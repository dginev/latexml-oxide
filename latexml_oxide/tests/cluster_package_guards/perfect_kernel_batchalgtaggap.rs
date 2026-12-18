//! Red/green guards for batch ALGTAGGAP: a numbered algorithm line's number is separated from its code in the HTML.
use super::perfect_kernel_batchoverflowwrap::raw_div;

/// An algpseudocode line keeps one space between its number and its code ("1: return x", as `\labelsep` does in the
/// PDF and Perl's collapsed indentation does), where a listing that keeps its source's spaces gets no separator after
/// the dropped tags' whitespace (OXIDIZED_DESIGN_DIVERGENCES #1298); an unnumbered line gets no space (2203.07814).
/// Distinct: the post-processor's line of a listing without source data. Repro
/// listings-algorithms/algpseudocode_numbered_line_separates_tag_from_code.
#[test]
fn numbered_algorithm_line_separates_its_number_from_its_code() {
  let html = latexml::util::test::convert_to_html_page(include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/algpseudocode_numbered_line_separates_tag_from_code.tex"
  ))
  .expect("HTML");
  let tag = |n: &str| {
    format!(
      r#"<span class="ltx_tag ltx_tag_listingline"><span class="ltx_text" style="font-size:80%;--ltx-font-scale:0.8;">{n}:</span></span> "#
    )
  };
  let first = [
    "<div class=\"ltx_listing ltx_listing\">\n",
    r#"<div id="algx1.l1" class="ltx_listingline">"#,
    &tag("1"),
    "return x\n\n</div>\n",
    r#"<div id="algx1.l2" class="ltx_listingline">"#,
    &tag("2"),
    r#"<math id="algx1.l2.m1" class="ltx_Math" alttext="y\leftarrow 2" display="inline"><mrow><mi>y</mi>"#,
    r#"<mo stretchy="false">←</mo><mn>2</mn></mrow></math>"#,
    "\n\n</div>\n</div>",
  ]
  .concat();
  assert_eq!(
    raw_div(
      &html,
      " class=\"ltx_listing ltx_listing\">\n<div id=\"algx1.l1\""
    ),
    first,
    "{html}"
  );
  let second = [
    "<div class=\"ltx_listing ltx_listing\">\n",
    r#"<div id="algx2.l1" class="ltx_listingline">x"#,
    "\n\n</div>\n",
    r#"<div id="algx2.l2" class="ltx_listingline">"#,
    &tag("2"),
    "y\n\n</div>\n</div>",
  ]
  .concat();
  assert_eq!(
    raw_div(
      &html,
      " class=\"ltx_listing ltx_listing\">\n<div id=\"algx2.l1\""
    ),
    second,
    "{html}"
  );
}
