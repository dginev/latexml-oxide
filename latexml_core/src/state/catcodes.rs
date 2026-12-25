//! The state's catcode table, with the answers for the ASCII characters kept beside it.

use std::cell::Cell;

use super::{Stored, Table};
use crate::{common::arena, token::Catcode};

/// The catcode [`Table`] and, per ASCII character, the answer last read from it: the mouth asks for one per character.
/// [`Self::table_mut`], the only way to write the table, forgets the kept answers, so none outlives a change.
#[derive(Default)]
pub(super) struct CatcodeTable {
  table: Table,
  ascii: AsciiAnswers,
}

/// `None`: not read since the table was last writable; `Some(None)`: the table does not hold the character.
struct AsciiAnswers([Cell<Option<Option<Catcode>>>; 128]);

impl Default for AsciiAnswers {
  fn default() -> Self { AsciiAnswers([const { Cell::new(None) }; 128]) }
}

impl From<Table> for CatcodeTable {
  fn from(table: Table) -> Self { CatcodeTable { table, ..Self::default() } }
}

impl CatcodeTable {
  pub(super) fn table(&self) -> &Table { &self.table }

  pub(super) fn table_mut(&mut self) -> &mut Table {
    self.ascii = AsciiAnswers::default();
    &mut self.table
  }

  /// The catcode the table holds for `c`, if any.
  #[inline]
  pub(super) fn get(&self, c: char) -> Option<Catcode> {
    match self.ascii.0.get(c as usize).and_then(Cell::get) {
      Some(known) => {
        debug_assert_eq!(known, self.probe(c), "a stale catcode for {c:?}");
        known
      },
      None => self.read(c),
    }
  }

  #[inline(never)]
  fn read(&self, c: char) -> Option<Catcode> {
    let read = self.probe(c);
    if let Some(answer) = self.ascii.0.get(c as usize) {
      answer.set(Some(read));
    }
    read
  }

  fn probe(&self, c: char) -> Option<Catcode> {
    match self.table.get(&arena::pin_char(c))?.front() {
      Some(Stored::Catcode(cc)) => Some(*cc),
      _ => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::super::*;

  /// Each read keeps an answer; each write after it, however scoped or undone, is seen by the next read.
  #[test]
  fn a_kept_catcode_does_not_outlive_a_write() {
    let cc = || lookup_catcode('|');
    let set = |to, scope| assign_catcode('|', to, scope);
    set(Catcode::OTHER, Some(Scope::Global));
    assert_eq!(cc(), Some(Catcode::OTHER));
    push_frame();
    set(Catcode::ACTIVE, None);
    assert_eq!(cc(), Some(Catcode::ACTIVE), "a local assignment");
    set(Catcode::LETTER, None);
    assert_eq!(cc(), Some(Catcode::LETTER), "a second one in its group");
    pop_frame().expect("the group");
    assert_eq!(cc(), Some(Catcode::OTHER), "the group's end");
    push_frame();
    set(Catcode::ACTIVE, Some(Scope::Global));
    assert_eq!(cc(), Some(Catcode::ACTIVE));
    pop_frame().expect("the group");
    assert_eq!(cc(), Some(Catcode::ACTIVE), "a global one stays");

    let journal = begin_assignment_journal().expect("no journal open");
    set(Catcode::IGNORE, None);
    assert_eq!(cc(), Some(Catcode::IGNORE));
    assert!(journal.rollback());
    assert_eq!(cc(), Some(Catcode::ACTIVE), "a rollback");

    let scope = arena::pin("readfast scope");
    set(Catcode::COMMENT, Some(Scope::Named(scope)));
    assert_eq!(cc(), Some(Catcode::ACTIVE), "a named scope not active");
    push_frame();
    activate_scope(scope);
    assert_eq!(cc(), Some(Catcode::COMMENT), "active");
    deactivate_scope(scope);
    assert_eq!(cc(), Some(Catcode::ACTIVE), "and no more");
    pop_frame().expect("the group");
  }

  /// The standard and the style table answer for themselves, and a State put in place brings its own answers.
  #[test]
  fn each_state_keeps_its_own_answers() {
    assign_catcode('@', Catcode::ACTIVE, Some(Scope::Global));
    assert_eq!(lookup_catcode('@'), Some(Catcode::ACTIVE));
    use_sty_state();
    assert_eq!(lookup_catcode('@'), Some(Catcode::LETTER));
    use_main_state();
    assert_eq!(lookup_catcode('@'), Some(Catcode::ACTIVE));
    use_std_state();
    assert_eq!(lookup_catcode('@'), None);
    use_main_state();
    assert_eq!(lookup_catcode('@'), Some(Catcode::ACTIVE));
    set_state(State::default());
    assert_eq!(lookup_catcode('@'), None);
  }
}
