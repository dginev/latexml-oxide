//! The events a `\label` can name, each with a serial by which its element is found (`document::step_objects`): a
//! counter's step (Perl RefStepCounter), an id's (RefStepID, Package.pm:857-870), the begin of a float or note. The
//! latest one in scope is local, as LaTeX's `\@currentlabel` is (latex.ltx:14956-14967).

use std::cell::Cell;

use crate::{common::arena::SymStr, pin, state::*};

thread_local! {
  static SERIALS: Cell<i64> = const { Cell::new(0) };
}

/// The serial of the latest event in scope that is no counter step and no begin ([`note_event`]; local).
fn current_event_serial() -> SymStr { pin!("current_event_serial") }
/// The serial of the begin of the innermost object open ([`begin_object`]; local).
fn object_begin_serial() -> SymStr { pin!("object_begin_serial") }

fn next_serial() -> i64 {
  SERIALS.with(|serials| {
    serials.set(serials.get() + 1);
    serials.get()
  })
}

/// An event with a serial of its own, in scope now: an id's step, or a listing line's number made for its label.
pub fn note_event() -> i64 {
  let serial = next_serial();
  assign_value_sym(
    current_event_serial(),
    Stored::Int(serial),
    Some(Scope::Local),
  );
  serial
}

/// An object begins, in its own group: a float, a sub-float or a note, whose number is made in it (its caption's step;
/// a note's, which LaTeXML makes after the text) or never. Perl's `beforeFloat` and `afterFloat` are this pair
/// (latex_constructs.pool.ltxml:3373-3448); its whatsit's `refstep` is [`object_begun`].
pub fn begin_object() {
  assign_value_sym(
    object_begin_serial(),
    Stored::Int(next_serial()),
    Some(Scope::Local),
  );
}

/// The event `serial` stays in scope after the group it was made in ([`globalize_raw_refstep`](super::dialect)).
pub(super) fn globalize_event(serial: i64) {
  assign_value_sym(
    current_event_serial(),
    Stored::Int(serial),
    Some(Scope::Global),
  );
}

/// The serial of the begin of the innermost object open.
pub fn object_begun() -> Option<i64> { serial_in(object_begin_serial()) }

/// The serial of the latest event in scope: the greatest one, as serials only grow.
pub fn event_in_scope() -> Option<i64> {
  [
    current_event_serial(),
    object_begin_serial(),
    current_refstep_serial(),
  ]
  .into_iter()
  .filter_map(serial_in)
  .max()
}

fn serial_in(key: SymStr) -> Option<i64> {
  with_value_sym(key, |value| match value {
    Some(Stored::Int(serial)) => Some(*serial),
    _ => None,
  })
}

/// The serial of the counter step in scope ([`note_refstep`]; local).
fn current_refstep_serial() -> SymStr { pin!("current_refstep_serial") }
/// The serial of the latest counter step made ([`note_refstep`]; global).
fn latest_refstep_serial() -> SymStr { pin!("latest_refstep_serial") }

/// A counter has stepped: its serial, in scope (local, as LaTeX's `\@currentlabel` is, latex.ltx:14963) and the latest
/// one made (global). A `\label` whose scope's step is not the latest comes after a step a group has since undone
/// ([`label_follows_an_undone_step`]).
pub(super) fn note_refstep() -> i64 {
  let serial = next_serial();
  assign_value_sym(
    current_refstep_serial(),
    Stored::Int(serial),
    Some(Scope::Local),
  );
  assign_value_sym(
    latest_refstep_serial(),
    Stored::Int(serial),
    Some(Scope::Global),
  );
  serial
}

/// Whether a `\label` made now follows a counter step a group has since undone: LaTeX's `\label` names
/// `\@currentlabel` (latex.ltx:14963-14967), which reverts when the group of the step that set it closes, so a label
/// after `\end{equation}` inside a theorem names the theorem, not the equation (math0107195, "Theorem 5.3"). Such a
/// label never names the object that closed step numbered, however near it is (`Document::float_to_label_scoped`).
pub fn label_follows_an_undone_step() -> bool {
  serial_in(latest_refstep_serial()).is_some_and(|latest| refstep_in_scope() != Some(latest))
}

/// The serial of the counter step in scope, which a `\label` made now names (`\@currentlabel`, latex.ltx:14963): what
/// tells a step made inside a frontmatter item from one made before it (`\lx@set@frontmatter@label`).
pub fn refstep_in_scope() -> Option<i64> { serial_in(current_refstep_serial()) }

/// The latest counter step stays the one in scope although the group it was made in has closed: a wrapper group of
/// LaTeXML's own (caption's `\captionof` set in a float, caption_sty.rs `\@captionof@`) around a step LaTeX makes in
/// the current group (caption.sty:390-391 `\setcaptiontype*` then `\caption`), so a `\label` after it names the step's
/// object (2402.05535 `\captionof{figure}{…}\fi\label{…}`).
pub fn keep_latest_refstep_in_scope() {
  if let Some(latest) = serial_in(latest_refstep_serial()) {
    assign_value_sym(current_refstep_serial(), latest, Some(Scope::Local));
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// `\refstepcounter{a}{\refstepcounter{b}}\label{x}`: the label is under a's step again, and after an undone one.
  #[test]
  fn a_step_is_out_of_scope_after_its_group() {
    let outer = note_refstep();
    assert!(!label_follows_an_undone_step());
    push_frame();
    let inner = note_refstep();
    assert!(inner > outer);
    assert_eq!(refstep_in_scope(), Some(inner));
    pop_frame().unwrap();
    assert_eq!(refstep_in_scope(), Some(outer));
    assert!(label_follows_an_undone_step());
    keep_latest_refstep_in_scope();
    assert_eq!(refstep_in_scope(), Some(inner));
    assert_eq!(event_in_scope(), Some(inner));
  }

  /// `\refstepcounter{a}\begin{figure}\caption{}\end{figure}`: the float begins before its caption's step, an id's step
  /// changes no number, and after the float a's step is in scope again.
  #[test]
  fn a_float_begins_before_its_captions_step() {
    let own = note_refstep();
    push_frame();
    begin_object();
    let float = object_begun().unwrap();
    assert_eq!(event_in_scope(), Some(float));
    assert_eq!(refstep_in_scope(), Some(own));
    let caption = note_refstep();
    assert!(own < float && float < caption);
    push_frame();
    begin_object();
    assert_ne!(object_begun(), Some(float));
    pop_frame().unwrap();
    let id = note_event();
    assert_eq!(object_begun(), Some(float));
    assert_eq!(
      (event_in_scope(), refstep_in_scope()),
      (Some(id), Some(caption))
    );
    pop_frame().unwrap();
    assert_eq!(
      (event_in_scope(), refstep_in_scope()),
      (Some(own), Some(own))
    );
    assert_eq!(object_begun(), None);
  }
}
