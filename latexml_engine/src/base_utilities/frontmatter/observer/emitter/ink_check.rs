//! Whether the flush will print the ink the rehearsal read. LaTeXML's own question: TeX typesets the block once, the flush
//! digests its parts again after the names, so in a loop over a counter, `\ifnum\ac<3 \csname\the\ac name\endcsname …`, a run
//! may print another name or none (2504.13757, 2010.11186).

use std::collections::BTreeMap;

use latexml_core::token::AUTHOR_PROV_POS_MASK;

use super::{
  super::{
    events::{Event, EventKind},
    rehearsal::{footnotes_carried, for_the_check, set_footnotes_carried},
    resolver::{Assoc, Resolved, entry_span_in},
  },
  content::Field,
  dom::norm,
  emit::{event_run_at, flush_place},
  plan::contact_key,
  *,
};
use crate::base_utilities::frontmatter::classify::SEPARATOR_LINE_BREAKS;

/// How many times the runs are digested, those that failed left out.
const ROUNDS: usize = 3;

/// An event's ink and the run the writer takes it from.
struct Run {
  /// its own positions, the field's
  at:     (u16, u16),
  kind:   EventKind,
  text:   String,
  /// the inks in it: a name's one each, several of one command (`\textit{\today}`, its comma parting them)
  inks:   Vec<String>,
  tokens: Vec<Token>,
  /// whether a conditional read a token of it
  tested: bool,
}

/// The positions of the inks of `events` the flush would print otherwise ([`super::super::group_steps::FieldFrames::unlike`]),
/// in a field one of whose runs holds a conditional: the runs are digested once more, in the flush's order
/// ([`in_flush_order`]). `digest` rehearses tokens as `field` was, `declared` the definitions its tokens made.
fn unlike_inks(
  field: &Field,
  events: &[Event],
  declared: &[Event],
  written: Option<(usize, &Resolved)>,
  mut digest: impl FnMut(&Tokens) -> Result<Option<Vec<Event>>>,
) -> Result<Vec<(u16, u16)>> {
  let mut runs = runs_of(field, events);
  let mut unlike = Vec::new();
  if !runs.iter().any(|run| run.tested) {
    return Ok(unlike);
  }
  if let Some((index, resolved)) = written {
    runs = in_flush_order(runs, events, index, resolved);
  }
  let at = |p: u16| usize::from(p).checked_sub(field.base);
  let lead: Vec<Token> = declared
    .iter()
    .filter_map(|e| field.tokens.get(at(e.span?.0)?..at(e.span?.1)?))
    .flatten()
    .copied()
    .collect();
  // (one left out, written from its text, steps nothing for those after it: they are digested again without it. A note is
  // never left out, `item_call` takes its call's argument; and no answer, a block past the positions or the allowance, refuses none)
  for _ in 0..ROUNDS {
    let Some(printed) = print_again(&runs, &lead, field.base, &mut digest)? else {
      break;
    };
    let before = runs.len();
    let mut printed = printed.into_iter();
    runs.retain(|run| {
      let kept = printed.next().unwrap_or(true) || run.kind == EventKind::Note;
      if !kept {
        unlike.push(run.at);
      }
      kept
    });
    if runs.len() == before {
      break;
    }
  }
  Ok(unlike)
}

/// `runs` of the block at ledger `index` as the flush digests them: the names, then the items as [`flush_place`] has them. Left
/// out is what the flush writes as its text: an address read in a text ([`super::emit`]'s `item_call`), an ink of neither.
fn in_flush_order(runs: Vec<Run>, events: &[Event], index: usize, resolved: &Resolved) -> Vec<Run> {
  let creators = resolved.creators.iter().filter(|c| c.source == index);
  let names: Vec<String> = creators.map(|c| norm(&c.name)).collect();
  let items: Vec<((u16, u16), &Assoc)> = (resolved.creators.iter())
    .flat_map(|c| c.affiliations.iter().chain(&c.contacts).chain(&c.notes))
    .chain(&resolved.block)
    .filter_map(|item| match item.source {
      // (its whole entry, as `item_call` writes it: the piece after a comma is its ink too)
      Some((source, Some(span))) if source == index => {
        let whole = entry_span_in(events, span, &contact_key(item).1);
        Some((whole.unwrap_or(span), item))
      },
      _ => None,
    })
    .collect();
  let mut placed: Vec<_> = runs
    .into_iter()
    .filter_map(|run| {
      let is_name = run.kind == EventKind::Name;
      let holding: Vec<&Assoc> = items
        .iter()
        .filter(|((s, t), _)| *s <= run.at.0 && run.at.1 <= *t)
        .map(|&(_, item)| item)
        .collect();
      // (one no item holds is a part of a name, or what the reading writes as text)
      let is_named = |name: &String| {
        (run.inks.iter()).any(|ink| name == ink || holding.is_empty() && name.contains(ink))
      };
      if is_name && names.iter().any(is_named) {
        return Some((None, run));
      }
      let digested = holding
        .iter()
        .filter(|item| !(is_name && item.role == "email"));
      let place = digested.map(|item| flush_place(item)).min()?;
      Some((Some(place), run))
    })
    .collect();
  placed.sort_by_key(|(place, _)| *place);
  placed.into_iter().map(|(_, run)| run).collect()
}

