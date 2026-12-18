//! Red/green guards for batch PGFFIX, two roots of "Dimension too large" in pgf pictures: a picture's box carries
//! pgfsys's trim kerns (pgfsys.code.tex:1582/1584; KNOWN_PERL_ERRORS #1484), and pgfmath reads a `)` with no `(` as
//! pgf's postfix operator, reducing what it read and going on (pgfmathparser.code.tex:757-795; KNOWN_PERL_ERRORS
//! #1485). What its grammar leaves stays silent (repro `pgfmath_unread_remainder_errs_red`, row PGFREMAINDER). The
//! pure-parser rows of the `)` are `pgfmath_golden_tests` (latexml_package).
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

fn convert(source: &str) -> (String, String) { convert_files_with(source, &[], Some("ar5iv.sty")) }

/// The trim kerns: `trim axis left/right`, `trim left/right` inside the picture (negative kerns) and outside it (a
/// positive one), with `baseline`, and a trimmed picture in a node's text, whose node then measures as pdflatex's.
#[test]
fn batchpgffix_trim_kerns_give_the_picture_box_its_width() {
  let (log, xml) = convert(include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/pgf_trim_kerns_picture_width.tex"
  ));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    "<p xml:id=\"p1.1\">[E=54.99994pt]\n[L=56.24936pt]\n[T=56.9055pt]\n[O=57.10548pt]\n[B=28.65274pt]\n\
     [S=71.35208pt]\n[U=128.65756pt]</p>",
  );
}

/// A pgf core without trims (pgf 2.00, shipped by 0710.3603) defines neither trim macro: no kern, no undefined-macro
/// Error (round 1: 2 Errors, 2 Warnings), the untrimmed width.
#[test]
fn batchpgffix_trim_kerns_wait_on_a_core_that_defines_them() {
  let (log, xml) = convert(include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/pgf_trim_kerns_core_without_trims.tex"
  ));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">[W=28.85274pt]</p>"#,
  );
}

/// The width solve tikzscale runs on a trimmed axis (2008.04356's mechanism): the box is the axis alone, so the solve
/// keeps the target and pgfplots never sees a width too small (base: 2 Errors, 20 Warnings).
#[test]
fn batchpgffix_tikzscale_width_solve_on_a_trimmed_axis() {
  let (log, xml) = convert(include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/pgf_trim_tikzscale_width_solve.tex"
  ));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">[W=86.2503pt]</p>"#,
  );
}

/// A `)` with no `(` reduces and the parse goes on (2401.12327): the values pdflatex prints, and a coordinate whose
/// formula holds one stays in range (base: 2 Errors, "Dimension too large").
#[test]
fn batchpgffix_stray_paren_reduces_and_continues() {
  let (log, xml) = convert(include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_stray_paren_reduces_and_continues.tex"
  ));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    "<p xml:id=\"p1.1\">[A=30.0]\n[B=15.0]\n[C=0.50029]\n[F=40.0]\n[G=18.0]\n[K=10.0]\n[L=4]</p>",
  );
}
