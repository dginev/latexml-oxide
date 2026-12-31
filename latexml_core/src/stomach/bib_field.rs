//! A bibliography entry's data, digested in bounds of its own: a `.bib` field ends where BibTeX ended it, whatever TeX
//! found open there (OXIDIZED_DESIGN_DIVERGENCES #1335).

use super::*;
use crate::gullet::{InputMark, input_unread_since};

/// [`digest`] bibliography entry `key`'s data under the `.bib` field leniency ([`gullet::BIB_FIELD_DATA`],
/// OXIDIZED_DESIGN_DIVERGENCES #1335), bound in the current group and taken back after it — also when the data leaves a
/// group open (`\bibitem[{Sm\begingroup ith}(2000)]{a}`) — so the leniency ends with the data and no group is added.
pub fn digest_bib_field_data<T: Into<Tokens>>(key: &str, tokens: T) -> Result<Digested> {
  const DATA: &str = gullet::BIB_FIELD_DATA;
  let depth = get_frame_depth();
  let shadowed = is_value_bound(DATA, Some(0))
    .then(|| value_in_frame(DATA, 0))
    .flatten();
  assign_value(DATA, key.to_string(), Some(Scope::Local));
  let outer_cuts = CUTS.take();
  let digested = digest(tokens);
  CUTS.set(outer_cuts);
  // Unless the data closed the binding's group, it is `open` frames down: frames the data opened above it lose theirs.
  if let Some(open) = get_frame_depth().checked_sub(depth) {
    (0..open).for_each(|frame| unbind_value_in_frame(DATA, frame));
    match shadowed {
      Some(value) => bind_value_in_frame(DATA, open, value),
      None => unbind_value_in_frame(DATA, open),
    }
  }
  digested
}

/// Bound in a `{bib@entry}`: its values come with their `$` paired by count (latexml_engine bibtex.rs
/// `demote_unmatched_dollars`), so they are read by count here too, a lone `$` in a display ignored as in Perl.
pub const BIB_ENTRY: &str = "lx@bib@entry";

thread_local! {
  /// How many `.bib` fields are being digested ([`digest_bib_field`]).
  static FIELDS: Cell<usize> = const { Cell::new(0) };
  /// The argument scans the innermost field's or data's groups cut short ([`note_cut_bib_argument`]).
  static CUTS: RefCell<Cuts> = const { RefCell::new(Cuts::NONE) };
}

/// The cut calls of one field or data: how many, the first one's group depth, and those still running, each marked
/// behind the `}` that cut it.
#[derive(Default)]
struct Cuts {
  count: usize,
  depth: usize,
  open:  Vec<(Option<Token>, InputMark)>,
}
impl Cuts {
  const NONE: Self = Cuts {
    count: 0,
    depth: 0,
    open:  Vec::new(),
  };
}

/// How many calls one field or data may cut, and how many groups deeper than the first: a macro that puts back more than
/// it reads (`\def\X{{\'}abc\X}`) meets a new `}` every round, one that also eats the `}` a deeper one.
const MAX_CUTS: usize = 10_000;
const MAX_CUT_DEPTH: usize = 10;

/// Forgets the cut calls a conversion left behind (an unwind past [`digest_bib_field`]): `reset_conversion_state`.
pub(crate) fn reset_cut_bib_arguments() { CUTS.take(); }

/// A macro in the `.bib` field being digested runs on an argument its group's `}` cut short: an Error of its body is
/// the broken field's (`{\a}`, `\csname\string#1\endcsname`: 2608.20753). Whether the cut makes progress: `call`, cut
/// again while the input `behind` an earlier cut of it is unread, goes round without end (mhchem's `\ce${…}`: 2608.21316).
pub(crate) fn note_cut_bib_argument(call: Option<Token>, behind: InputMark) -> bool {
  CUTS.with_borrow_mut(|cuts| {
    if cuts.count == 0 {
      cuts.depth = get_frame_depth();
    }
    cuts.count += 1;
    cuts.open.retain(|(_, mark)| input_unread_since(mark));
    let new = cuts.count <= MAX_CUTS
      && get_frame_depth() <= cuts.depth + MAX_CUT_DEPTH
      && !cuts.open.iter().any(|(open, _)| *open == call);
    cuts.open.push((call, behind));
    new
  })
}

/// Whether a `.bib` field is being digested. An undefined name there is a Warning (`common::error::emit_record`), its
/// text kept: no build of the document reads the field (OXIDIZED_DESIGN_DIVERGENCES #1335). Borrow-safe.
pub fn digesting_bib_field() -> bool { FIELDS.get() > 0 }

struct FieldScope;
impl FieldScope {
  fn enter() -> Self {
    FIELDS.set(FIELDS.get() + 1);
    FieldScope
  }
}
impl Drop for FieldScope {
  fn drop(&mut self) { FIELDS.set(FIELDS.get() - 1); }
}

/// `source`, a `.bib` field's handler and its value, digested to its end and no further: the groups, math, environments
/// and conditionals the value leaves open are closed there with one Warning naming `field` (TeX's off_save, tex.web
/// §1064), its text kept. The Errors of a field broken so, or by a cut argument, are Warnings. An autoclose mouth is no
/// such bound: a body reads past its end (`Digested`).
pub fn digest_bib_field(source: Mouth, field: &str) -> Result<Vec<Digested>> {
  let depth = get_frame_depth();
  let align = mark_align_group_count();
  let conditionals = open_conditional_count();
  let mark = StomachMark::take();
  let _field = FieldScope::enter();
  let outer_cuts = CUTS.take();
  let hold = crate::util::logger::DiagnosticsHold::begin();
  let result = gullet::reading_from_mouth(source, || digest_next_body(None));
  let open = get_frame_depth() > depth || open_conditional_count() > conditionals;
  let unwound = pop_frames_to(depth);
  mark.restore();
  restore_align_group_count(align);
  if CUTS.replace(outer_cuts).count > 0 || open {
    hold.commit_errors_as_warnings();
  } else {
    hold.commit();
  }
  if open {
    let key = lookup_string(gullet::BIB_FIELD_DATA);
    Warn!(
      "expected",
      "}",
      s!(
        "The {field} field of bibliography entry '{key}' leaves a group, formula or conditional open; closed at its end"
      )
    );
  }
  let digested = result?;
  unwound?;
  Ok(digested)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::gullet::input_mark;

  /// The same call cut twice with nothing read between is one `}` met again; a cut once the input went on is a new one.
  #[test]
  fn reset_conversion_state_forgets_cut_bib_arguments() {
    let cut = || note_cut_bib_argument(None, input_mark());
    gullet::reading_from_mouth(Mouth::default(), || {
      gullet::unread(Tokens::new(vec![T_LETTER!("a"), T_LETTER!("b")]));
      assert!(cut());
      assert!(!cut());
      gullet::read_token()?;
      assert!(cut());
      Ok(())
    })
    .unwrap();
    crate::reset_conversion_state();
    assert!(CUTS.with_borrow(|cuts| cuts.count == 0 && cuts.open.is_empty()));
    assert!(cut());
    CUTS.take();
  }
}
