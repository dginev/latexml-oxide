//! Red/green guard for batch PGF1007: calc `\let`s `\real` and `\ratio` to `\relax` only when undefined
//! (calc.sty:170-171), so a document's own macro of that name stands, and calc still reads them by name after `*` and
//! `/` (calc.sty:174-187). The pgfmath side (pgf's Error, calc's value) is a row of `error_boundary`.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// pdflatex 0 `!`: ℝ, [0.2], [3.0pt][18.0pt][2.0pt], [0.4] (1805.06061, 2501.13830; OD #1007).
#[test]
fn batchpgf1007_calc_real_ratio_yield() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/expansion-primitives/calc_real_ratio_yield_to_document.tex"
  );
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r#"<p xml:id="p1.1"><Math mode="inline" tex="x\in\mathbb{R}" text="x element-of R" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok meaning="element-of" name="in" role="RELOP">∈</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok><XMTok font="blackboard" role="UNKNOWN">R</XMTok></XMApp></XMath></Math> [0.2]</p>"#,
  );
  for (id, element) in [
    (
      "p2",
      r#"<para xml:id="p2"><p xml:id="p2.1">[3.0pt][18.0pt][2.0pt]</p></para>"#,
    ),
    (
      "p3",
      r#"<para xml:id="p3"><p xml:id="p3.1">[0.4]</p></para>"#,
    ),
  ] {
    assert_element(&xml, "para", &[&format!("xml:id=\"{id}\"")], element);
  }
}

/// A picture an earlier error left open is still open when the next begins; `\setlength` there called itself without
/// end (2607.05393, 2409.20267, 2610.20317). It now adds nothing to the Errors of the same file without `\setlength`,
/// whose number depends on the pgf version.
#[test]
fn a_picture_left_open_adds_no_error_to_the_next() {
  let [(log, _), (control, _)] = [
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/picture_left_open_then_a_second_one.tex"
    ),
    include_str!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/picture_left_open_then_a_second_one_CONTROL.tex"
    ),
  ]
  .map(|tex| convert_files_with(tex, &[], Some("[rawstyles,rawclasses]latexml.sty")));
  assert!(!log.contains("Fatal:"), "{log}");
  assert!(error_count(&control) > 0, "{control}");
  assert_eq!(error_count(&log), error_count(&control), "{log}");
}
