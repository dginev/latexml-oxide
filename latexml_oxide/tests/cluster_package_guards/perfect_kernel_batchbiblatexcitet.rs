//! BIBLATEXCITET: a textual biblatex citation (`\textcite`, natbib=true's `\citet`) of an entry its backend labelled
//! prints the label in the brackets, as `\cite` does. Such an entry has no number tag (make_bibliography.rs
//! `given_label`), and the post cross-referencer's `Number` show now takes its refnum (crossref.rs `make_bibcite`;
//! OXIDIZED_DESIGN_DIVERGENCES #786). Each guard converts its repro under `tools/perfect_kernel/repros/index-bib/` with
//! the biber `.bbl` beside it to HTML and asserts the whole paragraph against pdflatex's text. Witnesses 2202.12012,
//! 1612.02057, 2402.00791, 2503.17572, 1405.2249 (alphabetic; ar5iv issue 373).
use latexml::util::test::assert_element;

use super::{
  bibref_show::convert_html_with,
  perfect_kernel_batch46::{error_count, warning_count},
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/index-bib/",
      $path
    ))
  };
}

/// Convert `tex` as `t.tex` with `bbl` as its `t.bbl` (none: no `.bbl`) under ar5iv.sty: 0 errors, 0 warnings, and
/// the first paragraph as `expected`.
fn assert_paragraph(tex: &str, bbl: Option<&str>, expected: &str) {
  let files: Vec<(&str, &str)> = bbl.into_iter().map(|bbl| ("t.bbl", bbl)).collect();
  let (log, html) = convert_html_with(tex, &files, "--preload=ar5iv.sty");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&html, "p", &["id=\"p1.1\""], expected);
}

/// alphabetic.cbx:23-42's `textcite` brackets the `cite` macro's labelalpha (:14-21): "Sterling and Harper [SH21]",
/// the pre- and postnote inside the brackets; `\cite` unchanged. Red (MAIN1211): each textual link empty, "Sterling
/// and Harper []", "Angiuli et al. [see , p. 3]".
#[test]
fn alphabetic_textcite_prints_the_label() {
  assert_paragraph(
    repro!("biblatex_alphabetic_textcite_prints_the_label.tex"),
    Some(repro!("biblatex_alphabetic_textcite_prints_the_label.bbl")),
    concat!(
      r##"<p id="p1.1" class="ltx_p">Text <cite class="ltx_cite ltx_citemacro_citet">Sterling and Harper [<a href="#bib.bib2" title="Logical Relations as Types" class="ltx_ref">SH21</a>]</cite> and <cite class="ltx_cite ltx_citemacro_citet">Angiuli et al. [<a href="#bib.bib1" title="Syntax and models of Cartesian cubical type theory" class="ltx_ref">Ang+21</a>]</cite>; cite <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bib2" title="Logical Relations as Types" class="ltx_ref">SH21</a>]</cite>. See <cite class="ltx_cite ltx_citemacro_citet">Angiuli et al. [see <a href="#bib.bib1" title="Syntax and models of Cartesian cubical type theory" class="ltx_ref">Ang+21</a>, p."##,
      "\u{a0}",
      r##"3]</cite>.</p>"##
    ),
  );
}

/// A shorthand is a numeric style's label too (biblatex.sty:8920 `\let\abx@field@labelnumber\abx@field@shorthand`):
/// "Univalent Foundations Program [HoTT]". Red (MAIN1211): "Univalent Foundations Program []".
#[test]
fn numeric_textcite_of_a_shorthand_prints_it() {
  assert_paragraph(
    repro!("biblatex_numeric_textcite_shorthand_prints_it.tex"),
    Some(repro!("biblatex_numeric_textcite_shorthand_prints_it.bbl")),
    r##"<p id="p1.1" class="ltx_p">Text <cite class="ltx_cite ltx_citemacro_citet">Univalent Foundations Program [<a href="#bib.bib1" title="Homotopy Type Theory" class="ltx_ref">HoTT</a>]</cite>; cite <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bib1" title="Homotopy Type Theory" class="ltx_ref">HoTT</a>]</cite>.</p>"##,
  );
}

/// No-regression: a numeric entry without a shorthand keeps its number tag, which the textual citation prints (as on
/// MAIN1211 and in pdflatex).
#[test]
fn numeric_textcite_prints_the_number() {
  assert_paragraph(
    repro!("biblatex_numeric_textcite_prints_the_number.tex"),
    Some(repro!("biblatex_numeric_textcite_prints_the_number.bbl")),
    r##"<p id="p1.1" class="ltx_p">Text <cite class="ltx_cite ltx_citemacro_citet">Angiuli et al. [<a href="#bib.bib1" title="Syntax and models of Cartesian cubical type theory" class="ltx_ref">1</a>]</cite> and <cite class="ltx_cite ltx_citemacro_citet">Sterling and Harper [<a href="#bib.bib2" title="Logical Relations as Types" class="ltx_ref">2</a>]</cite>; cite <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_cite">[<a href="#bib.bib2" title="Logical Relations as Types" class="ltx_ref">2</a>]</cite>.</p>"##,
  );
}

/// No-regression: an author-year `\textcite` links the year, not a label (as on MAIN1211 and in pdflatex).
#[test]
fn authoryear_textcite_links_the_year() {
  assert_paragraph(
    repro!("biblatex_authoryear_textcite_prints_the_year.tex"),
    Some(repro!("biblatex_authoryear_textcite_prints_the_year.bbl")),
    r##"<p id="p1.1" class="ltx_p">Text <cite class="ltx_cite ltx_citemacro_citet">Angiuli et al. (<a href="#bib.bib1" title="Syntax and models of Cartesian cubical type theory" class="ltx_ref">2021</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citet">Sterling and Harper (<a href="#bib.bib2" title="Logical Relations as Types" class="ltx_ref">2021</a>)</cite>.</p>"##,
  );
}

/// No-regression outside biblatex: natbib's numbers-mode `\citet` over labelled `\bibitem[Author(Year)]`s prints the
/// number, which natbib_sty.rs tags on every bibitem (as on MAIN1211 and in pdflatex).
#[test]
fn natbib_numbers_citet_of_a_labelled_bibitem_prints_the_number() {
  assert_paragraph(
    repro!("natbib_numbers_citet_labelled_bibitem.tex"),
    None,
    concat!(
      r##"<p id="p1.1" class="ltx_p">Text <cite class="ltx_cite ltx_citemacro_citet">Smith [<a href="#bib.bib1" title="" class="ltx_ref">1</a>]</cite> and <cite class="ltx_cite ltx_citemacro_citet">Jones et"##,
      "\u{a0}",
      r##"al. [<a href="#bib.bib2" title="" class="ltx_ref">2</a>]</cite>; cite <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[<a href="#bib.bib1" title="" class="ltx_ref">1</a>]</cite>.</p>"##
    ),
  );
}
