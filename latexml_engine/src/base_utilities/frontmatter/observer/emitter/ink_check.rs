//! Whether a run holding a conditional or a part of one ([`Field::content_cut`]) prints, digested again, the ink the
//! rehearsal read there: in a loop over a counter, `\ifnum\ac<3 \csname\the\ac name\endcsname …`, it may print another name
//! or none (2504.13757, 2010.11186).

use std::collections::BTreeSet;

use latexml_core::token::AUTHOR_PROV_POS_MASK;

use super::{
  super::{
    events::{Event, EventKind},
    rehearsal::{footnotes_carried, for_the_check, set_footnotes_carried},
  },
  content::Field,
  dom::norm,
  emit::event_run_at,
  *,
};
use crate::base_utilities::frontmatter::classify::SEPARATOR_LINE_BREAKS;

/// How many times the runs are digested, those that failed left out: past it every run holding a conditional is refused.
const ROUNDS: usize = 3;

/// An event's ink and the run the writer takes it from.
struct Run {
  /// its own positions, the field's
  at:     (u16, u16),
  kind:   EventKind,
  text:   String,
  tokens: Vec<Token>,
  /// whether a conditional read a token of it
  tested: bool,
}

/// The positions of the inks of `events` whose runs print something else, in a field one of whose runs holds a conditional
/// ([`super::super::group_steps::FieldFrames::unlike`]). `digest` rehearses tokens as `field` was, `declared` the
/// definitions its tokens made. The runs are digested in order, each in a group on a line of its own, as the items are
/// written; then each twice more, what a run reads moved on (the names, then the rest from the last one back, as they are
/// written after the names): one that prints the same both times steps nothing itself, and must print its ink there too.
fn unlike_inks(
  field: &Field,
  events: &[Event],
  declared: &[Event],
  mut digest: impl FnMut(&Tokens) -> Result<Option<Vec<Event>>>,
) -> Result<Vec<(u16, u16)>> {
  let mut taken = BTreeSet::new();
  let mut runs: Vec<Run> = events
    .iter()
    .filter_map(|e| run_of(field, events, e, &mut taken))
    .collect();
  let at = |p: u16| usize::from(p).checked_sub(field.base);
  let lead: Vec<Token> = declared
    .iter()
    .filter_map(|e| field.tokens.get(at(e.span?.0)?..at(e.span?.1)?))
    .flatten()
    .copied()
    .collect();
  let mut unlike = Vec::new();
  if !runs.iter().any(|run| run.tested) {
    return Ok(unlike);
  }
  // (one left out, written from its text, steps nothing for those after it: they are digested again without it)
  for _ in 0..ROUNDS {
    let Some(printed) = print_again(&runs, &lead, field.base, &mut digest)? else {
      break;
    };
    let before = runs.len();
    let mut printed = printed.into_iter();
    runs.retain(|run| {
      let kept = printed.next().unwrap_or(false);
      if !kept {
        unlike.push(run.at);
      }
      kept
    });
    if runs.len() == before {
      return Ok(unlike);
    }
  }
  unlike.extend(runs.iter().filter(|run| run.tested).map(|run| run.at));
  Ok(unlike)
}

/// The run `event`'s ink is written from, `None` for one with no ink, no run, or a run an event before it has (`taken`).
fn run_of(
  field: &Field,
  events: &[Event],
  event: &Event,
  taken: &mut BTreeSet<(usize, usize)>,
) -> Option<Run> {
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
  taken.insert((from, end)).then(|| Run {
    at: own,
    kind: event.kind.clone(),
    text,
    tokens,
    tested: field.holds_a_test(from, end),
  })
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

/// Whether each of `runs` prints its ink again ([`unlike_inks`]); `None` where no rehearsal said.
fn print_again(
  runs: &[Run],
  lead: &[Token],
  base: usize,
  digest: &mut impl FnMut(&Tokens) -> Result<Option<Vec<Event>>>,
) -> Result<Option<Vec<bool>>> {
  let mut tokens = lead.to_vec();
  let mut lines = Vec::new();
  let is_name = |(_, run): &(usize, &Run)| run.kind == EventKind::Name;
  let names = runs.iter().enumerate().filter(is_name);
  let others = runs.iter().enumerate().rev().filter(|run| !is_name(run));
  let again = names.chain(others).flat_map(|run| [run, run]);
  for (n, run) in runs.iter().enumerate().chain(again) {
    let start = tokens.len();
    tokens.push(T_BEGIN!());
    tokens.extend_from_slice(&run.tokens);
    tokens.push(T_END!());
    lines.push((n, start..tokens.len()));
    tokens.push(T_CS!(SEPARATOR_LINE_BREAKS[0]));
  }
  if base + tokens.len() > usize::from(AUTHOR_PROV_POS_MASK) {
    return Ok(None);
  }
  let Some(events) = digest(&Tokens::new(tokens))? else {
    return Ok(None);
  };
  let mut inks: Vec<Vec<String>> = vec![Vec::new(); runs.len()];
  for (n, line) in lines {
    let line = base + line.start..base + line.end;
    inks[n].push(inks_in(&events, &runs[n].kind, line));
  }
  Ok(Some(
    runs
      .iter()
      .zip(inks)
      .map(|(run, ink)| ink[0] == run.text && (ink[1] == run.text || ink[1] != ink[2]))
      .collect(),
  ))
}

/// [`unlike_inks`] with `rehearse`, its reads the check's own ([`for_the_check`]) and the conditionals as they were after.
pub(in crate::base_utilities::frontmatter::observer) fn check_inks(
  field: &Field,
  events: &[Event],
  declared: &[Event],
  rehearse: impl FnMut(&Tokens) -> Result<Option<Vec<Event>>>,
) -> Result<Vec<(u16, u16)>> {
  if field.frames.conditionals.is_empty() {
    return Ok(Vec::new());
  }
  let mark = StomachMark::take();
  let carried = footnotes_carried();
  let unlike = for_the_check(|| unlike_inks(field, events, declared, rehearse));
  set_footnotes_carried(carried);
  mark.restore();
  unlike
}
