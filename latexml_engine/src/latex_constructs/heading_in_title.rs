//! A heading in the title of the bibliography: `\renewcommand\refname{\section*{References}}` (1312.5985, 1902.10334) runs
//! inside the class's own `\section*{\refname}` (article.cls:566), where TeX prints the one heading. It is the title's
//! text here, after its number, not a unit of its own.

use super::*;

/// Whether a title is being digested in which a heading is text.
const READING: &str = "lx_reading_a_title";

/// Digest a title in which a heading is text.
pub(super) fn reading_a_title<T>(digest: impl FnOnce() -> Result<T>) -> Result<T> {
  let outer = lookup_bool(READING);
  assign_value(READING, true, Some(Scope::Global));
  let title = digest();
  assign_value(READING, outer, Some(Scope::Global));
  title
}

/// What the heading of type `unit`, met in such a title, stands for before its `[short]{title}`; `None` elsewhere.
/// `starred`: it has no `[short]`. The title of a list that goes on after a heading was numbered when the list began
/// (its close drops this one, `drop_own_bibliography_heading`).
pub(super) fn heading_in_title(unit: &Tokens, starred: bool, numbered: bool) -> Option<Tokens> {
  if !lookup_bool(READING) {
    return None;
  }
  let numbered = numbered && !lookup_bool("lx_bibliography_is_continued");
  Some(match (starred, numbered) {
    (true, _) => Tokens!(),
    (false, false) => Tokens!(T_CS!("\\lx@title@of@heading")),
    (false, true) => {
      let mut tokens = vec![T_CS!("\\lx@numbered@title@of@heading"), T_BEGIN!()];
      tokens.extend(unit.clone().unlist());
      tokens.push(T_END!());
      Tokens::new(tokens)
    },
  })
}
