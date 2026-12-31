//! Guard for batch PLAINATBEGIN: a plain TeX document has no `\AtBeginDocument` (the plain base defined a Rust-only
//! stub), so files that tell LaTeX from plain by that name take their plain branch. The other shapes are `% row:`
//! lines of `tools/perfect_kernel/repros/loader/plain_*`.
use latexml::util::test::{assert_element, check_requirements, records};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// `\input plainenc` (cyrplain) reads babel.def, whose line 43 probes `\AtBeginDocument`: with the stub defined its
/// plain layer (:44-408) was skipped, 34 Errors and control-sequence names for text (1412.7992, 1403.2253, 1810.11005,
/// 1211.2009, 1601.05984, 1701.08017, 1905.01439, 2111.08613). The one Error left is pdftex's own (txtbabel.def:40).
#[test]
fn plain_plainenc_takes_babels_plain_branch() {
  if !check_requirements(&["plainenc.tex", "amssym.tex"]) {
    return;
  }
  let (log, xml) = latexml::util::test::convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/loader/plain_plainenc_reads_babels_plain_layer.tex"
    ),
    &[],
    Some("ar5iv.sty"),
  );
  let errors: Vec<&str> = records(&log, "Error").collect();
  assert_eq!(error_count(&log), 1, "{log}");
  assert!(
    errors[0].starts_with("Error:undefined:\\bbl@opt@layout "),
    "{log}"
  );
  assert_eq!(warning_count(&log), 0, "{log}");
  assert!(!log.contains("Fatal:"), "{log}");
  assert_element(
    &xml,
    "p",
    &[],
    "<p xml:id=\"id1.1\">Saluton, mondo: the body must survive. <Math mode=\"inline\" tex=\"x\\in{{\\tenmsb R}}\" \
     text=\"x element-of R\" xml:id=\"id1.1.1\"><XMath xml:id=\"id1.1.1.1\"><XMApp xml:id=\"id1.1.1.1.1\"><XMTok \
     meaning=\"element-of\" name=\"in\" role=\"RELOP\">∈</XMTok><XMTok font=\"italic\" \
     role=\"UNKNOWN\">x</XMTok><XMTok font=\"blackboard\" role=\"UNKNOWN\">R</XMTok></XMApp></XMath></Math></p>",
  );
}
