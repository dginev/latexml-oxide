//! Red/green guards for batch PGFMATHSP: pgfmath computes on scaled points, as pgf's functions do in TeX dimension
//! registers (DG 2026-12-05; OXIDIZED_DESIGN_DIVERGENCES #1229, KNOWN_PERL_ERRORS #1391). One row per path: the
//! parser's values against pdflatex's printed digits, and the shape whose exact cancellation decides a tikz branch
//! (2609.20331), the other function families and overflow, and a shape library's anchors (a cloud). The pure-parser
//! rows are `pgfmath_golden_tests` (latexml_package).
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The parser's arithmetic, rounding, comparison, ln/exp/pow, sin/cos and veclen families, each value pdflatex's: a
/// cancellation to exactly 0, products and quotients with pgf's last digit, `int(100*sin(30))` 50, `floor(log2(8))` 2.
#[test]
fn batchpgfmathsp_values_as_pgf_computes_them() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_values_as_pgf_computes_them.tex"
    ),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    "<p xml:id=\"p1.1\">[0.0]\n[-0.21725]\n[-0.35004]\n[-5.80035]\n[0.33333]\n[0.7143]\n[342.46568]\n[50]\n[2.0]\n[0.5]\n\
     [0.7071]\n[2.30257]\n[2.71825]\n[1.41411]\n[4.99994]\n[1.5]\n[-3.0]\n[1]</p>",
  );
}

/// The primitives' path (`\pgfmathadd@`, `\pgfmathsubtract@` under a shape's anchors): a `rounded rectangle`'s corners
/// cancel to 0pt, so its border anchor takes the arc branch and no intersection overflows (2609.20331).
#[test]
fn batchpgfmathsp_rounded_rectangle_anchor_no_overflow() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_rounded_rectangle_anchor_no_overflow.tex"
    ),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">[0.0pt]</p>"#,
  );
}

/// The other function families, each pgf's algorithm: tan/cot/sec/cosec from the sine and cosine table and
/// `reciprocal`, asin/acos/atan/atan2 from pgf's 1001-entry tables, sinh/cosh/tanh from `exp` and `divide`, `sqrt` digit
/// by digit; and a register past `\maxdimen` as TeX's, an Error and `\maxdimen` at each scan with its sign kept only
/// where scanned (`-16000-1000` is +16383.99998). The long division's quotients of 10 or more (every digit of a count
/// before the point, a count of 10 behind it carried), the text `sqrt`, `pi` and `\pgfmathsqrt` write, `sinh` past
/// `\maxdimen`, and the macro forms of a division. pdflatex: the same values and 10 `!`, 3 of them inside `exp`'s
/// series (a row).
#[test]
fn batchpgfmathsp_functions_as_pgf_computes_them() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_functions_as_pgf_computes_them.tex"
    ),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(error_count(&log), 7, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(
    log
      .matches("Error:pgfmath:overflow Dimension too large")
      .count(),
    7,
    "{log}"
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    "<p xml:id=\"p1.1\">[0.57732]\n[2.67473]\n[2.01529]\n[-1.407]\n[17.45761]\n[135.42563]\n[74.87656]\n[-150.25594]\n\
     [1.6983]\n[4.14418]\n[0.6042]\n[6.10783]\n[2.0]</p>",
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p2.1""#],
    "<p xml:id=\"p2.1\">[16383]\n[16383.99998]\n[16383]\n[16383.74998]\n[16384]</p>",
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p3.1""#],
    "<p xml:id=\"p3.1\">[10.0]\n[151.51501]\n[4848.48035]\n[10.00005]\n[6553.6001]\n[10]\n[164.14001]\n[1.41421]\n\
     [1.73205]\n[2.00000]\n[3.141592654]\n[1.41421]\n[8191.99998]</p>",
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p4.1""#],
    "<p xml:id=\"p4.1\">[40.0]\n[133]\n[86.22038pt]</p>",
  );
}

/// A cloud's anchors, pgfmath compositions inside a shape library (atan2/asin/acos, veclen, sqrt, the sp-grid search
/// of KNOWN_PERL_ERRORS #461), are pdflatex's to the last digit.
#[test]
fn batchpgfmathsp_cloud_anchors_as_pdflatex() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_cloud_anchors_as_pdflatex.tex"
    ),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p2.1""#],
    "<p xml:id=\"p2.1\">(33.95422pt,-19.97305pt) (0.0pt,28.65367pt) (46.51595pt,0.00099pt) (-46.15541pt,8.9196pt) \
     (-28.48787pt,-23.2105pt) (-37.37866pt,-13.60335pt)</p>",
  );
}

/// The text pgf writes for a result keeps what goes with it, each value pdflatex's: the units its operand declared
/// (`sqrt(16pt)` 4.00000 with `\ifpgfmathunitsdeclared`, so the TikZ coordinate `({sqrt(16pt)},0)` is 4.0pt), the
/// pieces `int` and `frac` split from their operand's text (`frac(sqrt(3))` 0.73205, `frac(pi)` 0.141592654), and a
/// declared function's `\pgfmathresult`, handed on as written and taken as written for an argument.
#[test]
fn batchpgfmathsp_written_text_kept() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_written_text_kept.tex"
    ),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    "<p xml:id=\"p1.1\">[4.00000U]\n[7.54357U]\n[2.0U]\n[28.45274U]</p>",
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p2.1""#],
    "<p xml:id=\"p2.1\">[0.73205]\n[0.41421]\n[0.141592654]\n[1]\n[0.00000]\n[0.41422]\n[0]</p>",
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p3.1""#],
    "<p xml:id=\"p3.1\">[1.41421]\n[1.41422]\n[3.141592654]\n[6.28317]\n[.5]\n[0.73205]\n[1.41421]\n\
     [2.718281828]</p>",
  );
  assert_element(
    &xml,
    "text",
    &[r#"xml:id="p4.pic1.1""#],
    r#"<text xml:id="p4.pic1.1">[4.0pt][7.54356pt]</text>"#,
  );
}