/// The runs the inks of `events` are written from, each once. The names one command prints (one position of their own:
/// `\textit{\loc}`, "Paris, France") are one run printing them all, never a name cut out beside another (`\textbf{A, B}`).
fn runs_of(field: &Field, events: &[Event]) -> Vec<Run> {
  let mut runs: Vec<Run> = Vec::new();
  let mut taken = BTreeMap::new();
  for (at, run) in events.iter().filter_map(|e| run_of(field, events, e)) {
    match taken.get(&at) {
      None => {
        taken.insert(at, runs.len());
        runs.push(run);
      },
      Some(&first) => {
        let first: &mut Run = &mut runs[first];
        if run.kind == EventKind::Name && first.kind == run.kind && first.at == run.at {
          first.text.push_str(&run.text);
          first.inks.extend(run.inks);
        }
      },
    }
  }
  runs
}

/// The run `event`'s ink is written from and where it stands in the field, `None` for one with no ink or no run.
fn run_of(field: &Field, events: &[Event], event: &Event) -> Option<((usize, usize), Run)> {
  let at = |p: u16| usize::from(p).checked_sub(field.base);
  let text = norm(&event.text);
  if text.is_empty() {
    return None;
  }
  let span = event.span?;
  let (own, text, tokens, from, end) = match event.kind {
    EventKind::Name => {
      let (tokens, (from, _), end, _) = event_run_at(field, events, (event, event), None, &[])?;
      (event.marks.unwrap_or(span), text, tokens, from, end)
    },
    EventKind::Contact | EventKind::Note => {
      let from = at(span.0)?;
      let (tokens, end) = field.content_of((from, at(span.1)?), 0, from)?;
      // (a list of addresses one command prints is one run: `\{a,b\}@x.org`)
      let text = inks_in(events, &event.kind, field.base + from..field.base + end);
      (span, text, tokens.unlist(), from, end)
    },
    _ => return None,
  };
  let run = Run {
    at: own,
    kind: event.kind.clone(),
    inks: vec![text.clone()],
    text,
    tokens,
    tested: field.holds_a_test(from, end),
  };
  Some(((from, end), run))
}

/// The ink of the events of `kind` that start in `at`, field positions.
fn inks_in(events: &[Event], kind: &EventKind, at: std::ops::Range<usize>) -> String {
  events
    .iter()
    .filter(|e| {
      e.kind == *kind
        && e
          .span
          .is_some_and(|(start, _)| at.contains(&usize::from(start)))
    })
    .map(|e| norm(&e.text))
    .collect()
}

/// Whether each of `runs`, digested in order, prints its ink again, each in a group on a line of its own as the items are
/// written; `None` where no rehearsal said.
fn print_again(
  runs: &[Run],
  lead: &[Token],
  base: usize,
  digest: &mut impl FnMut(&Tokens) -> Result<Option<Vec<Event>>>,
) -> Result<Option<Vec<bool>>> {
  let mut tokens = lead.to_vec();
  let mut lines = Vec::with_capacity(runs.len());
  for run in runs {
    let start = base + tokens.len();
    tokens.push(T_BEGIN!());
    tokens.extend_from_slice(&run.tokens);
    tokens.push(T_END!());
    lines.push(start..base + tokens.len());
    tokens.push(T_CS!(SEPARATOR_LINE_BREAKS[0]));
  }
  if base + tokens.len() > usize::from(AUTHOR_PROV_POS_MASK) {
    return Ok(None);
  }
  let Some(events) = digest(&Tokens::new(tokens))? else {
    return Ok(None);
  };
  Ok(Some(
    runs
      .iter()
      .zip(lines)
      .map(|(run, line)| inks_in(&events, &run.kind, line) == run.text)
      .collect(),
  ))
}

/// [`unlike_inks`] with `rehearse`, its reads the check's own ([`for_the_check`]) and the conditionals as they were after.
/// `written`: the block's ledger index and the reading its items are written from; none for a call's content, its pieces
/// digested as they stand.
pub(in crate::base_utilities::frontmatter::observer) fn check_inks(
  field: &Field,
  events: &[Event],
  declared: &[Event],
  written: Option<(usize, &Resolved)>,
  rehearse: impl FnMut(&Tokens) -> Result<Option<Vec<Event>>>,
) -> Result<Vec<(u16, u16)>> {
  if field.frames.conditionals.is_empty() {
    return Ok(Vec::new());
  }
  let mark = StomachMark::take();
  let carried = footnotes_carried();
  let unlike = for_the_check(|| unlike_inks(field, events, declared, written, rehearse));
  set_footnotes_carried(carried);
  mark.restore();
  unlike
}
