//! BibTeX's style language: runs a document's own `.bst` over its `.bib` files, so a list no `.bbl` came with takes its
//! members, order and labels from the style, as bibtex(1) gives them. After bibtex.web and btxhak.tex; the design is that
//! of LaTeXML's pull request 1955 (`LaTeXML::BibTeX`), whose strings know the field they came from.

mod database;
mod heads;
mod limits;
mod names;
mod run;
mod string;
mod style;
#[cfg(test)]
mod tests;
mod titles;

use latexml_core::binding::content::{FindFileOptions, find_file};
use rustc_hash::FxHashSet as HashSet;

pub use self::{
  limits::{Budget, Limit, Limits},
  names::items,
  string::{BstStr, Case, change_case},
  style::Style,
};

/// The list a style makes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listing {
  /// The `.bbl` without its entries' text: what comes before the first entry, each `\bibitem[label]{key}` (or
  /// `\harvarditem`), and the list's end.
  pub tex:    String,
  /// The works it lists, in order.
  pub keys:   Vec<String>,
  /// The works it read and lists not (IEEEtran's `@IEEEtranBSTCTL`).
  pub silent: Vec<String>,
  /// The titles it prints.
  pub titles: Titles,
  /// The works whose text it starts with their `key` field.
  pub keyed:  Vec<String>,
}

/// The works whose title a style prints, and the title where that is in another case than it is entered in.
pub type Titles = Vec<(String, Option<Vec<u8>>)>;

/// The style `name` names, beside the document or in the TeX tree. The name may be in another case (2607.25635,
/// 2603.05547), and carry a path (2512.06423) and the extension (2511.23185).
pub fn find_style(name: &str) -> Option<Style> {
  let name = name.trim();
  if name.is_empty() {
    return None;
  }
  // (a `.bst` a `filecontents` writes is in the session's own store)
  let file = if name.ends_with(".bst") {
    name.to_string()
  } else {
    format!("{name}.bst")
  };
  if let Some(contents) = latexml_core::binding::virtual_files::vfs_read(&file) {
    return Some(Style::parse(contents.as_bytes()));
  }
  let path = find_file(
    name,
    Some(FindFileOptions {
      ext_type: Some("bst".into()),
      ..FindFileOptions::default()
    }),
  )?;
  Some(Style::parse(&std::fs::read(path).ok()?))
}

/// The list `style` makes of the works `cites` names, in citation order (`*` for all), from the `.bib` files `sources`:
/// `None` when it writes no entry LaTeX would number (amsrn.bst writes amsrefs' `\bib`s). A work an entry's own fields
/// cite is cited by the `.bbl`, so the next bibtex run lists it too.
pub fn listing(
  style: &Style,
  sources: &[Vec<u8>],
  cites: &[String],
  budget: &mut Budget,
) -> Result<Option<Listing>, Limit> {
  if style.length > Limits::SOURCE {
    return Err(Limit::Size);
  }
  budget.start_list();
  budget.spend(style.length)?;
  let mut cites = cites.to_vec();
  let mut known: HashSet<String> = cites.iter().map(|key| key.to_ascii_lowercase()).collect();
  let database = loop {
    let database = database::read(sources, &cites, style, budget)?;
    if known.contains("*") || !database.add_cited(&mut cites, &mut known, budget)? {
      break database;
    }
    budget.rerun()?;
  };
  let output = run::run(style, database, budget)?;
  let Some(mut made) = heads::listing(&output, sources, budget)? else {
    return Ok(None);
  };
  if let Some(title) = style.fields.iter().position(|name| name == "title") {
    made.titles = titles::printed(&output, title as u32, budget)?;
  }
  if let Some(key) = style.fields.iter().position(|name| name == "key") {
    made.keyed = heads::keyed(&output, key as u32);
  }
  Ok(Some(made))
}
