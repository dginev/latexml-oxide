//! The one added step at the flush (`docs/parity/FRONTMATTER_SINGLE_ENGINE_PLAN.md`, Route D; OXIDIZED_DESIGN_DIVERGENCES
//! #980), the one engine since the old driver's deletion: for a paper with an author block read, the queued creators and
//! their annotations are replaced by Perl's own calls built from the reading
//! (`Resolved`) — `\lx@add@frontmatter@now{ltx:creator}`,
//! `\lx@annotate@frontmatter@now{ltx:creator}{ltx:contact}`, `\lx@add@thanks` — the owners by Perl's `label=` and
//! `annotations=`. What Perl's `\lx@add@authors` (Base_Utility.pool.ltxml:687) cuts with `SplitTokens` at the call, this
//! cuts at the digested list's positions, as digested material doesn't exist at the call. A token slice is the API's
//! argument; where it's cut comes from the events' spans.

use std::{
  cell::OnceCell,
  collections::{BTreeMap, BTreeSet, btree_map::Entry as Entry2},
  rc::Rc,
};

use latexml_core::{
  definition::{expandable::Expandable, origin::DefinitionOrigin},
  document::tag::RawFrontmatter,
  state::current_meanings_where,
  token::TOKEN_ENDCSNAME,
};
use rustc_hash::FxHashSet;

use super::{
  address_cut::{
    EntryCut, cut_entry_call, cut_mail_call, entry_cuts, span_tokens_cut, span_tokens_within,
  },
  calls::{document_note_call, note_call_end},
  content::{arguments_end, reads_definition, reads_no_argument, reads_past},
  dom::{Kind, norm},
  ink_check::check_inks,
  plan::{self, Key, Owner, api_call},
  repart::{crosses_columns, entry_span, joined_across_cells, prefix_tokens},
  *,
};
use crate::{
  base_utilities::{
    defs::{
      author_macros::KEPT_WHOLE,
      frontmatter_api::{BLOCK_CREATOR, CORRESPONDING, LABEL_PRINTS, PRINTED_LABEL, STOPGAP_ENTRY},
      frontmatter_fields::{
        TITLE_MARK_STEP, orcid_icon_link, title_notes_print_marks, under_author_markup,
      },
    },
    frontmatter::{
      classify::shared_call_item,
      fallback::{
        PerlAuthorBranch, PerlCalls, perl_author_branch, perl_author_calls,
        tabular_juggles_in_a_whole_block, whole_block_author,
      },
      insert::{
        FOOTNOTE_TEXT, MARK_FROM_COUNTER, MARK_IN_TEXT, MARK_UNKNOWN, NAME_MARK, NAME_PRINTED,
      },
      observer::{
        events::{
          self as events, BreakKind, EventKind, Formula, InkTable, SepKind, font_declaration,
          inked, lex_with_inks, text_font_command,
        },
        field_notes::{FieldCreator, HeldExpansion},
        group_steps::FieldFrames,
        ledger::{
          ApiCall, AuthorBlock, MarkLedEntry, Unsaid, annotated_parent, content_text,
          field_stamped, symbol,
        },
        policy::{self, TitleMarks},
        reading::{UNFOLD_LEVELS, unfold_held_names},
        rehearsal::{Rehearsal, rehearse},
        resolver::{
          BlockCheck, LostInk, MarkBy, MarkLedger, NameMark, RCreator, RuleDrop, Side, Written,
          check_blocks, contact_parts, creator_call, creator_call_level, creator_call_pieces,
          is_creator_call, labelseq_pieces, merged_names, note_shows, own_email_label,
          printed_email_label, read_events, shares_the_row, split_pieces, split_pieces_as,
          uncoordinated_marks, words_of,
        },
      },
      place::DEFERRED_TO_FLUSH_END,
      relocate::{BLOCK_ZONE, FOOTER_ZONE},
    },
  },
  latex_constructs::{FOOTNOTE_VALUE, TITLE_CELL_DECLARED, TITLE_CELL_ENTER},
};

/// The State value saying a flush emitted: the ledger's
/// generation whose reading the last emit wrote to its end ([`Ledger::generation`]), which a later flush with nothing queued
/// and nothing new read writes again as nothing. A State value, as a speculative run's flush is undone with it.
const EMITTED: &str = "lx_fm_emitted";

/// Whether a flush of this conversion emitted.
pub(in crate::base_utilities) fn emitted() -> bool { lookup_value(EMITTED).is_some() }
/// The State value holding the labels the names this flush writes show, `\u{1}`-separated: the superscripts they keep
/// and print ([`per_author_marks`]), no `\\inst` and no creator call's own label (OD #1009; 1209.0041). Reset at each
/// flush, the outer flush's restored after it (`place::digest_front_matter`).
pub(in crate::base_utilities) const NAMES_SHOWN_LABELS: &str = "lx_fm_names_shown_labels";

/// Whether the names this flush writes show `label` ([`NAMES_SHOWN_LABELS`]): a binding list's entry it labels shows
/// its mark (`frontmatter_api::MARK_SHOWN_WITH_NAMES`; 2505.02655's `\\inst{1,3}\\textsuperscript{(\\Letter)}` shows none).
pub(in crate::base_utilities) fn names_show_label(label: &str) -> bool {
  lookup_string(NAMES_SHOWN_LABELS)
    .split('\u{1}')
    .any(|shown| shown == label)
}
/// The State value true inside `\\lx@frontmatter@itemonly`: what an item's content marks labels nothing, the reading's
/// labels stand (`with_pending_entry_attr`).
pub(in crate::base_utilities) const EMITTING: &str = "lx_fm_emitting";
/// The State mappings of what earlier flushes emitted, as `num_<tag>` counts (Perl's way of carrying a flush's counts):
/// a creator's `source#letters#place` to its `role:N`, and an item's `owner|kind|text` (and a ledger call a flush digested
/// as queued, `taken|<index>`: [`take_digested`]).
const EMITTED_CREATORS: &str = "lx_fm_emitted_creators";
const EMITTED_ITEMS: &str = "lx_fm_emitted_items";
/// The State value true while a flush digests an item the emitter wrote from an author block whose rehearsal ran a
/// frontmatter setter making no creator (`AuthorBlock::queued`), where [`recover_queued`] wrote that block's entries as
/// queued, at this flush or an earlier one: the item's command opens with `\lx@frontmatter@setters@of{<the block's
/// ledger index>}`, which sets it ([`setters_recovered`]; `place::digest_queued_entry` clears it for every entry), and
/// `\lx@add@frontmatter@now` writes nothing under it, so each setter writes its entry once — ejpecp's
/// `\AUTHORS{Rick Durrett\footnote{Duke University \EMAIL{rtd@math.duke.edu}} }`, whose note written from its argument
/// wrote a second `<note role="email">` (1406.5876, 1904.02213, 1904.07135, 2206.01959).
pub(in crate::base_utilities) const SETTERS_RECOVERED: &str = "lx_fm_setters_recovered";

/// Whether [`recover_queued`] wrote the entries the setters of the author block at ledger index `index` queued, at this
/// flush or an earlier one ([`SETTERS_RECOVERED`]).
pub(in crate::base_utilities) fn setters_recovered(index: &str) -> bool {
  lookup_mapping(EMITTED_ITEMS, &s!("recovered|{index}")).is_some()
}

/// Whether the ledger entry at `index` is an author block whose rehearsal ran a frontmatter setter making no creator
/// (`AuthorBlock::queued`), whose entries [`recover_queued`] writes.
fn block_ran_setters(index: usize) -> bool {
  with_ledger(
    |ledger| matches!(ledger.entries().get(index), Some(Entry::Author(block)) if !block.queued.is_empty()),
  )
}

/// The State value saying a flush wrote the author block's own creator ([`block_creator`]).
const BLOCK_CREATOR_WRITTEN: &str = "lx_fm_block_creator";
/// Whether a flush wrote the author block's own creator ([`block_creator`]), which `relocate_annotations` then settles.
pub(in crate::base_utilities) fn block_creator_written() -> bool {
  lookup_value(BLOCK_CREATOR_WRITTEN).is_some()
}

/// `\lx@add@frontmatter@now`, the flush's own creator call.
fn add_now() -> Token { T_CS!("\\lx@add@frontmatter@now") }

/// Tokens of an internal string.
fn internal(text: &str) -> Vec<Token> {
  mouth::tokenize_internal(TeXString::assembled(text.to_string())).unlist()
}

/// Tokens of a key list `keys`, its values characters: its structure (`=`, `,`, braces, a command) as [`internal`] reads it,
/// every other special a character of catcode other. A key's value is digested, and what the reading wrote back into it is
/// text (a label, a mark, a name): `mark={#}` of the legend `\textsuperscript{\#}Corresponding author.` read `#` as a
/// parameter there (2607.18332), a cleaned label's `_` a subscript (1910.05766).
pub(super) fn key_tokens(keys: &str) -> Vec<Token> {
  // (the catcodes `internal` gives a special that no key list's structure is)
  const SPECIALS: [Catcode; 6] = [
    Catcode::MATH,
    Catcode::ALIGN,
    Catcode::PARAM,
    Catcode::SUPER,
    Catcode::SUB,
    Catcode::ACTIVE,
  ];
  let mut out = Vec::new();
  for (i, part) in keys.split('%').enumerate() {
    if i > 0 {
      out.push(T_OTHER!("%"));
    }
    out.extend(internal(part).into_iter().map(|t| {
      if SPECIALS.contains(&t.get_catcode()) {
        T_OTHER!(t.with_str(|s| s.to_string()))
      } else {
        t
      }
    }));
  }
  out
}

/// The key `annotations={…}` holding `labels` as plain characters, as a label is written back elsewhere
/// (`frontmatter_stores.rs`'s legend note): the key's value is digested, and a cleaned label holds the `_` its spaces
/// became (`affiliation:D._Kopta_et_al.`, authblk's `\author[D. Kopta et al.]`, 1910.05766), an error in text mode as
/// `internal`'s subscript.
fn annotations_key(labels: &str) -> Vec<Token> {
  let mut key = key_tokens("annotations=");
  key.push(T_BEGIN!());
  key.extend(ExplodeText!(labels));
  key.push(T_END!());
  key
}

/// Records `mark`, printed on a name its written name leaves out, with the `labels` it requests: the glyph it printed —
/// a glued mark parted into requests its whole ([`NameMark::whole`]), BESIII's `$^{50A,50C}$` "50A,50C" beside its entry
/// 50, never "A,C" (1705.11109, 1507.02068, 2204.09614), one mark for all its pieces; else the label's glyph
/// (`insert::unanswered_mark_text`).
fn left_mark(left: &mut Vec<(Vec<String>, String)>, mark: &NameMark, labels: &[String]) {
  match &mark.whole {
    Some(whole) => match left.iter_mut().find(|(_, glyph)| glyph == whole) {
      Some((pieces, _)) => pieces.extend(labels.iter().cloned()),
      None => left.push((labels.to_vec(), whole.clone())),
    },
    None => {
      for label in labels {
        let mark = label.strip_prefix("affiliation:").unwrap_or(label);
        left.push((
          vec![label.clone()],
          unanswered_mark_text(mark).unwrap_or_default(),
        ));
      }
    },
  }
}

/// The marks a written name leaves out ([`left_mark`]), each where its name ends, keyed by the labels it requests
/// (`\lx@frontmatter@namemark`, OD #1061): `insert::settle_name_marks` drops those an entry answers.
fn left_marks(left: &[(Vec<String>, String)]) -> Vec<Token> {
  left
    .iter()
    .flat_map(|(labels, glyph)| {
      let labels: Vec<Token> = ExplodeText!(&labels.join(",")).into_iter().collect();
      let glyph: Vec<Token> = ExplodeText!(glyph).into_iter().collect();
      cs_group(NAME_MARK, &[&labels, &glyph])
    })
    .collect()
}

/// The key `_corresponding=true` on a creator the reading marks the corresponding author ([`RCreator::corresponding`]), which
/// the Link step of an entry's addresses reads for the one address left of several carriers (`insert::link_entry_addresses`,
/// repro llncs_legend_corresponding_author_takes_the_left_address); empty for any other.
fn corresponding_key(c: &RCreator) -> Vec<Token> {
  if !c.corresponding {
    return Vec::new();
  }
  let mut key = vec![T_OTHER!(",")];
  key.extend(key_tokens(&s!("{CORRESPONDING}=true")));
  key
}

/// `f` on the rehearsed block at ledger index `index`, else `default`.
fn with_block<R>(index: usize, default: R, f: impl FnOnce(&AuthorBlock, &[Event]) -> R) -> R {
  with_ledger(|ledger| match ledger.entries().get(index) {
    Some(Entry::Author(block)) => match &block.outcome {
      Outcome::Events { events, .. } => f(block, events),
      _ => default,
    },
    _ => default,
  })
}

/// The entry `assoc` of a block the emitter writes as the call labelled `item`, where a mark of its label leads it — the
/// last event before its span past what prints no word (the `)` of 2204.02412's `(CAP$^3$), New York University Abu
/// Dhabi`) — in its `\\and` column ([`MarkLedEntry`]). A cut list's marks are cut at the queue by the same reading
/// (`calls::split_marked_pieces`), a glued one no entry's.
fn labelled_entry(item: &str, assoc: &Assoc) -> Option<MarkLedEntry> {
  let label = assoc.label.clone()?;
  let (index, Some((start, end))) = assoc.source? else {
    return None;
  };
  with_block(index, None, |_, events| {
    let before = |e: &Event| e.span.is_some_and(|(_, t)| t <= start);
    let column = events
      .iter()
      .filter(|e| matches!(e.kind, EventKind::Sep(SepKind::And(_) | SepKind::Column(_))))
      .filter(|e| before(e))
      .count();
    let at = events.iter().rposition(|e| {
      before(e)
        && !(e.kind == EventKind::Name && words_of(&e.text).next().is_none())
        && !matches!(e.kind, EventKind::Sep(SepKind::Gap { .. }))
    })?;
    let lead = &events[at];
    if lead.kind != EventKind::Mark {
      return None;
    }
    // (the ink it is glued to, a separator's word between at most: `calls::split_marked_pieces`'s reading)
    let ink = |i: usize| {
      let e: &Event = &events[i];
      (e.kind == EventKind::Name && words_of(&e.text).next().is_some()).then_some(e.span)?
    };
    let mut words = Vec::new();
    let glued = match at.checked_sub(1).map(|i| (i, &events[i].kind)) {
      _ if lead.line_first => None,
      Some((i, EventKind::Sep(SepKind::Word(word)))) => {
        words.push(word.clone());
        i.checked_sub(1).and_then(ink)
      },
      Some((i, _)) => ink(i),
      None => None,
    };
    words.extend(words_of(&lead.text));
    Some(MarkLedEntry {
      item: item.to_string(),
      list: (index, column),
      label,
      entry: (start, end, norm(&assoc.text)),
      mark: lead.span,
      glued,
      words,
    })
  })
}

/// `\cs{arg}…`
fn cs_group(cs: &str, args: &[&[Token]]) -> Vec<Token> {
  let mut out = vec![T_CS!(cs)];
  for arg in args {
    out.push(T_BEGIN!());
    out.extend_from_slice(arg);
    out.push(T_END!());
  }
  out
}

/// `[keys]{content}` after `head`.
fn with_keys(head: Vec<Token>, keys: &str, content: &[Token]) -> Tokens {
  with_key_tokens(head, key_tokens(keys), content)
}

/// `[keys]{content}` after `head`, the keys tokens.
fn with_key_tokens(mut head: Vec<Token>, keys: Vec<Token>, content: &[Token]) -> Tokens {
  head.push(T_OTHER!("["));
  head.extend(keys);
  head.push(T_OTHER!("]"));
  head.push(T_BEGIN!());
  head.extend_from_slice(content);
  head.push(T_END!());
  Tokens::new(head)
}

/// `\lx@annotate@frontmatter@now{ltx:creator}{ltx:contact}[keys]{content}`.
pub(super) fn annotate_now(tag: &str, keys: &str, content: &[Token]) -> Tokens {
  let mut head = vec![T_CS!("\\lx@annotate@frontmatter@now")];
  head.extend(cs_group_args(&["ltx:creator", tag]));
  with_keys(head, keys, content)
}

fn cs_group_args(args: &[&str]) -> Vec<Token> {
  let mut out = Vec::new();
  for arg in args {
    out.push(T_BEGIN!());
    out.extend(internal(arg));
    out.push(T_END!());
  }
  out
}

/// The reading's text as tokens that print it: its specials as their commands (an OTHER `_` in OT1 prints `˙`: 2605.20715).
pub fn printed_text_tokens(text: &str) -> Vec<Token> {
  let mut out = Vec::new();
  for c in text.chars() {
    match c {
      '_' => out.push(T_CS!("\\_")),
      '#' => out.push(T_CS!("\\#")),
      '%' => out.push(T_CS!("\\%")),
      '&' => out.push(T_CS!("\\&")),
      '$' => out.push(T_CS!("\\$")),
      '{' => out.push(T_CS!("\\{")),
      '}' => out.push(T_CS!("\\}")),
      '~' => out.push(T_CS!("\\textasciitilde")),
      '^' => out.push(T_CS!("\\textasciicircum")),
      '\\' => out.push(T_CS!("\\textbackslash")),
      ' ' => out.push(T_SPACE!()),
      c => out.push(T_OTHER!(&c.to_string())),
    }
  }
  out
}

/// Where a queued call's key list opens and closes: its first `[` and `]` outside any group.
fn key_list_bounds(v: &[Token]) -> (Option<usize>, Option<usize>) {
  let mut depth = 0;
  let mut open = None;
  for (i, t) in v.iter().enumerate() {
    depth += t.group_step();
    if depth != 0 {
      continue;
    }
    if open.is_none() && t.get_catcode() == Catcode::OTHER && t.with_str(|s| s == "[") {
      open = Some(i);
    } else if open.is_some() && t.get_catcode() == Catcode::OTHER && t.with_str(|s| s == "]") {
      return (open, Some(i));
    }
  }
  (open, None)
}

/// Whether a queued call's key `key` places it — the keys the reading's own placement replaces: `label`, `labelseq`,
/// `annotate`, `owner`, `annotations` unless kept, and the internal `_` keys but `_kinded`, `_markshown` (read already),
/// `_fnpart` (the footnote it is part of, `FOOTNOTE_PART`), `_markfromcounter` (a mark its command prints, which no glyph
/// typed on a name is: `MARK_FROM_COUNTER`, sn-jnl's author notes, revSNJNLb S3), `_unread` (a line the flush's Kind step does not read,
/// frontmatter_stores.rs `displaced_entries`) and, where kept, `_zone` (where it prints).
fn routing_key(key: &str, keep_annotations: bool, zone: bool) -> bool {
  (key.starts_with('_')
    && !(matches!(
      key,
      "_kinded" | "_markshown" | "_fnpart" | "_unread" | MARK_FROM_COUNTER
    ) || (zone && key == "_zone")))
    || matches!(key, "label" | "labelseq" | "annotate" | "owner")
    || (key == "annotations" && !keep_annotations)
}

/// The key list of a queued call between its brackets `open` and `close`, cut at its top-level commas: each key's name
/// (trimmed, before any `=`), its tokens, and how many of them come before the `=`.
fn key_pairs(v: &[Token], open: usize, close: usize) -> Vec<(String, &[Token], usize)> {
  let mut pairs = Vec::new();
  let (mut depth, mut from) = (0, open + 1);
  for i in open + 1..=close {
    depth += v[i].group_step();
    if i == close
      || (depth == 0 && v[i].get_catcode() == Catcode::OTHER && v[i].with_str(|s| s == ","))
    {
      let pair = &v[from..i];
      let mut eq = 0;
      let key: String = pair
        .iter()
        .take_while(|t| !t.with_str(|s| s == "="))
        .inspect(|_| eq += 1)
        .map(|t| t.with_str(ToString::to_string))
        .collect::<String>()
        .trim()
        .to_string();
      pairs.push((key, pair, eq));
      from = i + 1;
    }
  }
  pairs
}

/// A queued call's tokens with its routing keys gone and `add` first: its other keys (`role`, `name`, …) stand. This reads
/// the API call's own key list, which `queue_front_matter`'s caller built, at its top-level commas: no TeX spelling.
fn rekeyed(
  command: &Tokens,
  add: &[Token],
  keep_annotations: bool,
  only: bool,
  zone: bool,
) -> Option<Tokens> {
  let v = command.unlist_ref();
  let (open, close) = key_list_bounds(v);
  let mut out: Vec<Token> = Vec::with_capacity(v.len() + 8);
  if let (Some(open), Some(close)) = (open, close) {
    out.extend_from_slice(&v[..=open]);
    out.extend_from_slice(add);
    // (a label its binding prints with the line, `_labelprints`: the call's label goes with it, in a key of its own,
    // `_printedlabel`, which says it prints, the reading's label replacing the call's — the Kind step for a legend reads it,
    // `insert::legend_mark`: authblk's `\\affil[*]{Corresponding author …}`, 2605.31330, 2201.11910; P2 NT, P2r2)
    let (mut label, mut prints) = (None, false);
    for (key, pair, eq) in key_pairs(v, open, close) {
      if !key.is_empty() && !routing_key(&key, keep_annotations, zone) {
        out.push(T_OTHER!(","));
        out.extend_from_slice(pair);
      }
      if key == "label" {
        label = pair.get(eq..);
      }
      prints |= key == LABEL_PRINTS;
    }
    if prints && let Some(label) = label {
      out.extend(internal(&s!(",{PRINTED_LABEL}")));
      out.extend_from_slice(label);
    }
    out.extend_from_slice(&v[close..]);
    return Some(call_tokens(out, only));
  }
  // (no keys: before the last group)
  let last = v.iter().rposition(|t| t.get_catcode() == Catcode::END)?;
  let mut depth = 0;
  let start = (0..=last).rev().find(|&i| {
    depth += v[i].group_step();
    depth == 0
  })?;
  out.extend_from_slice(&v[..start]);
  out.push(T_OTHER!("["));
  out.extend_from_slice(add);
  out.push(T_OTHER!("]"));
  out.extend_from_slice(&v[start..]);
  Some(call_tokens(out, only))
}

/// How many spaces `content` opens with, which print nothing there: an item's digestion skips them.
pub(super) fn leading_spaces(content: &[Token]) -> usize {
  content
    .iter()
    .take_while(|t| t.get_catcode() == Catcode::SPACE)
    .count()
}

/// `\\lx@frontmatter@itemonly{content}`: past the spaces a content opens with ([`leading_spaces`]).
pub(super) fn item_only(content: &[Token]) -> Vec<Token> {
  cs_group("\\lx@frontmatter@itemonly", &[
    &content[leading_spaces(content)..]
  ])
}

/// A call's tokens with its content, its last group, an emitted item's: its marks label nothing, and with `only` the API
/// calls in it are none.
fn call_tokens(mut call: Vec<Token>, only: bool) -> Tokens {
  call.pop();
  let mut depth = 0;
  let open = call.iter().rposition(|t| {
    depth += t.group_step();
    depth == 1
  });
  if let Some(open) = open {
    let inner = call.split_off(open + 1);
    if only {
      call.extend(item_only(&inner));
    } else {
      call.extend(cs_group(NAME_ITEM, &[&inner]));
    }
  }
  call.push(T_END!());
  Tokens::new(call)
}

/// The content of a note's span: the argument of the note command it covers (`\thanks{…}`, `\footnote[1]{…}`), by the
/// span's brace structure — but never an argument of plain characters printing less than the note `printed` (its
/// digested text): the command around it prints more, its argument no note, as SCITEPRESS's `\orcidAuthor{0000-…}`
/// (`\thanks{\epsfig{…}~https://orcid.org/#1}`) printing its link whole, never the id alone (2608.08994, 2202.03759).
fn note_argument(tokens: &Tokens, printed: Option<&str>) -> Option<Vec<Token>> {
  let argument = brace_argument(tokens)?;
  let plain = argument.iter().all(|t| {
    matches!(
      t.get_catcode(),
      Catcode::LETTER | Catcode::OTHER | Catcode::SPACE
    )
  });
  let text = || {
    argument
      .iter()
      .map(|t| t.with_str(str::to_string))
      .collect::<String>()
  };
  if plain && printed.is_some_and(|printed| norm(printed) != norm(&text())) {
    return None;
  }
  Some(argument)
}

/// [`note_argument`]'s argument, by the span's brace structure alone.
fn brace_argument(tokens: &Tokens) -> Option<Vec<Token>> {
  let v = tokens.unlist_ref();
  let mut at = v.iter().position(|t| t.get_catcode() != Catcode::SPACE)?;
  (v[at].get_catcode() == Catcode::CS).then_some(())?;
  at += 1;
  if v.get(at)?.with_str(|s| s == "[") {
    while !v.get(at)?.with_str(|s| s == "]") {
      at += 1;
    }
    at += 1;
  }
  (v.get(at)?.get_catcode() == Catcode::BEGIN).then_some(())?;
  let mut depth = 0;
  for (i, t) in v.iter().enumerate().skip(at) {
    depth += t.group_step();
    if depth == 0 {
      return v[i + 1..]
        .iter()
        .all(|t| t.get_catcode() == Catcode::SPACE)
        .then(|| v[at + 1..i].to_vec());
    }
  }
  None
}

/// `span` of the block at ledger index `index`, its end grown over what its call read past its last box and printed nothing
/// of: `\tikz\draw (0,0)--(1,0);`'s `;`, read as the path's end after the picture's last box, and the `}` closing a
/// `\thanks{… \tikz…;}` its last box leaves open (a note's span is its boxes', `events::deep_span`). Only those: spaces, one
/// `;`, the `\end{…}` of an environment the span opens (`\end{tikzpicture}`) and the closers of the groups the span leaves
/// open, never past a brace closing one it doesn't open, up to the next
/// event's start or the block's end, and stopping at the first command or other character — a `\and`, `\\` or `,` glued to
/// the picture is the block's separator, never the note's (`…\end{tikzpicture}\and Bob Baker`, `\tikz\node{Zebraword};\and
/// Bob Baker`: the note held the word "and", review revCR8 finding 1). Spaces after the last such token are not the call's. The
/// picture written whole is then its tokens as written (the rewritten `\tikz…` without its `;` erred "Giving up on this
/// path. Did you forget a semicolon?", CR5's textless repro, as Perl's split does), and such a note's argument balanced.
fn past_unprinted_tail(index: usize, span: (u16, u16)) -> (u16, u16) {
  with_block(index, span, |block, events| {
    fn starts(events: &[Event], from: u16, out: &mut Option<u16>) {
      for e in events {
        if let Some((s, _)) = e.span
          && s >= from
        {
          *out = Some(out.map_or(s, |o| o.min(s)));
        }
        starts(&e.inner, from, out);
        starts(&e.body, from, out);
      }
    }
    let mut next = None;
    starts(events, span.1, &mut next);
    let tokens = block.read_tokens().unlist_ref();
    let at = |p: u16| usize::from(p).checked_sub(block.range.0);
    let (Some(from), Some(to)) = (at(span.0), at(span.1)) else {
      return span;
    };
    let limit = next.and_then(at).unwrap_or(tokens.len()).min(tokens.len());
    if tokens.get(from..to).is_none() || from > limit {
      return span;
    }
    // (`\begin{name}`'s or `\end{name}`'s name, its group's characters, at `k`, and where the group ends: the environments
    // the span opens and doesn't close, whose `\end{…}` after its last box — a `tikzpicture`'s — its call read too, and
    // the name of one whose `\end` the span's last box is, `{tikzpicture}` after it. Token reads, as no box or event holds
    // what a call read past its last box: e0's pins raised for them, CR8b)
    let env_name = |k: usize| -> Option<(String, usize)> {
      let mut k = k;
      while tokens.get(k) == Some(&T_SPACE!()) {
        k += 1;
      }
      (tokens.get(k)?.get_catcode() == Catcode::BEGIN).then_some(())?;
      let close = tokens[k + 1..]
        .iter()
        .position(|t| t.get_catcode() != Catcode::LETTER && t.get_catcode() != Catcode::OTHER)?;
      let close = k + 1 + close;
      (tokens[close].get_catcode() == Catcode::END).then_some(())?;
      let name: String = tokens[k + 1..close]
        .iter()
        .map(|t| t.with_str(str::to_string))
        .collect();
      Some((name, close + 1))
    };
    let mut open: Vec<String> = Vec::new();
    let mut to = to;
    for (k, token) in tokens.iter().enumerate().take(to).skip(from) {
      if *token == T_CS!(ENV_BEGIN) {
        open.extend(env_name(k + 1).map(|(name, _)| name));
      } else if *token == T_CS!(ENV_END)
        && let Some((name, past)) = env_name(k + 1)
        && open.last() == Some(&name)
      {
        open.pop();
        to = to.max(past.min(limit));
      }
    }
    let mut depth: i32 = tokens[from..to].iter().map(Token::group_step).sum();
    // (one `;` ends a `\tikz` path: none past the span when the span's own last token is it — a text node's box reaches
    // past its path's `;`, `Ann Able \tikz\node{Zebraword};; Bob Baker` printing the second, review revCR8b finding 5)
    let ended = tokens[from..to].iter().rev().find(|t| **t != T_SPACE!()) == Some(&T_OTHER!(";"));
    let (mut at, mut end, mut semicolon) = (to, to, ended);
    while at < limit {
      let token = &tokens[at];
      let step = token.group_step();
      if *token == T_SPACE!() {
        at += 1;
        continue;
      }
      if *token == T_CS!(ENV_END)
        && let Some((name, past)) = env_name(at + 1)
        && open.last() == Some(&name)
        && past <= limit
      {
        open.pop();
        at = past;
        end = at;
        continue;
      }
      let unread_end = step < 0 && depth + step >= 0;
      let path_end = !semicolon && step == 0 && *token == T_OTHER!(";");
      if !(unread_end || path_end) {
        break;
      }
      semicolon |= path_end;
      depth += step;
      at += 1;
      end = at;
      if depth == 0 && step < 0 {
        break;
      }
    }
    u16::try_from(end + block.range.0).map_or(span, |end| (span.0, end))
  })
}

/// `end`, or past the letter, the control sequence or the group an accent sets, which the cover of its box stops short of, as
/// nothing prints there but through it (`Živkovi\\'c`, `Petri\\v{c}`, ``Chiriv\\`\\i``: 2406.17108, 1202.0103, 1709.03335): a
/// control sequence last, no event until past that. The argument as TeX reads an undelimited one: one token (a control word
/// such as `\\i` included) or a balanced group.
fn past_what_it_set(field: &Field, events: &[Event], end: usize) -> usize {
  let (tokens, pos) = (field.tokens, field.base + end);
  // (or the bytes a multi-byte character's first reads, under `inputenc`: `（李银杰）`, 2201.01905)
  let byte = |t: &Token| t.with_str(|s| s.chars().next().is_some_and(|c| !c.is_ascii()));
  if end > 0 && tokens.get(end - 1).is_some_and(byte) {
    let bytes = tokens[end..].iter().take_while(|t| byte(t)).count();
    let printed = events.iter().any(|e| {
      e.kind != EventKind::Layout
        && e
          .span
          .is_some_and(|(s, _)| usize::from(s) >= pos && usize::from(s) < pos + bytes)
    });
    return if printed { end } else { end + bytes };
  }
  // (`\a` and its selector are the accent they name, which reads the operand after them: `B\a'{e}` is `B\'{e}`,
  // latex.ltx:10005-10007; 2008.10659, 2008.12721)
  let accent = |i: usize| {
    let (selector, from) = match tokens.get(i + 1)?.get_catcode() {
      Catcode::BEGIN if tokens.get(i + 3)?.get_catcode() == Catcode::END => {
        (tokens.get(i + 2)?, i + 4)
      },
      _ => (tokens.get(i + 1)?, i + 2),
    };
    tabacckludge_command(tokens.get(i)?, selector).map(|accent| (accent, from))
  };
  let last = match end.checked_sub(1).and_then(|i| tokens.get(i)) {
    Some(t) if t.get_catcode() == Catcode::CS => accent(end - 1).or(Some((*t, end))),
    Some(_) => {
      (end.saturating_sub(4)..end).find_map(|i| accent(i).filter(|(_, from)| *from == end))
    },
    None => None,
  };
  // (a parameterless macro sets nothing after it: `\todaysdate\vspace{-3ex}` took the `\vspace` alone, which read the
  // wrapper's `\let` as its dimension, 2401.17245, 2505.18108, 2205.07842, 1807.07558, 1605.01407)
  let Some((last, from)) = last else {
    return end;
  };
  let at = (from..tokens.len())
    .find(|&i| tokens[i].get_catcode() != Catcode::SPACE)
    .unwrap_or(tokens.len());
  let before_a_command = tokens
    .get(at)
    .is_none_or(|t| t.get_catcode() == Catcode::CS);
  if reads_no_argument(&last, before_a_command) {
    return end;
  }
  // (a command there that reads arguments by its meaning is a call of its own, taken whole or not at all)
  let call = tokens.get(at).and_then(|_| arguments_end(tokens, at, true));
  let past = match tokens.get(at).map(Token::get_catcode) {
    _ if call.is_some() => match call.flatten() {
      Some(call_end) => call_end,
      None => return end,
    },
    Some(Catcode::LETTER | Catcode::OTHER | Catcode::CS) => at + 1,
    Some(_) if tokens[at].group_step() > 0 => {
      let mut depth = 0;
      (at..tokens.len())
        .find(|&i| {
          depth += tokens[i].group_step();
          depth == 0
        })
        .map_or(end, |close| close + 1)
    },
    _ => end,
  };
  let printed = events
    .iter()
    .filter(|e| e.kind != EventKind::Layout)
    .any(|e| {
      e.span.is_some_and(|(start, _)| {
        usize::from(start) >= pos && usize::from(start) < field.base + past
      })
    });
  if printed { end } else { past }
}

/// `at`, or past the `[…]` there.
fn past_option(tokens: &[Token], at: usize) -> usize {
  if tokens.get(at).is_none_or(|t| !t.with_str(|s| s == "[")) {
    return at;
  }
  tokens[at..]
    .iter()
    .position(|t| t.with_str(|s| s == "]"))
    .map_or(at, |close| at + close + 1)
}

/// Where the mark `s..t` of `tokens` ends: past its number (a `\footnotemark`'s, past its span: 2209.15209; one whose
/// span ends on its option's `[`, past a `\protect` before it: `\protect\endnotemark[2]`, 1703.08733) and past the
/// arguments of a macro printing it, its span the call alone (aiaa-tc's `\thanksibid{2}`, 1505.07844, 1411.3642,
/// 1602.00849; a preamble's `\footrecall{uva}`, 2503.21719, 2407.13730, 2606.19583: `content::arguments_end`).
fn mark_end(tokens: &[Token], s: usize, t: usize) -> usize {
  let t = past_option(tokens, s + 1)
    .max(past_option(tokens, t.saturating_sub(1)))
    .max(t);
  arguments_end(tokens, s, true)
    .flatten()
    .map_or(t, |end| end.max(t))
}

/// The span of a mark, note or formula separator `events[k]` of a block's field from its own first token (`base` the
/// field's first position): a span starts where the box before it began (the `\qquad` before it, the mark before it),
/// so it is cut at the end of the piece or spacing read before it and at `done`, where the run written before it ends;
/// `None` when nothing is left, the piece inside a run written already (review revSHGNEXT B1, P1).
fn own_span(events: &[Event], k: usize, base: usize, done: usize) -> Option<(usize, usize)> {
  let at = |p: u16| usize::from(p).checked_sub(base);
  let (s, t) = events[k].span.and_then(|(s, t)| Some((at(s)?, at(t)?)))?;
  let before = events[..k]
    .iter()
    .rev()
    .find(|e| {
      matches!(
        e.kind,
        EventKind::Sep(SepKind::Gap { .. }) | EventKind::Mark | EventKind::Note
      ) || (matches!(e.kind, EventKind::Sep(_)) && e.role.as_deref() == Some("math"))
    })
    .and_then(|e| at(e.span?.1))
    .filter(|&end| end < t)
    .unwrap_or(0);
  let s = s.max(before).max(done);
  (s < t).then_some((s, t))
}

/// A mark a macro call's expansion prints: no position of its own (`Event::own_at`, a `\\textsuperscript`'s) and no
/// formula or group but its cover, so its tokens are the call's, at the call's position (`token::inherit_field_prov`):
/// ptephy's `\\name{…}{1,\\ast}` (`#1\\lx@inst@mark{1}\\lx@inst@mark{\\ast}`) — not a document's `\\nm{Ann Able}{1}`
/// (`#1$^{#2}$`), whose formula mark is no call's (Known RED `omnibus_author_name_macros_with_marks_keep_them_red`); never a
/// mark a wrapper holds, `\\textbf{Yizheng Sun\\textsuperscript{1}}` (2606.08894), whose own
/// position is past the name's (OXIDIZED_DESIGN_DIVERGENCES #993 P3).
fn made_by_its_call(e: &Event) -> bool {
  e.span.is_some()
    && e.own_at.is_none()
    && e
      .formula
      .and_then(|f| f.span)
      .is_none_or(|f| Some(f) == e.span)
}

/// The tokens from the event `first` through `last` of a block: their boxes' covers' run, or their own tokens in the font they
/// print in where a cover is a wrapper's holding what else prints (`\\textbf{Ann, Bob}`, 2305.12182; a mark or a note after
/// the name, `\\textbf{Yan Yan$^{1}$\\thanks{…}}`, 2309.13682, 2212.02936, which the reading writes apart: P2 B) or past
/// an environment's opening, grown to what `grown` adds. `None` for a run in a formula holding more
/// (`$\\text{Ann}^{a},\\text{Bob}^{b}$`, 2602.01228), or no balanced one.
fn event_run(
  field: &Field,
  events: &[Event],
  ends: (&Event, &Event),
  grown: Option<(usize, usize)>,
  cuts: &[(usize, usize)],
) -> Option<Vec<Token>> {
  event_run_at(field, events, ends, grown, cuts).map(|(tokens, ..)| tokens)
}

/// A name's run as [`event_run_at`] takes it: its tokens, the run (from, to), where the tokens written end, and where it
/// reads on to past the name's cover.
type NameRun = (Vec<Token>, (usize, usize), usize, Option<usize>);

/// [`event_run`], the run of the block's tokens it was taken from (from, to), where the tokens written end (past
/// `to` where the run's balance or `content::Field::past_held_undefined` grew it), and where the run reads on to past
/// what the name's cover or its own tokens hold, over what an accent at its end sets ([`past_what_it_set`]), if it does.
pub(super) fn event_run_at(
  field: &Field,
  events: &[Event],
  (first, last): (&Event, &Event),
  grown: Option<(usize, usize)>,
  cuts: &[(usize, usize)],
) -> Option<NameRun> {
  let at = |p: u16| usize::from(p).checked_sub(field.base);
  let (start, end) = (at(first.span?.0)?, at(last.span?.1)?);
  let start = field.past_open_environment(start, end);
  let own_at = |e: &Event| {
    e.marks
      .filter(|_| e.kind == EventKind::Name)
      .and_then(|(s, t)| Some((at(s)?, at(t)?)))
  };
  let inside = |e: &Event| first.span <= e.span && e.span <= last.span;
  // (where the first name prints among the events, digestion order: what prints before it)
  let first_at = events
    .iter()
    .position(|e| e.kind == EventKind::Name && e.span == first.span && e.marks == first.marks)
    .unwrap_or(0);
  let first_own = own_at(first).map_or(start, |(own, _)| own);
  let last_own = own_at(last).map(|(_, own)| own);
  // (the cover its own tokens fill holds nothing else: most names)
  let filled = first_own <= start && own_at(last).is_some_and(|(_, own)| own >= end);
  let wider = !filled
    && events.iter().enumerate().any(|(i, e)| {
      let mark_at = e.formula.and_then(|f| f.span).map(|s| s.0).or(e.own_at);
      (e.kind == EventKind::Name
      && !inside(e)
      && own_at(e).is_some_and(|(own, _)| start <= own && own < end))
      // (a mark its cover holds before it, `\\textbf{$^2$Tencent Hunyuan}`, 2605.25195, or whose group opens before it,
      // `\\textbf{Yizheng Sun\\textsuperscript{1}}`, 2606.08894 — never a mark its call's expansion prints after the name,
      // at the call's position, before the name's own tokens: ptephy's `\\name{\\fname{Yoshiharu}
      // \\surname{Kawamura}}{1,\\ast}` (1304.2086's shape), written with the call, [`made_by_its_call`])
      || (e.kind == EventKind::Mark
        && (i < first_at || !made_by_its_call(e))
        && mark_at.and_then(at).is_some_and(|mark| start <= mark && mark < first_own))
      // (or a mark or a note after it, which the reading answers or writes apart: `\\textbf{Yan Yan$^{1}$\\thanks{…}}`
      // kept its answered mark on the name and wrote the note twice, 2309.13682, 2212.02936 — P2 B)
      || (matches!(e.kind, EventKind::Mark | EventKind::Note)
        && last_own.is_some_and(|own| {
          mark_at
            .or(e.span.map(|s| s.0))
            .and_then(at)
            .is_some_and(|mark| own <= mark && mark < end)
        }))
    });
  // (the names a formula holds have no run of their own)
  let formula = (field.formula_start(start), field.formula_end(end));
  let in_formula = (formula.0 < start || formula.1 > end)
    && events.iter().any(|e| {
      e.kind == EventKind::Name
        && !inside(e)
        && e
          .span
          .and_then(|s| at(s.0))
          .is_some_and(|s| formula.0 <= s && s < formula.1)
    });
  if in_formula || (wider && own_at(first).is_some_and(|(own, _)| field.formula_start(own) != own))
  {
    return None;
  }
  let (mut run_start, set_end, reads_on) = match (own_at(first), own_at(last)) {
    // (a name a creator call in the block printed is the call's name, its argument, the call left out: `\speaker{Ann Able}`
    // written again would add its creator twice, one with no name — the call's role is the creator's, `creator_role`)
    (Some((own, _)), Some((_, last))) if first.creator_call.is_some() => (own, last, false),
    // (past an environment the paper's macro opens there, whose call the first letter's cover starts at: `\parbox{…}{\bc Ann Able,
    // Bob Roe \ec}`, 1207.5684)
    (Some((own, _)), Some((_, last))) if wider => {
      (field.past_open_environment(own, last), last, true)
    },
    (_, Some((_, last))) => (start, end.max(last), true),
    _ => (start, end, true),
  };
  let read_on = reads_on
    .then(|| past_what_it_set(field, events, set_end))
    .filter(|&past| past > set_end);
  let mut run_end = read_on.unwrap_or(set_end);
  if let Some((s, t)) = grown {
    run_start = run_start.min(s);
    run_end = run_end.max(t);
  }
  let from = field.in_a_group(run_start, run_end);
  let (tokens, balanced_end) = field.content_cut((from, run_end), 0, run_start, cuts)?;
  // (never a run its balance grew over another name, one past the name's own run: an environment the names sit in opening
  // before the first, `\parbox{…}{\vspace{…}\begin{flushleft} Anja von der Linden$^{1,2,3}$\thanks{…}, Mark T. Allen$^{1,2}$,
  // … \end{flushleft}}`, whose first name's run took the environment whole, every name in one creator and each written again
  // (1208.0597) — its caller writes the name's text, counted)
  let other_name = events.iter().any(|e| {
    e.kind == EventKind::Name
      && !inside(e)
      && e
        .span
        .and_then(|span| Some((at(span.0)?, at(span.1)?)))
        .is_some_and(|(s, t)| from <= s && t <= balanced_end && (s < run_start || t > run_end))
  });
  if other_name {
    return None;
  }
  // (a run cut from its span's start digested in the font in effect there, which its switches change once,
  // `Event::lead_font`: `{\em\small Univ M}`; one cut from inside a wider cover in its first character's)
  let font = if wider {
    first.font.clone()
  } else {
    first.run_font()
  };
  let tokens = if wider || first_own <= start {
    in_its_font(font, tokens.unlist()).unlist()
  } else {
    tokens.unlist()
  };
  Some((tokens, (from, run_end), balanced_end, read_on))
}

/// The call a name or an item's tokens are written in, as Perl's `\lx@frontmatter@item` reads them.
const NAME_ITEM: &str = "\\lx@frontmatter@item";

/// A note's footnote step, as the title block digests it (`frontmatter_fields.rs`): a creator's notes written apart take
/// theirs beside its name ([`note_steps`]), a note before a mark its name prints past it in the name's tokens ([`block_names`]).
const FOOTNOTE_STEP: &str = "\\lx@title@footnote@step";

/// A block's name as [`block_names`] takes it: its tokens, the cites written after its text, the run (from, to) it was taken
/// from, the runs of the marks written past it, apart (each (from, to)), and where the notes start whose footnote steps its
/// tokens take, before a mark it prints past them ([`note_steps`] steps the others).
type BlockName = (
  Option<Vec<Token>>,
  Vec<Token>,
  Option<(usize, usize)>,
  Vec<(usize, usize)>,
  Vec<usize>,
);

/// The footnote counter's steps a block's notes take where they print, each note's on the creator whose name's run it is
/// in or follows (`runs`, by creator), after its name; a note before every name, or in a block none of whose names has a
/// run, on the block's first creator (`first`), before its name (review revNE2 A2): a note the emitter writes
/// apart (`note_call`) is digested after every creator, and its step there ran a later name's `\addtocounter{footnote}{-2}
/// \footnotemark` at the counter's 0, "Counter too large" (1507.05018, 2505.07115); off digests the `\thanks` in its
/// creator, as LaTeX's `\maketitle` steps it in place. A note a name's run holds is digested in it, its own step there;
/// a note before a mark its name prints past it is stepped in the name's tokens, before that mark (`stepped`,
/// [`block_names`]: 1610.06031). The steps of the bare `\footnotemark`s no name writes (`drops`, each its place and its
/// tokens: [`mark_dropped`]) go where they print too, among the notes' in print order.
fn note_steps(
  index: usize,
  runs: &[(usize, (usize, usize))],
  stepped: &BTreeSet<usize>,
  first: usize,
  drops: &[(usize, Vec<Token>)],
) -> Steps {
  let mut steps = Steps::new();
  let notes: Vec<usize> = with_block(index, Vec::new(), |block, events| {
    let at = |p: u16| usize::from(p).checked_sub(block.range.0);
    events
      .iter()
      .filter(|e| {
        e.kind == EventKind::Note && e.role.as_deref().is_some_and(|r| r.starts_with("thanks"))
      })
      .filter_map(|e| at(e.span?.0))
      .collect()
  });
  let notes = notes
    .into_iter()
    .filter(|at| !stepped.contains(at) && !runs.iter().any(|(_, (from, to))| from <= at && at < to))
    .map(|at| (at, vec![T_CS!(FOOTNOTE_STEP)]));
  for (at, tokens) in notes.chain(drops.iter().cloned()) {
    // (keyed by the creator and whether the step goes after its name)
    let owner = runs
      .iter()
      .filter(|(_, (from, _))| *from <= at)
      .map(|(i, _)| (*i, true))
      .next_back()
      .unwrap_or((first, false));
    let owned = steps.entry(owner).or_default();
    owned.push((at, tokens));
    owned.sort_by_key(|(at, _)| *at);
  }
  steps
}

/// The footnote counter's steps written beside the names (`note_steps`): per creator and whether after its name, each
/// step's place in its block and its tokens.
type Steps = BTreeMap<(usize, bool), Vec<(usize, Vec<Token>)>>;

/// A block's names' tokens: their marks with them where `marks` (a per-author class's block, whose names keep them printed as
/// Perl does), a `\\footnotemark` (what `relocate_footnote` moves its text to, 2203.12964) and an ORCID written on it, its logo in
/// the name as today's (2208.05251), in `on_names`; a `\\cite` with it always, a mark of no text of its own that the old reader
/// keeps in the personname (`name_takes_annotations`). `None` for a name its events don't spell, with the cites the
/// reading moved onto it from the remark its event opens (`Ann Able (for the\\cite{k} ATLAS Collaboration)`, review revG1
/// 3), which the writer writes after its text. With each name, the run of the block's tokens it was taken from (its offsets
/// in the block: [`note_steps`]).
fn block_names(
  index: usize,
  resolved: &Resolved,
  names: &[String],
  marks: bool,
  on_names: &mut BTreeSet<(usize, (u16, u16))>,
) -> Vec<BlockName> {
  with_ledger(|ledger| {
    let Some(Entry::Author(block)) = ledger.entries().get(index) else {
      return vec![(None, Vec::new(), None, Vec::new(), Vec::new()); names.len()];
    };
    let Outcome::Events {
      events, formulas, frames, held, ..
    } = &block.outcome
    else {
      return vec![(None, Vec::new(), None, Vec::new(), Vec::new()); names.len()];
    };
    let read = read_events(events);
    // (which name each mark and note beside spacing goes to: the reading's decision, `resolver::mark_ledger`)
    let none = MarkLedger::default();
    let ledger = resolved.mark_ledgers.get(&index).unwrap_or(&none);
    let found: Vec<(usize, &Event)> = read
      .iter()
      .enumerate()
      .filter(|(_, e)| e.kind == EventKind::Name && !norm(&e.text).is_empty())
      .collect();
    let field = Field {
      tokens: block.read_tokens().unlist_ref(),
      base: block.range.0,
      formulas,
      frames,
      held,
      aligned: aligned(events),
      groups: Default::default(),
    };
    let at = |p: u16| usize::from(p).checked_sub(block.range.0);
    let mut printed_at: BTreeMap<Option<(u16, u16)>, usize> = BTreeMap::new();
    for e in events
      .iter()
      .filter(|e| matches!(e.kind, EventKind::Name | EventKind::Contact))
    {
      *printed_at.entry(e.span).or_default() += 1;
    }
    type Taken = (Vec<Token>, (usize, usize), Vec<(usize, usize)>, Vec<usize>);
    // (what the names before wrote, their runs and the pieces past them: a later name's run takes none of it again)
    let mut written_before: Vec<(usize, usize)> = Vec::new();
    let mut name_tokens = |from: usize, to: usize| -> Option<Taken> {
      // (several events of one span: a macro the reading did not unfold printed them, one with parameters or a class's
      // (`reading::unfold_held_names`); `\\author{\\authorBlock}`, 2604.09547, is unfolded since AUT1)
      if found[from..=to]
        .iter()
        .any(|(_, e)| printed_at.get(&e.span).is_some_and(|n| *n > 1))
      {
        return None;
      }
      let is_orcid = |e: &Event| e.kind == EventKind::Contact && e.role.as_deref() == Some("orcid");
      let mark_kept = |e: &Event| {
        e.kind == EventKind::Mark
          && (marks || matches!(e.role.as_deref(), Some("footnotemark" | "cite")))
      };
      let beside =
        |e: &&Event| matches!(e.kind, EventKind::Mark | EventKind::Layout) || is_orcid(e);
      let (at_name, after_name) = (found[from].0, found[to].0 + 1);
      let mut grown = (usize::MAX, 0);
      if marks {
        for e in read[..at_name]
          .iter()
          .rev()
          .take_while(beside)
          .filter(|e| mark_kept(e) && e.line_first)
        {
          grown.0 = grown.0.min(at(e.span?.0)?);
        }
      }
      // (a kept mark whose cover holds the name's is the mark of the call that printed both, which is written whole, as it
      // digests to the name and its marks: ptephy's `\\name{Bob Baker}{2}` glued to the block's end, whose name's cover
      // stops short of the call, its arguments being the field's last tokens; written from inside the call, its marks'
      // argument was the name's text, "Bob Baker2" (repro `author_one_block/ptephy_author_list_glued_trailing_mark_leaves_the_name`, OD #993 P3).
      // Never a call printing another name)
      let names_span = found[from]
        .1
        .span
        .zip(found[to].1.span)
        .map(|(a, b)| (a.0, b.1));
      let other_name_in = |span: (u16, u16)| {
        read.iter().enumerate().any(|(i, e)| {
          e.kind == EventKind::Name
            && !norm(&e.text).is_empty()
            && !(found[from].0..=found[to].0).contains(&i)
            && e.span.is_some_and(|o| span.0 <= o.0 && o.1 <= span.1)
        })
      };
      let enclosing: Vec<(u16, u16)> = read
        .iter()
        .filter(|e| mark_kept(e) && made_by_its_call(e))
        .filter_map(|e| e.span)
        .filter(|span| {
          names_span.is_some_and(|name| span.0 < name.0 && name.1 <= span.1)
            && !other_name_in(*span)
        })
        .collect();
      for span in &enclosing {
        grown.0 = grown.0.min(at(span.0)?);
      }
      // (an IEEE ordinal the reading joined to the name, `join_ordinals`, stays with it, as today's personname:
      // `1\\textsuperscript{st} Sertac`, 2412.10792, 2202.06596, 1907.06250, 2605.00900)
      let name_span = found[from].1.span;
      if events.iter().any(|e| {
        e.kind == EventKind::Mark
          && e.ordinal
          && e
            .span
            .zip(name_span)
            .is_some_and(|(mark, name)| name.0 <= mark.0 && mark.1 <= name.1)
      }) {
        grown.0 = grown.0.min(at(name_span?.0)?);
      }
      // (past marks that stay out of it, each its own run; the scan runs on past a note, which the reading routes out to
      // an item, so a mark the name prints after its note stays with it, in source order: `G.
      // Citti\\thanks{…}\\footnotemark[1]`, 1610.06031; `Ann Able\\thanks{Univ X.}\\footnotemark`, TeX's Ann *†,
      // review revNE2r2 Q2 — 1910.05268, 1911.13299, 2103.01544, 2409.17728, 2510.10730, 2511.12633, 2602.21072,
      // 2101.04763. The note's footnote step, LaTeX's `\\thanks`' in place, is the name's then, written before the mark
      // past it — the mark prints the next symbol — and [`note_steps`] steps it no more; a note no kept mark follows
      // stays [`note_steps`]'. A mark past a note is never grown into the run, which would write the note in the name. So
      // does it past a separator a formula prints between two marks, written with the mark after it: `Bob
      // Baker\endnotemark[1]$^,$\endnotemark[2]`, 1703.08733)
      let math_sep =
        |e: &Event| matches!(e.kind, EventKind::Sep(_)) && e.role.as_deref() == Some("math");
      let past_note = |e: &&Event| beside(e) || e.kind == EventKind::Note || math_sep(e);
      // (and past the marks and notes the mark ledger gives this name past spacing, up to those it gives the next name
      // (`resolver::mark_ledger`: the name before, save a line's start or the block's edge proof — DG 2026-11-17): Perl's
      // personname keeps them — `Vivek Ramanujan \thanks{…} \ \footnotemark[2]`, `Ali Farhadi \ \footnotemark[3]`,
      // 1911.13299; `Xiao Wang\textsuperscript{1}\footnotemark[1] \ \footnotemark[2] \quad Qingyi Si`, 2412.20504. One on
      // the line a `\\` opens is no name's; one in a formula is written with the formula whole, a note in it twice —
      // `Xunzhi Xiang$^{1}\thanks{…}\,\,\footnotemark[2]$`, 2511.12633, stays `mark_dropped`'s)
      // (its whole span, the spacing before it with it: what a cut or a balance takes; a writer takes `own_run`'s)
      let mark_run = |e: &Event| -> Option<(usize, usize)> {
        let span = e.span?;
        let (s, t) = (at(span.0)?, at(span.1)?);
        Some((s, mark_end(field.tokens, s, t)))
      };
      // (what a writer writes of the piece `read[k]`: [`own_span`]'s, a mark's to its end)
      let own_run = |k: usize, done: usize| {
        own_span(&read, k, block.range.0, done).map(|(s, t)| (s, mark_end(field.tokens, s, t)))
      };
      // (the tokens from a piece's first to where it ends neither close a group opened before them nor leave one open:
      // `{Ann Able \qquad \footnotemark[2]} \ Bob`, review revSHGIVENc)
      let balanced = |(s, t): (usize, usize)| {
        let depths = field.tokens.get(s..t)?.iter().scan(0, |depth, t| {
          *depth += t.group_step();
          Some(*depth)
        });
        let (lowest, last) = depths.fold((0, 0), |(lowest, _), d| (lowest.min(d), d));
        Some(lowest == 0 && last == 0)
      };
      let past: Vec<_> = ledger.past(found[to].0).collect();
      // (the next name's pieces before it, past a cell's opening too: `Ann Able & \footnotemark[2]Bob Baker`)
      let next_name = (after_name..read.len())
        .find(|&i| read[i].kind == EventKind::Name)
        .unwrap_or(read.len());
      let next_pieces: Vec<usize> = ledger
        .records
        .iter()
        .filter(|r| r.side == Some(Side::After) && (after_name..next_name).contains(&r.at))
        .map(|r| r.at)
        .collect();
      let first_after = next_pieces.first().copied().unwrap_or(read.len());
      // (cut from this name's run where its balance took them: `{Ann Able \qquad \footnotemark[2]} \ \textsc{Bob Baker}`)
      let mut cuts: Vec<(usize, usize)> = next_pieces
        .iter()
        .filter_map(|&at| mark_run(&read[at]))
        .collect();
      // (and what the name before wrote inside this name's span: a piece glued to it, `Ann Able \quad
      // \footnotemark[2]Bob Baker`, Ann's by the ledger's default (DG 2026-11-17), the span running into Bob's)
      if let Some((s, t)) = found[from]
        .1
        .span
        .zip(found[to].1.span)
        .and_then(|(a, b)| Some((at(a.0)?, at(b.1)?)))
      {
        cuts.extend(
          written_before
            .iter()
            .map(|&(cs, ct)| (cs.max(s), ct.min(t)))
            .filter(|&(cs, ct)| cs < ct),
        );
      }
      let glued_end = (after_name..first_after)
        .find(|&i| !past_note(&&read[i]))
        .unwrap_or(first_after);
      let carried = past
        .iter()
        .all(|r| r.side.is_some())
        .then(|| {
          past
            .iter()
            .filter(|r| r.side == Some(Side::Before))
            .map(|r| r.at)
            .max()
        })
        .flatten()
        .filter(|&last| last >= glued_end)
        // (over spacing, the pieces and font changes alone: an item the reading writes apart stops it — `Bob
        // Baker\affil{2}\comma\corrauth,`, the affiliation's contact before the mark, review of SHGNEXT)
        .filter(|&last| {
          read[glued_end..=last].iter().enumerate().all(|(k, e)| {
            matches!(e.kind, EventKind::Sep(SepKind::Gap { .. }))
              || e.kind == EventKind::Layout
              || past.iter().any(|r| r.at == glued_end + k)
              // (past the comma the ledger reads as the name's ink, and the labels after it, which the reading's
              // requests answer: `Igor Pikovski,$^{1, 2 }$\footnotemark $\, \,$ Michael`, 1111.1979)
              || e.kind == EventKind::Sep(SepKind::Comma)
              || e.kind == EventKind::Mark
          })
        });
      let scan_end = carried
        .filter(|&last| {
          // (from the first piece past the glued ones to the last one's end)
          let from = read[glued_end..=last]
            .iter()
            .find(|e| matches!(e.kind, EventKind::Mark | EventKind::Note))
            .and_then(|e| at(e.span?.0));
          let to = mark_run(&read[last]).map(|(_, t)| t);
          from
            .zip(to)
            .and_then(|(s, t)| balanced((s, t.max(s))))
            .unwrap_or(false)
        })
        .map_or(glued_end, |last| last + 1);
      let steps_counter = |e: &Event| e.role.as_deref().is_some_and(|r| r.starts_with("thanks"));
      let mut apart: Vec<Token> = Vec::new();
      let mut apart_runs: Vec<(usize, usize)> = Vec::new();
      let (mut passed, mut stepped): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
      let mut seps: Vec<(usize, usize)> = Vec::new();
      // (where the last piece written ends: from the start, where the name's run reads on to over what an accent at its
      // end sets — a mark's span starts where the box before it began, `\a` in ``Ann Ba\a`u\footnotemark`` and
      // ``\textbf{Ann Ba\a`u\footnotemark}``, and from there it wrote the letter again, "Baùù" (review revAUTHTABACC B1))
      let mut done = (after_name < scan_end)
        .then(|| event_run_at(&field, events, (found[from].1, found[to].1), None, &cuts))
        .flatten()
        .and_then(|(.., read_on)| read_on)
        .unwrap_or(0);
      let comma = (after_name..scan_end).find(|&k| read[k].kind == EventKind::Sep(SepKind::Comma));
      for k in after_name..scan_end {
        let e = &read[k];
        // (past a comma, only the pieces the ledger gives the name, each its own run: the comma and the labels between
        // are no part of the name, its requests answering the labels — COMMAMARK, 1111.1979, OD #1057)
        let past_comma = comma.is_some_and(|c| k > c);
        if past_comma && !past.iter().any(|r| r.at == k) {
          continue;
        }
        if e.kind == EventKind::Note {
          if steps_counter(e)
            && let Some(s) = e.span.and_then(|span| at(span.0))
          {
            passed.push(s);
          }
          continue;
        }
        if math_sep(e) {
          if let Some(run) = own_span(&read, k, block.range.0, done) {
            seps.push(run);
          }
          continue;
        }
        if !(mark_kept(e) || is_orcid(e)) {
          continue;
        }
        let span = e.span?;
        // (its whole span the run of a name or a piece written before it holds)
        let cover = mark_run(e)?;
        let Some((s, t)) = own_run(k, done) else {
          apart_runs.push(cover);
          continue;
        };
        // (a mark past the close of a group of names the name's run opens no part of is the last name's, its own run
        // after the name: `{Ann Able$^{\star}$, …, David López-Pérez}$^{\sharp}$`, 2504.02633 — as the old reader's
        // names split, deleted in Z18k2, read it (a wrapper holding names with only marks after it split into them, the
        // marks the last name's); this writer's run is now its one owner; grown over the group's close, the run was no
        // balanced one and the name lost its markup, FB1's P4; the depth is counted from the name's first token, so
        // only a close of a group opened before the name counts — a group the name's run opens and closes itself is
        // none: revtex's `D. ${\rm Dorn}^{*}$`, whose `}` closes `{\rm Dorn}` and whose mark the run already holds,
        // written once; nor a mark in the formula the name's first token is in, the formula opening before it, which
        // the run takes whole: revtex's `${\rm Ann~Able}^{a}$`, whose `}` closes the `{\rm` the name opens inside, its
        // mark written twice — review revH5 finding 2)
        let past_group = || {
          let name_from = at(found[from].1.span?.0)?;
          let formula = field.formula_start(name_from);
          if formula < name_from && field.formula_start(s) == formula {
            return Some(false);
          }
          let closes = field.tokens.get(name_from..s)?.iter().scan(0, |depth, t| {
            *depth += t.group_step();
            Some(*depth)
          });
          Some(closes.min().is_some_and(|d| d < 0) && field.in_a_group(name_from, s) == name_from)
        };
        if !past_comma
          && (enclosing.contains(&span)
            || (marks && passed.is_empty() && stepped.is_empty() && past_group() != Some(true)))
        {
          grown.1 = grown.1.max(t);
          done = t;
          seps.clear();
        } else if let Some((tokens, end)) = field.content_of((s, t), 0, s) {
          if e.kind == EventKind::Mark {
            apart.extend(std::iter::repeat_n(T_CS!(FOOTNOTE_STEP), passed.len()));
            stepped.append(&mut passed);
            // (one the mark's own formula holds is written with it)
            for (from, to) in seps.drain(..) {
              if let Some((sep, end)) = field.content_of((from, to), 0, from)
                && end <= s
              {
                apart.extend(sep.unlist());
                // (to where the separator's tokens end, as the mark's run below: `$^,$\foo\footnotemark[2]` wrote
                // `\foo` twice, review revDEL5b finding 1)
                apart_runs.push((from, end.max(to)));
              }
            }
          }
          apart.extend(tokens.unlist());
          // (to where its tokens end: past an undefined command `content::Field::past_held_undefined` grew the piece over,
          // which the scan below then takes no more — `Ann Able\footnotemark\foo{} \and …` wrote `\foo` twice, two
          // stubs for its one Error, review revERR2c finding 1; from its whole span's start, the spacing before it no
          // one's)
          apart_runs.push((cover.0.min(s), end.max(t)));
          done = end.max(t);
        }
        if is_orcid(e) {
          on_names.insert((index, span));
        }
      }
      let (tokens, (run_from, run_to), written_to, _) = event_run_at(
        &field,
        events,
        (found[from].1, found[to].1),
        Some(grown),
        &cuts,
      )?;
      // (the pieces the mark ledger gives this name from before it, past spacing, written before its text in print order,
      // a note's footnote step where it prints (its note the reading's item of this name): `Ann Able \qquad
      // \footnotemark[2] \ Bob Baker`, pdflatex's † over Bob's name; a bare `\footnotemark` keeps its step there, so the
      // marks after it print theirs. One the name's run holds already is the run's)
      let mut prefix: Vec<Token> = Vec::new();
      let (mut done, mut last) = (0, None);
      for r in ledger.prefix_of(found[from].0) {
        let e = &read[r.at];
        let Some(cover) = mark_run(e) else {
          continue;
        };
        // (a glued prefix's span runs into the name's: `\footnotemark[2]Bob Baker`, whose `[2]` the name's cover holds —
        // written with it, no loss for `mark_dropped` to count)
        if cover.0 < run_to.max(written_to) && run_from < cover.1 {
          apart_runs.push(cover);
          continue;
        }
        if e.kind == EventKind::Note {
          if steps_counter(e) {
            prefix.push(T_CS!(FOOTNOTE_STEP));
            stepped.push(cover.0);
          }
          last = Some(r.at);
          continue;
        }
        // (a formula's separator between two of them is written before the one after it, as past a name:
        // `\footnotemark[1]$^,$\footnotemark[2]`, 1703.08733)
        for j in last.map_or(r.at, |l| l + 1)..r.at {
          if math_sep(&read[j])
            && let Some((s, t)) = own_span(&read, j, block.range.0, done)
            && let Some((sep, end)) = field.content_of((s, t), 0, s)
          {
            prefix.extend(sep.unlist());
            apart_runs.push((s, end.max(t)));
            done = end.max(t);
          }
        }
        last = Some(r.at);
        let Some((s, t)) = own_run(r.at, done) else {
          apart_runs.push(cover);
          continue;
        };
        // (in a group of its own: a switch its group holds stays its own, `{\small\footnotemark[2]} \ \textsc{Bob Baker}`)
        if balanced((s, t)) == Some(true)
          && let Some((tokens, end)) = field.content_of((s, t), 0, s)
        {
          prefix.push(T_BEGIN!());
          prefix.extend(tokens.unlist());
          prefix.push(T_END!());
          apart_runs.push((cover.0.min(s), end.max(t)));
          done = end.max(t);
        }
      }
      // (a note the name's tokens print is written with it, not again as an item: `\\newcommand{\\ann}{Ann
      // Able\\thanks{…}}`, whose name is the one token `\\ann` — revLO4; a wrapper's note is cut out of the run,
      // `event_run`: P2 B. So is an ORCID link the run prints, the link printing the name (`link_names`): the name's
      // `ltx:ref` to orcid.org is its ORCID, as off and Perl hold it, not a contact writing the link and the name again —
      // `\\href{https://orcid.org/…}{\\usebox{\\orcid}\\hspace{1mm}Luca Fehlings\\thanks{…}}`, 2410.07791, 2507.22485,
      // 2602.05817; `\\href{https://orcid.org/…}{E. L. Gagnon}$^{*,1,2}$`, 2312.16289)
      let printed_with_name = |e: &&Event| {
        e.kind == EventKind::Note || (e.kind == EventKind::Contact && contact_parts(e).0 == "orcid")
      };
      for e in events.iter().filter(printed_with_name) {
        if let Some(span) = e.span
          && at(span.0).is_some_and(|s| run_from <= s)
          && at(span.1).is_some_and(|t| t <= run_to)
        {
          on_names.insert((index, span));
        }
      }
      // (an undefined command its rehearsal held an Error at, past the name's run, its marks and notes, before the next
      // separator or name, is the name's, written after them: it prints nothing, so no event covers it, and the name
      // stopped short of it, its Error never raised again — Perl raises it in the personname, its whole-block creator's
      // one digestion (Base_Utility.pool.ltxml:691-693, State.pm:547-551): `Sanwoo
      // Lee\textsuperscript{\rm 1,2,3}\internship,` (2607.29185), `Songwei Liu\textsuperscript{\rm 1}\thanks{Porject
      // Leader.}\equalcorres,` (2508.21091), `E.Prandini\from{ins:x}\thanks{…}\ETC,` (1101.4098). The reading's
      // segmentation stays: only what prints nothing joins the name (OXIDIZED_DESIGN_DIVERGENCES #983; repro
      // sectioning-frontmatter/emitter_undefined_command_in_author_errs_once))
      let next_at = read
        .get(scan_end)
        .and_then(|e| at(e.span?.0))
        .unwrap_or(field.tokens.len());
      let covered = |i: usize| {
        events
          .iter()
          .filter_map(|e| Some((at(e.span?.0)?, at(e.span?.1)?)))
          .chain(apart_runs.iter().copied())
          .any(|(s, t)| s <= i && i < t)
      };
      let undefined: Vec<usize> = (run_to.max(written_to)..next_at.min(field.tokens.len()))
        .filter(|&i| field.held_undefined_at(i) && !covered(i))
        .collect();
      for i in undefined {
        apart.push(field.tokens[i]);
        apart_runs.push((i, i + 1));
      }
      // (a footnote symbol in a kept mark is shown apart from its numbers, `rewrite_symbol_superscripts`'s: 1610.06117)
      let mut out = prefix;
      if marks {
        out.extend(rewrite_symbol_superscripts(Tokens::new(tokens)).unlist());
      } else {
        out.extend(tokens);
      }
      if marks && !apart.is_empty() {
        out.extend(rewrite_symbol_superscripts(Tokens::new(apart)).unlist());
      } else {
        out.extend(apart);
      }
      written_before.push((run_from, run_to.max(written_to)));
      written_before.extend(apart_runs.iter().copied());
      Some((out, (run_from, run_to), apart_runs, stepped))
    };
    // (each name the Name events from the last one on spell, joined)
    let spelled_from = |from: usize, key: &str| {
      let mut joined = String::new();
      found[from..]
        .iter()
        .position(|event| {
          joined.push_str(&norm(&event.1.text));
          joined == key || !key.starts_with(&joined)
        })
        .filter(|_| joined == key)
    };
    // (the cites after a Name a name's text opens, up to the line's next separator: the remark's, which the reading moved
    // onto the name)
    let cites_of = |from: usize, key: &str| -> Vec<Token> {
      let Some(&(at_name, _)) = found[from..].iter().find(|(_, e)| {
        let text = norm(&e.text);
        text.len() > key.len() && text.starts_with(key)
      }) else {
        return Vec::new();
      };
      let within = |e: &&Event| {
        matches!(
          e.kind,
          EventKind::Name | EventKind::Mark | EventKind::Note | EventKind::Layout
        )
      };
      let mut cites = Vec::new();
      for e in read[at_name + 1..].iter().take_while(within) {
        if e.kind == EventKind::Mark
          && e.role.as_deref() == Some("cite")
          && let Some((s, t)) = e.span.and_then(|(s, t)| Some((at(s)?, at(t)?)))
          && let Some((tokens, _)) = field.content_of((s, t), 0, s)
        {
          cites.extend(tokens.unlist());
        }
      }
      cites
    };
    let mut cursor = 0;
    let mut tokens_of = |name: &String| {
      let key = norm(name);
      let Some((from, to)) =
        (cursor..found.len()).find_map(|from| Some((from, from + spelled_from(from, &key)?)))
      else {
        return (None, cites_of(cursor, &key), None, Vec::new(), Vec::new());
      };
      cursor = to + 1;
      match name_tokens(from, to) {
        Some((tokens, run, apart, stepped)) => {
          (Some(tokens), Vec::new(), Some(run), apart, stepped)
        },
        None => (None, Vec::new(), None, Vec::new(), Vec::new()),
      }
    };
    names.iter().map(&mut tokens_of).collect()
  })
}

/// The emitter's own reason to stay out ([`stays_out`]), beside the blocks' `SkipReason`s.
const NO_BLOCK: &str = "no author block";

/// Why the emitter stays out of the paper the ledger holds: no block, or a block no rehearsal read. A block calling a
/// binding's list setter is read as any other, its setter's calls written as they are ([`list_setter_runs`]).
///
/// A flush with no block whose queue `commands` holds a class's row contact (`_share=authors`: llncs's sole
/// `\institute`, OXIDIZED_DESIGN_DIVERGENCES #901) is written all the same: its creators are the API's calls (authblk's
/// `\author` under llncs, each one `\lx@add@creator`), and the reading places the row contact on every author, an
/// `\inst{n}`-picked one on its authors (`llncs_authblk_calls_share_the_sole_institute.tex`,
/// `llncs_authblk_calls_inst_marks_pick_the_institutes.tex`). Only such a flush: one without a row contact stays out (an
/// icml-style paper's labelled API contacts and legends, which the reading does not place yet; P27's S8 measure).
fn stays_out(commands: &[RawFrontmatter]) -> Option<&'static str> {
  let row_contact = || {
    commands
      .iter()
      .any(|(tag, attrs, _)| tag == "ltx:contact" && attrs.contains_key("_share"))
  };
  with_ledger(|ledger| {
    let mut blocks = 0;
    for entry in ledger.entries() {
      if let Entry::Author(block) = entry {
        blocks += 1;
        match &block.outcome {
          Outcome::Events { .. } | Outcome::Skipped(SkipReason::Empty) => {},
          Outcome::Skipped(reason) | Outcome::Deferred(reason) => return Some(reason.name()),
          Outcome::Pending => return Some(SkipReason::NoFlush.name()),
        }
      }
    }
    (blocks == 0 && !row_contact()).then_some(NO_BLOCK)
  })
}

/// The positions `start..end` of each call of a binding's list setter the block at `index` makes (`AuthorBlock::list_setter`:
/// sv_support.sty's, inst_support.sty's, aa.cls's and llncs.cls's `\institute` inside the block, `\and{Cy
/// Coe\inst{1}\institute{Univ X \and Lab Y}}`, cond-mat0605195; `\institute{${}^1$Univ X\\ ${}^2$Univ Y}` after the names,
/// 2502.07804): the setter's command through its argument. The emitter writes each as the call it is, after the block's
/// names: its digestion queues the list the binding numbers (`labelseq=affiliation`) or labels by its marks, which the
/// names' marks request — never the one affiliation of the block the rehearsal reads it as (`\lx@fm@obs@affil`). Empty for
/// a block calling none.
fn list_setter_runs(index: usize) -> Vec<(usize, usize)> {
  with_block(index, Vec::new(), |block, events| {
    let Some(setter) = block.list_setter else {
      return Vec::new();
    };
    let setter = T_CS!(setter);
    let tokens = block.read_tokens().unlist_ref();
    // (the rehearsal's Contact of each call, `\lx@fm@obs@affil`'s: its span the call's, opening with the setter's command)
    let calls = events.iter().filter(|e| {
      e.kind == EventKind::Contact
        && e.role.as_deref() == Some("affiliation")
        && e.span.is_some_and(|(s, _)| {
          usize::from(s)
            .checked_sub(block.range.0)
            .and_then(|at| tokens.get(at))
            == Some(&setter)
        })
    });
    calls
      .filter_map(|e| e.span)
      .map(|(s, t)| (usize::from(s), usize::from(t)))
      .collect()
  })
}

/// The tokens of the list setter call at the positions `run` of the block at `index` ([`list_setter_runs`]), balanced as
/// every span the emitter writes ([`span_tokens_of`]: a call ending the block, aa's `\author{… \institute{…}}`).
fn list_setter_call(index: usize, run: (usize, usize)) -> Option<Vec<Token>> {
  let span = (u16::try_from(run.0).ok()?, u16::try_from(run.1).ok()?);
  span_tokens_of(index, span).map(Tokens::unlist)
}

/// `resolved` without what its blocks' list setter calls hold (`runs`, by block: [`list_setter_runs`]): an item read in a
/// call, which the call writes as it is digested — and without the calls the written call's clear replaces (`replaced`,
/// [`replaced_by_setter`]).
fn without_list_setters(
  resolved: &Resolved,
  runs: &BTreeMap<usize, Vec<(usize, usize)>>,
  replaced: &BTreeSet<usize>,
) -> Resolved {
  let outside = |assoc: &Assoc| {
    !assoc.source.is_some_and(|(at, span)| {
      replaced.contains(&at)
        || span.is_some_and(|(s, e)| {
          runs.get(&at).is_some_and(|runs| {
            runs
              .iter()
              .any(|&(start, end)| start <= usize::from(s) && usize::from(e) <= end)
          })
        })
    })
  };
  let mut resolved = resolved.clone();
  for c in &mut resolved.creators {
    c.affiliations.retain(outside);
    c.contacts.retain(outside);
    c.notes.retain(outside);
  }
  resolved.block.retain(outside);
  resolved
}

/// The ledger indices of the calls the list setter call of the block at `block` replaces as the binding's clear does
/// (`\lx@clear@frontmatter{ltx:contact}[role=affiliation]`, [`list_setter_runs`]): each affiliation call queued before the
/// block since the last flush and not cleared already, a document's `\institute{Old Place}` before `\author{… \and{Cy
/// Coe\inst{1}\institute{Univ X \and Lab Y}}}` (cond-mat0605195's shape) — pdflatex prints only the block's list. The
/// emitter writes the call inside the flush, where its clear meets an empty queue (`place::digest_front_matter` takes
/// the queue first), so the reading drops them instead.
fn replaced_by_setter(block: usize) -> BTreeSet<usize> {
  with_ledger(|ledger| {
    let Some(Entry::Author(of)) = ledger.entries().get(block) else {
      return BTreeSet::new();
    };
    let calls = ledger.entries()[..block]
      .iter()
      .filter_map(|entry| match entry {
        Entry::Api(call)
          if call.epoch == of.epoch
            && !call.cleared
            && call.tag == "ltx:contact"
            && call.role == "affiliation" =>
        {
          Some(call.index)
        },
        _ => None,
      });
    calls.collect()
  })
}

/// An item or a name written from the reading's text, its markup lost (fonts, links, math): a Warning naming it and `why`, the
/// charter's count of what the emitter could not take from the tokens. `None` for an item that is its text (an ORCID's id).
fn by_text(why: Option<&str>, text: &str) -> Vec<Token> {
  if let Some(why) = why {
    Warn!(
      "unexpected",
      "frontmatter",
      s!("The frontmatter emitter writes \"{text}\" as its plain text, its markup lost: {why}")
    );
  }
  printed_text_tokens(text)
}

/// A note's call under `label`, as `\lx@add@thanks` and `\lx@add@note` make it (their `Let`s in an author's content,
/// `digest_frontmatter_item`), on `@now`: what's inside it is the reading's already. A legend's with the `mark` it prints,
/// a note's with the one it shows on its name ([`shown_mark`]), a `\footnote` so marked the `\thanks` note it is there
/// (`\lx@title@footnote`). Its footnote step is its creator's, where the note prints ([`note_steps`]); an unmarked
/// `\footnote` `given` its number steps none (`GIVEN_PART`, the front-matter footnotes' count: OD #1054). A mark read off
/// the text's bare head ([`requested_mark`]) is flagged so (`insert::MARK_IN_TEXT`), for the copy to be taken out there,
/// one its command prints so (`insert::MARK_FROM_COUNTER`), no typed glyph on the name being it.
fn note_call(
  footnote: bool,
  given: bool,
  (mark, number): (Option<&str>, Option<(i64, bool)>),
  from: MarkFrom,
  label: &str,
  content: Vec<Token>,
) -> Tokens {
  let kind = classify_thanks(Tokens::new(content.clone()).untex_string().as_ref());
  let body = cs_group("\\lx@frontmatter@itemonly", &[note_body(Tokens::new(
    content,
  ))
  .unlist_ref()]);
  let marked = mark.map_or_else(
    || {
      // (none where the mark the title prints is unknown here, flagged so: `insert::count_unknown_marks`)
      if crate::latex_constructs::title_marks_unknown(false) {
        s!("{MARK_UNKNOWN}=true,")
      } else {
        String::new()
      }
    },
    |mark| {
      let from = match from {
        MarkFrom::Counter => s!("{MARK_FROM_COUNTER}=true,"),
        MarkFrom::Legend => String::new(),
        MarkFrom::Text => s!("{MARK_IN_TEXT}=true,"),
      };
      s!("mark={{{mark}}},{from}")
    },
  );
  // (the footnote number it stands for, which a name's `\footnotemark` of that number on its carrier is its mark of, and
  // whether it is a `\footnotetext`, which no carrier prints but by that mark: `insert::link_marked_notes`, OD #1058)
  let marked = match number {
    Some((number, false)) => s!("{marked}{FOOTNOTE_VALUE}={number},"),
    Some((number, true)) => s!("{marked}{FOOTNOTE_VALUE}={number},{FOOTNOTE_TEXT}=true,"),
    None => marked,
  };
  if footnote && mark.is_none() {
    let given = if given {
      s!(",{FOOTNOTE_PART}={GIVEN_PART}")
    } else {
      String::new()
    };
    annotate_now(
      "ltx:contact",
      &s!("role=note,label={{{label}}}{given}"),
      &body,
    )
  } else {
    let keys =
      s!("role=thanks,class=ltx_note_frontmatter ltx_thanks_{kind},{marked}label={{{label}}}");
    annotate_now("ltx:note", &keys, &body)
  }
}

/// Where the `mark` of a note's call ([`note_call`]) comes from.
#[derive(Clone, Copy, Default)]
enum MarkFrom {
  /// The mark its command prints at its step ([`shown_mark`]).
  #[default]
  Counter,
  /// A legend's mark or label, printed apart from its text.
  Legend,
  /// The bare symbol its text opens with ([`requested_mark`]).
  Text,
}

/// The mark a note event shows on its name (`resolver::note_shows`, the rehearsal's `\thefootnote` at its step), where
/// its class's title block prints one for it ([`title_notes_print_marks`]): the `\thanks` of article (article.cls:205
/// `\@fnsymbol\c@footnote`), REVTeX 4.0's name `\footnote` given its number (revtex4.cls:4729
/// `\frontmatter@thefootnote`). 2502.19103, 1911.13299, 1607.07280 (FIDELITY_CHARTER §4, the mark rule).
fn shown_mark(note: &Event) -> Option<String> {
  title_notes_print_marks(note.footnote, note.given_number)
    .then(|| note_shows(note).map(String::from))
    .flatten()
}

/// The footnote symbols every name a note goes to shows (their requests, `RCreator::requests`): a symbol its printed
/// text opens with bare is among them where the reading placed it by that symbol ([`requested_mark`]).
fn requested_symbols(owners: &[Owner], creators: &[RCreator]) -> Vec<String> {
  let requests = |owner: &Owner| match owner {
    Owner::Creator(i) => creators
      .get(*i)
      .map(|c| c.requests().cloned().collect::<Vec<_>>())
      .unwrap_or_default(),
    Owner::Block => Vec::new(),
  };
  let Some((first, rest)) = owners.split_first() else {
    return Vec::new();
  };
  requests(first)
    .into_iter()
    .filter(|r| !r.is_empty() && r.chars().all(events::is_fnsymbol))
    .filter(|r| rest.iter().all(|owner| requests(owner).contains(r)))
    .collect()
}

/// The footnote symbol a note event's text opens with bare (the mark the lexer sets apart at its head, `line_first`), one
/// its names show (`requested`, [`requested_symbols`]): its mark, the copy in its text taken out at the placing
/// (`insert::strip_bare_mark`) — ieeeconf's `Murali Babu$^{1}$*` under `\thanks{*Authors to whom correspondence should be
/// addressed.}` (2606.00397).
fn requested_mark(note: &Event, requested: &[String]) -> Option<String> {
  let symbol = note
    .inner
    .iter()
    .find(|m| m.kind == EventKind::Mark && m.line_first)?
    .text
    .trim()
    .to_string();
  let form = |mark: &str| mark.trim().replace('\u{2217}', "*");
  (!symbol.is_empty()
    && symbol.chars().count() <= 3
    && symbol.chars().all(events::is_fnsymbol)
    && requested.iter().any(|r| form(r) == form(&symbol)))
  .then_some(symbol)
}

/// A picture's note under `label` ([`events::PICTURE_NOTE`]): a plain frontmatter note, role `note`, holding the picture's
/// tokens whole — no thanks (no `ltx_thanks_*` class, no "thanks:" label in HTML) and no mark it invents, as pdflatex
/// prints none (OD #989; review revCR8 finding 2: as a thanks, 2404.13552's notice read "† thanks:" behind Kim Butts
/// Pauly's name). The note an ink the reading holds no place for makes (`kept_inks`) is written so too.
fn picture_note_call(label: &str, content: &[Token]) -> Tokens {
  annotate_now(
    "ltx:note",
    &s!("role=note,label={{{label}}}"),
    &item_only(content),
  )
}

/// A block's or a piece's entry: `\\lx@frontmatter@itemkinded`, whose Kind step reads its lines of addresses, each
/// e-mail it makes of them given `email_keys` (the entry's line class, issue #783).
fn kinded_affiliation(keys: &str, email_keys: &str, content: &[Token]) -> Tokens {
  let mut head = vec![T_CS!("\\lx@frontmatter@itemkinded")];
  head.extend(cs_group_args(&["ltx:creator", "ltx:contact", email_keys]));
  with_keys(
    head,
    keys,
    &cs_group("\\lx@affiliation@withinst", &[content]),
  )
}

/// The tokens of the event's `span` of the block at `index`, balanced.
fn span_tokens_of(index: usize, span: (u16, u16)) -> Option<Tokens> {
  span_tokens_cut(index, span, &[])
}

/// A call's tokens around its last argument, and that argument's: through its opening brace, inside, from its closing one.
pub(super) fn last_argument(call: &Tokens) -> Option<(Vec<Token>, Vec<Token>, Vec<Token>)> {
  let mut tokens = call.unlist_ref().to_vec();
  let close = tokens
    .iter()
    .rposition(|t| t.get_catcode() == Catcode::END)?;
  let mut depth = 0;
  let open = (0..=close).rev().find(|&i| {
    depth += tokens[i].group_step();
    depth == 0
  })?;
  let after = tokens.split_off(close);
  let content = tokens.split_off(open + 1);
  Some((tokens, content, after))
}

/// The tokens of the block at ledger index `index` that the span `span` covers, as written: a call's own, whatever formula
/// holds it ([`span_tokens_of`] takes that formula whole), made whole as TeX reads it (`content::Field::whole`); `None` where
/// no whole run holds it.
fn span_call_tokens(index: usize, span: (u16, u16)) -> Option<Tokens> {
  with_ledger(|ledger| {
    let Some(Entry::Author(block)) = ledger.entries().get(index) else {
      return None;
    };
    let at = |p: u16| usize::from(p).checked_sub(block.range.0);
    let tokens = block.read_tokens().unlist_ref();
    let (start, end) = (at(span.0)?, at(span.1)?);
    if start > end || end > tokens.len() {
      return None;
    }
    let Outcome::Events {
      events, formulas, frames, held, ..
    } = &block.outcome
    else {
      return None;
    };
    let field = Field {
      tokens,
      base: block.range.0,
      formulas,
      frames,
      held,
      aligned: aligned(events),
      groups: Default::default(),
    };
    field.whole(start, end).map(Tokens::new)
  })
}

/// `call`, its content's printed list written down to the one `address` of it (the reading's `ruling3:written-out`): its last
/// argument rehearsed, the run from its first ink to its last is the list, and the address the tokens of the ink printing it
/// (`\\textcolor{blue}{a@x}, \\textcolor{blue}{b@y}`, review revZ4a; `\\lx@address@urlfont{a@x, b@y}`, `\\textcolor{blue}{a@x,
/// b@y}`, 2211.14973), what's around the list stands; its text in the list's font where no ink prints it alone.
fn one_address(call: &Tokens, address: &str) -> Result<Tokens> {
  let Some((mut tokens, content, after)) = last_argument(call) else {
    return Ok(call.clone());
  };
  let read = rehearsed(&content)?;
  let none = FieldFrames::default();
  let (events, formulas, frames) = read
    .as_ref()
    .map_or((&[][..], &[][..], &none), |(e, f, n, _)| {
      (e.as_slice(), f.as_slice(), n)
    });
  let field = Field {
    tokens: &content,
    base: 0,
    formulas,
    frames,
    held: &[],
    aligned: aligned(events),
    groups: Default::default(),
  };
  let inks: Vec<&Event> = events
    .iter()
    .filter(|e| matches!(e.kind, EventKind::Name | EventKind::Contact) && e.span.is_some())
    .collect();
  let list = inks
    .iter()
    .filter_map(|e| e.span)
    .fold(None, |list: Option<(u16, u16)>, (s, t)| {
      Some(list.map_or((s, t), |(from, to)| (from.min(s), to.max(t))))
    });
  // (the whole argument, where no run of inks reads as the list)
  let (from, to) = list
    .and_then(|(s, t)| field.balanced(usize::from(s), usize::from(t), 0))
    .unwrap_or((0, content.len()));
  // (the ink that is the address, as printed: a brace list's `gilba\}@x` is no ink of `gilba@x`, 2411.10891; without the
  // spacing between the list's addresses its run opens with, `a@x \quad b@y`'s `\quad` before `b@y`, which prints no part
  // of the address: 2310.01324's `\email{xinhaoli00@… \quad zyuhan0812@… \quad lmwang@…}`)
  let spaced = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
  let printed = inks
    .iter()
    .find(|e| spaced(&e.text) == spaced(address))
    .and_then(|e| event_run(&field, events, (e, e), None, &[]))
    .map(|run| run[leading_spacing_end(&run)..].to_vec());
  // (the separators the list's argument opens or ends with print no part of one address: `\email{\{neeraj.battan,
  // abbhinav.venkat\}@research.iiit.ac.in, }`, 1908.05750 — "…iiit.ac.in," had been each address)
  let separators = |run: &[Token]| {
    run
      .iter()
      .all(|t| t.get_catcode() == Catcode::SPACE || *t == T_OTHER!(",") || *t == T_OTHER!(";"))
  };
  let (before, after_list) = (&content[..from], &content[to..]);
  if !separators(before) {
    tokens.extend_from_slice(before);
  }
  // (or its text in the font the list prints in, where no ink is it alone, `a@x; b@y`, 1305.0477, 1510.05412, or no rehearsal
  // reads the argument, past the positions: counted, its link lost)
  let font = inks.first().and_then(|e| e.font.clone());
  // (a list written in plain characters and control symbols — `\email{\{able,baker\}@x.edu}`, as the old split
  // wrote each address of it (`row_email_calls`, deleted at P27b): its text is all it printed, so writing an address of it
  // as text loses no markup, and no Warning counts one (2501.11774's `\email{\{kalinowski, lromao, …\}@inf.puc-rio.br}`);
  // a control symbol prints its one character (`\{`, `\}`, `\_`, the content text's control-symbol test
  // `ledger::symbol`). The text written is tested too: one holding a control sequence's name or a tie lost what it
  // printed, counted (`\email{\{a, b\}@x\footnote{…}}` writes `a@x\lx@fm@obs@fnnote`, review revZ18c S3; 2008.05861's
  // `…hk~~`); a well-formedness test would count `\{a,b\}@x\_y.org`'s `a@x_y.org`, all it prints (review revZ18d finding 1)
  // A math shift or a group's brace around printed characters prints nothing of its own (2206.10050's
  // `\email{{jsliwinski,wattenhofer}@ethz.ch}`), nor a separator between the list's addresses (a tie, spacing:
  // `classify::is_call_separator`), which the address written holds none of (1701.08125's
  // `$\{$stomforde$|$bsick$\}$@uni-kassel.de;~cms@…`, which the old split wrote as text too): no markup lost.
  let plain = !address.contains(['\\', '~'])
    && content[from..to].iter().all(|t| {
      use Catcode::{BEGIN, END, LETTER, MATH, OTHER, SPACE};
      matches!(t.get_catcode(), LETTER | OTHER | SPACE | MATH | BEGIN | END)
        || symbol(t).is_some()
        || is_call_separator(t)
    });
  let why = if read.is_none() {
    Some("one address of a list past the positions")
  } else {
    (!plain).then_some("one address of a list no ink prints alone")
  };
  tokens.extend(printed.unwrap_or_else(|| in_its_font(font, by_text(why, address)).unlist()));
  if !separators(after_list) {
    tokens.extend_from_slice(after_list);
  }
  tokens.extend(after);
  Ok(Tokens::new(tokens))
}

/// The labels of the marks of `role` the block at ledger index `source` prints.
fn marks_of(source: usize, role: &str) -> Vec<String> {
  with_block(source, Vec::new(), |_, events| {
    events
      .iter()
      .filter(|e| e.kind == EventKind::Mark && e.role.as_deref() == Some(role))
      .filter_map(|e| e.label.as_deref())
      .flat_map(mark_labels)
      .collect()
  })
}

/// The superscripts (`sup`, `math`, parted) a block prints, `(start, end, labels)` at field offsets, by start (a span runs
/// forward), and where each of its written names starts: read once per block, each name's marks a range query
/// (hep-ph0301204, 210 names).
struct NameMarks {
  marks:   Vec<(usize, usize, Vec<String>)>,
  /// whether each of `marks` lies in some written name's run
  written: Vec<bool>,
  /// each creator of the block with written runs, by index, and its runs' first start
  starts:  Vec<(usize, Option<usize>)>,
}

impl NameMarks {
  /// The block at ledger index `source`, its creators `members` and their written runs `name_runs`.
  fn of(
    source: usize,
    members: &[usize],
    name_runs: &BTreeMap<usize, Vec<(usize, usize)>>,
  ) -> Self {
    let mut marks = with_block(source, Vec::new(), |block, events| {
      let offset = |p: u16| usize::from(p).checked_sub(block.range.0);
      events
        .iter()
        .filter(|e| {
          e.kind == EventKind::Mark
            && matches!(
              e.role.as_deref(),
              Some("sup" | "math" | "sup parted" | "math parted")
            )
        })
        .filter_map(|e| {
          let (s, t) = e.span.and_then(|(s, t)| Some((offset(s)?, offset(t)?)))?;
          Some((s, t, mark_labels(e.label.as_deref()?)))
        })
        .collect::<Vec<_>>()
    });
    marks.sort_by_key(|mark| mark.0);
    let mut of_block: Vec<(usize, &Vec<(usize, usize)>)> = members
      .iter()
      .filter_map(|&j| Some((j, name_runs.get(&j)?)))
      .collect();
    of_block.sort_unstable_by_key(|(j, _)| *j);
    let starts = of_block
      .iter()
      .map(|(j, runs)| (*j, runs.iter().map(|run| run.0).min()))
      .collect();
    // (the written runs by start, with the furthest end of each prefix: a span lies in some run iff the furthest end of
    // the runs starting at or before it reaches its end)
    let mut runs: Vec<(usize, usize)> = of_block
      .iter()
      .flat_map(|(_, runs)| runs.iter().copied())
      .collect();
    runs.sort_unstable();
    let reach: Vec<usize> = runs
      .iter()
      .scan(0, |end, run| {
        *end = run.1.max(*end);
        Some(*end)
      })
      .collect();
    let written = marks
      .iter()
      .map(|&(s, t, _)| {
        let k = runs.partition_point(|run| run.0 <= s);
        k > 0 && reach[k - 1] >= t
      })
      .collect();
    NameMarks { marks, written, starts }
  }

  /// The indices of the marks within `from..=to`.
  fn within(&self, (from, to): (usize, usize)) -> impl Iterator<Item = usize> + '_ {
    let first = self.marks.partition_point(|mark| mark.0 < from);
    (first..self.marks.len())
      .take_while(move |&k| self.marks[k].0 <= to)
      .filter(move |&k| self.marks[k].1 <= to)
  }

  /// The labels of the marks the block prints in `runs` (a written name's): superscripts, no `\\inst` or binding's request,
  /// which print nothing (ptephy's `\\name{…}{1}`, 1703.03659; 1804.00518's `$^2$Yuankai Qi`, whose mark no name's run holds).
  fn marks_in(&self, runs: &[(usize, usize)]) -> Vec<String> {
    runs
      .iter()
      .flat_map(|&run| self.within(run))
      .flat_map(|k| self.marks[k].2.iter().cloned())
      .collect()
  }

  /// The labels of the superscripts creator `i`'s block prints after its name's runs (`name_runs`) and before the next
  /// written name's, in no name's run: the marks the reading gave it that its written name does not print.
  fn unwritten_after(
    &self,
    name_runs: &BTreeMap<usize, Vec<(usize, usize)>>,
    i: usize,
  ) -> Vec<String> {
    let Some(from) = name_runs
      .get(&i)
      .and_then(|runs| runs.iter().map(|run| run.1).max())
    else {
      return Vec::new();
    };
    let next = self.starts.partition_point(|(j, _)| *j <= i);
    let to = self
      .starts
      .get(next)
      .and_then(|(_, start)| *start)
      .unwrap_or(usize::MAX);
    self
      .within((from, to))
      .filter(|&k| !self.written[k])
      .flat_map(|k| self.marks[k].2.iter().cloned())
      .collect()
  }
}

/// Whether the item is one a label places in Perl's `relocateAnnotations`, or what the reading gives the block with it.
fn by_label(assoc: &Assoc) -> bool { assoc.label.is_some() || assoc.rule.contains("api:owner:") }

/// The event of the block at ledger index `index` printed at `span`, read by `f`.
fn event_at<R>(
  index: usize,
  span: (u16, u16),
  kind: fn(&Event) -> bool,
  f: impl FnOnce(&Event) -> R,
) -> Option<R> {
  with_block(index, None, |_, events| {
    let inner = events.iter().flat_map(|e| &e.inner);
    events
      .iter()
      .chain(inner)
      .find(|e| e.span == Some(span) && kind(e))
      .map(f)
  })
}

/// Whether the item `span` of the block at ledger index `index` prints on a line under its author's name: the last line
/// break or column before it is a line break, no name printed since (`names`, the runs of the block's names: IEEE's
/// `Cat~Cole, \\ Dan~Doe, Eve~Elm,~\IEEEmembership{…}` prints the grade beside its name, 2408.01902), and no note
/// holds it (issue #783).
fn on_an_author_line(index: usize, span: (u16, u16), names: &BlockNameRuns) -> bool {
  with_block(index, false, |block, events| {
    let holds = |s: (u16, u16)| s.0 <= span.0 && span.1 <= s.1;
    let runs = names.get(&index).map_or(&[][..], Vec::as_slice);
    let at = |p: u16| usize::from(p).saturating_sub(block.range.0);
    let a_name = |s: (u16, u16)| runs.iter().any(|&(a, b)| at(s.0) < b && a < at(s.1));
    let mut line = false;
    for e in events {
      if e.kind == EventKind::Note && e.span.is_some_and(holds) {
        return false;
      }
      if e.span.is_some_and(|s| s.0 >= span.0) {
        break;
      }
      match e.kind {
        EventKind::Break => line = e.break_kind != Some(BreakKind::Column),
        EventKind::Sep(SepKind::And(_) | SepKind::Column(_)) => line = false,
        EventKind::Name if e.span.is_some_and(a_name) => line = false,
        _ => {},
      }
    }
    line
  })
}

/// Per author block (its ledger index), the runs of its tokens the reading's names were taken from (`block_names`).
type BlockNameRuns = BTreeMap<usize, Vec<(usize, usize)>>;

/// The note `span` of the block at ledger index `index` is one piece of, strictly inside it: from one of its body's
/// events' start to one's end (the reading's cut of a marked `\thanks`, `Resolver::keep_note`), its span.
fn note_piece(index: usize, span: (u16, u16)) -> Option<(u16, u16)> {
  with_block(index, None, |_, events| {
    let inner = events.iter().flat_map(|e| &e.inner);
    events.iter().chain(inner).find_map(|e| {
      e.span.filter(|&s| {
        e.kind == EventKind::Note
          && s != span
          && s.0 <= span.0
          && span.1 <= s.1
          && e
            .body
            .iter()
            .any(|b| b.extent().is_some_and(|b| b.0 == span.0))
          && e
            .body
            .iter()
            .any(|b| b.extent().is_some_and(|b| b.1 == span.1))
      })
    })
  })
}

/// A note the reading gives the author block alone, as Perl prints it: digested inside the entry's contact, where `\\thanks`
/// is `\\lx@add@pubnote@thanks` and `\\footnote` `\\lx@add@pubnote` (Base_Utility.pool.ltxml:331-332), one `<pubnote>` of
/// the document — its own tokens so made (`document_note_call`, the token reader's one conversion of a note to the document's).
/// 2504.09745's `$^{\\ddagger}$Ericsson Canada\\thanks{…}` once, where the old driver printed it per relocated copy and the
/// block's creator held it (review revLO2 1). `None` for an item of another kind or owners, or a note of another command
/// (`\\thanks[…]{…}`, `\\thanksref`), which the block's creator holds as before.
fn block_pubnote(item: &Item) -> Option<Vec<Token>> {
  if item.key.0 != Kind::Note || item.owners != [Owner::Block] {
    return None;
  }
  let (index, Some(span)) = item.assoc.source? else {
    return None;
  };
  event_at(index, span, |e| e.kind == EventKind::Note, |_| ())?;
  // (the note's command through its closing brace, out of a group switching its font: `{\\small\\thanks{…}}`)
  let tokens = span_tokens_of(index, span)?;
  let note = tokens.unlist_ref();
  let (start, end) = (0..note.len()).find_map(|i| note_call_end(note, i).map(|end| (i, end)))?;
  document_note_call(&note[start..end])
}

/// `tokens`, with the space written just before `span` of the block at `index` first: the entry's, as Perl's `SplitTokens`
/// leaves it after a line break or a mark.
fn spaced(index: usize, span: (u16, u16), tokens: Vec<Token>) -> Vec<Token> {
  let (lead, breaks) = with_block(index, (None, Vec::new()), |block, events| {
    let written = block.read_tokens().unlist_ref();
    let after_mark = events
      .iter()
      .rfind(|e| e.kind != EventKind::Layout && e.span.is_some_and(|s| s.1 < span.0))
      .is_some_and(|e| e.kind == EventKind::Mark);
    let lead = usize::from(span.0)
      .checked_sub(block.range.0 + 1)
      .and_then(|at| written.get(at).copied())
      // (a plain space after a break the split trims, one after a mark or a line's end it leaves)
      .filter(|t| t.get_catcode() == Catcode::SPACE && (after_mark || *t != T_SPACE!()));
    // (and no space before a line break of it, as Perl's split leaves none: 0902.0240)
    let breaks: Vec<Token> = events
      .iter()
      .filter(|e| e.kind == EventKind::Break)
      .filter_map(|e| {
        written
          .get(usize::from(e.span?.0).checked_sub(block.range.0)?)
          .copied()
      })
      .collect();
    (lead, breaks)
  });
  let mut out: Vec<Token> = lead.into_iter().collect();
  for t in tokens {
    if breaks.contains(&t) {
      while out
        .last()
        .is_some_and(|last| last.get_catcode() == Catcode::SPACE)
      {
        out.pop();
      }
    }
    out.push(t);
  }
  out
}

/// The tokens of an entry whose lines no balanced run holds (`{\\small $^1$Univ A}\\\\ {\\small Town}`, 2203.00365,
/// cond-mat0404185): each line's, at the Break events of `span`, with its break — without the runs `cuts` (an entry's address
/// runs, `address_cut`), each inside one line's (`\\begin{small} …\\end{small} \\\\ \\begin{small} … a@x \\end{small}`,
/// 1312.5468) or a whole line's, which goes with one break beside it (a label line, `\\ \\small{\\textbf{Correspondence:}
/// \\href{mailto:a@x}{a@x},}`: 2604.06805, review revP1br2 S1), else `None`.
fn lines_run(
  field: &Field,
  events: &[Event],
  span: (u16, u16),
  cuts: &[(usize, usize)],
) -> Option<Vec<Token>> {
  let mut lines: Vec<Vec<&Event>> = vec![Vec::new()];
  for e in events
    .iter()
    .filter(|e| e.span.is_some_and(|s| s.0 >= span.0 && s.1 <= span.1))
  {
    match e.kind {
      EventKind::Break => lines.push(Vec::new()),
      EventKind::Layout => {},
      _ => lines.last_mut()?.push(e),
    }
  }
  if lines.len() < 2 {
    return None;
  }
  let at = |p: u16| usize::from(p).checked_sub(field.base);
  let mut out = Vec::new();
  let mut runs = Vec::new();
  let mut kept = 0;
  for line in &lines {
    let ends = line
      .first()
      .zip(line.last())
      .and_then(|(first, last)| Some((at(first.span?.0)?, at(last.span?.1)?)));
    // (a line a cut takes whole, and the break before it — the one after it, the first line's)
    if let Some((start, end)) = ends
      && let Some(&whole) = cuts.iter().find(|&&(s, t)| s <= start && end <= t)
    {
      runs.push(whole);
      continue;
    }
    if kept > 0 {
      out.push(T_CS!("\\\\"));
    }
    kept += 1;
    if let (Some(first), Some(last)) = (line.first(), line.last()) {
      let (tokens, run, ..) = event_run_at(field, events, (first, last), None, cuts)?;
      out.extend(tokens);
      runs.push(run);
    }
  }
  cuts
    .iter()
    .all(|&(s, t)| runs.iter().any(|&(from, to)| from <= s && t <= to))
    .then_some(out)
}

/// `tokens` digested in the font their first ink printed in, against the flush's: what a group or a switch before them set.
pub(super) fn in_its_font(font: Option<Rc<Font>>, tokens: Vec<Token>) -> Tokens {
  let changes = font
    .zip(lookup_font())
    .map(|(font, root)| Rc::new(events::font_changes(&root, &font)));
  match changes {
    Some(changes) => plan::entry_font_tokens(&changes, Tokens::new(tokens)),
    None => Tokens::new(tokens),
  }
}

/// The groups a joined run's link prints inside ([`joined_run_link`]), outermost first: a text font command's
/// argument (`\textit{`) or a group opening with font declarations (`{\tt\small`), each closed once after the address.
struct RunWrap(Vec<Vec<Token>>);

impl RunWrap {
  fn around(&self, inner: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = self.0.concat();
    out.extend(inner);
    out.extend(std::iter::repeat_n(T_END!(), self.0.len()));
    out
  }
}

/// The plain text of a link's braced argument at `tokens[open]` and the index past it: its letters, other characters and
/// spaces, `None` for a command or a group inside it.
fn link_argument(tokens: &[Token], open: usize) -> Option<(String, usize)> {
  let open = open
    + tokens
      .get(open..)?
      .iter()
      .take_while(|t| t.get_catcode() == Catcode::SPACE)
      .count();
  if tokens.get(open)?.get_catcode() != Catcode::BEGIN {
    return None;
  }
  let mut text = String::new();
  for (k, t) in tokens.iter().enumerate().skip(open + 1) {
    match t.get_catcode() {
      Catcode::END => return Some((text, k + 1)),
      Catcode::LETTER | Catcode::OTHER => text.push_str(&t.to_string()),
      Catcode::SPACE => text.push(' '),
      _ => return None,
    }
  }
  None
}

/// A joined run of links in the block's tokens over `span` (`resolver::joined_address_pieces`), for its `address`: the groups
/// the link to it prints inside, else the run's first `\url`/`\href` ([`RunWrap`]), and the link to the address where one of the run targets it
/// exactly — `\url{X}` or an `\href` whose target is `X` or `mailto:X`, as written when it prints the address whole,
/// else the `\href` to its target printing the address (`\href{mailto:X}{X}`: review revZ18h S-a, 2505.15472). `None`
/// when the run holds no such call.
fn joined_run_link(
  block: &AuthorBlock,
  span: (u16, u16),
  address: &str,
) -> Option<(RunWrap, Option<Vec<Token>>)> {
  let tokens = block.read_tokens().unlist_ref();
  let at = |p: u16| usize::from(p).checked_sub(block.range.0);
  let (from, to) = (at(span.0)?, at(span.1)?.min(tokens.len()));
  let mut first = None;
  let mut link: Option<(usize, Vec<Token>)> = None;
  for k in from..to {
    let url = content::is_cs(&tokens[k], "\\url");
    if !(url || content::is_cs(&tokens[k], "\\href")) {
      continue;
    }
    first.get_or_insert(k);
    if link.is_some() {
      continue;
    }
    let Some((target, past)) = link_argument(tokens, k + 1) else {
      continue;
    };
    let target = target.trim();
    if url {
      if target == address {
        link = Some((k, tokens[k..past].to_vec()));
      }
      continue;
    }
    if target != address && target.strip_prefix("mailto:").map(str::trim) != Some(address) {
      continue;
    }
    let printed = link_argument(tokens, past);
    link = Some((k, match printed {
      Some((text, end)) if text.trim() == address => tokens[k..end].to_vec(),
      _ => {
        let mut call = tokens[k..past].to_vec();
        call.push(T_BEGIN!());
        call.extend(printed_text_tokens(address));
        call.push(T_END!());
        call
      },
    }));
  }
  let first = link.as_ref().map(|(k, _)| *k).or(first)?;
  // (back from the first link: each group still open there, outermost last)
  let mut opens: Vec<Vec<Token>> = Vec::new();
  let mut depth = 0i32;
  for i in (0..first).rev() {
    match tokens[i].get_catcode() {
      Catcode::END => depth += 1,
      Catcode::BEGIN if depth > 0 => depth -= 1,
      Catcode::BEGIN => {
        if i > 0 && text_font_command(&tokens[i - 1]) {
          opens.push(tokens[i - 1..=i].to_vec());
        } else {
          let declarations: Vec<Token> = tokens[i + 1..first]
            .iter()
            .take_while(|t| t.get_catcode() == Catcode::SPACE || font_declaration(t))
            .filter(|t| t.get_catcode() != Catcode::SPACE)
            .cloned()
            .collect();
          if !declarations.is_empty() {
            let mut open = vec![tokens[i]];
            open.extend(declarations);
            opens.push(open);
          }
        }
      },
      _ => {},
    }
  }
  opens.reverse();
  Some((RunWrap(opens), link.map(|(_, call)| call)))
}

/// The call for one item of the reading, under `label`.
#[allow(clippy::too_many_arguments)]
fn item_call(
  key: &Key,
  assoc: &Assoc,
  label: &str,
  separate: &BTreeSet<usize>,
  names: &BlockNameRuns,
  memo: &mut CallCuts,
  whole: &mut BTreeSet<usize>,
  cuts: &[EntryCut],
  requested: &[String],
) -> Result<Tokens> {
  let role = assoc.role.as_str();
  // (a contact the block prints on a line of its own under the name, Perl's `\\` line (Base_Utility.pool.ltxml:722-726):
  // marked so, and each e-mail the Kind step makes of it, issue #783)
  let line_class = if key.0 != Kind::Note
    && let Some((index, Some(span))) = assoc.source
    && on_an_author_line(index, span, names)
  {
    ",class=ltx_author_line"
  } else {
    ""
  };
  let mut keys = s!("role={role},label={{{label}}}{line_class}");
  // (an entry the reading took addresses out of: written as it printed, its tokens cut at the runs, `address_cut` — written by its
  // text, counted, where the path its whole takes doesn't cut; each address its owner's e-mail as printed, named by its label)
  if let Some(call) = cut_mail_call(cuts, assoc, &keys) {
    return Ok(call);
  }
  if key.0 == Kind::Affiliation
    && let Some(call) = cut_entry_call(
      cuts,
      assoc,
      |entry, cut| {
        let key = (Kind::Affiliation, norm(&entry.text));
        item_call(
          &key,
          entry,
          label,
          separate,
          names,
          memo,
          whole,
          std::slice::from_ref(cut),
          requested,
        )
      },
      || {
        kinded_affiliation(
          &keys,
          line_class,
          &by_text(Some("an entry's addresses cut"), &assoc.text),
        )
      },
    )
  {
    return call;
  }
  let cut = cuts.iter().find(|cut| cut.is_entry(assoc));
  // (an address the block prints after its label word is named by it, as printed, as the Kind steps name it: `E-mail:
  // \\email{…}`, 1412.5940; `E-mail: \\texttt{a@x}`, 0802.3384; `Emails:` on each of a list's, 2511.22090; `email`, 1209.0869)
  if role == "email"
    && let Some((index, Some(span))) = assoc.source
    && let Some((word, own)) = with_block(index, None, |_, events| {
      printed_email_label(events, span, &assoc.text)
        .map(|word| (word, own_email_label(events, span).is_some()))
    })
  {
    keys = s!("{keys},name={{{word} }}");
    // (the label the class's own command prints with the address, which its call written as the content prints again:
    // taken out of the content once as it is placed, `insert::NAME_PRINTED` — `\\def\\email#1{E-mail: #1}` on the
    // author's line, review revX2 2; 2603.18265)
    if own {
      keys = s!("{keys},{NAME_PRINTED}=true");
    }
  }
  let contact_role = matches!(key.0, Kind::Contact(_));
  let note = key.0 == Kind::Note;
  let written_out = assoc.rule.contains("ruling3:written-out");
  // (a legend an API call holds: its carriers' note, its mark printed, as the Kind step makes one: `kind_legend_contacts`,
  // 2607.02294, 1611.06354)
  if role == "legend"
    && let Some((index, None)) = assoc.source
    && let Some(call) = api_call(index)
    && let Some((mark, from)) = call
      .events
      .iter()
      .find(|e| e.kind == EventKind::Mark)
      .map(|e| (e.text.as_str(), MarkFrom::Text))
      // (or the label its binding prints: `\\affil[*]{Corresponding author.}`, 2107.01943, 1812.03816)
      .or(
        assoc
          .label
          .as_deref()
          .map(|label| (label, MarkFrom::Legend)),
      )
  {
    whole.insert(index);
    return Ok(note_call(
      false,
      false,
      (Some(mark), None),
      from,
      label,
      call.content.unlist_ref().to_vec(),
    ));
  }
  // (the call, where it is this item: `\\email{…}` as the document gave it; an entry's Kind steps read it whole: a legend,
  // `kind_legend_contacts`, its addresses, `link_entry_addresses`. A contact inside it is its own item where the reading
  // doesn't leave it to the entry, [`separate`])
  if let Some((index, None)) = assoc.source
    && let Some(call) = api_call(index)
    && (call.role == role || (note && call.parent == "ltx:creator"))
    && let Some(command) = call.command.as_ref()
    && (split_pieces(&call.events, &call.role).len() < 2
      || resolver::hand_marked_share(&call.attrs, &call.events))
    // (an entry whose inner contact prints through no API call stays in its content: its piece, or its text, 2401.05290)
    && (contact_role
      || !call.events.iter().any(|e| {
        e.kind == EventKind::Contact
          && e.role.as_deref() == Some("email")
          && e.meaning == events::EmailMeaning::Own
      }))
  {
    if written_out {
      let command = one_address(command, &assoc.text)?;
      if let Some(tokens) = rekeyed(
        &command,
        &key_tokens(&s!("label={{{label}}}")),
        true,
        false,
        true,
      ) {
        return Ok(tokens);
      }
    } else if let Some(tokens) = {
      // (or its piece, where the reading cut a numbered call at its `\and`s: `labelseq_call_cut`)
      let piece = labelseq_piece(&call, assoc, &key.1, &mut memo.labelseq)?;
      let command = cut
        .and_then(|cut| cut.command.as_ref())
        .or(piece.as_ref())
        .unwrap_or(command);
      // (an affiliation-kind entry's class e-mail calls, which the reading places: without the separators and labels
      // around them, `entry_email_cut` — `\institute{Univ X\\ \email{p1@x.edu}, \email{p2@x.edu}}` had kept "Univ X ,")
      let emails_cut = if matches!(role, "affiliation" | "address" | "altaffiliation") {
        entry_email_cut(
          command,
          label,
          separate.contains(&index),
          shares_the_row(&call.attrs),
        )?
      } else {
        None
      };
      // (an entry the block prints moves back to its place by its zone, what a label places alone: `at_queue_position`;
      // an entry the reading shares among every author says so, `insert::ROW_SHARED`, which the Kind step for an address
      // line reads)
      let mut keys = if assoc.rule.contains("api:share:authors") {
        s!("label={{{label}}},{}={{true}}", ROW_SHARED)
      } else {
        s!("label={{{label}}}")
      };
      // (an entry its run's stopgap alone gave its carriers says so, `STOPGAP_ENTRY`, which the Link step of the
      // addresses the Kind step takes out of it reads: `\affil{Univ C; zz@x.org}` under `$^{N}$` names)
      if assoc.rule.contains(resolver::RUN_LEFTOVER) {
        keys = s!("{keys},{STOPGAP_ENTRY}={{true}}");
      }
      rekeyed(
        emails_cut.as_ref().unwrap_or(command),
        &key_tokens(&keys),
        true,
        separate.contains(&index),
        by_label(assoc) || !matches!(role, "affiliation" | "address"),
      )
    } {
      whole.insert(index);
      cut
        .filter(|cut| cut.command.is_some())
        .inspect(|cut| cut.applied.set(true));
      return Ok(tokens);
    }
  }
  let wrap = |content: &[Token]| -> Tokens {
    if note {
      note_call(
        false,
        false,
        (None, None),
        MarkFrom::Legend,
        label,
        content.to_vec(),
      )
    } else if key.0 == Kind::Affiliation {
      kinded_affiliation(&keys, line_class, content)
    } else {
      annotate_now("ltx:contact", &keys, &item_only(content))
    }
  };
  match assoc.source {
    // (a block's: the tokens its span covers)
    Some((index, Some(span))) => {
      // (a note's: its argument, under the note's own kind, but an entry a mark leads, as `\\lx@add@thanks` reads it: 2102.08072)
      // (a note in a formula is its own call's, the formula around it the name's mark: `Derek F. Wong$^1\thanks{Corresponding
      // Author}$`, 2603.20851, 2407.15815 — its span's content is the whole formula, `content_of`)
      let cut_runs = cut.map_or(&[][..], |cut| &cut.cuts[..]);
      // (a picture's note: the tokens drawing it, whole — its markup, `ltx:picture` and its `svg`, never its text; a note
      // written apart from the name, as the user's ruling of 2026-11-10 has a picture inside `\author`, OD #989:
      // 2404.13552's page-overlay notice)
      if note && event_at(index, span, events::is_picture_note, |_| ()).is_some() {
        let content = match span_call_tokens(index, past_unprinted_tail(index, span)) {
          Some(tokens) => tokens.unlist(),
          None => by_text(Some("a picture no balanced run draws"), &assoc.text),
        };
        return Ok(picture_note_call(label, &content));
      }
      let argument = event_at(
        index,
        span,
        |e| e.kind == EventKind::Note,
        |e| e.text.clone(),
      )
      .and_then(|printed| {
        (span_tokens_cut(index, span, cut_runs)
          .as_ref()
          .and_then(|tokens| note_argument(tokens, Some(&printed))))
        .or_else(|| {
          span_call_tokens(index, span)
            .as_ref()
            .and_then(|tokens| note_argument(tokens, Some(&printed)))
        })
        .or_else(|| {
          span_call_tokens(index, past_unprinted_tail(index, span))
            .as_ref()
            .and_then(|tokens| note_argument(tokens, Some(&printed)))
        })
      });
      // (or one piece of a note the reading cut at its marks, read within the note grown over the closers its last box
      // leaves open — never the formula around it (rck2), never cut again (revG5 1): 2509.19480, 2206.07648, 2605.00634,
      // 2606.00313, 2606.07062; else the span's slice made whole)
      let piece = argument
        .is_none()
        .then(|| note_piece(index, span))
        .flatten();
      let argument = argument.or_else(|| {
        piece
          .and_then(|note| {
            span_tokens_within(
              index,
              span,
              Some(past_unprinted_tail(index, note)),
              cut_runs,
            )
            .or_else(|| span_call_tokens(index, span))
          })
          .map(Tokens::unlist)
      });
      let piece = piece.is_some();
      // (never a `\\footnote`'s, which `\\lx@add@note` keeps a note: `\\footnote{\\textsuperscript{1}These authors
      // contributed equally …}`, 2110.12892 — P2 NT)
      let footnote = event_at(
        index,
        span,
        |e| e.kind == EventKind::Note,
        |e| (e.footnote, given_footnote(e)),
      );
      let an_entry = key.0 == Kind::Affiliation
        || (role == "legend"
          && footnote.is_none_or(|(footnote, _)| !footnote)
          && argument.as_ref().is_some_and(|argument| {
            piece || starts_with_affiliation_mark(&Tokens::new(argument.clone()))
          }));
      if note
        && !an_entry
        && let Some((footnote, given)) = footnote
      {
        let content = argument;
        // (or the symbol its text opens with bare that its names show; a `\footnotetext`, which prints no mark of its
        // own, the mark its names' `\footnotemark` of its number prints, where the class's title marks are known —
        // `resolver::answer_note_texts` gives it to them by that number, 2407.04435; OD #1058)
        let (mark, from, number, text_only) = event_at(
          index,
          span,
          |e| e.kind == EventKind::Note,
          |e| {
            let text_only = e
              .role
              .as_deref()
              .is_some_and(|r| r.starts_with("footnotetext"));
            let (mark, from) = match shown_mark(e) {
              Some(mark) => (Some(mark), MarkFrom::Counter),
              None if text_only => (None, MarkFrom::Counter),
              None => (requested_mark(e, requested), MarkFrom::Text),
            };
            (mark, from, e.number, text_only)
          },
        )
        .unwrap_or_default();
        let mark = match number {
          Some(number) if text_only && title_notes_print_marks(false, true) => {
            with_block(index, None, |_, events| {
              events
                .iter()
                .find(|m| {
                  m.kind == EventKind::Mark
                    && m.number == Some(number)
                    && m
                      .role
                      .as_deref()
                      .is_some_and(|r| r.starts_with("footnotemark"))
                })
                .map(|m| m.text.trim().to_string())
                .filter(|m| !m.is_empty())
            })
          },
          _ => mark,
        };
        return Ok(note_call(
          footnote,
          given,
          (mark.as_deref(), number.map(|n| (n, text_only))),
          from,
          label,
          content.unwrap_or_else(|| by_text(Some("note no argument"), &assoc.text)),
        ));
      }
      // (a contact's command: as written, its meaning the class's, a call inside the contact taking its label as Perl's
      // `\lx@annotate@frontmatter@now` has it, an empty contact around it dropped)
      // (one a mark's formula holds is its text, the formula its run would grow to printing the mark: an ORCID icon,
      // `$^{1\,\orcidicon{…}}$`, 2210.03748, 2206.03602; the id is the item, no markup of it lost, no Warning)
      let in_a_mark = with_block(index, false, |_, events| {
        events.iter().any(|e| {
          let formula = e.formula.and_then(|f| f.span);
          e.kind == EventKind::Mark && formula.is_some_and(|s| s.0 <= span.0 && span.1 <= s.1)
        })
      });
      if contact_role && in_a_mark {
        return Ok(wrap(&by_text(None, &assoc.text)));
      }
      // (a note a contact command of the block makes is that command too, a contact as its binding makes it: jheppub's
      // `\note{…}` = `\lx@add@contact[role=note]{…}` inside an `\author`, Perl's jheppub.sty.ltxml:39 — 1403.1099,
      // 2001.06318, 2308.04217, which lost it inside a `ltx:note` around the call. Only where the span prints this one
      // event: one a macro holding a name and the command spans, `\newcommand{\ann}{Ann Able\note{…}}`, or two commands,
      // `\note{…}\note{…}`, is the whole macro, written for each item — the name twice, a note moved to the next author
      // (review revLO3 1); it is its text, as below)
      let events_there = with_block(index, 0, |_, events| {
        let inner = events.iter().flat_map(|e| &e.inner);
        events
          .iter()
          .chain(inner)
          .filter(|e| {
            matches!(
              e.kind,
              EventKind::Name | EventKind::Contact | EventKind::Note
            ) && e.span == Some(span)
          })
          .count()
      });
      if (contact_role || note)
        && events_there == 1
        && event_at(
          index,
          span,
          |e| e.kind == EventKind::Contact,
          |e| role != "email" || norm(&e.text) == key.1,
        ) == Some(true)
        && let Some(tokens) = span_tokens_of(index, span)
      {
        // (an ORCID whose link prints no word — the TikZ "iD" icon of the `\orcidicon` template, `\newcommand{\orcidA}
        // {\href{https://orcid.org/…}{\orcidicon}}`, a logo graphic — is the kernel's ORCID link, its iD in the link and its
        // title, the icon as printed (`\lx@orcid@href`), as `\lx@author@href` makes a name's link the contact
        // (OXIDIZED_DESIGN_DIVERGENCES #960): written as a plain link, the iD's title was lost (2008.02173, 2009.11534;
        // 2507.12319, 2503.04867, 2406.08258))
        let printed = event_at(
          index,
          span,
          |e| e.kind == EventKind::Contact,
          |e| e.text.clone(),
        )
        .unwrap_or_default();
        let icon = printed
          .split(|c: char| !c.is_alphanumeric())
          .all(|word| word.is_empty() || word.eq_ignore_ascii_case("id"));
        let id = dom::orcid_id(&assoc.text).trim();
        if role == "orcid" && icon && !id.is_empty() {
          let content = orcid_icon_link(id, tokens.unlist_ref());
          return Ok(annotate_now("ltx:contact", &keys, &content));
        }
        return Ok(annotate_now("ltx:contact", &keys, tokens.unlist_ref()));
      }
      // (an entry a note holds, a mark leading it: its argument under the mark's reader, as `\\lx@add@thanks` makes it,
      // each mark's segment apart: 2102.09361, 2503.08005)
      if an_entry && let Some(argument) = argument {
        let segments = if piece {
          vec![Tokens::new(argument)]
        } else {
          split_wrapped_affiliation_marks(Tokens::new(argument))?
        };
        let its_mark = assoc
          .label
          .as_deref()
          .and_then(|label| label.rsplit(':').next());
        let segment = segments
          .iter()
          .find(|seg| {
            entry_mark(seg.unlist_ref())
              .and_then(|mark| mark_label(&mark))
              .is_some_and(|mark| Some(mark.rsplit(':').next().unwrap_or(&mark)) == its_mark)
          })
          .or(segments.first());
        if let Some(segment) = segment {
          cut.inspect(|cut| cut.applied.set(true));
          return Ok(kinded_affiliation(
            &s!("role=affiliation,label={{{label}}}"),
            "",
            &cs_group("\\lx@affiliation@withsup", &[segment.unlist_ref()]),
          ));
        }
      }
      // (one address of what prints several, or in a note: its text in the font it prints in there — where its span holds
      // two or more inks, any such address, a run of link pieces the reading joined (`resolver::joined_address_pieces`,
      // which no event holds) or a list one font prints (IEEEtran's `{\tt\small \{gdelmas, fmoreno\}@…}`, 2210.11795),
      // the font of the first event holding it, else of its first ink that has one. A joined run of links (`\url`,
      // `\href`) is written as it prints, in the groups' text fonts and declarations around its first link: the address
      // a link of the run targets exactly (`\href{mailto:X}{…}`, `\url{X}`) that link to it — `\texttt{\href{mailto:…}
      // {\{samdie2016}, \href{mailto:…}{yanyibo70\}@gmail.com}}` is two typewriter `mailto` links to the whole addresses
      // (2505.15472, review revZ18h S-a), `\small\textit{\url{robin.andre@ira.uka.de}, \{\url{…}}\}\url{@kit.edu}}`
      // robin.andre@'s typewriter italic link (1710.01968, revZ18h B1r) —, any other its text, the run's links lost and
      // counted)
      if role == "email" {
        let address = assoc.text.trim();
        let (font, links, linkable) = with_block(index, (None, false, false), |_, events| {
          let holds = |e: &&Event| e.span.is_some_and(|s| s.0 <= span.0 && span.1 <= s.1);
          // (the run's inks, two or more inside its span: its first may span the group around them all)
          let inside: Vec<&Event> = events
            .iter()
            .filter(|e| inked(e) && e.span.is_some_and(|s| span.0 <= s.0 && s.1 <= span.1))
            .collect();
          let joined = inside.len() > 1;
          let font = events
            .iter()
            .filter(holds)
            .find_map(|e| e.font.clone())
            .or_else(|| {
              joined
                .then(|| inside.iter().find_map(|e| e.font.clone()))
                .flatten()
            });
          // (a link among them, whatever its target: a `\url` piece, an `\href` to a page or an address)
          let link = |e: &&&Event| {
            e.kind == EventKind::Contact && (e.target.is_some() || e.role.as_deref() == Some("url"))
          };
          let links = joined && inside.iter().any(|e| link(&e));
          // (whether one of them links to the address itself, by its target: the decision the events make, the tokens only
          // what is written)
          let linkable = links
            && inside.iter().filter(link).any(|e| {
              let target = e.target.as_deref().unwrap_or(&e.text).trim();
              target == address || target.strip_prefix("mailto:").map(str::trim) == Some(address)
            });
          (font, links, linkable)
        });
        // (an address of a class's e-mail call's list, which the rehearsal reads plain, set as the class's command sets
        // the list (`calls::email_command_address`): eptcs's `\email{a@x \qquad b@y}`, `{\footnotesize\tt #1}`, each
        // address in typewriter type as the single call's (1101.4424))
        let command = with_block(index, None, |block, events| {
          let at = |p: u16| usize::from(p).checked_sub(block.range.0);
          events
            .iter()
            .filter(|e| {
              e.kind == EventKind::Contact
                && e.role.as_deref() == Some("email")
                && e.span.is_some_and(|s| s.0 <= span.0 && span.1 <= s.1)
            })
            .find_map(|e| {
              block
                .read_tokens()
                .unlist_ref()
                .get(at(e.span?.0)?)
                .copied()
            })
        })
        .filter(|cs| font.is_none() && !links && is_email_command(cs).unwrap_or(false));
        let written = links
          .then(|| {
            with_block(index, None, |block, _| {
              joined_run_link(block, span, address)
            })
          })
          .flatten();
        let content = match written {
          Some((wrap, Some(link))) if linkable => in_its_font(font, wrap.around(link)),
          Some((wrap, _)) => in_its_font(
            font,
            wrap.around(by_text(
              Some("an address joined from link pieces, its links lost"),
              &assoc.text,
            )),
          ),
          None => in_its_font(
            font,
            by_text(
              links.then_some("an address joined from link pieces, its links lost"),
              &assoc.text,
            ),
          ),
        };
        let content = match command {
          Some(cmd) => email_command_address(&cmd, content)?,
          None => content,
        };
        return Ok(annotate_now("ltx:contact", &keys, content.unlist_ref()));
      }
      // (several events of one span: a macro the reading did not unfold printed them, 2604.09547)
      let printed_there =
        |e: &&Event| matches!(e.kind, EventKind::Name | EventKind::Contact) && e.span == Some(span);
      if with_block(index, 0, |_, events| {
        events.iter().filter(printed_there).count()
      }) > 1
      {
        let text = by_text(Some("a macro's span"), &assoc.text);
        // (a note a contact command made there is that contact, by its text: `<contact role="note">`, as the old driver had
        // it — jheppub's `\note{…}` in `\newcommand{\ann}{Ann Able\note{…}}`, review revLO3 1)
        if note && event_at(index, span, |e| e.kind == EventKind::Contact, |_| ()).is_some() {
          return Ok(annotate_now("ltx:contact", &keys, &item_only(&text)));
        }
        return Ok(wrap(&text));
      }
      let found = entry_span(index, span, &key.1);
      if found.is_none()
        && event_at(
          index,
          span,
          |e| e.kind != EventKind::Layout,
          |e| norm(&e.text) == key.1,
        ) != Some(true)
      {
        // (an affiliation the reading wrote without the address its line prints last: the tokens printing it, cut inside the
        // ink the address ends — 2203.10777, `prefix_tokens`)
        if key.0 == Kind::Affiliation
          && let Some((cut, tokens)) = prefix_tokens(index, span, &key.1)
        {
          let font = event_at(
            index,
            span,
            |e| e.kind != EventKind::Layout,
            Event::run_font,
          );
          return Ok(wrap(
            in_its_font(font.flatten(), spaced(index, cut, tokens.unlist())).unlist_ref(),
          ));
        }
        return Ok(wrap(&by_text(Some("span letters differ"), &assoc.text)));
      }
      let span = found.unwrap_or(span);
      // (an IJCAI sectioned block's entry over a section marker its rehearsal held an Error at: the class's split, off's,
      // reads `\\emails` as its delimiter, defined only inside the class's `\\author` (ijcai19.sty:127), so the entry the
      // reading continued onto the address line past it (`line:continued`) written as its tokens digested the marker
      // undefined, an Error off never raises — written by its text, counted: 2501.02356. The reading ends at the held marker
      // before the addresses now (`resolver::Input::Block`'s `markers`), so this is a backstop for any other)
      let over_marker = with_ledger(|ledger| match ledger.entries().get(index) {
        Some(Entry::Author(block)) if block.sectioned => match &block.outcome {
          Outcome::Events { held, .. } => held
            .iter()
            .filter_map(|error| error.span)
            .any(|(from, _)| span.0 <= from && from < span.1),
          _ => false,
        },
        _ => false,
      });
      if over_marker {
        return Ok(wrap(&by_text(
          Some("a sectioned block's entry over an Error its rehearsal held"),
          &assoc.text,
        )));
      }
      // (its tokens, from its mark for a note's legend; in the font it prints in, the group or the switch before its mark too)
      let run = with_ledger(|ledger| {
        let Some(Entry::Author(block)) = ledger.entries().get(index) else {
          return None;
        };
        let Outcome::Events {
          events, formulas, frames, held, ..
        } = &block.outcome
        else {
          return None;
        };
        let field = Field {
          tokens: block.read_tokens().unlist_ref(),
          base: block.range.0,
          formulas,
          frames,
          held,
          aligned: aligned(events),
          groups: Default::default(),
        };
        let within = |e: &&Event| {
          e.kind != EventKind::Layout && e.span.is_some_and(|s| s.0 >= span.0 && s.1 <= span.1)
        };
        // (never the fill a column prints past its cell's text, which stands at the cell's command, before that text: a run
        // ending at it held that command without its argument, `\makecell{Cid Clay \\ Univ C}`'s, 2504.14368)
        let fill = |at: usize, e: &Event| {
          matches!(e.kind, EventKind::Sep(SepKind::Gap { .. }))
            && events[..at]
              .iter()
              .filter(within)
              .any(|before| before.span.map(|s| s.1) > e.span.map(|s| s.1))
        };
        let (first, last) = (
          events.iter().find(within)?,
          (0..events.len())
            .rev()
            .find(|&at| within(&&events[at]) && !fill(at, &events[at]))
            .map(|at| &events[at])?,
        );
        let mark = events
          .iter()
          .rfind(|e| e.kind != EventKind::Layout && e.span.is_some_and(|s| s.1 <= span.0))
          .filter(|e| e.kind == EventKind::Mark && note);
        let grown = mark.and_then(|e| Some((usize::from(e.span?.0).checked_sub(field.base)?, 0)));
        let tokens = match event_run(&field, events, (first, last), grown, cut_runs) {
          Some(tokens) => {
            cut.inspect(|cut| cut.applied.set(true));
            tokens
          },
          None => {
            let tokens = lines_run(&field, events, span, cut_runs)?;
            cut.inspect(|cut| cut.applied.set(true));
            tokens
          },
        };
        Some((tokens, first.run_font(), mark.map(|e| e.text.clone())))
      });
      let Some((tokens, font, mark)) = run else {
        return Ok(wrap(&by_text(Some("span no balanced run"), &assoc.text)));
      };
      if note {
        // (its run grown to the mark: `*equally contributed`, 2609.16600)
        let legend = mark.as_deref().filter(|_| role == "legend");
        let tokens = in_its_font(font, tokens).unlist();
        return Ok(note_call(
          false,
          false,
          (legend, None),
          MarkFrom::Text,
          label,
          tokens,
        ));
      }
      if key.0 != Kind::Affiliation {
        return Ok(wrap(&tokens));
      }
      Ok(wrap(
        in_its_font(font, spaced(index, span, tokens)).unlist_ref(),
      ))
    },
    // (an API call's: its piece where the reading cut it)
    Some((index, None)) => {
      let Some(call) = api_call(index) else {
        return Ok(wrap(&by_text(Some("note text"), &assoc.text)));
      };
      // (a contact inside it: its command as written, as a block's)
      if contact_role && let Some(tokens) = call_contact(&call, assoc, written_out)? {
        // (a shared row entry's e-mail: the labels its call carries go with it, as `entry_email_cut` cuts them from the
        // entry — the e-mail label its name, a label of its own in its content, `shared_call_item`)
        if role == "email"
          && shares_the_row(&call.attrs)
          && let Some((name, content)) = shared_call_item(&call.content, &assoc.text, &tokens)?
        {
          let keys = match name {
            Some(name) if !keys.contains(",name=") => s!("{keys},name={{{name} }}"),
            _ => keys,
          };
          return Ok(annotate_now("ltx:contact", &keys, &content));
        }
        return Ok(annotate_now("ltx:contact", &keys, tokens.unlist_ref()));
      }
      // (a note inside it: its command's argument as written, under the note's own kind, as a block's note — its fonts,
      // links and formulas kept: `\author{Craig Rae\thanks{Note \textit{italic} and $x^2$.}}`, review revG5 3)
      if note && let Some((footnote, given, mark, argument)) = call_note(&call, assoc)? {
        return Ok(note_call(
          footnote,
          given,
          (mark.as_deref(), None),
          MarkFrom::Counter,
          label,
          argument,
        ));
      }
      let found = match memo.pieces.entry(index) {
        Entry2::Occupied(held) => held.into_mut(),
        Entry2::Vacant(place) => place.insert(call_pieces(&call)?),
      };
      // (the one piece by the reading's count, not the runs cut: one no run holds gives no other its place, review revZ4a)
      let piece = found.iter().find(|(text, _)| *text == key.1);
      // (a list's item, `events::item_led_pieces`: written as the whole call is, its tag kept — no mark of it a label)
      let listed = !note && !events::item_led_pieces(&call.events).is_empty();
      match piece.or(found.first().filter(|_| found.len() == 1)) {
        Some((_, Some(tokens))) if listed => Ok(annotate_now(
          "ltx:contact",
          &keys,
          &cs_group(NAME_ITEM, &[tokens]),
        )),
        Some((_, Some(tokens))) => Ok(wrap(tokens)),
        Some(_) => Ok(wrap(&by_text(Some("call: no run holds it"), &assoc.text))),
        None => Ok(wrap(&by_text(Some("call: no piece holds it"), &assoc.text))),
      }
    },
    None => Ok(wrap(&by_text(Some("no source"), &assoc.text))),
  }
}

/// A call's content as a stamped rehearsal reads it ([`rehearsed`]): its events, formulas, environments and where its inks
/// printing an `@` print.
type CallRead = (Vec<Event>, Vec<Formula>, Box<FieldFrames>, InkTable);

/// A creator's role, Perl's `role=` key: its creator call's in the block that printed it (PoS's `\speaker`, 0910.5686,
/// 1007.2355, 1111.2428, 1111.6944), an API call's own, else `author`.
fn creator_role(c: &RCreator) -> String {
  c.role
    .clone()
    .or_else(|| {
      api_call(c.source)
        .filter(|call| !call.role.is_empty())
        .map(|call| call.role)
    })
    .unwrap_or_else(|| "author".to_string())
}

/// A creator's keys on Perl's call, `\lx@add@creator[#1]`'s `[role=author,#1]` (Base_Utility.pool.ltxml:586), with the
/// reading's `labels`: the keyvals of the creator call in its block that printed it as that call gave them, tokens (PoS's
/// `\speaker`'s `role=speaker`, ams `\contrib`'s `name=`), the labels joining the call's own annotations; else its role.
fn creator_keys(c: &RCreator, labels: &[String]) -> Vec<Token> {
  let labels = labels.join(",");
  let Some(call) = creator_call_of(c) else {
    let mut keys = internal(&s!("role={},", creator_role(c)));
    // (the block's own `annotations` where they hold a command, as the old driver digested them on each of its creators: a
    // note there is the document's, authblk's `\\author[1\\thanks{Equal contribution.}]`, 2308.08363, 2410.16774, 2207.11475,
    // 2207.11842 — [`block_annotations`]; brief CL7, C5)
    let own = with_ledger(|ledger| match ledger.entries().get(c.source) {
      Some(Entry::Author(block)) => block
        .keyvals
        .as_deref()
        .and_then(block_annotations)
        .and(block.keyval_tokens.as_ref())
        .and_then(annotations_tokens),
      _ => None,
    });
    let Some(own) = own else {
      keys.extend(annotations_key(&labels));
      return keys;
    };
    keys.extend(internal("annotations="));
    keys.push(T_BEGIN!());
    keys.extend(own);
    if !labels.is_empty() {
      keys.push(T_OTHER!(","));
    }
    keys.extend(ExplodeText!(&labels));
    keys.push(T_END!());
    return keys;
  };
  let mut keys = internal("role=author,");
  keys.extend(call.keys.unlist());
  keys.extend(internal(",annotations="));
  keys.push(T_BEGIN!());
  if let Some(own) = call.annotations {
    keys.extend(own.unlist());
    if !labels.is_empty() {
      keys.push(T_OTHER!(","));
    }
  }
  keys.extend(ExplodeText!(&labels));
  keys.push(T_END!());
  keys
}

/// The `annotations` value of an author block's keyvals as the ledger keeps them (`AuthorBlock::keyvals`, the call's text), its
/// outer braces off, where it holds a command, which no label does and a note does: authblk's
/// `\\author[1\\thanks{Equal contribution.}]`, `annotations={1\\thanks {…}}` (2308.08363, 2410.16774, 2207.11475, 2207.11842)
/// — what the old driver digested on each creator.
fn block_annotations(keyvals: &str) -> Option<String> {
  let mut depth = 0i32;
  let mut start = 0;
  let mut parts = Vec::new();
  for (i, c) in keyvals.char_indices() {
    match c {
      '{' => depth += 1,
      '}' => depth -= 1,
      ',' if depth == 0 => {
        parts.push(&keyvals[start..i]);
        start = i + 1;
      },
      _ => {},
    }
  }
  parts.push(&keyvals[start..]);
  let value = parts.into_iter().rev().find_map(|part| {
    let (key, value) = part.split_once('=')?;
    (key.trim() == "annotations").then(|| value.trim())
  })?;
  // (one group around the whole value is its braces)
  let inner = value
    .strip_prefix('{')
    .and_then(|v| v.strip_suffix('}'))
    .filter(|inner| {
      let mut depth = 0i32;
      inner.chars().all(|c| {
        match c {
          '{' => depth += 1,
          '}' => depth -= 1,
          _ => {},
        }
        depth >= 0
      }) && depth == 0
    })
    .unwrap_or(value);
  // (a command, not `no_label`'s every character a label can't hold: elsarticle's `\\author[inst_riteh]` is a label whose `_`
  // retokenized is a subscript, 10 Errors, 2201.04449)
  inner.contains('\\').then(|| inner.to_string())
}

/// The tokens of the last `annotations` value in an author block's keyvals as the call gave them
/// (`AuthorBlock::keyval_tokens`), its outer braces off: what the writer hands on where [`block_annotations`] carries them,
/// never their text retokenized, where a command glues to the letters after it — lni's `\\author[Christian Burkert \\and
/// Jonathan Balack …]` read back `\\andJonathan`, an Error per name (2205.13776, 2406.04210, 2302.12131, 2307.15427,
/// 2309.09081, 2310.00933, 2407.04435, 2210.04484; brief NE4).
fn annotations_tokens(keyvals: &Tokens) -> Option<Vec<Token>> {
  let mut depth = 0;
  keyvals
    .unlist_ref()
    .split(|t| {
      depth += t.group_step();
      depth == 0 && t.with_str(|s| s == ",")
    })
    .filter_map(|pair| {
      let eq = pair.iter().position(|t| t.with_str(|s| s == "="))?;
      (Tokens::new(pair[..eq].to_vec()).to_string().trim() == "annotations")
        .then(|| Tokens::new(pair[eq + 1..].to_vec()).strip_braces().unlist())
    })
    .last()
}

/// Whether a creator's request is no label, its key's value tokenized: one spelled with a command, `\\author[a,b\\thanks{…}]`'s
/// (2207.11842), or a character no label holds.
fn no_label(request: &str) -> bool {
  request.contains(['\\', '_', '^', '%', '#', '$', '&', '{', '}', '~'])
}

/// The creator call in its block that printed `c`'s name, its keyvals (`RCreator::call`, `field_notes::FieldCreator`).
fn creator_call_of(c: &RCreator) -> Option<FieldCreator> {
  c.call.and_then(|k| {
    with_ledger(|ledger| match ledger.entries().get(c.source) {
      Some(Entry::Author(block)) => match &block.outcome {
        Outcome::Events { creators, .. } => creators.get(usize::from(k)).cloned(),
        _ => None,
      },
      _ => None,
    })
  })
}

/// A call's content's events, formulas and environments, from a stamped rehearsal of it, as `plan::cut` reads a piece (its
/// positions the call's own, from 0: the author field's 15 bits).
pub(super) fn rehearsed(content: &[Token]) -> Result<Option<CallRead>> {
  let Some((read, _)) = rehearsed_with_expansions(content)? else {
    return Ok(None);
  };
  inks_checked(content, read).map(Some)
}

/// `read` with the inks of `content` no cut of it prints again marked ([`check_inks`]).
fn inks_checked(content: &[Token], mut read: CallRead) -> Result<CallRead> {
  let (events, formulas, frames, _) = &read;
  let field = Field {
    tokens: content,
    base: 0,
    formulas,
    frames,
    held: &[],
    aligned: aligned(events),
    groups: Default::default(),
  };
  let unlike = check_inks(&field, events, &[], None, |tokens| {
    let stamped = field_stamped(2, 0, tokens.unlist_ref());
    Ok(
      match rehearse(stamped, None, TitleMarks::Fnsymbol, &[], lex_with_inks)? {
        Rehearsal::Done { value: (events, ..), .. } => Some(events),
        Rehearsal::Skipped(_) => None,
      },
    )
  })?;
  read.2.unlike = unlike;
  Ok(read)
}

/// [`rehearsed`], with the expansions of the document's macros the content calls (`field_notes::HeldExpansion`).
fn rehearsed_with_expansions(content: &[Token]) -> Result<Option<(CallRead, Vec<HeldExpansion>)>> {
  if content.len() > usize::from(AUTHOR_PROV_POS_MASK) {
    return Ok(None);
  }
  let stamped = field_stamped(2, 0, content);
  Ok(
    match rehearse(stamped, None, TitleMarks::Fnsymbol, &[], lex_with_inks)? {
      Rehearsal::Done {
        value: (events, formulas, inks),
        frames,
        expansions,
        ..
      } => Some(((events, formulas, frames, inks), expansions)),
      Rehearsal::Skipped(_) => None,
    },
  )
}

/// A call's content and its read ([`rehearsed`]), the document macros printing several of its names unfolded, as the block's
/// are (`reading::unfold_held_names`): authblk's and acmart's `\author{\aut}`.
fn rehearsed_unfolded(content: &[Token]) -> Result<Option<(Vec<Token>, CallRead)>> {
  let Some((mut read, mut expansions)) = rehearsed_with_expansions(content)? else {
    return Ok(None);
  };
  let mut tokens = content.to_vec();
  for _ in 0..UNFOLD_LEVELS {
    let Some(unfolded) = unfold_held_names(&tokens, 0, &read.0, &expansions) else {
      break;
    };
    let Some(again) = rehearsed_with_expansions(&unfolded)? else {
      break;
    };
    (read, expansions) = again;
    tokens = unfolded;
  }
  let read = inks_checked(&tokens, read)?;
  Ok(Some((tokens, read)))
}

/// The tokens of the contact printing `assoc` in `call`'s content, or with `within` its first's (one printing a list), written down to
/// its address ([`one_address`]).
fn call_contact(call: &ApiCall, assoc: &Assoc, within: bool) -> Result<Option<Tokens>> {
  let key = plan::contact_key(assoc).1;
  let Some((events, formulas, frames, _)) = rehearsed(call.content.unlist_ref())? else {
    return Ok(None);
  };
  let field = Field {
    tokens:   call.content.unlist_ref(),
    base:     0,
    formulas: &formulas,
    frames:   &frames,
    held:     &[],
    aligned:  aligned(&events),
    groups:   Default::default(),
  };
  let contact = events.iter().find_map(|e| {
    let (start, end) = e.span?;
    let (start, end) = (usize::from(start), usize::from(end));
    (e.kind == EventKind::Contact && (within || norm(&e.text) == key))
      .then(|| field.content_of((start, end), 0, start))
      .flatten()
      .map(|(tokens, _)| tokens)
  });
  match contact {
    Some(tokens) if within => one_address(&tokens, &assoc.text).map(Some),
    contact => Ok(contact),
  }
}

/// A call's note ([`call_note`]): whether it is a `\\footnote`'s, whether one given its number ([`given_footnote`]), the
/// mark it shows ([`shown_mark`]) and its argument.
type CallNote = (bool, bool, Option<String>, Vec<Token>);

/// The argument of the note command printing `assoc` in `call`'s content (the one by its text, else its only note),
/// whether it is a `\\footnote`'s, one given its number, and the mark it shows ([`shown_mark`]), as [`note_argument`]
/// reads a block's note.
fn call_note(call: &ApiCall, assoc: &Assoc) -> Result<Option<CallNote>> {
  let Some((events, formulas, frames, _)) = rehearsed(call.content.unlist_ref())? else {
    return Ok(None);
  };
  let field = Field {
    tokens:   call.content.unlist_ref(),
    base:     0,
    formulas: &formulas,
    frames:   &frames,
    held:     &[],
    aligned:  aligned(&events),
    groups:   Default::default(),
  };
  let notes: Vec<&Event> = events
    .iter()
    .filter(|e| e.kind == EventKind::Note)
    .collect();
  let key = norm(&assoc.text);
  let Some(note) = notes
    .iter()
    .find(|e| norm(&e.text) == key)
    .or(notes.first().filter(|_| notes.len() == 1))
  else {
    return Ok(None);
  };
  let Some((start, end)) = note.span else {
    return Ok(None);
  };
  let (start, end) = (usize::from(start), usize::from(end));
  Ok(
    field
      .content_of((start, end), 0, start)
      .and_then(|(tokens, _)| note_argument(&tokens, Some(&note.text)))
      .map(|argument| {
        (
          note.footnote,
          given_footnote(note),
          shown_mark(note),
          argument,
        )
      }),
  )
}

/// Whether a Note event is a `\footnote` given its number (`\footnote[1]{…}`, its role `thanks mark=1 …`: 1607.07280).
fn given_footnote(note: &Event) -> bool {
  note.footnote
    && note
      .role
      .as_deref()
      .is_some_and(|role| role.starts_with("thanks mark="))
}

/// A call's piece ([`call_pieces`]): its text, and its tokens, `None` where no balanced run holds it.
type Piece = (String, Option<Vec<Token>>);

/// What a flush's item calls cut, each call's once, by its place in the ledger (`ApiCall::index`): a call's pieces
/// ([`call_pieces`]), and a numbered contact call's ([`labelseq_call_cut`], which rehearses the call again: each of an
/// N-author list's entries is a piece of the one `\institute` call).
#[derive(Default)]
struct CallCuts {
  pieces:   BTreeMap<usize, Vec<Piece>>,
  labelseq: BTreeMap<usize, Option<LabelseqCut>>,
}

/// `call`'s content cut into the reading's entries (`split_pieces`), one each, its text and what it prints but its marks and its
/// contacts, cut at their spans, in the font it prints in: an entry whose contact prints through no API call (0911.3853's `\\email`
/// in an `\\institute`, 1001.0337). A container (a Layout event) and what it or a formula holds are the piece's, whole: no cut at
/// one, nor inside one (`nest`, `Field::formulas`): `$^{1}$Univ X \\begin{tabular}{c}a\\\\ b\\end{tabular}`, `\\begin{ee}a b\\end{ee}`,
/// `$\\begin{array}{c}a\\end{array}$` (review revZ4a).
fn call_pieces(call: &ApiCall) -> Result<Vec<Piece>> {
  let Some((events, formulas, frames, _)) = rehearsed(call.content.unlist_ref())? else {
    return Ok(Vec::new());
  };
  let field = Field {
    tokens:   call.content.unlist_ref(),
    base:     0,
    formulas: &formulas,
    frames:   &frames,
    held:     &[],
    aligned:  aligned(&events),
    groups:   Default::default(),
  };
  let pieces = split_pieces_as(&call.events, &events, &call.role);
  // (a list cut into entries shows the mark each opens with, as the Cut's `_markshown`: 1305.6194, hep-lat0501016)
  let shown = pieces.len() > 1;
  // (a list cut at its items, `events::item_led_pieces`: where each item starts)
  let listed = !pieces.is_empty()
    && pieces.iter().all(|(_, piece)| {
      piece.first().is_some_and(|e| {
        e.kind == EventKind::Layout && e.role.as_deref() == Some(events::ITEM_STEP)
      })
    });
  let item_starts: Option<Vec<usize>> = pieces
    .iter()
    .map(|(_, piece)| piece.first()?.span.map(|(start, _)| usize::from(start)))
    .collect();
  let mut out = Vec::new();
  for (at, (text, piece)) in pieces.into_iter().enumerate() {
    // (written as the whole call is, its fonts its own tokens')
    if listed {
      // (the value the digestion stepped the item's counter to, `ITEM_STEP`'s label: a counter set or stepped in the list
      // moves it, revCMPJ's `\setcounter{enumi}{3}` after the opening, a `\stepcounter` in an item)
      let value = piece
        .first()
        .and_then(|e| e.label.as_deref()?.parse::<i64>().ok());
      let tokens = item_starts
        .as_ref()
        .and_then(|starts| list_item_tokens(&field, starts, at, value))
        .unwrap_or_else(|| {
          by_text(
            Some("a list item cut without its list, its number and label lost"),
            &text,
          )
        });
      out.push((norm(&text), Some(tokens)));
      continue;
    }
    let inks: Vec<&Event> = piece
      .iter()
      .filter(|e| e.kind == EventKind::Name || (shown && e.kind == EventKind::Mark))
      .collect();
    let start = inks
      .first()
      .and_then(|first| first.formula.and_then(|f| f.span).or(first.span));
    let (Some((start, _)), Some((_, end))) = (start, inks.last().and_then(|last| last.span)) else {
      out.push((norm(&text), None));
      continue;
    };
    // (a line break between two printed lines of the piece is the piece's: its mark's entry runs on to the next mark, as
    // Perl's address and pdflatex print it, the break kept — `\address{$^{1}$ Dept, School of Yak\\ Owl University\\
    // $^{2}$ …}`, 2212.03638, 2211.03175, cond-mat0204589, 0904.3899, 1311.0012, which printed "School of
    // YakOwl University". A break with no printed line before it since the last one kept, or none after it, is cut, as
    // the contact it parts off is: `Dept\\ \email{x}\\ Univ` keeps one)
    let kept = kept_breaks(&piece);
    let cuts = piece
      .iter()
      .enumerate()
      .filter(|&(at, e)| {
        !(matches!(
          e.kind,
          EventKind::Name | EventKind::Sep(_) | EventKind::Layout
        ) || (shown && e.kind == EventKind::Mark)
          || e.nest > 0
          || kept.contains(&at))
      })
      .map(|(_, e)| e)
      .filter_map(|e| e.span)
      .filter(|&(s, t)| {
        let (s, t) = (usize::from(s), usize::from(t));
        field.formula_start(s) == s && field.formula_end(t) == t
      })
      .filter(|&(s, t)| s >= start && t <= end)
      .chain(std::iter::once((end, end)));
    let (mut tokens, mut from) = (Some(Vec::new()), usize::from(start));
    for (s, t) in cuts {
      let s = usize::from(s);
      if s > from {
        let run = field
          .content_of((from, s), 0, from)
          .map(|(run, _)| run.unlist());
        tokens = tokens.zip(run).map(|(mut held, run)| {
          held.extend(run);
          held
        });
      }
      from = usize::from(t).max(from);
    }
    let font = inks.first().and_then(|first| first.font.clone());
    out.push((
      norm(&text),
      tokens.map(|tokens| in_its_font(font, tokens).unlist()),
    ));
  }
  Ok(out)
}

/// The tokens writing the `at`-th item of the one enumerate list of `field` alone, its items starting at `starts`
/// ([`call_pieces`]): what opens the list, the counter set to one below `value` (the item's own, as digested), the item,
/// what closes the list — its number and its `\label` kept, as the list prints them. The list is the innermost environment around the items, as
/// the digestion's frames say it (`Field::environments`, whatever spells it). `None` when none is or an item's tokens are
/// no balanced run.
fn list_item_tokens(
  field: &Field,
  starts: &[usize],
  at: usize,
  value: Option<i64>,
) -> Option<Vec<Token>> {
  let content = field.tokens;
  let pos = |p: u16| usize::from(p).checked_sub(field.base);
  let (first, last) = (*starts.first()?, *starts.last()?);
  let mut open = Vec::new();
  let mut list: Option<(usize, usize)> = None;
  for step in &field.frames.environments {
    let (Some(from), Some(to)) = (pos(step.start), pos(step.end)) else {
      continue;
    };
    if step.opens {
      open.push((from, to));
    } else if let Some((opened, opened_end)) = open.pop()
      && opened <= first
      && from >= last
      && list.is_none_or(|(inner, _)| opened > inner)
    {
      list = Some((opened_end, from));
    }
  }
  // (no item starts before the list's opening ends: the first item's box carries the opening's position where `\item`
  // follows it, `\begin{enumerate}\item\label{xa} …`)
  let (opened, end) = list?;
  let start = |k: usize| starts.get(k).map(|&s| s.max(opened));
  let (from, to) = (start(at)?, start(at + 1).unwrap_or(end));
  let item = content.get(from..to)?;
  let mut depth = 0i32;
  for t in item {
    depth += t.group_step();
    if depth < 0 {
      return None;
    }
  }
  if depth != 0 {
    return None;
  }
  let mut out = content.get(..start(0)?)?.to_vec();
  if at > 0 {
    out.extend(TokenizeInternal!(r"\expandafter\setcounter\expandafter{\@listctr}").unlist());
    out.push(T_BEGIN!());
    out.extend(ExplodeText!(&(value? - 1).to_string()));
    out.push(T_END!());
  }
  out.extend_from_slice(item);
  out.extend_from_slice(content.get(end..)?);
  Some(out)
}

/// The line breaks of a piece ([`call_pieces`]) it keeps: a `\\` (no paragraph, section or column break) outside any
/// container, with a printed line before it since the last one kept and one after it before the next break — a name's
/// letters, or a word the reading parts at (`Turkey\\ and\\ Institute …`, a line of "and" alone: 1305.3804).
fn kept_breaks(piece: &[Event]) -> Vec<usize> {
  let printed = |e: &Event| match &e.kind {
    EventKind::Name => e.text.chars().any(char::is_alphanumeric),
    EventKind::Sep(SepKind::Word(_)) => true,
    _ => false,
  };
  let mut kept = Vec::new();
  let mut line = false;
  for (at, e) in piece.iter().enumerate() {
    if printed(e) {
      line = true;
    } else if e.kind == EventKind::Break {
      let next = piece[at + 1..]
        .iter()
        .take_while(|e| e.kind != EventKind::Break)
        .any(printed);
      if line && next && e.nest == 0 && e.break_kind.is_none() && e.span.is_some() {
        kept.push(at);
        line = false;
      }
    }
  }
  kept
}

/// The declarations of the blocks not yet emitted: an entry of their tokens, digested in the flush's group under the author
/// markup the blocks are digested under (`under_author_markup`), as pdflatex runs them inside the title code's group: a
/// paper's macro calling a title-code command declares there (`\newcommand\setaff[1]{\instref{#1}\gdef\affA{…}}`, klmm.sty's
/// `\instref`, 2606.12100), where apart it erred undefined. Each is followed by `\lx@title@cell@declared{<flush>:<creator>}`,
/// the one name its cell of the `\@author` tabular holds (`<flush>:-` for none, a line's; `<flush>:` for several): a
/// `\thefootnote` it sets holds in that name's field alone (`latex_constructs::title_cell_declared`); the names so keyed go
/// in `keyed`. A call left to run where the emitter writes it is not replayed ([`calls_in_place`]).
fn declarations(
  by_block: &BTreeMap<usize, Vec<usize>>,
  name_runs: &BTreeMap<usize, Vec<(usize, usize)>>,
  names: &BTreeMap<usize, (Option<Vec<Token>>, Vec<Token>)>,
  steps: &Steps,
  keyed: &mut BTreeSet<usize>,
) -> Vec<Token> {
  let flush = lookup_int(FRONTMATTER_FLUSHES);
  with_ledger(|ledger| {
    let blocks: Vec<(usize, &AuthorBlock, &[usize])> = (by_block.iter())
      .filter_map(|(&index, members)| match ledger.entries().get(index) {
        Some(Entry::Author(block)) => Some((index, block.as_ref(), members.as_slice())),
        _ => None,
      })
      .collect();
    let in_place = calls_in_place(&blocks, names, steps);
    let mut out = Vec::new();
    for (index, block, members) in blocks {
      let Outcome::Events { events, declarations, .. } = &block.outcome else {
        continue;
      };
      let at = |p: u16| usize::from(p).checked_sub(block.range.0);
      // (where a cell ends: `\and`, `&` or `\\` outside any container, latex.ltx:17219-17222)
      let ends: Vec<usize> = events
        .iter()
        .filter(|e| {
          e.nest == 0
            && matches!(
              e.kind,
              EventKind::Break | EventKind::Sep(SepKind::And(_) | SepKind::Column(_))
            )
        })
        .filter_map(|e| at(e.span?.0))
        .collect();
      // (the names whose run starts in the cell holding `offset`)
      let cell_names = |offset: usize| -> Vec<usize> {
        let from = ends.iter().copied().filter(|&end| end <= offset).max();
        let to = ends.iter().copied().filter(|&end| end > offset).min();
        members
          .iter()
          .copied()
          .filter(|i| {
            name_runs
              .get(i)
              .and_then(|runs| runs.first())
              .is_some_and(|&(start, _)| {
                from.is_none_or(|from| start > from) && to.is_none_or(|to| start < to)
              })
          })
          .collect()
      };
      let spanned: Vec<&Event> = declarations.iter().filter(|e| e.span.is_some()).collect();
      for (event, span) in spanned
        .into_iter()
        .zip(declaration_cuts(block, declarations))
      {
        let Some(span) = span else {
          continue;
        };
        if event
          .span
          .is_some_and(|call| in_place.contains(&(index, call)))
        {
          DebugFeature!(
            "frontmatter",
            "FRONT emit: block {index}'s declaration {:?} defining {:?} runs where it is written",
            event.span,
            event.label
          );
          continue;
        }
        out.extend_from_slice(span);
        let names = event.span.and_then(|(start, _)| at(start)).map(cell_names);
        let key = match names.as_deref() {
          Some([name]) => {
            keyed.insert(*name);
            s!("{flush}:{name}")
          },
          Some([]) => s!("{flush}:-"),
          _ => s!("{flush}:"),
        };
        out.extend(cs_group(TITLE_CELL_DECLARED, &[&internal(&key)]));
      }
    }
    if out.is_empty() {
      return out;
    }
    under_author_markup(out)
  })
}

/// What the declaration `event` defines.
fn definees(event: &Event) -> Vec<SymStr> {
  (event.label.as_deref().unwrap_or_default().split(' '))
    .filter(|key| !key.is_empty())
    .map(pin)
    .collect()
}

/// The declarations of `blocks` left to run where the emitter writes their calls, once (1111.4919, 1710.04997, 1711.08053,
/// 1802.01778): from the first global or printing one on, all of them, or none where one can't stay ([`runs_in_place`]). The
/// title page runs the calls from left to right (latex.ltx's `\@author`): one run ahead alone passed those before it (1901.08787).
fn calls_in_place(
  blocks: &[(usize, &AuthorBlock, &[usize])],
  names: &BTreeMap<usize, (Option<Vec<Token>>, Vec<Token>)>,
  steps: &Steps,
) -> BTreeSet<(usize, (u16, u16))> {
  let mut stay = BTreeSet::new();
  for &(index, block, members) in blocks {
    let Outcome::Events { events, declarations, .. } = &block.outcome else {
      continue;
    };
    let span_at = |e: &Event| {
      let at = |p: u16| usize::from(p).checked_sub(block.range.0);
      e.span.and_then(|(s, t)| Some((at(s)?, at(t)?)))
    };
    // (the names' tokens and the steps of the marks no name writes hold it as often as the block does: a name printed with a
    // mark of its own call is written twice, `\def\nm#1{#1\footnotemark…}`)
    let written: Vec<&[Token]> = (members.iter())
      .flat_map(|&i| {
        let name = names.get(&i).and_then(|(name, _)| name.as_deref());
        let beside = [false, true].map(|after| steps.get(&(i, after)));
        name
          .into_iter()
          .chain((beside.into_iter().flatten().flatten()).map(|(_, step)| step.as_slice()))
      })
      .collect();
    let block_tokens = block.read_tokens().unlist_ref();
    let readers = OnceCell::new();
    let readers = || {
      readers
        .get_or_init(|| may_read_any(block_tokens))
        .as_slice()
    };
    let held = |tokens: &[Token], call: &[Token]| {
      tokens
        .windows(call.len().max(1))
        .filter(|run| *run == call)
        .count()
    };
    let written_once = |call: &[Token]| {
      written
        .iter()
        .map(|tokens| held(tokens, call))
        .sum::<usize>()
        == held(block_tokens, call)
    };
    // (a mark or a note its cover joins, or a name of its own: the `\small` a name's run opens with prints none)
    let prints = |(from, to): (usize, usize)| {
      events.iter().any(|e| {
        span_at(e).is_some_and(|(s, t)| match e.kind {
          EventKind::Name => from <= s && t <= to,
          EventKind::Mark | EventKind::Note | EventKind::Contact => s < to && from < t,
          _ => false,
        })
      })
    };
    let spanned: Vec<&Event> = declarations.iter().filter(|e| e.span.is_some()).collect();
    for (event, cut) in spanned
      .into_iter()
      .zip(declaration_cuts(block, declarations))
    {
      let (Some(cut), Some(span), Some(call)) = (cut, event.span, span_at(event)) else {
        continue;
      };
      let acts = event.role.as_deref() == Some("global") || prints(call);
      // (before them all it runs ahead in its place)
      if !acts && stay.is_empty() {
        continue;
      }
      if !written_once(cut) || !runs_in_place(block, event, call.1, readers) {
        return BTreeSet::new();
      }
      stay.insert((index, span));
    }
  }
  stay
}

/// The macros `tokens` call that may read any definition, however deep: the paper's own, and those that spell a name
/// (`\csname…\endcsname`, `\@nameuse`).
fn may_read_any(tokens: &[Token]) -> Vec<SymStr> {
  let called: FxHashSet<SymStr> = tokens.iter().map(|t| t.text).collect();
  let spells = |d: &Expandable| {
    matches!(d.get_expansion(), Some(ExpansionBody::Tokens(body))
      if body.unlist_ref().contains(&TOKEN_ENDCSNAME))
  };
  let mut readers: Vec<SymStr> = current_meanings_where(|stored| {
    matches!(stored, Stored::Expandable(d)
      if d.made_in_own_file || d.get_origin() == DefinitionOrigin::Document || spells(d))
  })
  .into_iter()
  .map(|(key, _)| key)
  .filter(|key| called.contains(key))
  .collect();
  readers.push(TOKEN_ENDCSNAME.text);
  readers
}

/// Whether `declaration`, whose call ends at `to` of `block`, may run there alone: a global one, or one no later token of its
/// cell may read, which a name's run ends: itself, or one of `readers` ([`may_read_any`]). One of `\thefootnote` runs ahead,
/// its cell's ([`TITLE_CELL_DECLARED`]).
fn runs_in_place<'a>(
  block: &AuthorBlock,
  declaration: &Event,
  to: usize,
  readers: impl FnOnce() -> &'a [SymStr],
) -> bool {
  let Outcome::Events { events, declarations, .. } = &block.outcome else {
    return false;
  };
  let mut defined = definees(declaration);
  if defined.contains(&pin!("\\thefootnote")) {
    return false;
  }
  if declaration.role.as_deref() == Some("global") {
    return true;
  }
  // (`\protected@xdef` sets and restores it: latex.ltx)
  defined.retain(|&key| key != pin!("\\protect"));
  let span_at = |e: &Event| {
    let at = |p: u16| usize::from(p).checked_sub(block.range.0);
    e.span.and_then(|(s, t)| Some((at(s)?, at(t)?)))
  };
  let tokens = block.read_tokens().unlist_ref();
  let end = (events.iter())
    .filter(|e| e.nest == 0 && matches!(e.kind, EventKind::Sep(SepKind::And(_))))
    .filter_map(|e| Some(span_at(e)?.0))
    .filter(|&s| s >= to)
    .min()
    .unwrap_or(tokens.len());
  // (a later call that defines one of them itself reads the earlier one's only in its arguments)
  let mut own: BTreeSet<usize> = BTreeSet::new();
  for (s, t) in (declarations.iter())
    .filter(|e| definees(e).iter().any(|key| defined.contains(key)))
    .filter_map(span_at)
  {
    let mut depth = 0i32;
    for (i, token) in tokens.iter().enumerate().take(t).skip(s) {
      let step = token.group_step();
      depth += step;
      if depth == 0 && step == 0 {
        own.insert(i);
      }
    }
  }
  let later: Vec<Token> = (tokens.iter().enumerate())
    .take(end)
    .skip(to)
    .filter(|(i, _)| !own.contains(i))
    .map(|(_, t)| *t)
    .collect();
  !reads_definition(&later, &defined) && !reads_definition(&later, readers())
}

/// Each declaration of `block` cut from the tokens its events were read from (AUT1's unfolded names, 2605.24599); `None` for
/// one they can't give whole, out of them or its groups unbalanced, which [`declaration_reads_past`] declines (defensive: no
/// input is known to reach it — by the code, only a span starting before the block).
fn declaration_cuts<'a>(
  block: &'a AuthorBlock,
  declarations: &[Event],
) -> Vec<Option<&'a [Token]>> {
  let tokens = block.read_tokens().unlist_ref();
  let at = |p: u16| usize::from(p).checked_sub(block.range.0);
  let balanced = |span: &[Token]| {
    let mut depth = 0i32;
    span.iter().all(|t| {
      depth += t.group_step();
      depth >= 0
    }) && depth == 0
  };
  declarations
    .iter()
    .filter_map(|event| event.span)
    .map(|(start, end)| {
      tokens
        .get(at(start)?..at(end)?)
        .filter(|span| balanced(span))
    })
    .collect()
}

/// Where an association came from: `Assoc::source`.
type Source = (usize, Option<(u16, u16)>);

/// One item of the reading the emitter makes a call of: its key, the owners that don't hold it yet, the association, and its
/// place among the calls in source order.
struct Item<'a> {
  key:    Key,
  owners: Vec<Owner>,
  assoc:  &'a Assoc,
  place:  i64,
  /// the Perl labels of a declined block's split creators it goes to that no owner above names ([`marked_pieces`])
  labels: Vec<String>,
}

/// The items of `resolved` still to emit, one per source and text (a line printed for each of its authors, a call for each of
/// its creators: 0704.3133), in the reading's order, with what stays out of them: a footnote's text, what `relocate_footnote`
/// moves to the mark its name keeps; a title's note, kept as its call (`kept`); a line's note the old reader queued as the
/// document's; an ORCID left on its name; an entry's contact its entry takes along, the Link step placing it among the entry's
/// holders (one the reading gives anyone else `separate`: its own item, the entry's copy silent). Each once per owner, over flushes.
fn items_to_emit<'a>(
  resolved: &'a Resolved,
  owners: &[String],
  on_names: &BTreeSet<(usize, (u16, u16))>,
  kept: &mut Vec<RawFrontmatter>,
) -> (Vec<Item<'a>>, BTreeSet<usize>) {
  let pubnotes: BTreeSet<String> = with_ledger(|ledger| {
    let notes = ledger.entries().iter().filter_map(|entry| match entry {
      Entry::Api(call) if call.tag == "ltx:pubnote" => {
        Some(norm(&events::printed_text(&call.events)))
      },
      _ => None,
    });
    notes.collect()
  });
  let named = resolved
    .creators
    .iter()
    .enumerate()
    .filter(|(_, c)| !c.name.trim().is_empty());
  let held: Vec<(Owner, Key, &Assoc)> = named
    .flat_map(|(i, c)| {
      let items = plan::creator_items(c);
      items
        .into_iter()
        .map(move |(key, a)| (Owner::Creator(i), key, a))
    })
    .chain(
      plan::block_items(resolved)
        .into_iter()
        .map(|(key, a)| (Owner::Block, key, a)),
    )
    .collect();
  let inner_contact =
    |a: &Assoc| a.rule.contains("api:inner-contact") && !a.rule.contains("ruling3:written-out");
  // (a note's link its owner took (`ruling4:inner-contact`, `Resolver::note`) while a note written here still prints it —
  // its whole argument, the address in it — is that note's text, not a contact too: one record per fact, as the switch
  // off holds it (its writer declines the contact, today's note kept). `\thanks{Corresponding author:
  // \href{mailto:a@x}{a@x}}` (1410.4175, 2009.03378, 2604.08687, 2410.14846), aa's `\thanks{… (\email{\tt a@x}).}`
  // (0807.0895, the paper's own class), an ORCID link (2511.20681, 2609.20386), brief FX3. A binding's e-mail call — the
  // class's in place too — makes the contact and the note written prints it nowhere: that contact stays (siamart's
  // `\thanks{…, \email{wning@vt.edu}.}`, 2511.14713; llncs's `\thanks{Corresponding author: \email{…}}`, 2406.13066).
  // Only a note on the contact's own owner ties the address to it already: a note on another creator printing it leaves
  // the contact the only tie, kept (iclr's `Antonis Antoniades$^{1*}$, Albert Örwall$^{2}$\thanks{… Correspondence to:
  // \href{mailto:antonis@ucsb.edu}{…}, …}`, 2410.20285; brief FX3b, FIDELITY_CHARTER §4 "the author it spells")
  let notes: Vec<(Owner, usize, (u16, u16))> = held
    .iter()
    .filter(|(_, key, _)| key.0 == Kind::Note)
    .filter_map(|(owner, _, note)| match note.source {
      Some((index, Some(span))) => Some((*owner, index, span)),
      _ => None,
    })
    .collect();
  let in_a_written_note = |owner: Owner, a: &Assoc| {
    let Some((index, Some(span))) = a.source else {
      return false;
    };
    let routed = event_at(
      index,
      span,
      |e| e.kind == EventKind::Contact,
      |e| e.role.as_deref() == Some("email") && e.meaning != events::EmailMeaning::Own,
    );
    // (a link whose ink is a binding's e-mail call — `\thanks{… E-mail: \href{mailto:a@x}{\email{a@x}}.}`, 1004.3134 —
    // prints the address nowhere in the note: the call makes the contact, which stays, as it does without the link)
    let call_inside = with_block(index, false, |_, events| {
      let inner = events.iter().flat_map(|e| &e.inner);
      events.iter().chain(inner).any(|e| {
        e.kind == EventKind::Contact
          && e.role.as_deref() == Some("email")
          && e.meaning != events::EmailMeaning::Own
          && e
            .span
            .is_some_and(|(s, t)| span.0 <= s && t <= span.1 && (s, t) != span)
      })
    });
    a.rule.contains("ruling4:inner-contact")
      && routed == Some(false)
      && !call_inside
      && notes
        .iter()
        .any(|&(o, i, (s, t))| o == owner && i == index && s <= span.0 && span.1 <= t)
  };
  let prints_itself = |index: usize| {
    api_call(index).is_some_and(|call| {
      let own = |e: &Event| e.kind == EventKind::Contact && e.meaning == events::EmailMeaning::Own;
      call.events.iter().any(own)
    })
  };
  // (an entry an earlier item of its owner already writes, the same text from another source, is not written — the loop below
  // writes each owner's text once —, so the contact it holds is its own item, not left to it: svjour3's `\institute{Sibo
  // Cheng \at Data Science …\\ \email{sibo.cheng@…}}` under an author line printing the same affiliation, 2111.06447, brief FX5)
  let written_again = |at: usize| {
    let (owner, key, a) = &held[at];
    held[..at]
      .iter()
      .any(|(o, k, other)| o == owner && k == key && other.source != a.source)
  };
  // (a call written by its pieces — each line cut at its own mark, `item_call` writing the whole call only when it holds
  // fewer than two — prints its e-mails in none of them, so each is its own item: ws-p8's `\address{{}$^a$Dept …\\E-mail:
  // maarten@…\\{}$^b$IFAE …\\E-mail: peris@…}` whose names' marks the queue did not cut it by (`$^{\a 1}$` printing
  // "a1"), hep-ph0011101, brief KB1)
  let by_pieces = |index: usize| {
    api_call(index).is_some_and(|call| {
      split_pieces(&call.events, &call.role).len() >= 2
        && !resolver::hand_marked_share(&call.attrs, &call.events)
    })
  };
  // (an entry whose inner e-mail the reading wrote out whole — each address it prints its own item, `ruling3:written-out` —
  // keeps no copy of the call either: `\institute{University of Arizona\\ \email{$\{$npcarpenter\,|\,giacobazzi$\}@$arizona.edu}}`,
  // 2607.09128, whose whole call had stayed on both authors beside each one's own address. Not one written out in part, whose
  // call the Link step still writes out: 2410.20769's `\{eebinpu, eexmli\textsuperscript{\Letter}\}@ust.hk`)
  let written_whole = |index: usize| {
    let written: BTreeSet<&str> = held
      .iter()
      .filter(|(_, _, a)| {
        a.source.map(|s| s.0) == Some(index) && a.rule.contains("ruling3:written-out")
      })
      .map(|(_, _, a)| a.text.as_str())
      .collect();
    api_call(index).is_some_and(|call| {
      let inner = call.events.iter().flat_map(|e| &e.inner);
      let emails: Vec<&Event> = call
        .events
        .iter()
        .chain(inner)
        .filter(|e| e.kind == EventKind::Contact && e.role.as_deref() == Some("email"))
        .collect();
      !emails.is_empty()
        && emails.iter().all(|e| {
          // (every address it prints read: no `@` left outside the runs the take-out reads, a group set in math as
          // `addresses_in` reads it)
          let printed = resolver::addresses_in(&e.text);
          !printed.is_empty()
            && !resolver::address_take_out(&e.text.replace('$', ""), &[])
              .1
              .contains('@')
            && printed.iter().all(|a| written.contains(a.as_str()))
        })
    })
  };
  let written_out_inner = |a: &Assoc| {
    a.rule.contains("api:inner-contact")
      && a.rule.contains("ruling3:written-out")
      && a.source.is_some_and(|(index, _)| written_whole(index))
  };
  let separate: BTreeSet<usize> = held
    .iter()
    .filter(|(owner, _, a)| {
      let entry_of = |(at, (o, key, other)): (usize, &(Owner, Key, &Assoc))| {
        o == owner && key.0 == Kind::Affiliation && other.source == a.source && !written_again(at)
      };
      written_out_inner(a)
        || (inner_contact(a)
          && (!held.iter().enumerate().any(entry_of)
            || a
              .source
              .is_some_and(|(index, _)| prints_itself(index) || by_pieces(index))))
    })
    .filter_map(|(_, _, a)| a.source.map(|(index, _)| index))
    .collect();
  let mut items: Vec<Item> = Vec::new();
  let mut at: BTreeMap<(Key, Option<Source>), usize> = BTreeMap::new();
  for (owner, key, assoc) in held {
    let source = assoc.source;
    let of_footnote = source.is_some_and(|(index, _)| {
      with_ledger(|ledger| matches!(ledger.entries().get(index), Some(Entry::NoteText(_))))
    });
    if of_footnote {
      continue;
    }
    if assoc.rule.contains("api:title-note") {
      let once = s!("title-note|{}", key.1);
      if let Some(command) = source
        .and_then(|(index, _)| api_call(index))
        .and_then(|c| c.command)
        && lookup_mapping(EMITTED_ITEMS, &once).is_none()
      {
        assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
        kept.push(("ltx:note".to_string(), TagAttrs::default(), command));
      }
      continue;
    }
    if owner == Owner::Block
      && (assoc.rule.contains("note:unrequested") || assoc.rule.contains("note:address-line"))
      && pubnotes.contains(&key.1)
    {
      continue;
    }
    if inner_contact(assoc) && source.is_some_and(|(index, _)| !separate.contains(&index)) {
      continue;
    }
    if in_a_written_note(owner, assoc) {
      continue;
    }
    let id = match owner {
      Owner::Creator(i) => owners[i].as_str(),
      Owner::Block => "block",
    };
    let mut id = s!("{id}|{:?}|{}", key.0, key.1);
    // (two notes of the block printing one text are two notes, each written: IEEEtran's `\thanks{ORCID: \href{…0001}{profile}}`
    // and `\thanks{ORCID: \href{…0002}{profile}}` at the block's level, OD #1058 — the second lost before its words)
    if owner == Owner::Block
      && key.0 == Kind::Note
      && let Some((index, span)) = source
    {
      id = s!("{id}|{index}|{span:?}");
    }
    // (a call a flush took from the queue and digests as it stands is off the queue: [`take_digested`])
    let taken = source
      .is_some_and(|(index, _)| lookup_mapping(EMITTED_ITEMS, &s!("taken|{index}")).is_some());
    if taken || lookup_mapping(EMITTED_ITEMS, &id).is_some() {
      continue;
    }
    assign_mapping(EMITTED_ITEMS, &id, Some(Stored::Bool(true)));
    if matches!(source, Some((index, Some(span))) if on_names.contains(&(index, span))) {
      continue;
    }
    match at.get(&(key.clone(), source)) {
      Some(&n) => items[n].owners.push(owner),
      None => {
        at.insert((key.clone(), source), items.len());
        items.push(Item {
          key,
          owners: vec![owner],
          assoc,
          place: 0,
          labels: Vec::new(),
        });
      },
    }
  }
  (items, separate)
}

/// Where the flush digests an item among the others, after the names: whether a label places it, which comes last, then its
/// place in the source, one of none after the rest ([`in_perl_order`]; `ink_check` digests in the same order).
type FlushPlace = (bool, (bool, Option<(usize, (u8, u16))>));

/// The [`FlushPlace`] of the item `assoc`.
pub(super) fn flush_place(assoc: &Assoc) -> FlushPlace {
  let in_source = assoc
    .source
    .map(|(index, span)| (index, span.map_or((1, 0), |(s, _)| (0, s))));
  (by_label(assoc), (in_source.is_none(), in_source))
}

/// `items` in Perl's order of a creator's contacts: what no label places attaches as it digests, then `relocateAnnotations`
/// appends what a label places, the queue digested in source order, each call with that place (`\\lx@frontmatter@queued`),
/// which an entry the block prints returns to (`relocate::at_queue_position`). What attached as it digested moves nothing back, past
/// a contact of the footer's zone before it too.
fn in_perl_order(items: &mut [Item]) {
  items.sort_by_key(|item| flush_place(item.assoc).1);
  for (n, item) in items.iter_mut().enumerate() {
    item.place = i64::try_from(n).unwrap_or(i64::MAX) + 1;
  }
  items.sort_by_key(|item| flush_place(item.assoc));
  let mut past_footer: BTreeSet<Owner> = BTreeSet::new();
  for item in items {
    let footer = item.assoc.source.is_some_and(|(index, _)| {
      with_ledger(|ledger| {
        matches!(ledger.entries().get(index), Some(Entry::Api(call)) if call.attrs.contains("=footer"))
      })
    });
    if !footer && !by_label(item.assoc) && item.owners.iter().any(|o| past_footer.contains(o)) {
      item.place += FOOTER_ZONE - BLOCK_ZONE;
    }
    if footer {
      past_footer.extend(item.owners.iter().copied());
    }
  }
}

/// A call's word check ([`call_checks`]): the words it prints that the reading writes nowhere, and those it writes
/// more often than they print, each with whether its names alone do.
type CallCheck = (Vec<String>, Vec<(String, bool)>);

/// The call half of the reading's word check (`resolver::words`, whose block half runs before the emit decides what it writes
/// whole), both ways, against `written`: per API call (its ledger index), the words a creator's call prints that no word the
/// reading writes holds (which the emit counts but where it keeps the call or writes it whole, the call writing its own: a
/// note an entry's call holds, hep-ex0609057); and the words the reading writes of any call more often than it prints them
/// (2607.00684's llncs `\\institute{…\\email{…, \\{changhwan.sung, mtablo, …\\}@postech.ac.kr}}`, review revZ4br2).
fn call_checks(ledger: &Ledger, written: &Written) -> BTreeMap<usize, CallCheck> {
  let calls = ledger
    .entries()
    .iter()
    .enumerate()
    .filter_map(|(index, entry)| match entry {
      Entry::Api(call) if !call.cleared => {
        let words: Vec<String> = if creator_call(&call.tag, &call.parent) {
          let lost = written.lost_inks(index, &call.events, false).into_iter();
          lost.flat_map(|ink| ink.words).collect()
        } else {
          Vec::new()
        };
        let excess = written.excess(index, &call.events);
        (!words.is_empty() || !excess.is_empty()).then_some((index, (words, excess)))
      },
      _ => None,
    });
  calls.collect()
}

/// The reading of the ledger at a flush (`reading`, as resolved; `resolved`, an entry's addresses given back) and its
/// checks: the word check's block half ([`BlockCheck`]) and call half ([`call_checks`]), from one [`Written`]; the marks
/// and the separators (`resolver::net`). Made at the ledger's `generation` ([`Ledger::generation`]), kept on the ledger while
/// it reads the same ([`Ledger::analysis`]).
#[derive(Debug)]
pub(in crate::base_utilities) struct Analysis {
  generation: u64,
  reading:    Resolved,
  resolved:   Resolved,
  checks:     BTreeMap<usize, BlockCheck>,
  calls:      BTreeMap<usize, CallCheck>,
  marks:      BTreeMap<usize, Vec<String>>,
  merged:     BTreeMap<usize, Vec<String>>,
  /// the entries the reading took addresses out of that are written cut ([`entry_cuts`]); the others given back whole
  cuts:       Vec<EntryCut>,
  /// per block, its names as the comparison of two readings took them ([`unspelled_names`]): the writer's own, once
  taken:      BTreeMap<usize, NamesTaken>,
}

/// A block's names as [`block_names`] took them: the names asked, whether with their marks, the names taken and the
/// spans it set on names.
type NamesTaken = (
  Vec<String>,
  bool,
  Vec<BlockName>,
  BTreeSet<(usize, (u16, u16))>,
);

/// The ledger's [`Analysis`], made once while its entries read the same: a later flush with nothing new to read reads it as
/// the last did (1901.01540's 1,202 authors, no `\maketitle`, flushed at each section: resolved at every flush, +33 % of the
/// run's instructions).
fn analysis() -> Rc<Analysis> {
  let kept = with_ledger(|ledger| {
    let generation = ledger.generation();
    ledger
      .analysis
      .clone()
      .filter(|made| made.generation == generation)
  });
  if let Some(made) = kept {
    return made;
  }
  let (generation, inputs) = with_ledger(|ledger| (ledger.generation(), ledger_inputs(ledger)));
  // (a reading whose names lines enumerate their teams is kept only where none of its checks is worse than rc6's
  // ([`Checks::worse`]): `Ann Able$^{1}$ and the GAPS Team$^{2}$ \\ $^{1}$Univ A \\ $^{2}$ann@x.org`'s mark, Gemini
  // TEAMAUTH.17; a lost remark among names, the block written whole — harness)
  let readings = resolve_readings(&inputs);
  let on = Checks::of(readings.reading(), readings.rc6().is_some());
  let (rc6, checks) = match readings.rc6() {
    Some(rc6) => {
      // (rc6's names are taken only where the enumeration's write some from their text: none is the common case)
      let off = Checks::of(rc6, !on.unspelled.is_empty());
      if on.worse(readings.reading(), &off, rc6) {
        (true, off)
      } else {
        (false, on)
      }
    },
    None => (false, on),
  };
  let reading = readings.keep(rc6);
  // (an entry's addresses, taken out, are written cut from its tokens, each address its owner's e-mail, as the old driver's writer
  // cuts today's entry (`address_cut`: 2011.02560, astro-ph0610446, 2406.02913); an entry its tokens can't be cut so is given
  // back whole, the Kind steps' to cut in place after the flush, as for a paper with no block, `insert_frontmatter` — entry by
  // entry, not the old driver's whole paper; the checks read the reading and its drops, `Resolved::drops`, 1610.05419)
  let mut resolved = reading.clone();
  let cuts = entry_cuts(&reading, &mut resolved);
  let Checks {
    blocks,
    calls,
    marks,
    merged,
    taken,
    ..
  } = checks;
  let made = Rc::new(Analysis {
    generation,
    checks: blocks,
    calls,
    marks,
    merged,
    cuts,
    taken,
    reading,
    resolved,
  });
  with_ledger(|ledger| ledger.analysis = Some(Rc::clone(&made)));
  made
}

/// The reading the emitter wrote at the ledger's last flush, while the ledger reads the same ([`Analysis`]): rc6's where
/// [`Checks::worse`] chose it.
pub(in crate::base_utilities::frontmatter::observer) fn emitted_reading(
  ledger: &Ledger,
) -> Option<&Resolved> {
  let made = ledger.analysis.as_ref()?;
  (made.generation == ledger.generation()).then_some(&made.reading)
}

/// One reading's checks, [`Analysis`]'s: the word check's block and call halves, from one [`Written`]; the marks and the
/// separators (`resolver::net`); where two readings are compared, the names written from their text ([`unspelled_names`]).
struct Checks {
  blocks:    BTreeMap<usize, BlockCheck>,
  calls:     BTreeMap<usize, CallCheck>,
  marks:     BTreeMap<usize, Vec<String>>,
  merged:    BTreeMap<usize, Vec<String>>,
  unspelled: BTreeMap<usize, [usize; 2]>,
  taken:     BTreeMap<usize, NamesTaken>,
}

impl Checks {
  fn of(reading: &Resolved, compared: bool) -> Self {
    let mut checks = with_ledger(|ledger| {
      let keys = plan::written_keys(reading);
      let written = Written::new(ledger, reading, |a| {
        keys
          .get(&std::ptr::from_ref(a))
          .cloned()
          .unwrap_or_default()
      });
      Self {
        blocks:    check_blocks(ledger, &written),
        calls:     call_checks(ledger, &written),
        marks:     uncoordinated_marks(ledger, reading),
        merged:    merged_names(ledger, reading),
        unspelled: BTreeMap::new(),
        taken:     BTreeMap::new(),
      }
    });
    if compared {
      (checks.unspelled, checks.taken) = unspelled_names(reading);
    }
    checks
  }

  /// Whether these, the checks of `reading`, are worse than `than`, rc6's, in any one check, each judged by its own
  /// counts, never a sum: a block's names fail where they did not, or it loses more ink, writes more in excess or leaves
  /// more pictures — or loses any where its creators differ: the emitter keeps lost ink by its block's creators, a sole
  /// author's note, else a nameless creator (`Dan Dore$^{1}$; the Machine Learning Group$^{1}$ \\ … \\ Bob Baker`,
  /// harness); a call loses more words or writes more in excess; a block fails more marks, parts more names, or writes
  /// more names unspelled or overlapping from their text.
  fn worse(&self, reading: &Resolved, than: &Self, rc6: &Resolved) -> bool {
    let creators = |reading: &Resolved, block: usize| {
      reading
        .creators
        .iter()
        .filter(|c| c.source == block)
        .count()
    };
    let tally = |check: Option<&BlockCheck>| {
      check.map_or((false, [0; 3]), |check| {
        let fails =
          check.lost.iter().any(|ink| ink.names_fail) || check.excess.iter().any(|(_, name)| *name);
        (fails, [
          check.lost.len(),
          check.excess.len(),
          check.pictures,
        ])
      })
    };
    let blocks = self.blocks.keys().chain(than.blocks.keys()).any(|&block| {
      let ((fails, inks), (failed, had)) = (
        tally(self.blocks.get(&block)),
        tally(than.blocks.get(&block)),
      );
      let moved = creators(reading, block) != creators(rc6, block);
      (fails && !failed)
        || inks
          .iter()
          .zip(had)
          .enumerate()
          .any(|(k, (&ink, had))| ink > had || (k == 0 && moved && ink > 0))
    });
    let calls = self.calls.iter().any(|(index, (words, excess))| {
      than.calls.get(index).is_none_or(|(had_words, had_excess)| {
        words.len() > had_words.len() || excess.len() > had_excess.len()
      })
    });
    let more = |on: &BTreeMap<usize, Vec<String>>, off: &BTreeMap<usize, Vec<String>>| {
      on.iter()
        .any(|(block, failed)| off.get(block).map_or(0, Vec::len) < failed.len())
    };
    let unspelled = self.unspelled.iter().any(|(block, n)| {
      let had = than.unspelled.get(block).copied().unwrap_or_default();
      n.iter().zip(had).any(|(&n, had)| n > had)
    });
    blocks
      || calls
      || unspelled
      || more(&self.marks, &than.marks)
      || more(&self.merged, &than.merged)
  }
}

/// The names of a block's [`block_names`] whose runs overlap another's: each written from its text.
fn overlapping_names(tokens: &[BlockName]) -> BTreeSet<usize> {
  tokens
    .iter()
    .enumerate()
    .filter(|(k, (name, _, run, ..))| {
      name.is_some()
        && run.is_some_and(|(s, t)| {
          tokens.iter().enumerate().any(|(l, (other, _, run, ..))| {
            l != *k && other.is_some() && run.is_some_and(|(s2, t2)| s < t2 && s2 < t)
          })
        })
    })
    .map(|(k, _)| k)
    .collect()
}

/// Per author block with events, how many of `reading`'s names its events don't spell ([`block_names`]), and how many
/// they spell from runs that overlap ([`overlapping_names`]): each written from its text, a Warning
/// (`\author{\def\G{GAPS}Ann Able and the \G{} Team \\ CERN}`, advisor TEAMAUTH6 C).
fn unspelled_names(
  reading: &Resolved,
) -> (BTreeMap<usize, [usize; 2]>, BTreeMap<usize, NamesTaken>) {
  let mut by_block: BTreeMap<usize, Vec<String>> = BTreeMap::new();
  for c in &reading.creators {
    by_block.entry(c.source).or_default().push(c.name.clone());
  }
  let events = |source: usize| {
    with_ledger(|ledger| {
      matches!(ledger.entries().get(source), Some(Entry::Author(block))
        if matches!(block.outcome, Outcome::Events { .. }))
    })
  };
  let (mut counts, mut taken) = (BTreeMap::new(), BTreeMap::new());
  for (source, names) in by_block.into_iter().filter(|(source, _)| events(*source)) {
    let (marks, mut on_names) = (per_author_marks(source), BTreeSet::new());
    let written = block_names(source, reading, &names, marks, &mut on_names);
    let n = [
      written.iter().filter(|(name, ..)| name.is_none()).count(),
      overlapping_names(&written).len(),
    ];
    if n != [0, 0] {
      counts.insert(source, n);
    }
    taken.insert(source, (names, marks, written, on_names));
  }
  (counts, taken)
}

/// The words the reading drops by its own rule ([`Resolved::drops`]), as the ledger's last [`Analysis`] read them:
/// what the content check counts as separators' words (`placed::content_check`).
pub(super) fn reading_drops() -> BTreeSet<RuleDrop> {
  with_ledger(|ledger| {
    ledger
      .analysis
      .as_ref()
      .map(|made| made.reading.drops.iter().cloned().collect())
      .unwrap_or_default()
  })
}

/// The notes the ledger's last reading keeps whose text holds no letter or digit, each as its block wrote it: no item is
/// keyed by an empty text ([`plan::creator_items`], [`plan::block_items`]), so none is written — the content check counts
/// them (`\thanks{\dots}`, `\thanks{\LaTeX}`, `\thanks{\rule{1em}{1ex}}`: kernel_thanks_*_red; FIDELITY_CHARTER §4).
pub(super) fn unwritten_notes() -> Vec<String> {
  let Some(made) = with_ledger(|ledger| ledger.analysis.clone()) else {
    return Vec::new();
  };
  let reading = &made.reading;
  let notes = reading.creators.iter().flat_map(|c| {
    let contacts = c
      .contacts
      .iter()
      .filter(|a| plan::contact_key(a).0 == Kind::Note);
    c.notes.iter().chain(contacts)
  });
  let block = reading
    .block
    .iter()
    .filter(|a| Kind::of_block(&a.role) == Kind::Note);
  notes
    .chain(block)
    .filter(|a| a.role != events::PICTURE_NOTE && norm(&a.text).is_empty())
    .filter_map(|a| match a.source {
      Some((index, Some(span))) => span_tokens_of(index, span),
      _ => None,
    })
    .map(|tokens| tokens.untex_string().to_string().trim().to_string())
    .collect()
}

/// Whether the author block at ledger index `index` is written whole, as Perl's `\\lx@add@author` writes a block its
/// `\\lx@add@authors` can't cut (Base_Utility.pool.ltxml:692-694, its `{tabular}` fallback): where its reading would lose a
/// name's words (`lost`: an ink failing the names, `LostInk::names_fail`) — or as Perl's `\lx@add@authors` splits it, for a
/// footnote-counter or definition decline ([`split_decline`]). Decided once, at the flush that first reads it, which a later
/// one keeps (its creators are emitted).
fn written_whole(index: usize, lost: bool) -> bool {
  let once = s!("whole|{index}");
  match lookup_mapping(EMITTED_ITEMS, &once) {
    Some(Stored::Bool(whole)) => whole,
    _ => {
      assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(lost)));
      lost
    },
  }
}

/// Whether the author block at ledger index `index`'s own digestion moved the footnote counter where its names don't carry it
/// (`Outcome::Events::unsaid`, `field_notes::FieldNotes::counter_moves`): an assignment no event says, written only
/// where a name's run or a mark written with it holds it (`\addtocounter{footnote}{-2}\footnotemark` after a name: the
/// mark's box covers it, NE2's A, 1507.05018's Ortega, 2505.07115); elsewhere — between a name's notes, past the marks its
/// name takes — its place among the notes' steps decides what each prints, so the block is written as Perl's
/// `\lx@add@authors` writes it ([`split_decline`], `fallback::perl_author_calls`; OD #988), its pieces digested in order
/// (1507.05018's Ombao, whose `=2` creators gave Ortega † where LaTeX prints *: review revNE2 A1; 1003.2281, cs0404029,
/// 2410.22720 had merged into one creator), with a counted Warning, once per block over the flushes.
fn counter_moved(index: usize, resolved: &Resolved) -> bool {
  if unwritten(index, resolved, |unsaid| unsaid.counter_moves.clone()).is_empty() {
    return false;
  }
  let once = s!("counter|{index}");
  if lookup_mapping(EMITTED_ITEMS, &once).is_none() {
    assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
    Warn!(
      "unexpected",
      "frontmatter",
      s!(
        "The frontmatter emitter's reading holds no place for what its author block does to the footnote counter; {}",
        decline_written_as(index, resolved)
      )
    );
  }
  true
}

/// The spans of the author block at ledger index `index` that `spans` gives of its [`Unsaid`], block offsets, that no name's
/// run or mark written with it holds, as the emitter's own reading of the names writes them: what is written there is
/// digested in order.
fn unwritten(
  index: usize,
  resolved: &Resolved,
  spans: impl Fn(&Unsaid) -> Vec<(u16, u16)>,
) -> Vec<(usize, usize)> {
  let spans: Vec<(usize, usize)> = with_block(index, Vec::new(), |block, _| {
    let Outcome::Events { unsaid: Some(unsaid), .. } = &block.outcome else {
      return Vec::new();
    };
    let at = |p: u16| usize::from(p).checked_sub(block.range.0);
    spans(unsaid)
      .into_iter()
      .filter_map(|(s, t)| Some((at(s)?, at(t)?)))
      .collect()
  });
  if spans.is_empty() {
    return spans;
  }
  let spelled: Vec<String> = resolved
    .creators
    .iter()
    .filter(|c| c.source == index)
    .map(|c| c.name.clone())
    .collect();
  let mut on_names = BTreeSet::new();
  // (the emitter's own reading of the names: its `keeps(source)` is `per_author_marks(source)` for every block it writes
  // names of, cached per flush — review revNE2r2's nit)
  let written: Vec<(usize, usize)> = block_names(
    index,
    resolved,
    &spelled,
    per_author_marks(index),
    &mut on_names,
  )
  .into_iter()
  .flat_map(|(_, _, run, apart, _)| run.into_iter().chain(apart))
  .collect();
  spans
    .into_iter()
    .filter(|&(s, t)| !written.iter().any(|&(from, to)| from <= s && t <= to))
    .collect()
}

/// The `\footnotemark`s of block `index` no written name or item holds, each counted lost by [`warn_marks_lost`]: a given
/// one's label to `given_lost`, a bare one's step kept where it prints (`bare_lost`); `true` where the block is written
/// whole (OXIDIZED_DESIGN_DIVERGENCES #1057; 2101.04763, 2511.12633, 1912.01737, 1811.08622, 1610.06031, 1911.13299,
/// 2412.20504, 1807.02791, 1703.08733, 1111.1979).
fn mark_dropped(
  index: usize,
  resolved: &Resolved,
  given_lost: &mut Vec<String>,
  bare_lost: &mut Vec<(usize, String, Vec<Token>)>,
) -> bool {
  type Dropped = (usize, usize, bool, String, Option<Vec<Token>>);
  let marks: Vec<Dropped> = with_block(index, Vec::new(), |block, events| {
    let at = |p: u16| usize::from(p).checked_sub(block.range.0);
    let tokens = block.read_tokens().unlist_ref();
    // (its tokens with their option and arguments, balanced)
    let run = |s: usize, t: usize| {
      let run = tokens.get(s..mark_end(tokens, s, t))?;
      let mut depth = 0;
      for token in run {
        depth += token.group_step();
        if depth < 0 {
          return None;
        }
      }
      (depth == 0).then(|| run.to_vec())
    };
    // (one leading its line or cell with a name after it, which the reading may read as that line's label — `Ann Able
    // \and \footnotemark Bob Baker`, Bob an affiliation — keeps no step: the block is written whole)
    let leads_a_name = |k: usize| {
      let passed = |e: &&Event| {
        matches!(e.kind, EventKind::Sep(SepKind::Gap { .. }))
          || (e.kind == EventKind::Layout && e.role.as_deref() != Some("cell"))
      };
      let opens = events[..k]
        .iter()
        .rev()
        .find(|e| !passed(e))
        .is_none_or(|e| {
          matches!(
            e.kind,
            EventKind::Break
              | EventKind::Sep(SepKind::And(_) | SepKind::Column(_))
              | EventKind::Layout
          )
        });
      opens
        && events[k + 1..]
          .iter()
          .find(|e| !(passed(e) || matches!(e.kind, EventKind::Mark | EventKind::Note)))
          .is_some_and(|e| e.kind == EventKind::Name)
    };
    events
      .iter()
      .enumerate()
      .filter(|(_, e)| e.kind == EventKind::Mark && e.role.as_deref() == Some("footnotemark"))
      .filter_map(|(k, e)| {
        let (s, t) = (at(e.span?.0)?, at(e.span?.1)?);
        // (its own tokens, not the mark's before it: `own_span`)
        let own = own_span(events, k, block.range.0, 0).map_or(s, |(own, _)| own);
        let step = (!leads_a_name(k)).then(|| run(own, t)).flatten();
        Some((s, t, e.given_number, e.text.clone(), step))
      })
      .collect()
  });
  if marks.is_empty() {
    return false;
  }
  let base = with_block(index, 0, |block, _| block.range.0);
  let at = |p: u16| usize::from(p).checked_sub(base);
  let spelled: Vec<String> = resolved
    .creators
    .iter()
    .filter(|c| c.source == index)
    .map(|c| c.name.clone())
    .collect();
  let mut on_names = BTreeSet::new();
  // (what the names write, as the emitter reads them — `counter_moved`'s; and what the items hold, each its event's span)
  let mut written: Vec<(usize, usize)> = block_names(
    index,
    resolved,
    &spelled,
    per_author_marks(index),
    &mut on_names,
  )
  .into_iter()
  .flat_map(|(_, _, run, apart, _)| run.into_iter().chain(apart))
  .collect();
  written.extend(
    resolved
      .creators
      .iter()
      .flat_map(|c| c.affiliations.iter().chain(&c.contacts).chain(&c.notes))
      .chain(&resolved.block)
      .filter_map(|a| match a.source {
        Some((source, Some((s, t)))) if source == index => Some((at(s)?, at(t)?)),
        _ => None,
      }),
  );
  let carried = |&(s, t, ..): &Dropped| written.iter().any(|&(from, to)| from <= s && t <= to);
  let dropped: Vec<&Dropped> = marks.iter().filter(|m| !carried(m)).collect();
  if dropped
    .iter()
    .any(|(_, _, given, _, run)| !given && run.is_none())
  {
    let once = s!("mark|{index}");
    if lookup_mapping(EMITTED_ITEMS, &once).is_none() {
      assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
      Warn!(
        "unexpected",
        "frontmatter",
        "The frontmatter emitter's reading writes a footnote mark of its author block on no name and no item; the \
         block is written whole, as Perl's whole-block creator"
      );
    }
    return true;
  }
  for (s, _, given, label, run) in dropped {
    match run {
      Some(run) if !given => {
        let mut step = vec![T_CS!(TITLE_MARK_STEP), T_BEGIN!()];
        step.extend(run.iter().copied());
        step.push(T_END!());
        bare_lost.push((*s, label.clone(), step));
      },
      _ => given_lost.push(label.clone()),
    }
  }
  false
}

/// The counted Warning of the footnote marks the author block at ledger index `index`'s reading, its names written as read,
/// writes on no name and no item ([`mark_dropped`]): those given their number (`given`, their printed labels: a note's,
/// written already) and the bare ones whose steps are kept where they print (`bare`), once per block over the flushes:
/// never a silent loss.
fn warn_marks_lost(index: usize, given: &[String], bare: &[(usize, String, Vec<Token>)]) {
  let once = s!("markgiven|{index}");
  if (given.is_empty() && bare.is_empty()) || lookup_mapping(EMITTED_ITEMS, &once).is_some() {
    return;
  }
  assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
  // (a mark whose print failed, `\footnotemark[\value{foo}]` of a counter the rehearsal reads no number of: 2101.04763)
  let labels: Vec<&str> = given
    .iter()
    .chain(bare.iter().map(|(_, label, _)| label))
    .map(|label| {
      if label.is_empty() {
        "a mark printing nothing"
      } else {
        label
      }
    })
    .collect();
  let which = match (given.is_empty(), bare.is_empty()) {
    (false, true) => "given their number (a note's, written already) on no name and no item",
    (true, false) => "on no name and no item, their footnote steps kept where they print",
    _ => {
      "on no name and no item, those given their number (a note's, written already), the others' footnote steps \
       kept where they print"
    },
  };
  Warn!(
    "unexpected",
    "frontmatter",
    s!(
      "The frontmatter emitter's reading writes {} footnote mark(s) of its author block {which}; lost: {}",
      labels.len(),
      labels.join(", ")
    )
  );
}

/// Whether `call` is a contact of a class's address list printed apart from the names (`owner=sequence`, recorded
/// `_sequence=<n>`: jheppub's `\\emailAdd`, iopart's `\\ead`; OD #805), owned by its place in the list.
fn sequenced(call: &ApiCall) -> bool {
  call
    .attrs
    .split(',')
    .filter_map(|kv| kv.split_once('='))
    .any(|(key, _)| key.trim() == "_sequence")
}

/// The words of `text`, lowercased: its runs of two or more letters or digits (the content check's words).
fn plain_words(text: &str) -> impl Iterator<Item = String> + '_ {
  text
    .split(|c: char| !c.is_alphanumeric())
    .filter(|word| word.chars().count() >= 2)
    .map(str::to_lowercase)
}

/// Every word the reading `resolved` writes: its names and its items' texts ([`plain_words`]).
fn words_written(resolved: &Resolved) -> BTreeSet<String> {
  let items = resolved
    .creators
    .iter()
    .flat_map(|c| c.affiliations.iter().chain(&c.contacts).chain(&c.notes))
    .chain(&resolved.block)
    .map(|a| a.text.as_str());
  let names = resolved.creators.iter().map(|c| c.name.as_str());
  names.chain(items).flat_map(plain_words).collect()
}

/// The counted Warning of an entry the author block at ledger index `index`'s rehearsal queued besides its creators
/// (`AuthorBlock::queued`): a frontmatter setter run inside the block, `\date{\textsuperscript{1}BMW AG, Munich …}` inside
/// `\author` (2503.02741, LaTeX prints it as the date), which neither the emitter's creators nor its whole-block creator
/// writes (the setter's entry is queued during the flush's own digestion, past the queue it digests), once per block over the
/// flushes: never a silent loss. Only a block written whole: a read block's entries are queued at the flush
/// ([`recover_queued`]).
fn warn_queued_unwritten(index: usize, whole: bool) {
  if !whole {
    return;
  }
  let queued: Vec<String> = with_block(index, Vec::new(), |block, _| {
    block.queued.iter().map(|entry| entry.0.clone()).collect()
  });
  let once = s!("queued|{index}");
  if queued.is_empty() || lookup_mapping(EMITTED_ITEMS, &once).is_some() {
    return;
  }
  assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
  Warn!(
    "unexpected",
    "frontmatter",
    s!(
      "The frontmatter emitter's reading holds no place for what its author block, written whole, queues besides its \
       creators ({}); it is lost",
      queued.join(" ")
    )
  );
}

/// The counted Warning of the entries `lost` a frontmatter setter run inside a read author block (or a call of no recorded
/// command) digested where it stands (`rehearsal::note_frozen_digest`), which [`recover_queued`] has no queued entry of.
fn warn_queued_lost(lost: &[String]) {
  if lost.is_empty() {
    return;
  }
  Warn!(
    "unexpected",
    "frontmatter",
    s!(
      "The frontmatter emitter's reading holds no place for what a frontmatter setter inside an author block or a call \
       digests where it stands ({}); it is lost",
      lost.join(" ")
    )
  );
}

/// Whether two names of the author block at ledger index `index` are written from runs of its tokens that overlap — a macro
/// printing both — and the shared run digests a note (a `\thanks`, a `\footnote`) or a `\footnotemark`: no cut of the block
/// writes each name alone and keeps it, each name writing the run would print it twice (review revX1 finding 1). Then the
/// block is written whole, Perl's whole-block creator, with a counted Warning, once per block over the flushes. A shared run
/// printing names only, or marks the reading answers to labelled affiliations (math superscripts, cond-mat9310042's
/// `\def\riera{Riera$^1$ and Elbio Dagotto$^2$}`), keeps the reading, each name its text (NE3): `\author{\small\myauthors \\
/// …}` with `\newcommand{\myauthors}{Xing Shi Cai, Luc Devroye}` under scrartcl (1602.03850; review revCL9b finding 1).
fn names_overlap(index: usize, resolved: &Resolved) -> bool {
  // (what a shared run would digest: a note, or a footnote mark — never a mark the reading answers to a labelled
  // affiliation —, each its offsets in the block; a block printing none has no run to share, and its names aren't read)
  let notes: Vec<(usize, usize)> = with_block(index, Vec::new(), |block, events| {
    let at = |p: u16| usize::from(p).checked_sub(block.range.0);
    events
      .iter()
      .filter(|e| {
        e.kind == EventKind::Note
          || (e.kind == EventKind::Mark && e.role.as_deref() == Some("footnotemark"))
      })
      .filter_map(|e| Some((at(e.span?.0)?, at(e.span?.1)?)))
      .collect()
  });
  if notes.is_empty() {
    return false;
  }
  let spelled: Vec<String> = resolved
    .creators
    .iter()
    .filter(|c| c.source == index)
    .map(|c| c.name.clone())
    .collect();
  if spelled.len() < 2 {
    return false;
  }
  let mut on_names = BTreeSet::new();
  let runs: Vec<(usize, usize)> = block_names(
    index,
    resolved,
    &spelled,
    per_author_marks(index),
    &mut on_names,
  )
  .into_iter()
  .filter(|(name, ..)| name.is_some())
  .filter_map(|(_, _, run, ..)| run)
  .collect();
  // (a note two names' runs share: two overlapping runs both holding it — each name's run against the notes, not each two
  // runs against each other)
  let prints_a_note = notes.iter().any(|&(s, t)| {
    let holding: Vec<(usize, usize)> = runs
      .iter()
      .copied()
      .filter(|&(from, to)| from <= s && t <= to)
      .collect();
    holding
      .iter()
      .enumerate()
      .any(|(k, &(s1, t1))| holding[k + 1..].iter().any(|&(s2, t2)| s1 < t2 && s2 < t1))
  });
  if !prints_a_note {
    return false;
  }
  let once = s!("overlap|{index}");
  if lookup_mapping(EMITTED_ITEMS, &once).is_none() {
    assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
    Warn!(
      "unexpected",
      "frontmatter",
      "The frontmatter emitter's reading writes two names of its author block from one run of its tokens; the block is \
       written whole, as Perl's whole-block creator"
    );
  }
  true
}

/// Whether a declaration of the author block at ledger index `index` can't be replayed ([`declarations`]): one holds a
/// macro whose arguments run past it, by its own meaning, not its tail call's ([`reads_past`]: 2505.04436, 1511.09009; the
/// group-local `\let` of `\typeout` in IEEEtran's `\authorrefmark` is noted as one, 2609.25589), or a call printing apart
/// defines what a later piece reads ([`printing_read_later`]: 2407.13730, 2606.19583). The block is then written as Perl's
/// `\lx@add@authors` writes it ([`split_decline`]; OD #988, its FNR1 paragraph: 1404.5602, 2503.21719; 0809.5152 and
/// 1110.6375 until GRP1, whose `\received` now replays as far as it read and is no decline),
/// in order, with a counted Warning, once per block over the flushes.
fn declaration_reads_past(
  index: usize,
  resolved: &Resolved,
  apart: &OnceCell<Vec<ApartCall>>,
) -> bool {
  // (`Some(None)`: a declaration not cut whole)
  let past = with_block(index, None, |block, _| {
    let Outcome::Events { declarations, .. } = &block.outcome else {
      return None;
    };
    declaration_cuts(block, declarations)
      .into_iter()
      .find_map(|span| match span {
        Some(span) => reads_past(span, false).map(|call| Some(span[call])),
        None => Some(None),
      })
  });
  // (a printing call alone: where the split would be the whole block, CR7d, the replay is kept, review revFNR1 u01)
  let printing = past.is_none()
    && printing_read_later(index, resolved, apart)
    && !split_owns_falsely(index, resolved);
  if past.is_none() && !printing {
    return false;
  }
  DebugFeature!(
    "frontmatter",
    "FRONT emit: block {index}'s declaration holds {past:?}, reading past it or cut short, or prints apart: {printing}"
  );
  let once = s!("declaration|{index}");
  if lookup_mapping(EMITTED_ITEMS, &once).is_none() {
    assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
    Warn!(
      "unexpected",
      "frontmatter",
      s!(
        "The frontmatter emitter can't replay a definition of its author block apart from what the block prints; {}",
        decline_written_as(index, resolved)
      )
    );
  }
  true
}

/// Whether a call of the author block at ledger index `index` printing a note, a contact or a mark no name's run holds
/// ([`unwritten`]) defines what a later token of the block reads ([`reads_definition`]): a local definition up to the next
/// `\and`, which ends the author's tabular cell (latex.ltx `\and`). 2407.13730, 2606.19583.
/// A global call [`printing_kept`] can't cut whole is one too: never dropped. `apart`: the block's [`printing_apart`],
/// read once.
fn printing_read_later(
  index: usize,
  resolved: &Resolved,
  apart: &OnceCell<Vec<ApartCall>>,
) -> bool {
  apart
    .get_or_init(|| printing_apart(index, resolved))
    .iter()
    .any(|call| call.read || (call.global && !call.written && call.tokens.is_none()))
}

/// The calls [`printing_read_later`] reads that the block does not read again but whose definitions are all global, kept
/// for a reader past the block: `\maketitle`, a later block (iucrjournals.cls:212-232's `\IUCrAufn` stores its note in
/// `\aufnX<n>`, `\IUCr@printauthornotes` prints it; 2609.21618, 2511.12314, 2509.01370). TeX runs the call where it
/// stands; its print written apart, it runs in a box no one uses (`\lx@title@mark@step`), at its place among the
/// block's steps ([`note_steps`]).
fn printing_kept(
  index: usize,
  resolved: &Resolved,
  apart: &OnceCell<Vec<ApartCall>>,
) -> Vec<(usize, Vec<Token>)> {
  apart
    .get_or_init(|| printing_apart(index, resolved))
    .iter()
    .filter(|call| !call.read && call.global && !call.written)
    .filter_map(|call| {
      let mut step = vec![T_CS!(TITLE_MARK_STEP), T_BEGIN!()];
      step.extend(call.tokens.as_deref()?.iter().copied());
      step.push(T_END!());
      Some((call.from, step))
    })
    .collect()
}

/// A call [`printing_apart`] reads: its block offset, its tokens with their arguments (`None`: not balanced), whether
/// a later token of the block reads its definitions, whether every one is global, and whether the emitter writes what
/// it prints, so it is not run again: a note it writes and steps itself (`\footremember{dam}{…}`'s `\footnote` after a
/// `\footrecall`, 2509.04225: a second note, the counter stepped twice), or an item, a contact, affiliation or note, written
/// from the call's tokens (`\newcommand\mail[1]{\stepcounter{em}…\href{mailto:#1}{#1}}`: the counter stepped twice).
struct ApartCall {
  from:    usize,
  tokens:  Option<Vec<Token>>,
  read:    bool,
  global:  bool,
  written: bool,
}

/// The calls of the author block at ledger index `index` printing a note, a contact or a mark no name's run holds
/// ([`unwritten`]), defining what the block did not define before (`rehearsal::rehearse`).
fn printing_apart(index: usize, resolved: &Resolved) -> Vec<ApartCall> {
  let unheld = unwritten(index, resolved, |unsaid| {
    unsaid.printing.iter().map(|call| call.span).collect()
  });
  if unheld.is_empty() {
    return Vec::new();
  }
  with_block(index, Vec::new(), |block, events| {
    let Outcome::Events { unsaid: Some(unsaid), .. } = &block.outcome else {
      return Vec::new();
    };
    let tokens = block.read_tokens().unlist_ref();
    let at = |p: u16| usize::from(p).checked_sub(block.range.0);
    let span_at = |e: &Event| e.span.and_then(|(s, t)| Some((at(s)?, at(t)?)));
    // (the items the emitter writes from the block's tokens, each its event's span, as `mark_dropped` reads them)
    let items: Vec<(usize, usize)> = resolved
      .creators
      .iter()
      .flat_map(|c| c.affiliations.iter().chain(&c.contacts).chain(&c.notes))
      .chain(&resolved.block)
      .filter_map(|a| match a.source {
        Some((source, Some((s, t)))) if source == index => Some((at(s)?, at(t)?)),
        _ => None,
      })
      .collect();
    unsaid
      .printing
      .iter()
      .filter_map(|call| {
        let (from, to) = at(call.span.0).zip(at(call.span.1))?;
        let printed = |e: &&Event| {
          matches!(e.kind, EventKind::Note | EventKind::Contact | EventKind::Mark)
            && span_at(e).is_some_and(|(s, t)| s < to && from < t)
        };
        let apart = events.iter().any(|e| printed(&e));
        let written = events
          .iter()
          .filter(printed)
          .any(|e| e.kind == EventKind::Note)
          // an item that holds the whole call runs it when it is written (`unwritten`, `mark_dropped` test containment
          // too); one holding only part of it (an affiliation of the call's argument) does not
          || items.iter().any(|&(s, t)| s <= from && to <= t);
        if !unheld.contains(&(from, to)) || !apart {
          return None;
        }
        let end = if call.global {
          tokens.len()
        } else {
          events
            .iter()
            .filter(|e| e.nest == 0 && matches!(e.kind, EventKind::Sep(SepKind::And(_))))
            .filter_map(span_at)
            .map(|(s, _)| s)
            .filter(|&s| s >= to)
            .min()
            .unwrap_or(tokens.len())
        };
        // (past the call's own arguments, `\footremember{a}{…}`'s `{a}`)
        let arguments = (from < tokens.len()).then(|| arguments_end(tokens, from, false));
        let past = match arguments.flatten() {
          Some(Some(after)) => after.max(to),
          _ => to,
        };
        let read = tokens
          .get(past..end.min(tokens.len()))
          .is_some_and(|later| reads_definition(later, &call.definees));
        DebugFeature!(
          "frontmatter",
          "FRONT emit: block {index}'s call {from}..{to} prints apart, defining {:?}, read later: {read}",
          call.definees.iter().map(|&key| with(key, str::to_string)).collect::<Vec<_>>()
        );
        // (the call whole, by the macro reading its arguments: a robust command's `\protect \cs␣`)
        let own = (from < tokens.len())
          .then(|| arguments_end(tokens, from, true))
          .flatten()
          .flatten()
          .and_then(|after| tokens.get(from..after.max(to)))
          .filter(|run| {
            let mut depth = 0i32;
            run.iter().all(|t| {
              depth += t.group_step();
              depth >= 0
            }) && depth == 0
          });
        Some(ApartCall {
          from,
          tokens: own.map(<[Token]>::to_vec),
          read,
          global: call.global,
          written,
        })
      })
      .collect()
  })
}

/// Whether the author block at ledger index `index` was written whole ([`written_whole`]), as a flush decided.
pub(super) fn kept_whole(index: usize) -> bool {
  matches!(
    lookup_mapping(EMITTED_ITEMS, &s!("whole|{index}")),
    Some(Stored::Bool(true))
  )
}

/// The creator Perl's `\\lx@add@author` makes of the author block at ledger index `index`, with its keys and `keys`
/// (`fallback::whole_block_author`, the one writer of a block kept whole), its tabular juggles and columns the line
/// breaks they print (`tabular_juggles_in_a_whole_block`: 1511.05911's vldb.cls `\\alignauthor`).
fn whole_block(index: usize, keys: &str, annotations: &[Token]) -> Option<Result<Tokens>> {
  let (keys, written) = block_keys(index, keys, annotations)?;
  Some(whole_block_author(
    Some(keys),
    tabular_juggles_in_a_whole_block(written),
  ))
}

/// The branch of Perl's `\lx@add@authors` the author block at ledger index `index` takes (`fallback::perl_author_branch`):
/// what a decline writing it so ([`split_decline`]) says in its Warning.
fn declined_branch(index: usize) -> PerlAuthorBranch {
  with_block(index, PerlAuthorBranch::Whole, |block, _| {
    perl_author_branch(&block.tokens)
  })
}

/// The calls Perl's `\lx@add@authors` makes of the author block at ledger index `index` (`fallback::perl_author_calls`),
/// each creator given its keys and `keys`, the first `annotations` too (the items of the names it folds, as the creator of
/// a block written whole has them), the `corresponding`-th the key `_corresponding=true` (the creator the reading's
/// corresponding author maps to, [`perl_piece_of`]: the one the Link step's left-over address goes to, review revS5CR7b
/// S5-1), joined in order: a block a decline writes as Perl does ([`split_decline`]).
fn perl_block(
  index: usize,
  keys: &str,
  annotations: &[Token],
  corresponding: Option<usize>,
) -> Option<Result<Tokens>> {
  let (first, written) = block_keys(index, keys, annotations)?;
  let (rest, _) = block_keys(index, keys, &[])?;
  let keys_of = |n: usize| {
    let mut keys = if n == 0 { first.clone() } else { rest.clone() }.unlist();
    if corresponding == Some(n) {
      keys.push(T_OTHER!(","));
      keys.extend(key_tokens(&s!("{CORRESPONDING}=true")));
    }
    Some(Tokens::new(keys))
  };
  Some(
    perl_author_calls(keys_of, written)
      .map(|perl| Tokens::new(perl.calls.into_iter().flat_map(Tokens::unlist).collect())),
  )
}

/// The names of each creator Perl's `\lx@add@authors` makes of the author block at ledger index `index` ([`perl_block`]),
/// in order, each the words of its names line as it prints them, its notes' arguments aside (`outside_notes`,
/// `visible_name_text`; [`name_words`]): how many labels a flush gives the creators after it, and what the reading's names
/// are matched against ([`perl_piece_of`]). `None` where the block can't be read.
fn perl_block_pieces(index: usize) -> Option<Vec<Vec<String>>> {
  block_keys(index, "", &[])
    .and_then(|(_, written)| perl_author_calls(|_| None, written).ok())
    .map(|perl| perl_names_words(&perl))
}

/// The words of each creator's names in Perl's split `perl` ([`perl_block_pieces`]).
fn perl_names_words(perl: &PerlCalls) -> Vec<Vec<String>> {
  let words = |piece: &Tokens| {
    name_words(&visible_name_text(&words_parted(&outside_notes(
      piece.unlist_ref(),
    ))))
  };
  perl.names.iter().map(words).collect()
}

/// Whether Perl's split of the author block at ledger index `index` (`fallback::perl_author_calls`) would state an owner
/// its marks don't support — the fail-safe of a footnote-counter or definition decline ([`split_decline`]; OD #988):
/// then the block is written whole, Perl's whole-block creator, as the reading's decline wrote it before the split. Each
/// call's tokens are found in the block in order (`PerlCalls::cut`, a subsequence of them), and each digested event in the
/// call holding its first token. A creator's piece fails where
/// - an item in it — a note, a line under its names — leads with a printed mark (a note's text's first mark, a mark that
///   is its line's first ink after the piece's first) that the piece prints on none of its names: Perl's comma cut
///   gives 1110.6375's `T. Yankova$^\ast$,\thanks{$^\ast$Permanent address: …} D. H\"uvonen` note to Hüvonen, whose
///   name prints no ∗; `Carl Cole\affil{1}\\ \affil{2} Univ Y`, each `\\` line its piece's last name's
///   (Base_Utility.pool.ltxml:713-719), gives Univ Y to Carl, who prints 1 (review revCR7c B1, S1);
/// - or it isn't the first and its first ink is a mark: an address line led by its mark made a creator, 0809.5152's
///   `\vspace{6pt} \vspace{3pt} $^{a}${\em{Istituto …}}`, whose mark sits past Perl's 8 tokens of a marked affiliation
///   line (:701; review revCR7c B2).
///
/// - or a creator the reading found has a name in no creator's names ([`split_loses_a_name`]): the
///   split loses it, 1511.09009's `Yi Zhang\footremember{yi} \\, Yanghua Xiao\footremember{yh} \\, …`, whose `\\`
///   is each `\footremember`'s second argument (one printed line of four names) but parts the split's names line from
///   the three names under it (the kernel's comma cut of a names line only, OD #52), Perl's `\lx@add@authors`
///   splitting at every comma instead.
///
/// Ownership stated by marks is the rule: an address never an author, an item never on a name that doesn't print its
/// mark; and no name the reading found lost.
fn split_owns_falsely(index: usize, resolved: &Resolved) -> bool {
  let Some(perl) =
    block_keys(index, "", &[]).and_then(|(_, written)| perl_author_calls(|_| None, written).ok())
  else {
    return false;
  };
  with_block(index, false, |block, events| {
    // (each token of the block: the creator whose call holds it — `cut` found in the block in order)
    let tokens = block.read_tokens().unlist_ref();
    let mut holder: Vec<Option<usize>> = vec![None; tokens.len()];
    let mut at = 0;
    for (piece, cut) in &perl.cut {
      for t in cut {
        if let Some(k) = tokens[at.min(tokens.len())..].iter().position(|u| u == t) {
          holder[at + k] = *piece;
          at += k + 1;
        }
      }
    }
    let n = perl.names.len();
    // (each creator's marks printed on its names, the marks its items lead with, and whether its first ink is a mark)
    let mut printed = vec![BTreeSet::new(); n];
    let mut leading = vec![BTreeSet::new(); n];
    let mut inked = vec![false; n];
    let mut mark_first = vec![false; n];
    // (whether the next ink is its line's first: after a line break)
    let mut line_start = false;
    for e in events {
      if e.kind == EventKind::Break {
        line_start = true;
      }
      let Some(k) = e
        .span
        .and_then(|(s, _)| usize::from(s).checked_sub(block.range.0))
        .and_then(|s| holder.get(s).copied().flatten())
      else {
        continue;
      };
      // (a printed mark: a mark's labels, or an in-block affiliation's, cicp's `\affil{1}` the affiliation "1")
      let labels = match e.kind {
        EventKind::Mark => e.label.as_deref().map(mark_labels).unwrap_or_default(),
        EventKind::Contact
          if e.role.as_deref() == Some("affiliation") && !e.text.trim().is_empty() =>
        {
          vec![e.text.trim().to_string()]
        },
        EventKind::Name | EventKind::Contact => Vec::new(),
        EventKind::Note => {
          let opens = e
            .inner
            .iter()
            .filter(|i| i.kind == EventKind::Mark && i.line_first);
          leading[k].extend(
            opens
              .filter_map(|i| i.label.as_deref())
              .flat_map(mark_labels),
          );
          Vec::new()
        },
        _ => continue,
      };
      let first = !inked[k];
      let line_first =
        std::mem::take(&mut line_start) || (e.kind == EventKind::Mark && e.line_first);
      inked[k] = true;
      if labels.is_empty() {
        // (a contact's whole text is what a later address's label may name: `piece_marks`)
        if e.kind == EventKind::Contact && !e.text.trim().is_empty() {
          printed[k].insert(e.text.trim().to_string());
        }
        continue;
      }
      if first {
        mark_first[k] = true;
        printed[k].extend(labels);
      } else if line_first {
        leading[k].extend(labels);
      } else {
        printed[k].extend(labels);
      }
    }
    let fails = (0..n).find(|&k| (k > 0 && mark_first[k]) || !leading[k].is_subset(&printed[k]));
    if let Some(k) = fails {
      DebugFeature!(
        "frontmatter",
        "FRONT emit: block {index}'s Perl split states a false owner at creator {k}: prints {:?}, its items lead \
         with {:?}, its first ink a mark: {}",
        printed[k],
        leading[k],
        mark_first[k]
      );
      return true;
    }
    false
  }) || split_loses_a_name(index, resolved)
}

/// Whether Perl's split of the author block at ledger index `index` loses a name the reading `resolved` found: one of
/// its creators of the block whose name no creator's names hold ([`perl_piece_of`] of its words in [`perl_names_words`]),
/// for [`split_owns_falsely`] (1511.09009). Read only for a block a decline writes as Perl's split.
fn split_loses_a_name(index: usize, resolved: &Resolved) -> bool {
  let Some(pieces) = perl_block_pieces(index) else {
    return false;
  };
  let lost = resolved
    .creators
    .iter()
    .filter(|c| c.source == index)
    .find(|c| {
      name_words(&c.name)
        .iter()
        .any(|word| word.chars().count() > 1)
        && perl_piece_of(&c.name, &pieces, 0).is_none()
    });
  if let Some(c) = lost {
    DebugFeature!(
      "frontmatter",
      "FRONT emit: block {index}'s Perl split loses the name {:?}: no creator's names hold it",
      c.name
    );
  }
  lost.is_some()
}

/// What a footnote-counter or definition decline of the author block at ledger index `index` says the block is written
/// as: Perl's split ([`declined_branch`]), or whole where the split would state a false owner ([`split_owns_falsely`]).
fn decline_written_as(index: usize, resolved: &Resolved) -> &'static str {
  if split_owns_falsely(index, resolved) {
    "the block is written whole, as Perl's whole-block creator"
  } else {
    declined_branch(index).written_as()
  }
}

/// `tokens` with a space where a word of a name ends though no space prints — after a formula (`Robicheaux$^{2}$`), before
/// a command's argument (`\footremember{*}{Current address …}`) — so that [`visible_name_text`], which sets aside the
/// script and keeps the argument's letters, reads "Robicheaux Current", not the one word "robicheauxcurrent" no reading
/// name matches (1404.5602). An accent's argument keeps its word (`M\"{u}ller`: the accent's spaces are no text).
fn words_parted(tokens: &[Token]) -> Vec<Token> {
  let mut out = Vec::with_capacity(tokens.len());
  let mut in_math = false;
  for &t in tokens {
    let after_argument = out
      .last()
      .is_some_and(|p: &Token| matches!(p.get_catcode(), Catcode::CS | Catcode::END));
    if t.get_catcode() == Catcode::BEGIN && after_argument {
      out.push(T_SPACE!());
    }
    out.push(t);
    if t.get_catcode() == Catcode::MATH {
      if in_math {
        out.push(T_SPACE!());
      }
      in_math = !in_math;
    }
  }
  out
}

/// The words of a name as [`perl_piece_of`] matches them: its runs of letters and digits, accents folded
/// (`resolver::base_letters`: `Müller` as `M\"uller` prints, "muller"), lowercased.
fn name_words(text: &str) -> Vec<String> {
  resolver::base_letters(text)
    .to_lowercase()
    .split(|c: char| !c.is_alphanumeric())
    .filter(|word| !word.is_empty())
    .map(str::to_string)
    .collect()
}

/// The creator of Perl's split ([`perl_block_pieces`]) whose names hold the reading's name `name`, at `from` or after it
/// (the names in order): the one holding most of its words of two letters or more ([`name_words`]), each matched whole
/// among the piece's words — not inside one: "li" of `J. K. Li` is no word of `Ann Blinn` (review revS5CR7b S1, the
/// two-letter surnames Li, Wu, Xu, Ma, Yu) — and at least half of them; where none does, the first piece printing no word
/// (its name a macro spells, `\cat$^{1}$`). `None` where neither: one Perl's split doesn't hold (review revCR67 S4: equal counts need not be the same names — `Robert Heath, Jr.…
/// \and Ann Able~~~~Bob Baker` is Perl's "Robert Heath", "Jr.", "Ann Able~~~~Bob Baker" and the reading's "Robert Heath,
/// Jr.", "Ann Able", "Bob Baker").
fn perl_piece_of(name: &str, pieces: &[Vec<String>], from: usize) -> Option<usize> {
  let words: Vec<String> = name_words(name)
    .into_iter()
    .filter(|word| word.chars().count() > 1)
    .collect();
  if words.is_empty() {
    return None;
  }
  let mut best: Option<(usize, usize)> = None;
  for (k, piece) in pieces.iter().enumerate().skip(from) {
    let found = words.iter().filter(|word| piece.contains(word)).count();
    if 2 * found >= words.len() && best.is_none_or(|(_, most)| found > most) {
      best = Some((k, found));
    }
  }
  // (no piece holding its words: the first piece printing no word, a name a macro spells — `\cat$^{1}$` of
  // `\newcommand{\cat}{Cat Cole}` — for the name has no evidence against it; review revPB S1)
  best
    .map(|(k, _)| k)
    .or_else(|| (from..pieces.len()).find(|&k| pieces[k].is_empty()))
}

/// The marks each creator of Perl's split of the author block at ledger index `index` prints ([`perl_block_pieces`]): what
/// the block prints after each of its names, up to the next name — a mark's labels (`mark_labels`), or a contact's whole
/// text, cicp's `\affil{1}` the in-block affiliation "1" — given to the creator whose names hold that name
/// ([`perl_piece_of`]). An item its leading mark labels goes to those printing it ([`printed_mark_labels`]).
fn piece_marks(index: usize, pieces: &[Vec<String>]) -> Vec<BTreeSet<String>> {
  let mut marks = vec![BTreeSet::new(); pieces.len()];
  with_block(index, (), |_, events| {
    let mut at: Option<usize> = None;
    let mut from = 0;
    for e in events {
      match e.kind {
        EventKind::Name => {
          at = perl_piece_of(&e.text, pieces, from);
          from = at.unwrap_or(from);
        },
        EventKind::Mark => {
          if let (Some(k), Some(label)) = (at, e.label.as_deref()) {
            marks[k].extend(mark_labels(label));
          }
        },
        EventKind::Contact => {
          if let Some(k) = at
            && !e.text.trim().is_empty()
          {
            marks[k].insert(e.text.trim().to_string());
          }
        },
        _ => {},
      }
    }
  });
  marks
}

/// The labels of an item a printed mark labels — an API call's leading mark (`api:leading-mark`) or a `_withsup` line's
/// (`api:withsup-mark`) —, `None` for any other item.
fn printed_mark_labels(assoc: &Assoc) -> Option<Vec<String>> {
  let printed = assoc
    .rule
    .split_whitespace()
    .any(|t| matches!(t, "api:leading-mark" | "api:withsup-mark"));
  let labels = mark_labels(assoc.label.as_deref().filter(|_| printed)?);
  (!labels.is_empty()).then_some(labels)
}

/// The number of a creator's Perl label, `author:N`.
fn piece_number(owner: &str) -> Option<usize> { owner.rsplit_once(':')?.1.parse().ok() }

/// The keys of the author block at ledger index `index` with `keys` and `annotations`, and its tokens.
fn block_keys(index: usize, keys: &str, annotations: &[Token]) -> Option<(Tokens, Tokens)> {
  let (keyvals, written) = with_ledger(|ledger| match ledger.entries().get(index) {
    Some(Entry::Author(block)) => Some((block.keyval_tokens.clone(), block.tokens.clone())),
    _ => None,
  })?;
  // (the call's own keyvals as its tokens, as the old driver handed them on: never their text retokenized, where a command
  // glues to the letters after it, `\author[\dag a]` read back `\daga` — 2205.13776, brief NE4; the emit's own keys
  // `key_tokens`)
  let mut out: Vec<Token> = keyvals
    .filter(|kv| !kv.to_string().trim().is_empty())
    .map(Tokens::unlist)
    .unwrap_or_default();
  let keys = key_tokens(keys.trim());
  if !keys.is_empty() {
    if !out.is_empty() {
      out.push(T_OTHER!(","));
    }
    out.extend(keys);
  }
  let mut keys = out;
  if !annotations.is_empty() {
    if !keys.is_empty() {
      keys.push(T_OTHER!(","));
    }
    keys.extend_from_slice(annotations);
  }
  Some((Tokens::new(keys), written))
}

/// Whether the author block at ledger index `index`, written whole, is written as Perl's `\lx@add@authors` writes it
/// (`split`: its footnote-counter or definition decline, [`counter_moved`], [`declaration_reads_past`]) rather than whole
/// (Perl's tabular branch, [`whole_block`]), as the flush that decided it whole decided ([`written_whole`]); a split
/// stating an owner its marks don't support ([`split_owns_falsely`]) is never asked for (the fail-safe, OD #988).
fn split_decline(index: usize, split: bool) -> bool {
  let once = s!("split|{index}");
  match lookup_mapping(EMITTED_ITEMS, &once) {
    Some(Stored::Bool(split)) => split,
    _ => {
      assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(split)));
      split
    },
  }
}

/// What the emit does with the words a block or a call prints that it doesn't write ([`warn_unwritten`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Unwritten {
  /// the block is written whole, Perl's fallback
  Whole,
  /// the reading kept, each ink a note of the author block
  Kept,
  /// the call written as the old driver wrote it: its queued command, digested where the queue holds it
  AsQueued,
  Lost,
}

/// The counted Warning of the words a block or a call prints that the emit doesn't write, once per source over the flushes
/// (its `lost|<index>`, which a call's writing sets too), saying what it does instead. Whether it's the first.
fn warn_unwritten(index: usize, words: &[String], then: Unwritten) -> bool {
  let once = s!("lost|{index}");
  if lookup_mapping(EMITTED_ITEMS, &once).is_some() {
    return false;
  }
  assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
  let then = match then {
    Unwritten::Whole => "the block is written whole, as Perl's whole-block creator",
    Unwritten::Kept => "they are kept as a note of the author block",
    Unwritten::AsQueued => "the call is written as queued, the queue digested as Perl's",
    Unwritten::Lost => "they are lost",
  };
  Warn!(
    "unexpected",
    "frontmatter",
    s!(
      "The frontmatter emitter's reading holds no place for words its author block or call prints ({}); {then}",
      words.join(" ")
    )
  );
  true
}

/// The counted Warning of the words the reading writes of a block more times than it prints them ([`Written::excess`]), once
/// per block over the flushes. An entry's excess is counted, not answered: whether a note's digestion keeps an address its
/// contact writes too is digestion's (an.cls's raw `\\email` in a `\\thanks` keeps it, 0807.0895; siamart's routes it out).
fn warn_excess(index: usize, words: &[(String, bool)], whole: bool) {
  let once = s!("excess|{index}");
  if lookup_mapping(EMITTED_ITEMS, &once).is_some() {
    return;
  }
  assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
  let then = if whole {
    "the block is written whole, as Perl's whole-block creator"
  } else {
    "they are counted"
  };
  let words: Vec<&str> = words.iter().map(|(word, _)| word.as_str()).collect();
  let what = with_ledger(|ledger| match ledger.entries().get(index) {
    Some(Entry::Api(_)) => "call",
    _ => "author block",
  });
  Warn!(
    "unexpected",
    "frontmatter",
    s!(
      "The frontmatter emitter's reading writes words of its {what} more often than it prints them ({}); {then}",
      words.join(" ")
    )
  );
}

/// The counted Warning of the pictures an author block prints that no item the emit writes holds
/// ([`BlockCheck::pictures`]), once per block over the flushes: an image has no word for the word check to miss. A block
/// written whole keeps them in its tokens.
fn warn_unwritten_pictures(index: usize, pictures: usize) {
  let once = s!("pictures|{index}");
  if lookup_mapping(EMITTED_ITEMS, &once).is_some() {
    return;
  }
  assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
  Warn!(
    "unexpected",
    "frontmatter",
    s!(
      "The frontmatter emitter's reading holds no place for {pictures} picture(s) its author block prints; they are lost"
    )
  );
}

/// The counted Warning of an author block written whole because a name or an item of its reading joins ink across an
/// alignment's cells ([`crosses_columns`], [`joined_across_cells`]), once per block over the flushes.
fn warn_across_cells(index: usize) {
  let once = s!("cells|{index}");
  if lookup_mapping(EMITTED_ITEMS, &once).is_some() {
    return;
  }
  assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
  Warn!(
    "unexpected",
    "frontmatter",
    s!(
      "The frontmatter emitter can't cut an author block (a name or an item of its reading joins ink across an alignment's cells): it is written whole, as Perl's whole-block creator"
    )
  );
}

/// The counted Warning of a check of the safety net (`resolver::net`) its reading fails, once per `key` over the flushes.
fn warn_net(key: &str, what: &str) {
  if lookup_mapping(EMITTED_ITEMS, key).is_some() {
    return;
  }
  assign_mapping(EMITTED_ITEMS, key, Some(Stored::Bool(true)));
  Warn!(
    "unexpected",
    "frontmatter",
    s!("The frontmatter safety net: {what}; they are counted")
  );
}

/// A creator call its own `\and`s cut ([`creator_call_pieces`]: acmart's `\author{Ann Able \and Bob Baker}`, authblk's
/// `\author{\aut}`), written as one creator call per piece: the call's own command, its keyvals (role, label,
/// annotations) and its wrappers (`\lx@personname{\lx@author@withinst{…}}`) kept, the group holding the `\and`s holding
/// the piece alone — the tokens between two `\and`s, where each `\and`'s own tokens (a literal one, a `\csname
/// and\endcsname`, an active character) part no ink, a macro of no parameters holding them read in its place first
/// ([`rehearsed_unfolded`]); else, a macro holding names and `\and`s together that is not unfolded, each piece's name by
/// its text, counted ([`by_text`]), and only where the piece prints nothing but its name. `None` for a
/// call not cut, or one whose pieces neither way gives (the call stays whole, its merge counted by
/// `flag_merged_creators`). OXIDIZED_DESIGN_DIVERGENCES #993; witnesses 1909.10278, 2501.11185.
fn creator_call_cut(call: &ApiCall) -> Result<Option<Vec<Tokens>>> {
  if call.tag != "ltx:creator" || call.inside || call.cleared || call.unread.is_some() {
    return Ok(None);
  }
  let Some(command) = call.command.as_ref() else {
    return Ok(None);
  };
  let Some(count) = creator_call_pieces(&call.events).map(|pieces| pieces.len()) else {
    return Ok(None);
  };
  let content = call.content.unlist_ref();
  if last_group(command).unlist_ref() != content {
    return Ok(None);
  }
  // (the content rehearsed again for its positions: the ledger's events carry none, `ApiCall::errors`)
  let Some((content, (events, formulas, frames, _))) = rehearsed_unfolded(content)? else {
    return Ok(None);
  };
  let Some(pieces) = creator_call_pieces(&events).filter(|pieces| pieces.len() == count) else {
    return Ok(None);
  };
  let own = creator_call_level(&events);
  let field = Field {
    tokens:   &content,
    base:     0,
    formulas: &formulas,
    frames:   &frames,
    held:     &[],
    aligned:  aligned(&events),
    groups:   Default::default(),
  };
  let runs = cut_at_separators(
    &field,
    &events,
    own,
    &pieces,
    false,
    Some("a creator call cut where a macro holds its names and the separators between them"),
  );
  Ok(runs.and_then(|(runs, _)| {
    runs
      .into_iter()
      .map(|piece| with_last_group(command, piece))
      .collect()
  }))
}

/// The contents of the pieces `pieces` (each holding a name) of a call's content `field` (its formulas at position 0),
/// cut at its `\and`s at nest `own` (`events`, a stamped rehearsal of it: [`rehearsed`]) — the group holding the
/// `\and`s holding the piece alone: the tokens between two `\and`s, where each `\and`'s own tokens (a literal one, a
/// `\csname and\endcsname`, an active character) part no ink; else, each piece's name by its text, counted where `why`
/// says so ([`by_text`]), and only where the piece prints nothing but its name — and whether it was. With `whole`,
/// where no group of `content` holds the `\and`s, `content` itself is that group (a contact call's content, which no
/// wrapper of its own holds: [`labelseq_call_cut`]). `None` where neither way gives them. [`creator_call_cut`]'s and
/// [`labelseq_call_cut`]'s, OXIDIZED_DESIGN_DIVERGENCES #993, #995.
fn cut_at_separators(
  field: &Field,
  events: &[Event],
  own: u8,
  pieces: &[&[Event]],
  whole: bool,
  why: Option<&str>,
) -> Option<(Vec<Vec<Token>>, bool)> {
  let (content, count) = (field.tokens, pieces.len());
  let seps: Vec<&Event> = events
    .iter()
    .filter(|e| e.nest == own && matches!(e.kind, EventKind::Sep(SepKind::And(_))))
    .collect();
  // (the group each `\and` stands in, directly: the innermost brace open before it)
  let open_at = |at: usize| {
    let mut open: Vec<usize> = Vec::new();
    for (i, t) in content[..at.min(content.len())].iter().enumerate() {
      match t.group_step() {
        1 => open.push(i),
        -1 => {
          open.pop();
        },
        _ => {},
      }
    }
    open.last().copied()
  };
  let first = seps.first().and_then(|e| e.span)?;
  let group = open_at(usize::from(first.0));
  if group.is_none() && !whole {
    return None;
  }
  // (the group's content, from past its open brace to its close; the whole content where it is the group)
  let inner = group.map_or(0, |group| group + 1);
  let close = match group {
    Some(group) => {
      let mut depth = 0i32;
      content.iter().enumerate().skip(group).find_map(|(i, t)| {
        depth += t.group_step();
        (depth == 0).then_some(i)
      })?
    },
    None => content.len(),
  };
  let inks = |e: &&Event| {
    matches!(
      e.kind,
      EventKind::Name | EventKind::Mark | EventKind::Contact | EventKind::Note
    )
  };
  // (the call's ink all inside that group, each event's span past its open brace and up to its close: ink before it or
  // after it — `Ann {Able \and Bob} Baker`, `\textsc{Ann Able \and Bob Baker} Jr.`, `{…}$^*$` — is no piece's alone, and a
  // piece wrapped in it would print it once a piece, inventing names; such a call, or an event of no span, stays whole,
  // its merge counted, revOC1c B1)
  if events.iter().filter(inks).any(|e| {
    e.span
      .is_none_or(|(a, b)| usize::from(a) < inner || usize::from(b) > close)
  }) {
    return None;
  }
  // (each `\and`'s own tokens in that group, parting no ink: no other event's span meets them)
  let spans: Option<Vec<(usize, usize)>> = seps
    .iter()
    .map(|e| {
      let (s, t) = e.span?;
      let (s, t) = (usize::from(s), usize::from(t));
      let clear = open_at(s) == group
        && s >= inner
        && t <= close
        && !events.iter().filter(inks).any(|ink| {
          ink
            .span
            .is_some_and(|(a, b)| usize::from(a) < t && usize::from(b) > s)
        });
      clear.then_some((s, t))
    })
    .collect();
  // (its groups closed, and no formula cut: a run starting or ending inside one leaves the name in math, however the
  // formula opens, `$`, `\(`, `\begin{math}`)
  let balanced = |(s, t): (usize, usize)| {
    let mut depth = 0i32;
    let run = content.get(s..t)?;
    (run.iter().all(|t| {
      depth += t.group_step();
      depth >= 0
    }) && depth == 0
      && field.formula_start(s) == s
      && field.formula_end(t) == t)
      .then_some(run)
  };
  // (each piece's run: from its first event's position to its last's — the spaces around the `\and`, a control space after
  // a `\csname and\endcsname`, left out — or, where that run is no balanced one, everything between the two `\and`s)
  let segments: Vec<&[Event]> = events
    .split(|e| e.nest == own && matches!(e.kind, EventKind::Sep(SepKind::And(_))))
    .collect();
  let runs: Option<Vec<Vec<Token>>> = spans.and_then(|spans| {
    let mut bounds = vec![inner];
    for (s, t) in &spans {
      bounds.push(*s);
      bounds.push(*t);
    }
    bounds.push(close);
    let mut runs = Vec::new();
    for (k, segment) in segments.iter().enumerate() {
      if !segment.iter().any(|e| e.kind == EventKind::Name) {
        continue;
      }
      let (from, to) = (*bounds.get(2 * k)?, *bounds.get(2 * k + 1)?);
      let held: Vec<(usize, usize)> = segment
        .iter()
        .filter(|e| e.nest >= own && !matches!(e.kind, EventKind::Sep(_)))
        // (each through the whole formula it starts or ends in: a mark's own span is its script's, and a run ending or
        // starting there leaves the name inside math, `Bob Baker$^{2}$`, `\(^{2}\)`, `$^{1}$Ann`, `Ann \(\mathcal{A}\)`,
        // 1906.11649)
        .filter_map(|e| e.span)
        .map(|(a, b)| {
          let (a, b) = (usize::from(a), usize::from(b));
          (field.formula_start(a), field.formula_end(b))
        })
        .collect();
      let tight = held
        .iter()
        .map(|(a, _)| *a)
        .min()
        .zip(held.iter().map(|(_, b)| *b).max())
        .filter(|&(a, b)| from <= a && a < b)
        // (past the arguments of a command it ends on: `\end{math}`, whose formula's box its `\end` alone stamps)
        .map(|(a, b)| {
          (
            a,
            arguments_end(content, b - 1, false)
              .flatten()
              .map_or(b, |end| end.max(b)),
          )
        })
        .filter(|&(_, b)| b <= to)
        .and_then(balanced);
      let run = tight.or_else(|| balanced((from, to)))?;
      runs.push(run.to_vec());
    }
    Some(runs)
  });
  let (runs, by_texts) = match runs {
    Some(runs) if runs.len() == count => (runs, false),
    // (by its text, where the piece prints its name alone)
    _ => {
      let plain = |piece: &[Event]| {
        piece.iter().all(|e| match e.kind {
          EventKind::Name | EventKind::Sep(_) => true,
          EventKind::Layout => e.nest == 0 && own == 1,
          _ => false,
        })
      };
      if !pieces.iter().all(|piece| plain(piece)) {
        return None;
      }
      let texts = pieces.iter().map(|piece| {
        let names: Vec<&Event> = piece.iter().filter(|e| e.kind == EventKind::Name).collect();
        by_text(why, events::events_text(&names).trim())
      });
      (texts.collect(), true)
    },
  };
  let pieces = runs.into_iter().map(|run| {
    let mut piece = content[..inner].to_vec();
    piece.extend(run);
    piece.extend_from_slice(&content[close..]);
    piece
  });
  Some((pieces.collect(), by_texts))
}

/// `command` with its last top-level group holding `content` instead ([`place::last_group`]'s), `None` for one with none.
fn with_last_group(command: &Tokens, content: Vec<Token>) -> Option<Tokens> {
  let v = command.unlist_ref();
  let (mut depth, mut last) = (0i32, None);
  let mut open = 0;
  for (i, t) in v.iter().enumerate() {
    match t.group_step() {
      1 => {
        if depth == 0 {
          open = i;
        }
        depth += 1;
      },
      -1 if depth > 0 => {
        depth -= 1;
        if depth == 0 {
          last = Some((open, i));
        }
      },
      _ => {},
    }
  }
  let (open, close) = last?;
  let mut out = v[..=open].to_vec();
  out.extend(content);
  out.extend_from_slice(&v[close..]);
  Some(Tokens::new(out))
}

/// `command` with `content` replaced by `new`: its last top-level group's content ([`place::last_group`]'s), or the content
/// of the wrappers that group holds, one inside the other (`{\lx@affiliation@withinst{…}}`). `None` where `content` is
/// neither.
fn with_content(command: &Tokens, content: &[Token], new: Vec<Token>) -> Option<Tokens> {
  fn rewrap(group: &[Token], content: &[Token], new: Vec<Token>) -> Option<Vec<Token>> {
    if group == content {
      return Some(new);
    }
    match group {
      [cs, open, inner @ .., close]
        if cs.is_executable() && open.group_step() == 1 && close.group_step() == -1 =>
      {
        let mut out = vec![*cs, *open];
        out.extend(rewrap(inner, content, new)?);
        out.push(*close);
        Some(out)
      },
      _ => None,
    }
  }
  with_last_group(
    command,
    rewrap(last_group(command).unlist_ref(), content, new)?,
  )
}

/// A numbered contact call's pieces ([`labelseq_call_cut`]): each piece's text with its call, and whether they are written by
/// their text.
type LabelseqCut = (Vec<(String, Tokens)>, bool);

/// A numbered contact call the reading cut at its `\and`s ([`labelseq_pieces`]: a binding handing a class's whole
/// `\institute{Univ X \and Univ Y}` to the API as one `labelseq=affiliation` call, each piece an entry numbered in turn,
/// llncs.cls:870-885), written as one call per piece, as [`creator_call_cut`] writes a creator call's: the call's own
/// command, its keyvals and its wrappers kept, holding the piece alone ([`cut_at_separators`]: by its tokens, else by its
/// text, uncounted here: [`labelseq_piece`] counts the one it writes). Each piece's text (`norm`ed, as the reading's
/// entry's: what [`item_call`] matches) with its call, and whether the pieces are written by their text. Only
/// where every `\and` is at the call's own level (one inside a layout container of it is that container's, which no
/// piece cuts) and each piece prints its entry's words alone, its lines and containers kept — a mark, a contact or a note
/// in it is an item the reading places apart, which a piece written whole would print again. `None` for a call not cut
/// or one whose pieces neither way gives (the call is written as it is, today's). OXIDIZED_DESIGN_DIVERGENCES #995.
fn labelseq_call_cut(call: &ApiCall) -> Result<Option<LabelseqCut>> {
  if call.tag == "ltx:creator" || call.cleared || call.unread.is_some() {
    return Ok(None);
  }
  let Some(command) = call.command.as_ref() else {
    return Ok(None);
  };
  // (every convention numbers by place, `Policy::label_sequence`; the caller asks whether the reading numbered it)
  let Some(count) = labelseq_pieces(&call.attrs, &call.events, true).map(|pieces| pieces.len())
  else {
    return Ok(None);
  };
  let content = call.content.unlist_ref();
  // (the content rehearsed again for its positions: the ledger's events carry none, `ApiCall::errors`)
  let Some((events, formulas, frames, _)) = rehearsed(content)? else {
    return Ok(None);
  };
  if events
    .iter()
    .any(|e| e.nest != 0 && matches!(e.kind, EventKind::Sep(SepKind::And(_))))
  {
    return Ok(None);
  }
  let Some(pieces) =
    labelseq_pieces(&call.attrs, &events, true).filter(|pieces| pieces.len() == count && count > 1)
  else {
    return Ok(None);
  };
  let words_alone = |piece: &[Event]| {
    piece.iter().all(|e| {
      matches!(
        e.kind,
        EventKind::Name | EventKind::Sep(_) | EventKind::Break | EventKind::Layout
      )
    })
  };
  if !pieces.iter().all(|piece| words_alone(piece)) {
    return Ok(None);
  }
  let field = Field {
    tokens:   content,
    base:     0,
    formulas: &formulas,
    frames:   &frames,
    held:     &[],
    aligned:  aligned(&events),
    groups:   Default::default(),
  };
  let Some((runs, by_texts)) = cut_at_separators(&field, &events, 0, &pieces, true, None) else {
    return Ok(None);
  };
  let cut: Option<Vec<(String, Tokens)>> = pieces
    .iter()
    .zip(runs)
    .map(|(piece, run)| {
      let refs: Vec<&Event> = piece.iter().collect();
      with_content(command, content, run).map(|call| (norm(&events::events_text(&refs)), call))
    })
    .collect();
  Ok(cut.map(|cut| (cut, by_texts)))
}

/// The call of the piece of `call` the reading's entry `assoc` is, its text `key` ([`labelseq_call_cut`]), where the reading
/// numbered it by its place (`api:labelseq`, under conventions that do: `Policy::label_sequence`). A piece written by its
/// text is counted once, as the entry it writes. The call's cut is made once per flush (`cuts`).
fn labelseq_piece(
  call: &ApiCall,
  assoc: &Assoc,
  key: &str,
  cuts: &mut BTreeMap<usize, Option<LabelseqCut>>,
) -> Result<Option<Tokens>> {
  if !assoc
    .rule
    .split_whitespace()
    .any(|rule| rule == "api:labelseq")
  {
    return Ok(None);
  }
  let cut = match cuts.entry(call.index) {
    Entry2::Occupied(cut) => cut.into_mut(),
    Entry2::Vacant(place) => place.insert(labelseq_call_cut(call)?),
  };
  let Some((pieces, by_texts)) = cut.as_ref() else {
    return Ok(None);
  };
  let by_texts = *by_texts;
  let piece = pieces.iter().find(|(text, _)| text == key).cloned();
  if by_texts && piece.is_some() {
    by_text(
      Some(
        "a numbered contact call cut where a macro holds its entries and the separators between them",
      ),
      &assoc.text,
    );
  }
  Ok(piece.map(|(_, call)| call))
}

/// A queued annotation's `annotate={run:<cap>}` (authblk's unlabelled `\affil`, `authblk_sty.rs` `affil_run`: the
/// creators queued since the last `\affil`), its cap read off the ledger's record of the call (`ApiCall::attrs`), looked up
/// by the call's tokens as queued. `None` for a call of no such key.
fn run_cap(command: &Tokens) -> Option<usize> {
  let attrs = with_ledger(|ledger| {
    ledger.entries().iter().find_map(|entry| match entry {
      Entry::Api(call) if call.command.as_ref() == Some(command) => Some(call.attrs.clone()),
      _ => None,
    })
  })?;
  attrs
    .split(',')
    .find_map(|pair| pair.trim().strip_prefix("annotate="))?
    .trim_matches(|c| c == '{' || c == '}')
    .strip_prefix("run:")?
    .trim()
    .parse()
    .ok()
}

/// `command`, an annotation's call, with its `annotate=` key set to `run:<cap>`, its other keys as they stand. `None` for
/// a call of no key list.
fn with_run_cap(command: &Tokens, cap: usize) -> Option<Tokens> {
  let v = command.unlist_ref();
  let (Some(open), Some(close)) = key_list_bounds(v) else {
    return None;
  };
  let mut out = v[..=open].to_vec();
  for (k, (key, pair, _)) in key_pairs(v, open, close).into_iter().enumerate() {
    if k > 0 {
      out.push(T_OTHER!(","));
    }
    if key == "annotate" {
      out.extend(internal(&s!("annotate={{run:{cap}}}")));
    } else {
      out.extend_from_slice(pair);
    }
  }
  out.extend_from_slice(&v[close..]);
  Some(Tokens::new(out))
}

/// The queued entries of a paper with no author block whose creator calls are cut ([`creator_call_cut`]), each replaced
/// by its pieces' calls, in its place; the call taken (`take_digested`'s mark), as one written. An annotation after it
/// whose run (`annotate=run:<cap>`) counted the call as one queued creator counts its pieces: authblk's `\author{\aut}`
/// then `\affil{Univ X}`, which pdflatex prints under both names (`authblk.sty:115-116`, the `\AB@thenote` group). Every
/// cut call's added pieces are summed per annotation first, on the queue as it stands, and each annotation rewritten once
/// from its original cap: two cut calls before one `\affil` both counted (`\author{\autA}\author{\autB}\affil{Univ X}`,
/// revOC1c B2), each call matched to its own queue entry where two are spelled alike.
fn cut_creator_calls(commands: &mut Vec<RawFrontmatter>) -> Result<()> {
  let calls: Vec<ApiCall> = with_ledger(|ledger| {
    let calls = ledger.entries().iter().filter_map(|entry| match entry {
      Entry::Api(call)
        if call.tag == "ltx:creator" && creator_call_pieces(&call.events).is_some() =>
      {
        Some(call.clone())
      },
      _ => None,
    });
    calls.collect()
  });
  let mut claimed: Vec<usize> = Vec::new();
  let mut cuts: Vec<(usize, usize, Vec<Tokens>)> = Vec::new();
  for call in calls {
    let Some(at) = (0..commands.len())
      .find(|i| !claimed.contains(i) && Some(&commands[*i].2) == call.command.as_ref())
    else {
      continue;
    };
    claimed.push(at);
    let Some(pieces) = creator_call_cut(&call)? else {
      continue;
    };
    DebugFeature!(
      "frontmatter",
      "FRONT emit: creator call {} cut at its own separators into {}",
      call.index,
      pieces.len()
    );
    cuts.push((at, call.index, pieces));
  }
  if cuts.is_empty() {
    return Ok(());
  }
  let caps: Vec<Option<usize>> = commands
    .iter()
    .map(|entry| {
      (entry.0 != "ltx:creator")
        .then(|| run_cap(&entry.2))
        .flatten()
    })
    .collect();
  let mut raise = vec![0usize; commands.len()];
  for (at, _, pieces) in &cuts {
    let mut creators = 0;
    for (i, later) in commands.iter().enumerate().skip(*at) {
      if later.0 == "ltx:creator" {
        creators += 1;
      } else if let Some(cap) = caps[i]
        && creators <= cap
      {
        raise[i] += pieces.len() - 1;
      }
    }
  }
  for (i, more) in raise.into_iter().enumerate() {
    if let Some(cap) = caps[i]
      && more > 0
      && let Some(raised) = with_run_cap(&commands[i].2, cap + more)
    {
      DebugFeature!(
        "frontmatter",
        "FRONT emit: a run of {cap} counts the cut calls' {more} added pieces"
      );
      commands[i].2 = raised;
    }
  }
  cuts.sort_by_key(|(at, ..)| std::cmp::Reverse(*at));
  for (at, index, pieces) in cuts {
    let (tag, attrs, _) = commands.remove(at);
    for (k, piece) in pieces.into_iter().enumerate() {
      commands.insert(at + k, (tag.clone(), attrs.clone(), piece));
    }
    assign_mapping(
      EMITTED_ITEMS,
      &s!("taken|{index}"),
      Some(Stored::Bool(true)),
    );
  }
  Ok(())
}

/// The flush's added step: `commands`' creators and their annotations replaced by calls built from the reading. Whether
/// it did.
pub(in crate::base_utilities) fn emit_commands(commands: &mut Vec<RawFrontmatter>) -> Result<bool> {
  if rehearsal::rehearsing() {
    return Ok(false);
  }
  if let Some(why) = stays_out(commands) {
    DebugFeature!("frontmatter", "FRONT emit stays out: {why}");
    // (a paper with no author block whose creator calls hold their own `\and`s: each such call written as the creators
    // its pieces are, the rest of the queue digested as Perl's — `creator_call_cut`)
    if why == NO_BLOCK {
      cut_creator_calls(commands)?;
    }
    // (with no reader cutting at the call, a block no rehearsal read is Perl's whole-block creator, its queued entry: 2204.09614,
    // a block past the positions)
    if why != NO_BLOCK {
      if lookup_mapping(EMITTED_ITEMS, "unread").is_none() {
        assign_mapping(EMITTED_ITEMS, "unread", Some(Stored::Bool(true)));
        Warn!(
          "unexpected",
          "frontmatter",
          s!(
            "The frontmatter emitter can't read an author block ({why}): it is written whole, as Perl's whole-block creator"
          )
        );
      }
      // (each block's whole entry kept whole on purpose, its merge counted by that Warning, `KEPT_WHOLE`: the ledger's copy of
      // the queued call names its block, `whole_block` writes it so)
      let whole_entries: Vec<(Tokens, usize)> = with_ledger(|ledger| {
        let calls = ledger.entries().iter().filter_map(|entry| match entry {
          Entry::Api(call) if call.inside && call.tag == "ltx:creator" => {
            Some((call.command.clone()?, call.after_block?))
          },
          _ => None,
        });
        calls.collect()
      });
      for entry in commands.iter_mut() {
        if let Some(&(_, block)) = whole_entries
          .iter()
          .find(|(command, _)| *command == entry.2)
          && let Some(tokens) = whole_block(block, KEPT_WHOLE, &[])
        {
          entry.2 = tokens?;
        }
      }
    }
    return Ok(false);
  }
  let analysis = analysis();
  // (a flush with nothing queued and nothing new read writes what this conversion's last emit wrote of the same reading:
  // nothing)
  let generation = i64::try_from(analysis.generation).unwrap_or(i64::MAX);
  if commands.is_empty() && matches!(lookup_value(EMITTED), Some(Stored::Int(g)) if g == generation)
  {
    return Ok(true);
  }
  let resolved = &analysis.resolved;
  if resolved.creators.is_empty() && resolved.block.is_empty() {
    DebugFeature!("frontmatter", "FRONT emit stays out: no reading");
    return Ok(false);
  }
  // (a call printing no word of its own stays as it is, the note it holds the document's: `\\IEEEauthorblockA{\\thanks{…}}`,
  // 1502.03038, 2005.06428, 2110.05178)
  let own_words = |call: &ApiCall| {
    let words: Vec<&Event> = call
      .events
      .iter()
      .filter(|e| e.kind != EventKind::Note)
      .collect();
    norm(&events::events_text(&words))
  };
  let (wordless, wordless_calls): (BTreeSet<usize>, Vec<Tokens>) = with_ledger(|ledger| {
    let calls = ledger.entries().iter().filter_map(|entry| match entry {
      Entry::Api(call)
        if call.events.iter().any(|e| e.kind == EventKind::Note) && own_words(call).is_empty() =>
      {
        Some((call.index, call.command.clone()?))
      },
      _ => None,
    });
    calls.unzip()
  });
  // (the reading's word check, its block half: a block whose reading loses a name's words is written whole, Perl's fallback; one
  // losing other ink keeps its reading, the ink kept as a note of the author block, as the unclaimed-text net keeps a line no
  // field holds (`insert::keep_unclaimed_net_notes`): 2605.16481, 2607.28418; each counted)
  let checks = &analysis.checks;
  let read_blocks: BTreeSet<usize> = resolved
    .creators
    .iter()
    .map(|c| c.source)
    .filter(|&source| {
      with_ledger(|ledger| matches!(ledger.entries().get(source), Some(Entry::Author(_))))
    })
    .collect();
  // (the names themselves fail: an ink among them lost, or a word of a name written more often than it prints. Not any lost
  // ink: an affiliation line, a remark or an address's label lost keeps the reading, kept as a note of the block below
  // (brief CL9b — declining on any ink cost the segmentation of 2605.16481 and 2607.28418 and false-alarmed on 1905.00862's
  // one glued word; C3 cond-mat9906335, hep-th0001181 stay open))
  let names_fail = |source: usize| {
    checks.get(&source).is_some_and(|check| {
      for ink in check.lost.iter().filter(|ink| ink.names_fail) {
        DebugFeature!(
          "frontmatter",
          "FRONT net: a name lost at {source}: {}",
          ink.text
        );
      }

      check.lost.iter().any(|ink| ink.names_fail) || check.excess.iter().any(|(_, name)| *name)
    })
  };
  // (or a name or an item of it joins ink across an alignment's cells: no cut of the block makes it — its tokens hold the
  // alignment's `&` or join two columns' rows —, so the block is Perl's whole-block creator, as the old driver wrote it
  // (Base_Utility.pool.ltxml:691-693): names one per cell read as one, 1504.01048, 2607.22455, 2609.36783, 2507.07623,
  // 2512.13460, 2510.03886, 1902.06698, 2101.00440; an affiliation run on into the next column, 1304.3138, 2511.14288,
  // 2605.30319, 1711.10325, 1802.06894, 1704.06967; each counted)
  let across_cells = |source: usize| {
    // (a block of no alignment cell has none to cross: `repart::joined_across_cells` and `repart::crosses_columns` read its
    // digested `Layout{role="cell"}` events — its creators and items aren't read)
    let has_cells = with_block(source, false, |_, events| {
      events
        .iter()
        .any(|e| e.kind == EventKind::Layout && e.role.as_deref() == Some("cell"))
    });
    if !has_cells {
      return false;
    }
    let items = resolved
      .creators
      .iter()
      .flat_map(|c| c.affiliations.iter().chain(&c.contacts).chain(&c.notes))
      .chain(&resolved.block);
    // (its whole entry: the span the emit writes, over the lines it continues, `entry_span`)
    let crosses = |assoc: &Assoc| {
      assoc.source.is_some_and(|(at, span)| {
        at == source
          && span.is_some_and(|span| {
            let span = entry_span(at, span, &plan::contact_key(assoc).1).unwrap_or(span);
            crosses_columns(at, span)
          })
      })
    };
    resolved
      .creators
      .iter()
      .any(|c| c.source == source && joined_across_cells(c))
      || items.into_iter().any(crosses)
  };
  // (or its own digestion moves the footnote counter where no event says, which the reading has no place for: the block is
  // written as Perl's `\lx@add@authors` writes it, its pieces digested in order — 1507.05018's `\addtocounter{footnote}{-2}` between Ombao's
  // notes, whose creators gave Ortega † where LaTeX prints *; review revNE2 A1)
  // (a footnote-counter or definition decline writes the block as Perl's `\lx@add@authors` does, split where Perl splits
  // it, its pieces digested in order: `split`, `fallback::perl_author_calls`; the others Perl's tabular branch, whole)
  let mut split: BTreeSet<usize> = BTreeSet::new();
  // (per block, the footnote steps of the bare `\footnotemark`s no name writes: [`mark_dropped`])
  let mut drop_steps: BTreeMap<usize, Vec<(usize, Vec<Token>)>> = BTreeMap::new();
  let whole: BTreeSet<usize> = read_blocks
    .into_iter()
    .filter(|&source| {
      let cells = across_cells(source);
      let mut given_lost = Vec::new();
      let mut bare_lost = Vec::new();
      let mut kept_calls = Vec::new();
      let apart = OnceCell::new();
      let (declined, as_perl) = if names_fail(source) || cells {
        (true, false)
      } else if counter_moved(source, resolved) {
        (true, true)
      } else if names_overlap(source, resolved) {
        (true, false)
      } else if declaration_reads_past(source, resolved, &apart) {
        (true, true)
      } else {
        let dropped = mark_dropped(source, resolved, &mut given_lost, &mut bare_lost);
        // (a bare mark's step runs its call already)
        kept_calls = printing_kept(source, resolved, &apart);
        kept_calls.retain(|(at, _)| !bare_lost.iter().any(|(s, ..)| s == at));
        (dropped, false)
      };
      let whole = written_whole(source, declined);
      // (the fail-safe: a split stating an owner its marks don't support is the whole block, review revCR7c B1/B2)
      if whole && split_decline(source, as_perl && !split_owns_falsely(source, resolved)) {
        split.insert(source);
      }
      if whole && cells {
        warn_across_cells(source);
      }
      if !whole {
        warn_marks_lost(source, &given_lost, &bare_lost);
        drop_steps.insert(
          source,
          bare_lost
            .into_iter()
            .map(|(at, _, tokens)| (at, tokens))
            .chain(kept_calls)
            .collect(),
        );
      }
      warn_queued_unwritten(source, whole);
      whole
    })
    .collect();
  let mut kept_inks: Vec<(usize, &LostInk)> = Vec::new();
  for (&index, check) in checks {
    let whole = whole.contains(&index);
    let words: Vec<String> = check
      .lost
      .iter()
      .flat_map(|ink| ink.words.clone())
      .collect();
    let then = if whole {
      Unwritten::Whole
    } else {
      Unwritten::Kept
    };
    if !words.is_empty() && warn_unwritten(index, &words, then) && !whole {
      kept_inks.extend(check.lost.iter().map(|ink| (index, ink)));
    }
    if !check.excess.is_empty() {
      warn_excess(index, &check.excess, whole);
    }
    if check.pictures > 0 && !whole {
      warn_unwritten_pictures(index, check.pictures);
    }
  }
  // (the blocks calling a binding's list setter, whose entries its call queues as it is digested: `list_setter_runs`)
  let setters: BTreeSet<usize> = with_ledger(|ledger| {
    let blocks = ledger.entries().iter().filter_map(|entry| match entry {
      Entry::Author(block) if block.list_setter.is_some() => Some(block.index),
      _ => None,
    });
    blocks.collect()
  });
  // (each such block's setter calls the reading holds as one affiliation, by block: `list_setter_runs`)
  let all_runs: BTreeMap<usize, Vec<(usize, usize)>> = setters
    .iter()
    .map(|&source| (source, list_setter_runs(source)))
    .filter(|(_, runs)| !runs.is_empty())
    .collect();
  // (the coordination and separator checks, counted: `resolver::net` — not the marks of a block whose setter call is
  // written as it is, which request the entries the call queues and the reading holds none of: the insertion counts a
  // request no entry answers, as Perl's. A call the reading cut into its marked entries is checked as any block's)
  for (index, labels) in analysis
    .marks
    .iter()
    .filter(|(index, _)| !whole.contains(index) && !all_runs.contains_key(index))
  {
    warn_net(
      &s!("marks|{index}"),
      &s!(
        "a mark its author block prints on a name reaches no contact carrying its label, or a labelled contact no \
         name's mark reaches ({})",
        labels.join(" ")
      ),
    );
  }
  for (index, pairs) in analysis
    .merged
    .iter()
    .filter(|(index, _)| !whole.contains(index))
  {
    warn_net(
      &s!("merged|{index}"),
      &s!(
        "a separator its author block prints between names parts no creators ({})",
        pairs.join("; ")
      ),
    );
  }
  // (the queue: what the emitter takes, and what it leaves, in place; a taken call no recorded call is — a stand-in
  // binding's copy's, `ledger::records_now` — kept for the content check, `Ledger::unrecorded`)
  let (mut before, mut after, mut unprinted): (Vec<_>, Vec<_>, Vec<RawFrontmatter>) =
    Default::default();
  let mut seen = false;
  // (by fingerprint, `command_fingerprint`: each recorded command, in ledger order, with its reading's source)
  type Recorded = BTreeMap<u64, Vec<(Tokens, Option<usize>)>>;
  let mut recorded: Option<Recorded> = None;
  let mut unrecorded = Vec::new();
  // (each kept with the queued creators before it: the last one's the creator off writes it on)
  let mut unrecorded_kept: Vec<(Vec<String>, RawFrontmatter, usize)> = Vec::new();
  // (the queued creators, in queue order, each its reading's source: its block's, or its own call's)
  let mut queued_creators: Vec<Option<usize>> = Vec::new();
  let mut reading_words: Option<BTreeSet<String>> = None;
  // (the calls a frontmatter setter ran inside, which `recover_queued` may write as queued — none in most papers —, and
  // the attributes each was queued with, which it keeps)
  let setter_calls: Vec<Tokens> = with_ledger(|ledger| {
    let calls = ledger.entries().iter().filter_map(|entry| match entry {
      Entry::Api(call) if !call.queued.is_empty() && !call.inside => call.command.clone(),
      _ => None,
    });
    calls.collect()
  });
  let mut taken_attrs: Vec<(Tokens, TagAttrs)> = Vec::new();
  for entry in std::mem::take(commands) {
    let parent = annotated_parent(&entry.2);
    if entry.0 == "ltx:rdf" && parent == "ltx:creator" {
      unprinted.push(entry);
    } else if creator_call(&entry.0, &parent) && !wordless_calls.contains(&entry.2) {
      seen = true;
      if setter_calls.contains(&entry.2) {
        taken_attrs.push((entry.2.clone(), entry.1.clone()));
      }
      // (each recorded call's command, in ledger order, with its reading's source — a call inside a block its block's
      // (`after_block`, none while unset), else its own —, read once per flush, not once per queued creator)
      let recorded = recorded.get_or_insert_with(|| {
        with_ledger(|ledger| {
          let mut recorded: Recorded = BTreeMap::new();
          for entry in ledger.entries() {
            if let Entry::Api(call) = entry
              && let Some(command) = &call.command
            {
              let source = if call.inside {
                call.after_block
              } else {
                Some(call.index)
              };
              recorded
                .entry(command_fingerprint(command))
                .or_default()
                .push((command.clone(), source));
            }
          }
          recorded
        })
      });
      let calls = recorded.get(&command_fingerprint(&entry.2));
      if entry.0 == "ltx:creator" && parent.is_empty() {
        // (the first recorded call of its command that has a source)
        queued_creators.push(calls.and_then(|calls| {
          calls
            .iter()
            .find_map(|(command, source)| (*command == entry.2).then_some(*source).flatten())
        }));
      }
      if !calls.is_some_and(|calls| calls.iter().any(|(command, _)| *command == entry.2)) {
        let text = content_text(&queued_affiliation_text(&last_group(&entry.2)));
        // (one printing a word the reading writes nowhere is written as queued, as the old driver wrote it — the newest
        // creator's —, never taken to be lost: a binding's `\affiliation`, `\@add@to@frontmatter{ltx:creator}`
        // of a constructor, 1810.10099, 2402.10676 (brief CL9, C4); counted)
        let reading = reading_words.get_or_insert_with(|| words_written(resolved));
        let unwritten: Vec<String> = plain_words(&text)
          .filter(|word| !reading.contains(word))
          .collect();
        // (its text the content check's either way: written, it counts it printed once)
        unrecorded.push(text);
        if !unwritten.is_empty() {
          unrecorded_kept.push((unwritten, entry, queued_creators.len()));
        }
      }
    } else if seen {
      after.push(entry);
    } else {
      before.push(entry);
    }
  }
  if !unrecorded.is_empty() {
    with_ledger(|ledger| ledger.unrecorded.extend(unrecorded));
  }
  // (an unrecorded call a queued creator follows is the last creator's before it, as off digests the queue: written after
  // that creator's source's last creator of this flush, `mid_queue`; the rest after the items, in queue order — review
  // revCL9b finding 2)
  let mut mid_queue: Vec<(usize, RawFrontmatter)> = Vec::new();
  let mut at_end: Vec<RawFrontmatter> = Vec::new();
  for (words, entry, creators_before) in unrecorded_kept {
    let once = s!("unrecorded|{}", words.join(" "));
    if lookup_mapping(EMITTED_ITEMS, &once).is_none() {
      assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
      Warn!(
        "unexpected",
        "frontmatter",
        s!(
          "The frontmatter emitter's reading holds no place for words a queued creator call prints that no call recorded ({}); the call is written as queued, the queue digested as Perl's",
          words.join(" ")
        )
      );
    }
    match queued_creators.get(..creators_before).and_then(<[_]>::last) {
      Some(&Some(source)) if creators_before < queued_creators.len() => {
        mid_queue.push((source, entry))
      },
      _ => at_end.push(entry),
    }
  }
  // (the creators: each its Perl label, `author:N`, new or emitted at an earlier flush: as `num_<tag>` carries a flush's counts.
  // A block written whole is one creator, its first name's, which its other names' items go to)
  let mut owners: Vec<String> = Vec::with_capacity(resolved.creators.len());
  let mut fresh: Vec<usize> = Vec::new();
  let mut role_counts: BTreeMap<String, i64> = BTreeMap::new();
  let mut first_of: BTreeMap<usize, usize> = BTreeMap::new();
  let mut rep: Vec<usize> = (0..resolved.creators.len()).collect();
  // (a block written as Perl's `\lx@add@authors` writes it: each name the reading read the Perl label of the creator whose
  // names hold it, `author:N` after its first's (`perl_piece_of`, matched by name, not by count: review revCR67 S4), which
  // the items the reading gave it address — a revtex `\affiliation` under `\author{Ann\footremember{…}{…} and Bob}` both
  // names'; a name no later creator holds the first's, as a block written whole)
  let pieces_of: BTreeMap<usize, Vec<Vec<String>>> = split
    .iter()
    .filter_map(|&source| perl_block_pieces(source).map(|pieces| (source, pieces)))
    .collect();
  let mut piece_at: BTreeMap<usize, usize> = BTreeMap::new();
  for (i, c) in resolved.creators.iter().enumerate() {
    if whole.contains(&c.source) {
      if let Some(&first) = first_of.get(&c.source) {
        let from = piece_at.get(&c.source).copied().unwrap_or(0);
        if let Some(k) = pieces_of
          .get(&c.source)
          .and_then(|pieces| perl_piece_of(&c.name, pieces, from.max(1)))
          && let Some((role, n)) = owners[first].rsplit_once(':')
          && let Ok(n) = n.parse::<usize>()
        {
          piece_at.insert(c.source, k);
          owners.push(s!("{role}:{}", n + k));
          continue;
        }
        rep[i] = first;
        owners.push(owners[first].clone());
        continue;
      }
      first_of.insert(c.source, i);
    }
    let id = if whole.contains(&c.source) {
      s!("{}#whole", c.source)
    } else {
      s!("{}#{}#{i}", c.source, norm(&c.name))
    };
    owners.push(match lookup_mapping(EMITTED_CREATORS, &id) {
      Some(owner) => owner.to_string(),
      None => {
        let role = creator_role(c);
        let n = role_counts
          .entry(role.clone())
          .or_insert_with(|| lookup_mapping_int("num_ltx:creator", &role));
        *n += 1;
        let owner = s!("{role}:{n}");
        // (a block written as Perl's `\lx@add@authors` writes it makes its creators: the labels of those after it)
        if let Some(pieces) = pieces_of.get(&c.source) {
          *n += i64::try_from(pieces.len()).unwrap_or(1) - 1;
        }
        assign_mapping(EMITTED_CREATORS, &id, Some(Stored::String(pin(&owner))));
        fresh.push(i);
        owner
      },
    });
  }
  // (the blocks' names, block by block)
  let mut by_block: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
  for &i in &fresh {
    by_block
      .entry(resolved.creators[i].source)
      .or_default()
      .push(i);
  }
  by_block.retain(|source, _| {
    !whole.contains(source)
      && with_ledger(|ledger| matches!(ledger.entries().get(*source), Some(Entry::Author(_))))
  });
  // (each written block's list setter calls the reading holds as one affiliation (`list_setter_runs`): their entries the
  // call's, none of the reading's items. A call the reading cut into the entries its marks label is the reading's,
  // 2502.07804's `\institute{${}^1$…\\ ${}^2$…}`, its block's marks as any block's)
  let setter_runs: BTreeMap<usize, Vec<(usize, usize)>> = all_runs
    .iter()
    .filter(|(source, _)| by_block.contains_key(source))
    .map(|(&source, runs)| (source, runs.clone()))
    .collect();
  // (the call written: the flush's last, whose clear (`\lx@clear@frontmatter{ltx:contact}[role=affiliation]`) replaces
  // every list queued before it — an earlier call of the block, a document's `\institute` before the block — as the binding's
  // call does outside a flush and as pdflatex prints the last list; digested inside the flush, its clear meets an empty
  // queue, so what it replaces leaves the reading here (`replaced_by_setter`), not written to be numbered before its list)
  let written_run: Option<(usize, (usize, usize))> = setter_runs
    .iter()
    .flat_map(|(&source, runs)| runs.iter().map(move |&run| (source, run)))
    .max();
  let replaced: BTreeSet<usize> =
    written_run.map_or_else(BTreeSet::new, |(block, _)| replaced_by_setter(block));
  // (and what the content check counts no word of: the calls replaced, the setter calls not written)
  if written_run.is_some() {
    let runs = setter_runs.iter().flat_map(|(&source, runs)| {
      runs
        .iter()
        .filter(move |&&run| Some((source, run)) != written_run)
        .filter_map(move |&(s, t)| {
          Some((
            source,
            Some((u16::try_from(s).ok()?, u16::try_from(t).ok()?)),
          ))
        })
    });
    let calls = replaced.iter().map(|&index| (index, None));
    let gone: Vec<(usize, Option<(u16, u16)>)> = calls.chain(runs).collect();
    with_ledger(|ledger| ledger.replaced.extend(gone));
  }
  let keeps_marks: BTreeMap<usize, bool> = by_block
    .keys()
    .map(|&source| (source, per_author_marks(source)))
    .collect();
  let keeps = |source: usize| keeps_marks.get(&source).copied().unwrap_or(false);
  let mut names: BTreeMap<usize, (Option<Vec<Token>>, Vec<Token>)> = BTreeMap::new();
  // (the runs each name written from its tokens is taken from, its marks written past it too: what it prints, [`NameMarks::marks_in`])
  let mut name_runs: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
  let mut block_runs = BlockNameRuns::new();
  // (the footnote counter's steps of the notes written apart, on the creator where each prints: `note_steps`)
  let mut steps = Steps::new();
  let mut on_names: BTreeSet<(usize, (u16, u16))> = BTreeSet::new();
  for (&source, members) in &by_block {
    let spelled: Vec<String> = members
      .iter()
      .map(|&i| resolved.creators[i].name.clone())
      .collect();
    // (as the comparison took them, where it asked the same: `Analysis::taken`)
    let taken = analysis.taken.get(&source).filter(|(asked, marks, ..)| {
      *asked == spelled
        && *marks == keeps(source)
        && analysis.reading.mark_ledgers.get(&source) == resolved.mark_ledgers.get(&source)
    });
    let tokens = match taken {
      Some((_, _, written, on)) => {
        on_names.extend(on.iter().copied());
        written.clone()
      },
      None => block_names(source, resolved, &spelled, keeps(source), &mut on_names),
    };
    // (two names written from runs that overlap each print the other's ink: a macro printing both, `\author{\small
    // \myauthors \\ …}` with `\newcommand{\myauthors}{Xing Shi Cai, Luc Devroye}` under scrartcl, each creator written as the
    // macro, a name of two people twice (2 × merged_creators, 1602.03850; cond-mat9310042). Each is its text, counted — where
    // the shared run prints a note or a footnote mark, the block is written whole instead, `names_overlap`)
    let overlapping = overlapping_names(&tokens);
    let mut runs: Vec<(usize, (usize, usize))> = Vec::new();
    let mut stepped: BTreeSet<usize> = BTreeSet::new();
    for (k, (&i, (name, cites, run, apart, in_name))) in members.iter().zip(tokens).enumerate() {
      if let Some(run) = run {
        runs.push((i, run));
        block_runs.entry(source).or_default().push(run);
      }
      stepped.extend(in_name);
      let name = name.filter(|_| !overlapping.contains(&k));
      if name.is_some() {
        name_runs.insert(i, run.into_iter().chain(apart).collect());
      }
      names.insert(i, (name, cites));
    }
    if let Some(&first) = members.first() {
      let drops = drop_steps.remove(&source).unwrap_or_default();
      steps.extend(note_steps(source, &runs, &stepped, first, &drops));
    }
  }
  let without_setters;
  let resolved = if setter_runs.is_empty() {
    resolved
  } else {
    without_setters = without_list_setters(resolved, &setter_runs, &replaced);
    &without_setters
  };
  let mut kept: Vec<RawFrontmatter> = Vec::new();
  let (mut items, separate) = items_to_emit(resolved, &owners, &on_names, &mut kept);
  // (a block written whole prints its own items; its names' others are its creator's)
  items.retain(|item| !item.assoc.source.is_some_and(|(at, _)| whole.contains(&at)));
  for item in &mut items {
    let mut seen_owners = BTreeSet::new();
    item.owners = item
      .owners
      .iter()
      .map(|owner| match owner {
        Owner::Creator(i) => Owner::Creator(rep[*i]),
        Owner::Block => Owner::Block,
      })
      .filter(|owner| seen_owners.insert(*owner))
      .collect();
  }
  // (an item a printed mark labels, of a block a decline writes as Perl splits it: the creators whose pieces print its
  // mark, never the one the reading's names gave it — which read no request of that mark, review revS5CR7b B1:
  // cicp's `Lixiu Dong\affil{1}, …` under `\address{\affilnum{1}…\\\affilnum{2}…\\\affilnum{3}…}`, 2004.03371,
  // 2410.22720, 1510.04579 —; the block's own creator where none does)
  for (&source, pieces) in &pieces_of {
    let Some(&first) = first_of.get(&source) else {
      continue;
    };
    let Some((role, n)) = owners[first]
      .rsplit_once(':')
      .and_then(|(role, n)| Some((role.to_string(), n.parse::<usize>().ok()?)))
    else {
      continue;
    };
    let marks = piece_marks(source, pieces);
    for item in &mut items {
      let ours = |owner: &Owner| matches!(owner, Owner::Creator(i) if resolved.creators[*i].source == source);
      if !item.owners.iter().any(ours) {
        continue;
      }
      let Some(labels) = printed_mark_labels(item.assoc) else {
        continue;
      };
      item.owners.retain(|owner| !ours(owner));
      let printing: Vec<usize> = (0..marks.len())
        .filter(|&k| labels.iter().any(|label| marks[k].contains(label)))
        .collect();
      if printing.is_empty() {
        if !item.owners.contains(&Owner::Block) {
          item.owners.push(Owner::Block);
        }
        continue;
      }
      for k in printing {
        if k == 0 {
          item.owners.push(Owner::Creator(first));
        } else {
          item.labels.push(s!("{role}:{}", n + k));
        }
      }
    }
  }
  in_perl_order(&mut items);
  // (the labels: an item's own on every new owner; an owner made at an earlier flush holds its own copy under its Perl
  // `author:N`, its annotations long digested)
  // (by creator index, read once per owner of every item: no set lookup, no list per item)
  let mut is_fresh = vec![false; resolved.creators.len()];
  for &i in &fresh {
    is_fresh[i] = true;
  }
  let fresh_owner = |owner: &Owner| matches!(owner, Owner::Creator(i) if is_fresh[*i]);
  let mut annotations: Vec<Vec<String>> = vec![Vec::new(); resolved.creators.len()];
  // (the marks each name printed that its written name leaves out, each with the labels it requests and its glyph:
  // `left_marks`)
  let mut marks_left: Vec<Vec<(Vec<String>, String)>> = vec![Vec::new(); resolved.creators.len()];
  let mut calls: Vec<(String, &Item)> = Vec::new();
  let mut block_pubnotes: Vec<Vec<Token>> = Vec::new();
  for (n, item) in items.iter().enumerate() {
    if let Some(note) = block_pubnote(item) {
      block_pubnotes.push(note);
      continue;
    }
    if item.owners.contains(&Owner::Block) {
      calls.push(("addresses:block".to_string(), item));
    }
    for label in &item.labels {
      calls.push((label.clone(), item));
    }
    for owner in &item.owners {
      if let Owner::Creator(i) = owner
        && !is_fresh[*i]
      {
        calls.push((owners[*i].clone(), item));
      }
    }
    if item.owners.iter().any(fresh_owner) {
      let label = s!("item:{}:{n}", lookup_int(FRONTMATTER_FLUSHES));
      for owner in item.owners.iter().filter(|owner| fresh_owner(owner)) {
        if let Owner::Creator(i) = owner {
          annotations[*i].push(label.clone());
        }
      }
      calls.push((label, item));
    }
  }
  // (a request no item answers stays a request, its mark left on the name: `left_marks`, `insert::settle_name_marks`)
  let answered: BTreeSet<String> = resolved
    .creators
    .iter()
    .flat_map(|c| c.affiliations.iter().chain(&c.contacts).chain(&c.notes))
    .chain(&resolved.block)
    .filter_map(|a| a.label.as_deref())
    .flat_map(|label| mark_labels(label.rsplit(':').next().unwrap_or(label)))
    // (a `\\footnotemark` stays printed on its name: no request)
    .chain(
      by_block
        .keys()
        .flat_map(|&source| marks_of(source, "footnotemark")),
    )
    .collect();
  // (a mark kept on a name prints itself; a `\\inst` among them only requests: 1602.07956)
  let inst_marks: BTreeMap<usize, Vec<String>> = keeps_marks
    .iter()
    .filter(|(_, keep)| **keep)
    .map(|(&source, _)| (source, marks_of(source, "inst")))
    .collect();
  let mut shown_labels: BTreeSet<String> = BTreeSet::new();
  let mut name_marks: BTreeMap<usize, NameMarks> = BTreeMap::new();
  for &i in fresh
    .iter()
    .filter(|&&i| !whole.contains(&resolved.creators[i].source))
  {
    let c = &resolved.creators[i];
    // (a name written as its text keeps no mark of its own: its requests show them, as they would unkept — 2509.08362)
    let keeps = keeps(c.source) && names.get(&i).is_some_and(|(name, _)| name.is_some());
    // (its own `\\inst`'s, of a block of several names: a `*` printed after Ann's `\\inst{1,2}` is no request of hers
    // where Bob's `\\inst{1*}` requests `*`, 2407.13764)
    let inst_marks = inst_marks.get(&c.source).map_or(&[][..], Vec::as_slice);
    let own_inst =
      |request: &String| inst_marks.contains(request) && c.class_requests().any(|q| q == request);
    // (a creator call's own labels, which its keys write, print nothing: `creator_keys`)
    let own = creator_call_of(c)
      .map(|call| call.labels())
      .unwrap_or_default();
    // (the labels it shows: the requests its written runs print, [`NAMES_SHOWN_LABELS`])
    let marks = keeps.then(|| {
      &*name_marks.entry(c.source).or_insert_with(|| {
        let members = by_block.get(&c.source).map_or(&[][..], Vec::as_slice);
        NameMarks::of(c.source, members, &name_runs)
      })
    });
    let printed = name_runs
      .get(&i)
      .zip(marks)
      .map(|(runs, marks)| marks.marks_in(runs))
      .unwrap_or_default();
    shown_labels.extend(
      c.requests()
        .filter(|request| !own.contains(request) && printed.contains(request))
        .flat_map(|request| clean_frontmatter_labels(request, "affiliation")),
    );
    // (a kept superscript printed after its name's runs and before the next name's, in no written run — past a gap or a
    // comma, `Ann Able\, $^{1}$ ,` — shows as an unkept one: 2209.05831, 2201.04171, 2609.18180, 2403.18314)
    let unwritten = OnceCell::new();
    let unprinted = |request: &String| {
      keeps
        && !printed.contains(request)
        && unwritten
          .get_or_init(|| marks.map_or_else(Vec::new, |marks| marks.unwritten_after(&name_runs, i)))
          .contains(request)
    };
    // (a label its binding prints as written after the name, authblk's `\author[1,*,§]`: one the binding found no line
    // explains requests the mark it prints, which `insert::settle_name_marks` shows on the name unless an entry answers
    // it — `Policy::labels_print`, `policy::declare_unexplained_name_labels`; 2606.00446, 2606.17809)
    let labels_print = with_ledger(|ledger| match ledger.entries().get(c.source) {
      Some(Entry::Author(block)) => policy::policy_for(&block.binding, block.hook).labels_print,
      _ => false,
    });
    for mark in c.marks.iter().filter(|mark| mark.requests()) {
      let request = &mark.label;
      if labels_print
        && mark.by == MarkBy::Class
        && let Some(glyph) = policy::unexplained_name_label(request)
      {
        annotations[i].extend(clean_frontmatter_labels(&glyph, "affiliation"));
        continue;
      }
      if (keeps && !own_inst(request) && !unprinted(request)) || own.contains(request) {
        continue;
      }
      // (a key's value is tokenized: a request spelled with a command, `\author[a,b\thanks{…}]`'s, 2207.11842, is no label)
      if !answered.contains(request) && !no_label(request) {
        let labels = clean_frontmatter_labels(request, "affiliation");
        // (its mark, left where the name printed it — not an `\inst` the name's own tokens request, which leaves its own)
        if !own_inst(request) {
          left_mark(&mut marks_left[i], mark, &labels);
        }
        annotations[i].extend(labels);
      }
    }
  }
  if !shown_labels.is_empty() {
    DebugFeature!(
      "frontmatter",
      "FRONT the names show the labels {shown_labels:?}"
    );
    let shown: Vec<&str> = shown_labels.iter().map(String::as_str).collect();
    assign_value(
      NAMES_SHOWN_LABELS,
      Stored::String(pin(shown.join("\u{1}"))),
      Some(Scope::Global),
    );
  }
  // (the emission)
  let mut per_source: BTreeMap<usize, usize> = BTreeMap::new();
  for c in &resolved.creators {
    *per_source.entry(c.source).or_default() += 1;
  }
  let mut out = before;
  let entry =
    |tag: &str, tokens: Vec<Token>| (tag.to_string(), TagAttrs::default(), Tokens::new(tokens));
  let mut keyed: BTreeSet<usize> = BTreeSet::new();
  let decls = declarations(&by_block, &name_runs, &names, &steps, &mut keyed);
  if !decls.is_empty() {
    out.push(entry("ltx:emit", decls));
  }
  // (where each source's last creator of this flush ends in `out`, for `mid_queue`)
  let mut creator_end: BTreeMap<usize, usize> = BTreeMap::new();
  // (the creator calls cut at their own `\and`s, by source: `creator_call_cut`)
  let mut call_cuts: BTreeMap<usize, Option<Vec<Tokens>>> = BTreeMap::new();
  for &i in &fresh {
    let c = &resolved.creators[i];
    // (its cell's `\thefootnote`, which a declaration run ahead of the names set: [`declarations`])
    if keyed.contains(&i) {
      let key = s!("{}:{i}", lookup_int(FRONTMATTER_FLUSHES));
      out.push(entry(
        "ltx:emit",
        cs_group(TITLE_CELL_ENTER, &[&internal(&key)]),
      ));
    }
    creator_end.insert(c.source, out.len() + 1);
    let mut keys = annotations_key(&annotations[i].join(","));
    // (kept whole on purpose, as a tabular block is: no merge to flag beside its Warning, `flag_merged_creators`)
    let written = || {
      if split.contains(&c.source) {
        // (the creator the reading's corresponding author maps to: the first, or a name its piece holds)
        let corresponding = resolved.creators.iter().enumerate().find_map(|(j, other)| {
          (other.source == c.source && other.corresponding && (j == i || rep[j] == j))
            .then(|| piece_number(&owners[j]).zip(piece_number(&owners[i])))
            .flatten()
            .map(|(at, first)| at.saturating_sub(first))
        });
        perl_block(c.source, KEPT_WHOLE, &keys, corresponding)
      } else {
        whole_block(c.source, KEPT_WHOLE, &keys)
      }
    };
    if whole.contains(&c.source)
      && let Some(tokens) = written()
    {
      let tokens = tokens?;
      out.push(entry("ltx:creator", tokens.unlist()));
      continue;
    }
    // (a block kept whole is no one creator: none of its names is the corresponding author's)
    keys.extend(corresponding_key(c));
    // (the call, where it is this creator alone)
    let sole = per_source.get(&c.source) == Some(&1);
    // (or its piece, where the reading cut the call at its own `\and`s, one creator each: `creator_call_cut`)
    let piece = if !by_block.contains_key(&c.source) && !sole {
      if let std::collections::btree_map::Entry::Vacant(slot) = call_cuts.entry(c.source) {
        slot.insert(match api_call(c.source) {
          Some(call) => creator_call_cut(&call)?,
          None => None,
        });
      }
      let k = resolved.creators[..i]
        .iter()
        .filter(|other| other.source == c.source)
        .count();
      call_cuts
        .get(&c.source)
        .and_then(Option::as_ref)
        .filter(|pieces| Some(&pieces.len()) == per_source.get(&c.source))
        .and_then(|pieces| pieces.get(k).cloned())
    } else {
      None
    };
    let call = (!by_block.contains_key(&c.source) && sole)
      .then(|| api_call(c.source).and_then(|call| call.command))
      .flatten()
      .or(piece)
      .and_then(|command| {
        let mut add = keys.clone();
        add.push(T_OTHER!(","));
        rekeyed(&command, &add, false, true, true)
      });
    let tokens = call.unwrap_or_else(|| {
      let (name, cites) = names.remove(&i).unwrap_or_default();
      let name = name.unwrap_or_else(|| {
        let mut name = by_text(
          Some(&s!("a name its events don't spell [{}]", c.rule)),
          &c.name,
        );
        name.extend(cites);
        name
      });
      let item = cs_group(NAME_ITEM, &[&name]);
      let step = |after: bool| {
        steps
          .get(&(i, after))
          .into_iter()
          .flatten()
          .flat_map(|(_, tokens)| tokens.iter().copied())
      };
      let mut content: Vec<Token> = step(false).collect();
      // (a lead-in line printed before the name, its `before` as the PDF prints it between the names: `RCreator::printed_before`)
      if let Some(lead) = &c.printed_before {
        let lead: Vec<Token> = ExplodeText!(&s!(" {lead} ")).into_iter().collect();
        content.extend(cs_group("\\lx@author@printed@before", &[&lead]));
      }
      let mut name = cs_group("\\lx@author@withinst", &[&item]);
      name.extend(left_marks(&marks_left[i]));
      content.extend(cs_group("\\lx@personname", &[&name]));
      content.extend(step(true));
      let mut head = vec![add_now()];
      head.extend(cs_group_args(&["ltx:creator"]));
      let mut keys = creator_keys(c, &annotations[i]);
      keys.extend(corresponding_key(c));
      with_key_tokens(head, keys, &content)
    });
    out.push(entry("ltx:creator", tokens.unlist()));
  }
  // (the block's own creator goes below this flush's names, where an item or a kept ink is the block's: `block_creator`)
  let block_at = out.len();
  let of_the_block = calls.iter().any(|(label, _)| label == "addresses:block")
    || kept_inks.iter().any(|(_, ink)| ink.owner.is_none());
  // (an unprinted contact, where its call stands among the items: its author's, the last creator before it. Its call's place
  // in the ledger: `UnprintedCall::at`, of this flush's last ones)
  let unprinted_at: Vec<usize> = with_ledger(|ledger| {
    let at: Vec<usize> = ledger.unprinted.iter().map(|call| call.at).collect();
    at[at.len().saturating_sub(unprinted.len())..].to_vec()
  });
  let mut unprinted = unprinted_at.into_iter().zip(unprinted).peekable();
  let rdf_entry = |at: usize, rdf: RawFrontmatter| {
    let owner = resolved
      .creators
      .iter()
      .rposition(|c| c.source < at)
      .map(|last| &owners[last]);
    let keyed = owner.and_then(|owner| {
      rekeyed(
        &rdf.2,
        &key_tokens(&s!("label={{{owner}}}")),
        true,
        false,
        true,
      )
    });
    (rdf.0, rdf.1, keyed.unwrap_or(rdf.2))
  };
  let mut memo = CallCuts::default();
  // (the calls written whole, and the ones kept as they are)
  let mut written = wordless.clone();
  let base = lookup_int(QUEUE_ORDINAL_COUNTER);
  // (each item call's source, role, label and entry, where `recover_queued` puts a call back: only when one may be)
  let mut item_calls: Vec<ItemCall> = Vec::new();
  for (label, item) in calls {
    while let Some((at, rdf)) =
      unprinted.next_if(|(at, _)| item.assoc.source.is_some_and(|(index, _)| *at <= index))
    {
      out.push(rdf_entry(at, rdf));
    }
    if let Some(entry) = labelled_entry(&label, item.assoc) {
      with_ledger(|ledger| ledger.labelled.push(entry));
    }
    let requested = if item.key.0 == Kind::Note {
      requested_symbols(&item.owners, &resolved.creators)
    } else {
      Vec::new()
    };
    let tokens = item_call(
      &item.key,
      item.assoc,
      &label,
      &separate,
      &block_runs,
      &mut memo,
      &mut written,
      &analysis.cuts,
      &requested,
    )?;
    let tag = if item.key.0 == Kind::Note {
      "ltx:note"
    } else {
      "ltx:contact"
    };
    let mut placed = cs_group("\\lx@frontmatter@queued", &[&internal(
      &(base + item.place).to_string(),
    )]);
    // (an item of a block whose rehearsal ran a frontmatter setter names the block, so its digestion runs none the
    // recovery writes as queued: [`SETTERS_RECOVERED`])
    if let Some((source, _)) = item.assoc.source
      && block_ran_setters(source)
    {
      let mut named = cs_group("\\lx@frontmatter@setters@of", &[&internal(
        &source.to_string(),
      )]);
      named.append(&mut placed);
      placed = named;
    }
    placed.extend(tokens.unlist());
    let placed = entry(tag, placed);
    if !setter_calls.is_empty()
      && let Some((source, _)) = item.assoc.source
    {
      item_calls.push(ItemCall {
        source,
        role: item.assoc.role.clone(),
        label: label.clone(),
        command: placed.2.clone(),
      });
    }
    out.push(placed);
  }
  // (each list setter call after the items, as the whole block digests it after the names' own contacts (2502.07804's
  // ORCID links): its entries numbered in the count of the entries of their role before them, `labelseq`)
  if let Some((source, run)) = written_run
    && let Some(call) = list_setter_call(source, run)
  {
    out.push(entry("ltx:contact", call));
  }
  out.extend(unprinted.map(|(at, rdf)| rdf_entry(at, rdf)));
  // (the block's notes Perl prints as the document's: `block_pubnote`)
  out.extend(
    block_pubnotes
      .into_iter()
      .map(|note| entry("ltx:pubnote", note)),
  );
  // (an ink the reading holds no place for, as a note: of the author whose line it is, by the reading's own rule
  // (`LostInk::owner`: 2605.16481's Aiden Yiliu Li, 2110.03506's Kerianne L. Hobbs), else of the author block. Its tokens where
  // every word of it is lost; else its lost words' own text, its written addresses cut out (`LostInk::note_text`), in its
  // font, as the words written elsewhere stay there (`Correo electrónico: ann@a.org`, review revZ4br2; `POC: K. Hobbs
  // (kerianne.hobbs@us.af.mil)`, review revN1); a note no font holds says its markup is lost)
  for (index, ink) in kept_inks {
    let content = if ink.whole() {
      ink.span.and_then(|span| span_tokens_of(index, span))
    } else {
      None
    };
    let text = ink.note_text().to_string();
    let content = match (content, &ink.font) {
      (Some(tokens), _) => tokens.unlist(),
      (None, Some(font)) => in_its_font(Some(font.clone()), by_text(None, &text)).unlist(),
      (None, None) => by_text(Some("a note of ink the reading holds no place for"), &text),
    };
    let label = ink
      .owner
      .map_or_else(|| "addresses:block".to_string(), |one| owners[one].clone());
    let note = annotate_now(
      "ltx:note",
      &s!("role=note,label={{{label}}}"),
      &item_only(&content),
    );
    out.push(entry("ltx:note", note.unlist()));
  }
  // (a call written, at this flush or an earlier one, is never counted lost at a later one: its fact over the flushes, its
  // `lost|<index>` false, 2303.02975)
  for index in &written {
    let once = s!("lost|{index}");
    if lookup_mapping(EMITTED_ITEMS, &once).is_none() {
      assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(false)));
    }
  }
  // (a call whose printed words the reading holds no place for, and of which it writes nothing, is written as the old driver
  // wrote it — its queued command, below the items, the newest creator's as the old driver's queue digested it — never a
  // silent loss: iopart's `\ead{jborkowska astro.uni.torun.pl}`, whose text holds no address, 2112.14174 (brief CL7, C6). One
  // the reading writes part of keeps its reading, the rest counted (1802.00231, 2609.24170: brief CL9b keeps the reading,
  // never declining a block for it — hep-ex0609057, 2304.07772). Not a contact of a
  // class's address list of two or more calls printed apart from the names (`sequenced`): its owner is its place in the list,
  // which only the whole list digested in queue order gives — written below the items it named no creator, a nameless
  // creator invented (1901.02012, review revX2 finding 1) —, so its words stay counted lost. A list of one call is written
  // as queued, as off (iopart's single `\ead`, 2112.14174))
  let many_sequenced = with_ledger(|ledger| {
    ledger
      .entries()
      .iter()
      .filter(|e| matches!(e, Entry::Api(call) if !call.cleared && sequenced(call)))
      .count()
      > 1
  });
  for (&index, (words, excess)) in &analysis.calls {
    if !words.is_empty() {
      let untouched = !written.contains(&index)
        && !items
          .iter()
          .any(|item| item.assoc.source.is_some_and(|(at, _)| at == index));
      let queued = untouched
        .then(|| {
          with_ledger(|ledger| match ledger.entries().get(index) {
            Some(Entry::Api(call)) if !call.cleared && !(many_sequenced && sequenced(call)) => call
              .command
              .clone()
              .map(|command| (call.tag.clone(), command)),
            _ => None,
          })
        })
        .flatten();
      match queued {
        Some((tag, command)) if lookup_mapping(EMITTED_ITEMS, &s!("lost|{index}")).is_none() => {
          warn_unwritten(index, words, Unwritten::AsQueued);
          out.push((tag, TagAttrs::default(), command));
        },
        _ => {
          warn_unwritten(index, words, Unwritten::Lost);
        },
      }
    }
    if !excess.is_empty() {
      warn_excess(index, excess, false);
    }
  }
  out.extend(kept);
  // (each mid-queue call after its creator, in queue order; one whose creator this flush doesn't write, then the rest, after
  // the items, in queue order)
  let mut placed: BTreeMap<usize, Vec<RawFrontmatter>> = BTreeMap::new();
  for (source, call) in mid_queue {
    match creator_end.get(&source) {
      Some(&at) => placed.entry(at).or_default().push(call),
      None => out.push(call),
    }
  }
  out.extend(at_end);
  out.extend(after);
  if let Some(creator) = block_creator(of_the_block) {
    out.insert(block_at, entry("ltx:creator", creator.unlist()));
  }
  for (at, calls) in placed.into_iter().rev() {
    out.splice(at..at, calls);
  }
  // (a document's note's own `\\email` is the reading's item already: `api:note-spelled`, 0910.1640 — but in a note making a
  // creator, which no reading answers, each contact is the newest creator's as the note is digested, as Perl's:
  // 0807.4720's `\\thanks{… \\author{…}\\address{…}\\email{…}}`, `resolver::is_creator_call`)
  let makes_a_creator = |entry: &RawFrontmatter| {
    with_ledger(|ledger| {
      ledger.entries().iter().any(|e| {
        matches!(e, Entry::Api(call) if call.command.as_ref() == Some(&entry.2)
          && call.events.iter().any(is_creator_call))
      })
    })
  };
  for entry in out
    .iter_mut()
    .filter(|entry| entry.0 == "ltx:pubnote" && !makes_a_creator(entry))
  {
    entry.2 = Tokens::new(cs_group("\\lx@frontmatter@itemonly", &[entry
      .2
      .unlist_ref()]));
  }
  // (and what a frontmatter setter run inside a read block or a taken call queues: `recover_queued`)
  let taken = Taken {
    attrs:  &taken_attrs,
    items:  &item_calls,
    owners: &owners,
  };
  recover_queued(resolved, &whole, &mut out, &taken);
  *commands = out;
  assign_value(EMITTED, Stored::Int(generation), Some(Scope::Global));
  with_ledger(|ledger| ledger.emitted = true);
  Ok(true)
}

/// An item call the emitter wrote: its source (the ledger index of its block or call), its role, the label its owners
/// carry, and its entry in the flush's queue.
struct ItemCall {
  source:  usize,
  role:    String,
  label:   String,
  command: Tokens,
}

/// What [`recover_queued`] reads of the emitter's own entries: the attributes each taken call a setter ran inside was
/// queued with, the item calls written, and each creator's owner label (`author:N`).
struct Taken<'a> {
  attrs:  &'a [(Tokens, TagAttrs)],
  items:  &'a [ItemCall],
  owners: &'a [String],
}

/// The entries a frontmatter setter run inside an author block or an API call queues (`AuthorBlock::queued`,
/// `ApiCall::queued`: what its rehearsal noted, the frontmatter frozen), queued at the flush after the emitter's own, as the
/// old driver's digestion of the block or the call at the flush made them, so each is its own entry where the schema puts
/// it: `\date{$^1$ School of …}` inside `\author`, which LaTeX prints as the date (2503.02741, hep-th0304189; 1411.6693's,
/// its block nested in `\title` and read at a flush of its own, its setter's `@now` noted as such a command), and REVTeX
/// 3's `\pacs` inside an `\address`'s minipage (cond-mat9801109, cond-mat9906335, cond-mat9809277, cond-mat9909213), whose
/// emitted creators digest no setter (OXIDIZED_DESIGN_DIVERGENCES #985), nor do its items written from its tokens,
/// whose digestion writes no entry of these again ([`SETTERS_RECOVERED`]: a note's argument holding ejpecp's `\EMAIL`,
/// 1406.5876). A call whose run also digested an entry where it stands (`rehearsal::note_frozen_digest`: that
/// minipage's `\begin{abstract}`), which no queue holds, and of which the reading writes nothing, is written as queued,
/// as the old driver wrote it — its digestion at the flush runs every setter in it —, with the attributes it was queued
/// with, back at its ledger position among the item calls and labelled for its run's creators ([`run_labels`]), so its
/// contact is placed with theirs in queue order: unlabelled, the insertion put it in each creator before the items'
/// moved contacts, and an e-mail cut from the address before it landed after it (cond-mat9809277, review revCR2 finding
/// 1). Each once per conversion; not a block of no creator of this reading, one written whole (`whole`, whose digestion
/// runs the setter itself), a call the reading writes from (its written contact's digestion runs the setter: review
/// revCR2 finding 2), a call written as queued already (in `out`) or one a later clear removed. What no step writes —
/// an entry digested where it stands in a read block — is counted ([`warn_queued_lost`]).
fn recover_queued(
  resolved: &Resolved,
  whole: &BTreeSet<usize>,
  out: &mut Vec<RawFrontmatter>,
  taken: &Taken,
) {
  let read: BTreeSet<usize> = resolved.creators.iter().map(|c| c.source).collect();
  let written: BTreeSet<usize> = resolved
    .creators
    .iter()
    .flat_map(|c| c.affiliations.iter().chain(&c.contacts).chain(&c.notes))
    .chain(&resolved.block)
    .filter_map(|assoc| assoc.source.map(|(at, _)| at))
    .collect();
  // (each source: its index, its noted entries, and its command and role when it is a call)
  type Source = (usize, Vec<RawFrontmatter>, Option<(String, String, Tokens)>);
  let sources: Vec<Source> = with_ledger(|ledger| {
    // (a block of no name in the queue of a block read here — jheppub's `\author{\abstract{We define …} \keywords{defect
    // operator, …}}` after three named `\author[x]{…}`, which pdflatex prints as the abstract and the keywords, 1211.2861:
    // all lost with no Warning — runs its setters as a read block does, when no later block of its queue replaced it nor a
    // clear removed it: a replaced `\author` is never typeset, nor are the setters in it)
    let entries = ledger.entries();
    let epochs: BTreeSet<usize> = read
      .iter()
      .filter_map(|&at| match entries.get(at) {
        Some(Entry::Author(block)) => Some(block.epoch),
        _ => None,
      })
      .collect();
    let replaced = |block: &AuthorBlock| {
      entries[block.index + 1..].iter().any(|entry| {
        matches!(entry, Entry::Author(later) if later.epoch == block.epoch && later.replace)
      })
    };
    let nameless = |block: &AuthorBlock| {
      epochs.contains(&block.epoch)
        && !block.cleared
        && !replaced(block)
        && matches!(block.outcome, Outcome::Events { .. })
    };
    let sources = entries.iter().filter_map(|entry| match entry {
      Entry::Author(block)
        if !block.queued.is_empty()
          && (read.contains(&block.index) || nameless(block))
          && !whole.contains(&block.index) =>
      {
        Some((block.index, block.queued.clone(), None))
      },
      Entry::Api(call)
        if !call.queued.is_empty()
          && !call.inside
          && !call.cleared
          && !written.contains(&call.index)
          && call
            .command
            .as_ref()
            .is_none_or(|command| !out.iter().any(|entry| entry.2 == *command)) =>
      {
        let as_queued = call
          .command
          .clone()
          .map(|command| (call.tag.clone(), call.role.clone(), command));
        Some((call.index, call.queued.clone(), as_queued))
      },
      _ => None,
    });
    sources.collect()
  });
  // (each entry, after the `out` entry it follows: none at the end)
  let mut recovered: Vec<(Option<usize>, RawFrontmatter)> = Vec::new();
  // (an outer flush digests its queue around this one: a late block's, `\lx@frontmatter@late`)
  let outer_flushing = lookup_bool("lx_frontmatter_flushing");
  for (index, queued, as_queued) in sources {
    let once = s!("recovered|{index}");
    if lookup_mapping(EMITTED_ITEMS, &once).is_some() {
      continue;
    }
    assign_mapping(EMITTED_ITEMS, &once, Some(Stored::Bool(true)));
    let (digested, queued): (Vec<RawFrontmatter>, Vec<RawFrontmatter>) =
      queued.into_iter().partition(|entry| entry.2.is_empty());
    DebugFeature!(
      "frontmatter",
      "FRONT emit queues what a setter inside {index} queued: {}{}",
      queued
        .iter()
        .map(|entry| entry.0.as_str())
        .collect::<Vec<_>>()
        .join(" "),
      if digested.is_empty() {
        ""
      } else {
        " (and digested in place)"
      }
    );
    match as_queued {
      Some((tag, role, command)) if !digested.is_empty() => {
        let attrs = taken
          .attrs
          .iter()
          .find(|(queued, _)| *queued == command)
          .map(|(_, attrs)| attrs.clone())
          .unwrap_or_default();
        let labels = run_labels(index, &role, resolved, taken);
        // (one owner's label places it; a run of several, whose labels no one label joins, leaves it unlabelled, its
        // own `annotate=` placing it as the old driver's digestion did — a copy a label would digest its setters twice)
        let command = match labels.as_slice() {
          [label] => labelled(&command, label).unwrap_or(command),
          _ => command,
        };
        // (after the last item call of a source before it)
        let after = out.iter().rposition(|entry| {
          taken
            .items
            .iter()
            .any(|item| item.source < index && item.command == entry.2)
        });
        DebugFeature!(
          "frontmatter",
          "FRONT emit writes the call {index} as queued, label={}, after entry {after:?}",
          labels.join(",")
        );
        recovered.push((after, (tag, attrs, command)));
      },
      _ => {
        // (a date set in a block read while an outer flush digests its queue — `\title{…\author{…\date{One}}}` read at
        // `\maketitle`'s flush — is set as TeX typesets the block, after the queue's own: queued for the end of the
        // outermost flush, so a `\date{Two}` queued before it does not replace it; pdflatex prints "One", review revCR3b
        // finding 2, with a `\section` after `\maketitle` too, revCR4 finding 3. A date only: `\@maketitle` prints the
        // title before the author line, so a `\title` run in it changes nothing printed — `\title{A Title \author{Ann
        // Able \title{Inner}}}` prints "A Title", review revCR4b finding 1)
        let (deferred, queued): (Vec<RawFrontmatter>, Vec<RawFrontmatter>) = queued
          .into_iter()
          .partition(|entry| outer_flushing && entry.0 == "ltx:date");
        if !deferred.is_empty() {
          defer_to_flush_end(deferred);
        }
        recovered.extend(queued.into_iter().map(|entry| (None, entry)));
        let lost: Vec<String> = digested.into_iter().map(|entry| entry.0).collect();
        warn_queued_lost(&lost);
      },
    }
  }
  // (in order: the ones at the end, then each placed one from the last place back, so no place shifts)
  let (at_end, placed): (Vec<_>, Vec<_>) = recovered.into_iter().partition(|(at, _)| at.is_none());
  out.extend(at_end.into_iter().map(|(_, entry)| entry));
  let mut placed: Vec<(usize, usize, RawFrontmatter)> = placed
    .into_iter()
    .enumerate()
    .filter_map(|(n, (at, entry))| Some((at?, n, entry)))
    .collect();
  placed.sort_by_key(|(at, n, _)| std::cmp::Reverse((*at, *n)));
  for (at, _, entry) in placed {
    out.insert(at + 1, entry);
  }
}

/// Queues `entries` as they are for the end of the outermost flush, which digests them after its own queue
/// ([`DEFERRED_TO_FLUSH_END`], `place::digest_front_matter`): what a flush digests is off the queue before it digests,
/// so they come after the outer flush's remaining entries ([`recover_queued`]), and no `\section` closing the
/// frontmatter before a later flush loses them (review revCR4 finding 3).
fn defer_to_flush_end(entries: Vec<RawFrontmatter>) {
  if with_value(DEFERRED_TO_FLUSH_END, |v| {
    !matches!(v, Some(Stored::FrontmatterRaw(_)))
  }) {
    assign_value(
      DEFERRED_TO_FLUSH_END,
      Stored::FrontmatterRaw(Vec::new()),
      Some(Scope::Global),
    );
  }
  with_value_mut(DEFERRED_TO_FLUSH_END, |queue| {
    if let Some(&mut Stored::FrontmatterRaw(ref mut queue)) = queue {
      queue.extend(entries);
    }
  });
}

/// The labels the call at ledger index `index` of role `role`, written as queued, goes to: its run's creators, as the
/// insertion's `annotate=run` reaches them while the queue is digested — the owners of the item of its role written before
/// it when no author came between them (REVTeX 3's second `\address` after the first, the same authors'), else the
/// creators since the last item of its role. None before any creator. Only one is given as the call's label
/// ([`labelled`]); two or more leave it unlabelled, placed by its own `annotate=` as the old driver: joined as one
/// `label=`, the insertion's exact lookup never found it (an orphaned-annotation Warning, review revCR2b finding 1,
/// `revtex3_minipage_address_first_joins_run_labels.tex`).
fn run_labels(index: usize, role: &str, resolved: &Resolved, taken: &Taken) -> Vec<String> {
  let last_creator = resolved
    .creators
    .iter()
    .map(|c| c.source)
    .filter(|&source| source < index)
    .max();
  let last_same = taken
    .items
    .iter()
    .filter(|item| item.source < index && item.role == role)
    .map(|item| item.source)
    .max();
  let mut labels: Vec<String> = match (last_same, last_creator) {
    (Some(same), Some(creator)) if same > creator => taken
      .items
      .iter()
      .filter(|item| item.source == same && item.role == role)
      .map(|item| item.label.clone())
      .collect(),
    (_, Some(_)) => resolved
      .creators
      .iter()
      .zip(taken.owners)
      .filter(|(c, _)| c.source < index && last_same.is_none_or(|same| c.source > same))
      .map(|(_, owner)| owner.clone())
      .collect(),
    _ => Vec::new(),
  };
  let mut seen = BTreeSet::new();
  labels.retain(|label| seen.insert(label.clone()));
  labels
}

/// A queued call's tokens with `label={label}` first among its keys, which the insertion places it by, and its own routing
/// keys gone, as [`rekeyed`] drops them ([`routing_key`]: no second `label`, nor an `annotate` or `owner` beside it); none
/// where it has no key list.
fn labelled(command: &Tokens, label: &str) -> Option<Tokens> {
  let v = command.unlist_ref();
  let (Some(open), Some(close)) = key_list_bounds(v) else {
    return None;
  };
  let mut out: Vec<Token> = v[..=open].to_vec();
  out.extend(key_tokens(&s!("label={{{label}}}")));
  for (key, pair, _) in key_pairs(v, open, close) {
    if !key.is_empty() && !routing_key(&key, true, true) {
      out.push(T_OTHER!(","));
      out.extend_from_slice(pair);
    }
  }
  out.extend_from_slice(&v[close..]);
  Some(Tokens::new(out))
}

/// A command's fingerprint as its equality reads it, a space by its catcode (`Token::cycle_fingerprint`): equal commands
/// share it, so a lookup compares only the commands that do.
fn command_fingerprint(command: &Tokens) -> u64 {
  command.unlist_ref().iter().fold(0u64, |h, token| {
    (h.rotate_left(5) ^ token.cycle_fingerprint()).wrapping_mul(0x9E37_79B9_7F4A_7C15)
  })
}

/// The queue entries a flush digests as they stand (the emitter's rewrite done), each taken: the ledger call it is marked
/// `taken|<index>` before its digestion, so a later flush's emitter — the nested one of a block the entry's own digestion
/// calls late (`\\lx@frontmatter@late`) — writes none of its items again. memsait's `\\@opening` note, which the safety net
/// queues for a flush with no author block yet and whose digestion runs `\\title` and `\\author` (astro-ph9808358).
pub(in crate::base_utilities) fn take_digested(commands: &[RawFrontmatter]) {
  if rehearsal::rehearsing() {
    return;
  }
  if commands.is_empty() {
    return;
  }
  // (each call's command looked up among the queue's by its length, then its fingerprint, compared only where one shares
  // both, not with every queued entry: 2103.04797's ~1,000 creators, each ledger call against each; a call of no queued
  // length isn't read at all, 1901.01540's flush at each section)
  let lengths: BTreeSet<usize> = commands.iter().map(|entry| entry.2.len()).collect();
  let queued: BTreeMap<u64, Vec<&Tokens>> =
    commands.iter().fold(BTreeMap::new(), |mut queued, entry| {
      queued
        .entry(command_fingerprint(&entry.2))
        .or_default()
        .push(&entry.2);
      queued
    });
  let taken: Vec<usize> = with_ledger(|ledger| {
    let calls = ledger.entries().iter().filter_map(|entry| match entry {
      Entry::Api(call)
        if call.command.as_ref().is_some_and(|c| {
          lengths.contains(&c.len())
            && queued
              .get(&command_fingerprint(c))
              .is_some_and(|same| same.contains(&c))
        }) =>
      {
        Some(call.index)
      },
      _ => None,
    });
    calls.collect()
  });
  for index in taken {
    assign_mapping(
      EMITTED_ITEMS,
      &s!("taken|{index}"),
      Some(Stored::Bool(true)),
    );
  }
}

/// The author block's own creator, the first time a flush writes an item of the block (`label=addresses:block`: `of_the_block`):
/// Perl's one nameless creator below the names, holding only the block's contacts (OXIDIZED_DESIGN #159,
/// FIDELITY_CHARTER §4), into which `relocate_annotations`'s orphan procedure shares where it would promote a stub — a
/// block item still a sole author's, a named owner's, or no orphan where an author holds a copy under another label —
/// placing it below the last named author, or removing it where nothing reached it
/// (`\lx@add@frontmatter@now{ltx:creator}[role=author,annotations={addresses:block},_blockcreator=true]{}`; uncounted
/// among the names and no annotation's parent by place, [`BLOCK_CREATOR`]). One for the conversion: a later flush's block items find it — not one
/// `\lx@add@frontmatter@now` turns away as a supplement's ([`frontmatter_entry_sealed`]), which a later flush's block
/// items would not find. Witnesses 1012.4847, 1106.3045, 2402.19043, 2609.15094, 2009.10916.
fn block_creator(of_the_block: bool) -> Option<Tokens> {
  if !of_the_block
    || lookup_value(BLOCK_CREATOR_WRITTEN).is_some()
    || frontmatter_entry_sealed("ltx:creator", "author")
  {
    return None;
  }
  assign_value(
    BLOCK_CREATOR_WRITTEN,
    Stored::Bool(true),
    Some(Scope::Global),
  );
  let mut head = vec![add_now()];
  head.extend(cs_group_args(&["ltx:creator"]));
  Some(with_keys(
    head,
    &s!("role=author,annotations={{addresses:block}},{BLOCK_CREATOR}=true"),
    &[],
  ))
}

/// Whether the block at ledger index `source` keeps its marks printed on its names, as Perl's `\\lx@add@author` leaves them (a
/// name's marks are its content where no `\\lx@author@withsup` reads them): a name list a binding split, or a per-author class's
/// call whose lines answer none of them (`\\author[*]{… \\\\ $^1$DeepSeek-AI …}`, 2401.14196, is one that does) — any call adding to
/// the names before it: a binding's name list too, whose affiliations are calls of their own printing their marks (2410.01932).
fn per_author_marks(source: usize) -> bool {
  with_block(source, false, |block, events| {
    let marks = |first: bool| {
      events
        .iter()
        .filter(move |e| e.kind == EventKind::Mark && e.line_first == first)
    };
    let answers = marks(true).filter_map(|e| e.label.as_deref()).any(|label| {
      marks(false)
        .filter_map(|e| e.label.as_deref())
        .any(|names| mark_labels(names).iter().any(|name| name == label))
    });
    block.hook == "\\lx@add@author@split" || (!block.replace && !answers)
  })
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::base_utilities::frontmatter::observer::{ledger::TitleStamp, reset_fm_reading};

  /// A creator's labels are written back as plain characters: authblk's `\author[D. Kopta et al.]` keeps the label
  /// `affiliation:D._Kopta_et_al.` (`clean_label`, Perl Package.pm:510), whose `_` the digested `annotations=` value read
  /// as a subscript in text mode, an Error per underscore per creator under `=2` (1910.05766: 33). Its `_` is catcode
  /// other (batch NE2w B; no small document reaches it).
  #[test]
  fn a_creators_labels_are_plain_characters() {
    let key = annotations_key("item:1:2,affiliation:D._Kopta_et_al.");
    assert_eq!(
      Tokens::new(key.clone()).untex_string().as_ref(),
      "annotations={item:1:2,affiliation:D._Kopta_et_al.}"
    );
    // (three `_` of catcode other, none a subscript's, as `internal` makes it)
    let other = ExplodeText!("_");
    let subscript = internal("_");
    assert_eq!(key.iter().filter(|t| other.contains(t)).count(), 3);
    assert!(!key.iter().any(|t| subscript.contains(t)));
  }

  /// No reading outlives its conversion: the conversion's reset drops the ledger's reading and starts its count again, so a
  /// later conversion's first entries, counted from 0 as these were, read afresh (review revN1r3 5; the cortex worker resets the
  /// frontmatter per paper, never the engine). The count changes with the entries alone (`Ledger::entries_mut`).
  #[test]
  fn the_reset_drops_the_reading_and_its_count() {
    reset_fm_reading();
    with_ledger(|ledger| {
      ledger.push(Entry::Title(TitleStamp {
        index:  0,
        length: 1,
        range:  None,
      }));
      assert_eq!(ledger.generation(), 1);
      ledger.analysis = Some(Rc::new(Analysis {
        generation: ledger.generation(),
        reading:    Resolved::default(),
        resolved:   Resolved::default(),
        checks:     BTreeMap::new(),
        calls:      BTreeMap::new(),
        marks:      BTreeMap::new(),
        merged:     BTreeMap::new(),
        cuts:       Vec::new(),
        taken:      BTreeMap::new(),
      }));
    });
    reset_fm_reading();
    with_ledger(|ledger| {
      assert!(ledger.analysis.is_none());
      assert_eq!(ledger.generation(), 0);
    });
  }

  /// A queued call a flush digests as it stands is taken ([`take_digested`]): a later flush's emitter — the nested flush of a
  /// late block its digestion makes — writes none of its items again, and still writes a call no flush took. memsait's
  /// `\\@opening` note the safety net queues, digested at a flush with no author block, its `\\author` late (astro-ph9808358:
  /// 12 creators → 6). A unit guard: the paper's shape needs memsait's own readers of `\\@opening`, which no pdflatex-clean
  /// synthetic input reproduces.
  #[test]
  fn a_digested_queue_entry_is_never_written_again() {
    reset_fm_reading();
    let call = |index: usize, text: &'static str| {
      let command = TokenizeInternal!(text);
      Entry::Api(ApiCall {
        index,
        tag: "ltx:note".to_string(),
        role: "note".to_string(),
        epoch: 1,
        queue_position: index,
        after_block: None,
        inside: false,
        attrs: "role=note".to_string(),
        label: None,
        parent: "ltx:creator".to_string(),
        content: Tokens::new(Vec::new()),
        events: Vec::new(),
        inside_events: Box::default(),
        unread: None,
        rehearsed: true,
        queued: Vec::new(),
        cleared: false,
        errors: 0,
        command: Some(command),
      })
    };
    let (taken, kept) = (
      call(
        0,
        r"\lx@annotate@frontmatter@now{ltx:creator}{ltx:note}{Taken note}",
      ),
      call(
        1,
        r"\lx@annotate@frontmatter@now{ltx:creator}{ltx:note}{Kept note}",
      ),
    );
    let digested = match &taken {
      Entry::Api(call) => call.command.clone().unwrap(),
      _ => unreachable!(),
    };
    with_ledger(|ledger| {
      ledger.push(taken);
      ledger.push(kept);
    });
    take_digested(&[("ltx:note".to_string(), TagAttrs::default(), digested)]);
    let note = |index: usize, text: &str| Assoc {
      role:   "note".to_string(),
      text:   text.to_string(),
      label:  None,
      rule:   "test".to_string(),
      source: Some((index, None)),
      target: None,
    };
    let resolved = Resolved {
      block: vec![note(0, "Taken note"), note(1, "Kept note")],
      ..Resolved::default()
    };
    let (items, _) = items_to_emit(&resolved, &[], &BTreeSet::new(), &mut Vec::new());
    let texts: Vec<&str> = items.iter().map(|item| item.assoc.text.as_str()).collect();
    reset_fm_reading();
    assert_eq!(texts, ["Kept note"]);
  }
}
