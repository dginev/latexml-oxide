//! A bibliography entry's data, digested in bounds of its own: a `.bib` field ends where BibTeX ended it, whatever TeX
//! found open there (OXIDIZED_DESIGN_DIVERGENCES #1335).

use super::*;
use crate::Locator;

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
  /// The calls whose argument scan met the end of the innermost one's group, with the place ([`note_cut_bib_argument`]).
  static CUTS: RefCell<Vec<(Option<Token>, Locator)>> = const { RefCell::new(Vec::new()) };
}

/// Forgets the cut calls a conversion left behind (an unwind past [`digest_bib_field`]): `reset_conversion_state`.
pub(crate) fn reset_cut_bib_arguments() { CUTS.with_borrow_mut(Vec::clear); }

/// A macro in the `.bib` field being digested runs on an argument its group's `}` cut short: an Error of its body is
/// the broken field's (`{\a}`, `\csname\string#1\endcsname`: 2608.20753). Whether `call` is new at this place: one cut
/// there before goes round without end (mhchem's loop over `\ce${…}`: 2608.21316).
pub(crate) fn note_cut_bib_argument(call: Option<Token>, place: Locator) -> bool {
  CUTS.with_borrow_mut(|cuts| {
    let new = !cuts.contains(&(call, place));
    cuts.push((call, place));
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
  if !CUTS.replace(outer_cuts).is_empty() || open {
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

  #[test]
  fn reset_conversion_state_forgets_cut_bib_arguments() {
    assert!(note_cut_bib_argument(None, Locator::default()));
    assert!(!note_cut_bib_argument(None, Locator::default()));
    crate::reset_conversion_state();
    assert!(CUTS.with_borrow(Vec::is_empty));
    assert!(note_cut_bib_argument(None, Locator::default()));
    CUTS.take();
  }
}
