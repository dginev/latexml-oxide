//! chemnum declaration targets (perfect-kernel round 12, P8). forest's trees are guard rows: repros
//! `graphics-tikz/{forest_*,prooftrees_*}.tex`.
use latexml::util::test::assert_element;

use super::perfect_kernel_batch46::{convert_html, error_count, warning_count};

/// P8: a compound's first printed use is its hyper target (chemnum.sty:1358,
/// 1373-1378), also when that use is a sub-compound spec (`\cmpd{fourth.a}`
/// writes the main label first, :1324), so every `\refcmpd` resolves to an
/// `<a href>` in the HTML.
#[test]
fn chemnum_refcmpd_resolves_in_html() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/singletons/chemnum_sub_first_main_target.tex"
  );
  let (stderr, html) = convert_html(tex);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(warning_count(&stderr), 0, "{stderr}");
  assert_element(
    &html,
    "a",
    &[r##"href="#cmpd.first""##],
    r##"<a class="ltx_ref ltx_cmpd" href="#cmpd.first" title="">3</a>"##,
  );
  assert_element(
    &html,
    "a",
    &[r##"href="#cmpd.fourth""##],
    r##"<a class="ltx_ref ltx_cmpd" href="#cmpd.fourth" title="">5</a>"##,
  );
  assert_element(
    &html,
    "span",
    &[r#"id="cmpd.fourth""#],
    r#"<span class="ltx_text ltx_cmpd" id="cmpd.fourth"><span class="ltx_text ltx_cmpd" id="cmpd.fourth.a">5a</span></span>"#,
  );
}
