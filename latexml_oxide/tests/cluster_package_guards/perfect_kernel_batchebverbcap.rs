//! Red/green guards for batch EBVERBCAP: an argument TeX never reads is not read.
//! - biblatex's `.bbl` verbatim field: the inner `\verb` reads the rest of its line raw (biblatex.sty:7934-7939
//!   `\blx@bbl@verbadd`, every special other); tokenized, a doi's `\{_}` closed a group (2605.03828).
//! - a caption's list copy: TeX only writes it, so a last command the write leaves (robust, unexpandable) reads the
//!   `\lx@empty` stand-in, as the caption's own text does (`\caption\textbf{…}`, 2605.24621); an expandable one still
//!   reads its `}` (guard row `captions-floats/caption_sty_text_ends_before_a_token`).
//!
//! Both repros are checked against pdflatex (0 errors).
use latexml::util::test::assert_element;

use super::perfect_kernel_batch46::{convert_files_with, convert_with, error_count, warning_count};

macro_rules! repro {
  ($dir:literal, $name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/",
      $dir,
      "/",
      $name
    ))
  };
}

/// A `.bbl` verbatim field is the rest of each `\verb` line, as biblatex `\detokenize`s it: a doi holding `\{_}`, a
/// url holding `%` and `#`, an eprint, and a url biber split over two `\verb` lines, joined (pdflatex "doi:
/// 10.1142/9789814602648\{_}0002", "url: http://example.org/a%20b#frag", ".../a_very/long/path"; MAIN1399: 3 errors,
/// "Argument of \verb has an extra }"). 2605.03828, 1004.4538.
#[test]
fn bbl_verb_field_is_raw() {
  let (log, xml) = convert_files_with(
    repro!("index-bib", "bbl_verb_field_is_raw.tex"),
    &[("t.bbl", repro!("index-bib", "bbl_verb_field_is_raw.bbl"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "bibentry",
    &[r#"key="Jen14""#],
    r#"<bibentry key="Jen14" type="incollection" xml:id="bib.bib1"><bib-name role="author"><surname>Jensen</surname><givenname>Ronald</givenname></bib-name><bib-data role="labelalpha">Jen14</bib-data><bib-title>Some title</bib-title><bib-identifier href="https://dx.doi.org/10.1142/9789814602648%5F0002" id="10.1142/9789814602648_0002" scheme="doi">Document</bib-identifier><bib-date role="publication">2014</bib-date><bib-data role="self" type="BibTeX">@incollection{Jen14, author = {Jensen, Ronald}, labelalpha = {Jen14}, title = {Some title}, doi = {10.1142/9789814602648\{_}0002}, date = {2014}}</bib-data><bib-data role="labelnumber">1</bib-data></bibentry>"#,
  );
  assert_element(
    &xml,
    "bibentry",
    &[r#"key="Url15""#],
    r#"<bibentry key="Url15" type="website" xml:id="bib.bib2"><bib-title>A page</bib-title><bib-links>1501.00001</bib-links><bib-url href="http://example.org/a%20b#frag">Link</bib-url><bib-date role="publication">2015</bib-date><bib-data role="self" type="BibTeX">@online{Url15, title = {A page}, eprint = {1501.00001}, url = {http://example.org/a%20b#frag}, date = {2015}}</bib-data><bib-data role="labelnumber">2</bib-data></bibentry>"#,
  );
  assert_element(
    &xml,
    "bibentry",
    &[r#"key="Multi16""#],
    r#"<bibentry key="Multi16" type="website" xml:id="bib.bib3"><bib-title>Split</bib-title><bib-url href="http://example.org/a_very/long/path">Link</bib-url><bib-date role="publication">2016</bib-date><bib-data role="self" type="BibTeX">@online{Multi16, title = {Split}, url = {http://example.org/a_very/long/path}, date = {2016}}</bib-data><bib-data role="labelnumber">3</bib-data></bibentry>"#,
  );
}

/// `\caption\textbf{{…} …}` under caption.sty: the caption's argument is the lone `\textbf`, which caption3.sty:719,
/// :1712 give their `\par`; the braced text follows the caption in the float. The list entry is only written
/// (latex.ltx:17403), so its copy reads no `}` either (pdflatex 0 errors, "Table 1: Robustness to perturbations. The
/// relative comparison."; MAIN1399: 4 errors, "Argument of \textbf has an extra }" and of `\rob`, from the list copies).
/// 2605.24621.
#[test]
fn caption_lone_macro_list_copy() {
  let (log, xml) = convert_with(
    repro!("captions-floats", "caption_text_lone_macro_list_copy.tex"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "table",
    &[r#"xml:id="S0.T1""#],
    r#"<table inlist="lot" labels="LABEL:t" xml:id="S0.T1"><tags><tag>Table 1</tag><tag role="refnum">1</tag><tag role="typerefnum">Table 1</tag></tags><toccaption><tag close=" ">1</tag></toccaption><caption><tag close=": ">Table 1</tag></caption><p xml:id="S0.T1.1">Robustness to perturbations. The relative comparison.</p></table>"#,
  );
  // A robust last command (`\protect\rob␣`) is written as is too (pdflatex "Figure 1: Robust ()"); the copy's `()` is
  // its reading of the stand-in, where TeX never typesets the copy.
  assert_element(
    &xml,
    "figure",
    &[r#"xml:id="S0.F1""#],
    r#"<figure inlist="lof" xml:id="S0.F1"><tags><tag>Figure 1</tag><tag role="refnum">1</tag><tag role="typerefnum">Figure 1</tag></tags><toccaption><tag close=" ">1</tag>Robust ()</toccaption><caption><tag close=": ">Figure 1</tag>Robust ()</caption></figure>"#,
  );
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">After.</p></para>"#,
  );
}

/// A last macro with a parameter reads its argument before its body's `\protect` acts, so the list copy's
/// `\protected@write` reads its `}` and errs as in TeX (pdflatex 2 `!`, both of `\x`); a `\protected` one with a
/// parameter, and a parameterless `\protect\textbf`, are written as is (0). Distinct from `caption_lone_macro_list_copy`:
/// the parameter test of `write_leaves_last_command`.
#[test]
fn caption_list_copy_macro_with_parameters() {
  let (log, xml) = convert_with(
    repro!(
      "captions-floats",
      "caption_list_copy_macro_with_parameters.tex"
    ),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert!(log.contains(r"Argument of \x has an extra }"), "{log}");
  assert!(
    log.contains(r"Paragraph ended before \x was complete"),
    "{log}"
  );
  // (the empty `\textbf` is no item, so the `\par` after it takes the space, latex.ltx:9088)
  for (id, n, listed, text) in [
    ("S0.F1", 1, "Params ", "Params"),
    ("S0.F2", 2, "Protected []", "Protected []"),
    ("S0.F3", 3, "Bare", "Bare"),
  ] {
    assert_element(
      &xml,
      "figure",
      &[&format!(r#"xml:id="{id}""#)],
      &format!(
        r#"<figure inlist="lof" xml:id="{id}"><tags><tag>Figure {n}</tag><tag role="refnum">{n}</tag><tag role="typerefnum">Figure {n}</tag></tags><toccaption><tag close=" ">{n}</tag>{listed}</toccaption><caption><tag close=": ">Figure {n}</tag>{text}</caption></figure>"#
      ),
    );
  }
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">After.</p></para>"#,
  );
}
