//! Guards for INTERTEXTNUM: a display inside an equation group (an `\intertext`'s `{align*}`, `{equation*}` or
//! `{equation}`, a box's display in an `{eqnarray}` row) numbers in its own group, as amsmath's local `\st@rred`
//! (amsmath.sty:1764-1814), and leaves the global `\@eqnsw` to the group's next row end (`\math@cr@@@align`,
//! :1833-1844; latex.ltx:15795); an `{equation}` there makes its own `\label` (`\endmathdisplay@a`, :2821-2830).
//! KNOWN_PERL_ERRORS 1499; witness 2502.05244. Each guard converts its repro under
//! `tools/perfect_kernel/repros/cross-references/` to HTML and asserts the diagnostics and the referencing paragraph
//! whole: its links name the row's id and number as pdflatex prints them.
use super::perfect_kernel_batchamsnonumlabel::{
  assert_diagnostics, assert_see, html_and_log_of, link,
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/cross-references/",
      $path
    ))
  };
}

/// The brief's repro (2502.05244's shape): the `{align}` numbers its rows again after the `{align*}` in its
/// `\intertext` (pdflatex "See (1) and (2)"). Red (MAIN1403): 1 Error, eq:h unnumbered and lost.
#[test]
fn intertext_starred_align_keeps_the_numbering() {
  let (html, log) = html_and_log_of(
    repro!("amsmath_align_intertext_starred_align_keeps_the_numbering.tex"),
    0,
    0,
  );
  assert_diagnostics(&log, &[]);
  let (h, k) = (
    link("S2.E1", "In 2 Two", "1"),
    link("S2.E2", "In 2 Two", "2"),
  );
  assert_see(&html, &format!("({h}) and ({k})"));
}

/// The row end after an inner display prints no number (`\@eqnsw` left false): after an `\intertext`'s `{align*}`
/// the next row's, so eq:h is the row after it (1); in a `\parbox`, the row holding it, so eq:d is (2) (2502.05244's
/// `\margintag` shape); after an `{equation*}`, eq:w's row, whose label is never made (pdflatex "See (1), (2) and
/// (??)"). Red (MAIN1403): 2 Errors, every label lost.
#[test]
fn intertext_display_leaves_the_next_row_unnumbered() {
  let (html, log) = html_and_log_of(
    repro!("amsmath_align_intertext_display_leaves_the_next_row_unnumbered.tex"),
    0,
    1,
  );
  assert_diagnostics(&log, &[
    "Warning:expected:ids Missing Target for Label: LABEL:eq:w",
  ]);
  let missing = r#"<span class="ltx_ref ltx_missing_label ltx_ref_self">LABEL:eq:w</span>"#;
  let (h, d) = (
    link("S2.E1", "In 2 Two", "1"),
    link("S2.E2", "In 2 Two", "2"),
  );
  assert_see(&html, &format!("({h}), ({d}) and ({missing})"));
}

/// An `{equation}` in the `\intertext` makes its own `\label` (pdflatex "See (1) and (2)"). Red (MAIN1403): 1 Error,
/// eq:in waited on the outer group and both labels were lost.
#[test]
fn intertext_equation_keeps_its_label() {
  let (html, log) = html_and_log_of(
    repro!("amsmath_align_intertext_equation_keeps_its_label.tex"),
    0,
    0,
  );
  assert_diagnostics(&log, &[]);
  let (inner, h) = (
    link("S2.E1", "In 2 Two", "1"),
    link("S2.E2", "In 2 Two", "2"),
  );
  assert_see(&html, &format!("({inner}) and ({h})"));
}

/// An `{eqnarray}` row holding a `{equation*}` in a `\parbox` prints no number, and the next row is (1) (pdflatex
/// "See (1) and (2)"). Red (MAIN1403): eq:h linked the group S2.EGx1 as "2".
#[test]
fn eqnarray_row_display_leaves_its_row_unnumbered() {
  let (html, log) = html_and_log_of(
    repro!("eqnarray_row_display_leaves_its_row_unnumbered.tex"),
    0,
    0,
  );
  assert_diagnostics(&log, &[]);
  let (h, k) = (
    link("S2.E1", "In 2 Two", "1"),
    link("S2.E2", "In 2 Two", "2"),
  );
  assert_see(&html, &format!("({h}) and ({k})"));
}
