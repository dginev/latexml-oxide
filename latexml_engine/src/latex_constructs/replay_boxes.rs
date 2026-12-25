//! The boxes a replayed begin code or `\abstract` filled ([`super::replay_dropped_class_code`]). The kernel prints the
//! abstract, so a box the class keeps its own layout of it in goes back to what it held, wherever the code filled it:
//! imsart.sty:1813-1817's `\t@abstract`, filled one macro down (2208.07132). A setter's boxes are not looked at: one may
//! hold a masthead beside the title, which no one else prints (row SETTERBOXES).

use latexml_core::state::AssignmentJournalGuard;

use super::*;

thread_local! {
  /// What stands where the environment's body would, at the end of a replayed begin code ([`body_starts_here`]).
  static BODY_STARTS: RefCell<Option<Digested>> = const { RefCell::new(None) };
}

/// The empty box ending a replayed begin code: the register that holds it is the one the abstract would be set in.
pub(super) fn body_starts_here() -> Result<Vec<Digested>> {
  let here = Digested::from(Tbox::default());
  BODY_STARTS.set(Some(here.clone()));
  Ok(vec![here])
}

/// Forget the last replay's ([`super::reset_conversion_caches`]).
pub(super) fn reset() { BODY_STARTS.set(None); }

/// The boxes of a replay to put back, each with what it held before: those `\abstract{…}` filled, the one a begin code
/// left open for the abstract (`\setbox\t@abstract=\vbox\bgroup`; a masthead it closed stays), and those emptied into
/// them. Read from the replay's journal: a replay inside another one (a class command run on the cover,
/// `titlepage_class_run`) opens none, and only the boxes its own body fills go back (`filled_boxes`).
pub(super) fn refilled(
  journal: &AssignmentJournalGuard,
  begin_code: bool,
) -> Vec<(SymStr, Option<Stored>)> {
  let body = BODY_STARTS.take();
  let mut changed: Vec<(SymStr, Option<Stored>)> = journal
    .assigned(TableName::Value)
    .into_iter()
    .filter(|(key, before)| is_named_box(*key) && !same_box(now(*key).as_ref(), before.as_ref()))
    .collect();
  if changed.is_empty() {
    return changed;
  }
  let floats = float_boxes(journal);
  changed.retain(|(key, _)| !floats.contains(key));
  let filled: Vec<Digested> = changed
    .iter()
    .filter_map(|(key, _)| match now(*key) {
      Some(Stored::Digested(filled)) => Some(filled),
      _ => None,
    })
    .filter(|filled| !begin_code || body.as_ref().is_some_and(|body| holds(filled, body)))
    .collect();
  changed.retain(|(key, before)| match (now(*key), before) {
    (Some(Stored::Digested(now)), _) => filled.iter().any(|f| f.as_ptr() == now.as_ptr()),
    (None, Some(Stored::Digested(emptied))) => filled.iter().any(|f| holds(f, emptied)),
    _ => false,
  });
  changed
}

/// Whether `filled` holds the box `other`, whole or, `\unvbox`ed, a box of its contents.
fn holds(filled: &Digested, other: &Digested) -> bool {
  let mut parts = Vec::new();
  each_part(other, &mut |part| parts.push(part.as_ptr()));
  let mut held = false;
  each_part(filled, &mut |part| held |= parts.contains(&part.as_ptr()));
  held
}

/// `item` and every box in it.
fn each_part(item: &Digested, see: &mut dyn FnMut(&Digested)) {
  see(item);
  match item.data() {
    DigestedData::List(list) => list.borrow().boxes.iter().for_each(|d| each_part(d, see)),
    DigestedData::Whatsit(w) => {
      let w = w.borrow();
      w.get_args()
        .iter()
        .flatten()
        .for_each(|d| each_part(d, see));
      if let Ok(Some(body)) = w.get_body() {
        each_part(&body, see);
      }
    },
    _ => {},
  }
}

/// What the register holds, `None` when it is void.
fn now(key: SymStr) -> Option<Stored> { with_value_sym(key, |v| v.cloned()).filter(is_filled) }

fn is_filled(value: &Stored) -> bool { !matches!(value, Stored::None) }

fn same_box(now: Option<&Stored>, before: Option<&Stored>) -> bool {
  match (now, before.filter(|b| is_filled(b))) {
    (None, None) => true,
    (Some(Stored::Digested(a)), Some(Stored::Digested(b))) => a.as_ptr() == b.as_ptr(),
    _ => false,
  }
}

/// A box register's key, but for the scratch registers of plain.tex and latex.ltx (0-9, 255), which hold no store.
fn is_named_box(key: SymStr) -> bool {
  with(key, |name| {
    name
      .strip_prefix("box")
      .and_then(|n| n.parse::<u32>().ok())
      .is_some_and(|n| n > 9 && n != 255)
  })
}

/// The boxes LaTeX's floats are set in: `\@currbox`, and those free when the replay began (latex.ltx:17443 `\@next
/// \@currbox\@freelist`). A float the code began is no store of the abstract.
fn float_boxes(journal: &AssignmentJournalGuard) -> Vec<SymStr> {
  let freelist = T_CS!("\\@freelist");
  let key = meaning_key(&freelist);
  let before = journal
    .assigned(TableName::Meaning)
    .into_iter()
    .find(|(assigned, _)| *assigned == key)
    .map_or_else(|| lookup_meaning(&freelist), |(_, before)| before);
  let mut boxes = no_argument_body(before.as_ref()).unwrap_or_default();
  boxes.push(T_CS!("\\@currbox"));
  boxes
    .iter()
    .filter_map(|cs| match lookup_meaning(cs) {
      Some(Stored::Register(_)) => reading_from_mouth(Mouth::default(), || {
        unread(Tokens!(*cs));
        read_number()
      })
      .ok(),
      _ => None,
    })
    .map(|n| pin(s!("box{}", n.value_of())))
    .collect()
}
