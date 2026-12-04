//! Guards for batch IJCAICITENAME (ar5iv #249): the ijcai binding borrows natbib, which no IJCAI style loads, and claims
//! the cite commands the style defines itself. The document-level cases are guard rows (`package-bindings/ijcai_*.tex`).
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// A paper's copy of the style, read as the file the binding stands in for, `\def`s `\citeauthor` and `\citeyear`
/// (2105.02711's ijcai21.sty:291-292): the binding claimed natbib's borrowed ones, so they are its own and the copy's
/// stand only inside the copy (OD #731, state.rs `owned_by_the_semantic_layer`). No-regression guard: base keeps them as
/// natbib's; the borrow without the claim's ownership made them the copy's.
#[test]
fn a_copy_keeps_the_claimed_citeauthor() {
  let (log, xml) = convert_files_with(
    repro!("stand-in-copies/ijcai_claim/ijcai_copy_keeps_claimed_citeauthor.tex"),
    &[("ijcai.sty", repro!("stand-in-copies/ijcai_claim/ijcai.sty"))],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  // (the copy is read, not refused: the other `Info:provide:ijcai.sty` line says "not read")
  const READ: &str = "Info:provide:ijcai.sty The paper's ijcai.sty declares itself ijcai: read as the file its binding stands in for";
  assert!(log.lines().any(|line| line == READ), "{log}");
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    r#"<p xml:id="p1.1">By <cite class="ltx_citemacro_citeauthor"><bibref bibrefs="linke" separator=";" show="Authors" yyseparator=","/></cite> in <cite class="ltx_citemacro_citeyear"><bibref bibrefs="linke" separator=";" show="Year" yyseparator=","/></cite>.</p>"#,
  );
}
