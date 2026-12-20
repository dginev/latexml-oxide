//! Red/green guards for batch PGFATFNPT: pgf's `@`-functions read an operand as `\pgfmath@x=#1pt\relax`
//! (pgfmathfunctions.basic.code.tex:562-564), so an operand ending in `\@gobbletwo` takes the `pt` (KNOWN_PERL_ERRORS
//! 1500). One guard per path: the operand shapes against pdflatex's digits, and yquant's swap gate (2504.06175).
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Each operand shape of the natives (`\the\dimexpr…\@gobbletwo`, `\dimexpr…\@gobbletwo`, a macro, `\the\count@`,
/// `\pgfmath@tonumber`, plain numbers) gives pdflatex's digits; a dimen register or `\the` of one ends the scan itself,
/// so pgf's `pt` is typeset, as pdflatex typesets it.
#[test]
fn batchpgfatfnpt_operands_scanned_as_pgf_scans_them() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/pgfmath_operand_scanned_as_pgf_scans_it.tex"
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
    "<p xml:id=\"p1.1\">[1.22474]\n[2.00000]\n[1.49992]\n[0.5]\n[3.0]\n[0.5]\n[2.00000]\n[3.00000]\n[3.0]\n[10.0]\n\
     [2.50000]\n[5.0]\n[9]\n[8103.07903]\n[1.0]</p>",
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p2.1""#],
    "<p xml:id=\"p2.1\">Bpt[1.50000]\nCpt[1.50000]</p>",
  );
}

/// yquant's swap gate (yquant-shapes.tex:240) converts without error, its crosses clipped .5\pgflinewidth/sqrt(2) wide
/// as pdflatex draws them (2504.06175).
#[test]
fn batchpgfatfnpt_yquant_swap_gobbles_the_pt() {
  if !latexml::util::test::check_requirements(&["yquant.sty"]) {
    return;
  }
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/yquant_swap_gobbles_the_pt.tex"
    ),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "svg:clipPath",
    &[r#"id="pgfcp1""#],
    r#"<svg:clipPath id="pgfcp1"><svg:path d="M 10.63 -3.15 L 11.02 -2.76 L 13.78 -5.51 L 16.54 -2.76 L 16.93 -3.15 L 16.93 -8.66 L 16.54 -9.05 L 13.78 -6.3 L 11.02 -9.05 L 10.63 -8.66 Z M 10.63 -18.9 L 11.02 -18.51 L 13.78 -21.26 L 16.54 -18.51 L 16.93 -18.9 L 16.93 -24.41 L 16.54 -24.8 L 13.78 -22.04 L 11.02 -24.8 L 10.63 -24.41 Z M -11335.27 -11335.27 h 22670.54 v 22670.54 h -22670.54 Z"/></svg:clipPath>"#,
  );
}
