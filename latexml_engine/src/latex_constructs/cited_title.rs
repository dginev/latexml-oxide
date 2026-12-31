//! The title in the text a class's `\maketitle` sets beside its title block (`\@maketitle`): a licence note or a
//! running notice that cites it (ismir.sty:194-213 `\permission`, 2208.08706; log_2022.sty `\@notice`, 2309.09045).
//! The block reads the fields empty, as the frontmatter prints them; the text beside it reads the title.

use std::cell::RefCell;

use latexml_core::util::logger::DeferredDiagnostics;

use super::{
  sect05::{TITLE_BLOCK_PRINTS_TITLE, fields_as_held},
  *,
};
use crate::frontmatter_stores::{parameterless_body, skip_optional_arguments};

/// The document's title without its notes ([`note_title`]).
const CITED_TITLE: &str = "lx_cited_title";
/// Whether the title block runs in the replay.
const IN_TITLE_BLOCK: &str = "lx_in_title_block";

/// The class's `\@maketitle` as the title block, and the title cited around it, where it prints the title. After
/// [`fields_as_held`], which takes out of `\@maketitle` the labels the frontmatter holds (ptptex.cls:115 "Subject
/// Index:", 1211.1378).
pub(super) fn title_block() -> String {
  let cited = if lookup_bool(TITLE_BLOCK_PRINTS_TITLE) {
    r"\let\@title\lx@cited@title"
  } else {
    ""
  };
  s!(
    r"\let\lx@own@maketitle\@maketitle\let\lx@own@thanks\thanks\let\lx@own@footnote\footnote\let\@maketitle\lx@title@block{cited}"
  )
}

/// What `\lx@title@block` deposits: `\@maketitle` as the deposit made alone runs it, its notes included
/// (`\let\footnote\thanks`, 1712.07561), a default the class's `\maketitle` just gave a store held too (an.cls:532).
/// They are the frontmatter's then, not the `\@thanks` the class prints next (iis.cls, 1304.7352).
fn block_deposit() -> String {
  s!(
    r"\let\lx@own@title\@title\let\lx@own@author\@author\let\lx@own@date\@date{}\let\thanks\lx@own@thanks\lx@own@maketitle\let\thanks\lx@replay@thanks\global\let\@thanks\@empty\let\@title\lx@own@title\let\@author\lx@own@author\let\@date\lx@own@date",
    fields_as_held()
  )
}

/// Runs the title block with `run`, given its tokens.
pub(super) fn in_title_block<T>(run: impl FnOnce(Tokens) -> Result<T>) -> Result<T> {
  let block = mouth::tokenize_internal(TeXString::assembled(block_deposit()));
  AssignValue!(IN_TITLE_BLOCK => true, Some(Scope::Global));
  let ran = run(block);
  AssignValue!(IN_TITLE_BLOCK => false, Some(Scope::Global));
  ran
}

/// `\lx@replay@thanks`, `\thanks` in the replay beside the title block: nothing. In the block, a copy the class's
/// `\maketitle` made of it (`\let\footnote\thanks`, SCIS2025.cls:190, 2309.07117) sets the note in place, as the copy a
/// class makes there does, whose `\let` the lock on `\footnote` refuses (qjmam.cls:160, 1712.07561).
pub(super) fn replay_thanks() -> Token {
  if lookup_bool(IN_TITLE_BLOCK) {
    T_CS!("\\lx@own@footnote")
  } else {
    T_CS!("\\@gobble")
  }
}

/// What the title block typeset where the replay ran it, with what it reported: the title page keeps both, the text
/// beside it or not.
pub(super) struct BlockRun {
  pub(super) boxes:  Vec<Digested>,
  pub(super) report: Option<DeferredDiagnostics>,
}

thread_local! {
  /// The block's run in the replay under way ([`note_block_run`]); none, and the replay never reached it.
  static BLOCK_RUN: RefCell<Option<BlockRun>> = const { RefCell::new(None) };
}

/// `\lx@title@block` ran: its last run, as a class measures it first (`\setbox0\vbox{\@maketitle}`, sn-jnl.cls).
pub(super) fn note_block_run(boxes: &[Digested], report: Option<DeferredDiagnostics>) {
  BLOCK_RUN.set(Some(BlockRun { boxes: boxes.to_vec(), report }));
}

/// The block's run in the replay, taken.
pub(super) fn take_block_run() -> Option<BlockRun> { BLOCK_RUN.take() }

/// The commands whose argument the title block has given to the frontmatter or the document already.
fn notes() -> [Token; 4] { ["\\thanks", "\\footnote", "\\label", "\\index"].map(|cs| T_CS!(cs)) }

/// Keeps the document's title, without its notes, for [`cited_title`].
pub(super) fn note_title() {
  let title = parameterless_body(&T_CS!("\\@title")).unwrap_or_default();
  let (title, notes) = (title.unlist_ref(), notes());
  let mut cited = Vec::with_capacity(title.len());
  let mut at = 0;
  while let Some(t) = title.get(at) {
    at += 1;
    if notes.iter().any(|note| t.defined_as(note)) {
      at = tokens_read_argument(title, skip_optional_arguments(title, at).unwrap_or(at)).1;
    } else {
      cited.push(*t);
    }
  }
  AssignValue!(CITED_TITLE => Tokens::new(cited), Some(Scope::Global));
}

/// `\lx@cited@title`: that title, and nothing in the title block, which may print a copy of `\@title` made ahead of it
/// (`\let\mytitle\@title`).
pub(super) fn cited_title() -> Tokens {
  match lookup_value(CITED_TITLE) {
    Some(Stored::Tokens(title)) if !lookup_bool(IN_TITLE_BLOCK) => title,
    _ => Tokens::default(),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn reset_conversion_caches_clears_block_run() {
    note_block_run(&[], None);
    reset_conversion_caches();
    assert!(take_block_run().is_none());
  }
}
