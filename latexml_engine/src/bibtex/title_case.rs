//! The case of a bibliography's titles: the one the document's BibTeX style prints them in, and where no style prints
//! them the one most styles give, `change.case$` with "t" (bibtex.web §364-376).

use std::cell::RefCell;

use latexml_core::common::cleaners::normalize_bib_key;
use rustc_hash::FxHashMap as HashMap;

use super::{
  TitleCaseMode,
  bst::{BstStr, Case, Titles, change_case},
  recase_title_with,
};

thread_local! {
  /// The titles the style of the list being read prints, by key ([`Titles`]).
  static PRINTED: RefCell<HashMap<String, Option<Vec<u8>>>> = RefCell::new(HashMap::default());
}

/// The next `.bib` is read for the list of a style that prints `titles`.
pub fn set_printed_titles(titles: Titles) {
  let by_key = |(key, title): (String, _)| (normalize_bib_key(&key), title);
  PRINTED.set(titles.into_iter().map(by_key).collect());
}

/// The title `entered` of the entry `key` in the case its list prints it in, or in `mode`'s where no style prints it:
/// none ran, or it leaves titles out (REVTeX's, without the `@CONTROL` entry `longbibliography` writes; 2602.10008).
pub(super) fn listed_title(
  entered: &str,
  key: &str,
  mode: TitleCaseMode,
  cs_defined: impl Fn(&str) -> bool,
) -> String {
  PRINTED
    .with_borrow(|printed| match printed.get(key) {
      Some(Some(title)) => in_case_of(entered, title, cs_defined),
      Some(None) => None,
      None => Some(recase_title_with(entered, mode, cs_defined)),
    })
    .unwrap_or_else(|| entered.to_string())
}

/// `title` as `change.case$` with "t" recases it, each `$…$` as entered: no style prints this title, so nothing in TeX
/// makes `$SU(2)$` an `$su(2)$` (2604.20584, 2606.25828, 2603.12961, 2601.05141).
pub(super) fn title_case(title: &str, cs_defined: impl Fn(&str) -> bool) -> String {
  let cased = change_case(&BstStr::from(title.as_bytes()), Case::Title);
  in_case_of(title, cased.bytes(), cs_defined)
    .map_or_else(|| title.to_string(), |cased| with_formulas_of(title, cased))
}

/// `cased`, which is `title` but for the case of its ASCII letters, with each closed `$…$` as `title` has it. A `\$` opens
/// none.
fn with_formulas_of(title: &str, mut cased: String) -> String {
  let mut opened = None;
  let mut escaped = false;
  for (at, c) in title.char_indices() {
    if c == '$' && !escaped {
      match opened.take() {
        Some(start) => cased.replace_range(start..at, &title[start..at]),
        None => opened = Some(at),
      }
    }
    escaped = c == '\\' && !escaped;
  }
  cased
}

/// `title` with the case of the ASCII letters of `cased`, the same text but for its white space and encoding; `None`
/// where it is another. A control word keeps its name where `cs_defined` rejects the recased one: pdflatex would stop on
/// the `\latexe` BibTeX makes of a bare `\LaTeXe` (lshort-german/l2kurz).
fn in_case_of(title: &str, cased: &[u8], cs_defined: impl Fn(&str) -> bool) -> Option<String> {
  let mut letters = cased.iter().filter(|c| c.is_ascii_alphabetic());
  let mut out = String::with_capacity(title.len());
  let mut rest = title;
  while let Some(first) = rest.chars().next() {
    let word = 1
      + rest
        .bytes()
        .skip(1)
        .take_while(u8::is_ascii_alphabetic)
        .count();
    let len = match first {
      '\\' if word > 1 => word,
      // (a control symbol: `\\LaTeX` is a line break and a word)
      '\\' => 1 + rest[1..].chars().next().map_or(0, char::len_utf8),
      c => c.len_utf8(),
    };
    let (piece, tail) = rest.split_at(len);
    let start = out.len();
    for c in piece.chars() {
      if c.is_ascii_alphabetic() {
        let letter = letters.next().map(|l| char::from(*l));
        out.push(letter.filter(|l| l.eq_ignore_ascii_case(&c))?);
      } else {
        out.push(c);
      }
    }
    if first == '\\' && word > 1 && out[start..] != *piece && !cs_defined(&out[start + 1..]) {
      out.truncate(start);
      out.push_str(piece);
    }
    rest = tail;
  }
  letters.next().is_none().then_some(out)
}

#[cfg(test)]
mod tests {
  use super::{in_case_of, title_case};

  #[test]
  fn formulas_keep_their_letters_where_no_style_prints_the_title() {
    let cased = |title: &str| title_case(title, |_| true);
    assert_eq!(
      cased("The $\\Lambda$CDM Model: A $SU(2)$ Study of \u{d6}l and $Z$ Bosons"),
      "The $\\Lambda$cdm model: A $SU(2)$ study of \u{d6}l and $Z$ bosons"
    );
    assert_eq!(cased("$Z$ Boson"), "$Z$ boson");
    // (a dollar sign is no formula, nor is one that is never closed)
    assert_eq!(
      cased("The \\$5 Bill and \\$6 More"),
      "The \\$5 bill and \\$6 more"
    );
    assert_eq!(cased("The Case $X Left"), "The case $x left");
  }

  #[test]
  fn the_case_goes_to_the_same_text_only() {
    let given = |title: &str, cased: &[u8]| in_case_of(title, cased, |name| name == "oe");
    // (a `.bib`'s lines, and its bytes in Latin-1)
    assert_eq!(
      given(
        "A  Study:\n  \u{d6}l On \\OE \\TeX\\\\Now",
        b"a study: \xd6L on \\oe \\tex\\\\now"
      )
      .as_deref(),
      Some("a  study:\n  \u{d6}L on \\oe \\TeX\\\\now")
    );
    assert_eq!(given("A Study", b"a Study of"), None);
    assert_eq!(given("A Study of", b"a Study"), None);
    assert_eq!(given("A Study", b"a Sturdy"), None);
  }
}
