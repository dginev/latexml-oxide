//! What LaTeX writes to an `.aux` for BibTeX: the `\citation`s in the order the document makes them, and the
//! `\bibstyle`. One record per list unit (`CITE_UNIT`: chapterbib's and bibunits' own `.aux` files).

use rustc_hash::FxHashSet;

use crate::prelude::*;

const CITATIONS: &str = "lx@aux@citation@";
const STYLE: &str = "lx@aux@bibstyle@";
/// Set while a `.bib` is read: its entries' citations are the `.bbl`'s, not the document's.
const CLOSED: &str = "lx@aux@closed";
/// The unit of a citation outside any (an `ltx:bibref` without `inlist`, latexml_post scan.rs).
pub const MAIN_UNIT: &str = "bibliography";

/// The list unit being typeset.
pub fn unit() -> String {
  match lookup_string("CITE_UNIT") {
    unit if unit.trim().is_empty() => MAIN_UNIT.to_string(),
    unit => unit,
  }
}

/// `\citation{keys}` (latex.ltx `\@citex`, `\nocite`: written at once, not with the page).
pub fn note_citation(keys: &str) -> Result<()> {
  if reading_bibliography() {
    return Ok(());
  }
  for list in unit().split_whitespace() {
    for key in keys.split(',').map(str::trim).filter(|key| !key.is_empty()) {
      push_value(&s!("{CITATIONS}{list}"), Stored::String(pin(key)))?;
    }
  }
  Ok(())
}

/// The keys cited in the units `lists` names, each once, in the order of their first citation.
pub fn citations(lists: &str) -> Vec<String> {
  let mut seen = FxHashSet::default();
  let mut keys = Vec::new();
  for list in lists.split_whitespace() {
    let Some(Stored::VecDequeStored(cited)) = lookup_value(&s!("{CITATIONS}{list}")) else {
      continue;
    };
    for key in cited {
      let key = key.to_string();
      if seen.insert(key.clone()) {
        keys.push(key);
      }
    }
  }
  keys
}

/// The time in which a bibliography is read: the record is stopped, and taken up again at the end.
pub struct BibliographyRead(());
impl BibliographyRead {
  #[allow(clippy::new_without_default)]
  pub fn new() -> Self {
    assign_value(CLOSED, true, Some(Scope::Global));
    BibliographyRead(())
  }
}
impl Drop for BibliographyRead {
  fn drop(&mut self) { assign_value(CLOSED, false, Some(Scope::Global)); }
}

/// Whether a bibliography is read, a document of its own.
pub fn reading_bibliography() -> bool { lookup_bool(CLOSED) }

/// Whether the last `\bibliographystyle` is the document's: REVTeX's only sets `\@bibstyle`, written once at the
/// document's end (revtex4-2.cls:7075-7077, :7134-7141; 2601.05141).
pub fn last_style_wins() -> bool { lookup_bool("lx@aux@bibstyle@last") }

/// `\bibstyle{style}` in the unit's `.aux`, and the style BibTeX then runs: the first, a later one is refused
/// ("Illegal, another \bibstyle command").
pub fn note_style(style: &str) -> String {
  if !last_style_wins()
    && let Some(first) = noted_style()
  {
    return first;
  }
  note_style_of(&unit(), style);
  style.to_string()
}

/// `\bibstyle{style}` as the first line of the unit `list`'s `.aux` (bibunits.sty:277).
pub fn note_style_of(list: &str, style: &str) {
  assign_value(&s!("{STYLE}{list}"), pin(style), Some(Scope::Global));
}

/// The style noted for the current unit.
pub fn noted_style() -> Option<String> { style_of(&unit()) }

/// The style noted for the unit `list`.
pub fn style_of(list: &str) -> Option<String> {
  Some(lookup_string(&s!("{STYLE}{list}"))).filter(|style| !style.is_empty())
}

/// The style a class writes itself where the document names none (REVTeX's society's, jmlr.cls:178, achemso.cls:1426).
pub fn implicit_style() -> Option<String> {
  Some(lookup_string("lx@implicit@bibstyle")).filter(|style| !style.is_empty())
}
