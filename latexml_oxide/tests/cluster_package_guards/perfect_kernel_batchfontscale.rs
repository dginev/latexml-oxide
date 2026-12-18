//! Red/green guards for batch FONTSCALE: a relative font size reaches the HTML as a custom property too.
use super::perfect_kernel_batchoverflowwrap::raw_div;

/// A relative size (`fontsize="70%"`) is written both as the inline `font-size:70%` (Perl's `base-styling`) and as
/// `--ltx-font-scale:0.7`, the percent over 100, so a stylesheet can floor a tiny size that the inline percent alone
/// compounds unreadably on screen (OXIDIZED_DESIGN_DIVERGENCES #1333; ar5iv issues 163, 268; 2203.07814's
/// listings (45 % comments), 1611.02036's `\tiny` tables). Each shape a size reaches the HTML through: an inline group, a size
/// inside a size (56 %, relative to its parent), `\fontsize` (75 %), an enlarging one, a size environment's paragraph,
/// a tabular cell, a listing line's `basicstyle`. Distinct: the XSLT's `base-styling` from a conversion. Repro
/// fonts-nfss/relative_size_carries_its_scale_to_the_html.
#[test]
fn relative_size_carries_its_scale_to_the_html() {
  let html = latexml::util::test::convert_to_html_page(include_str!(
    "../../../tools/perfect_kernel/repros/fonts-nfss/relative_size_carries_its_scale_to_the_html.tex"
  ))
  .expect("HTML");
  let span = |class: &str, pct: &str, scale: &str, body: &str| {
    format!(
      r#"<span class="{class}" style="font-size:{pct}%;--ltx-font-scale:{scale};">{body}</span>"#
    )
  };
  let text = |pct: &str, scale: &str, body: &str| span("ltx_text", pct, scale, body);
  let p1 = [
    "<div id=\"p1\" class=\"ltx_para\">\n<p class=\"ltx_p\">",
    &text("50", "0.5", "a"),
    " ",
    &text("70", "0.7", "b"),
    " ",
    &text("120", "1.2", "c"),
    " ",
    &text("90", "0.9", &format!("d {}", text("56", "0.56", "e"))),
    " ",
    &text("75", "0.75", "h"),
    " ",
    // article.cls.ltxml's `\Huge` is 29.8pt (KNOWN_PERL_ERRORS #23), kept.
    &text("298", "2.98", "i"),
    "</p>\n</div>",
  ]
  .concat();
  assert_eq!(raw_div(&html, " id=\"p1\""), p1, "{html}");
  let p2 = [
    "<div id=\"p2\" class=\"ltx_para\">\n<p class=\"ltx_p\">",
    &text("50", "0.5", "j\n"),
    "</p>\n</div>",
  ]
  .concat();
  assert_eq!(raw_div(&html, " id=\"p2\""), p2, "{html}");
  let cell = [
    r#"<td class="ltx_td ltx_align_left">"#,
    &text("50", "0.5", "f"),
    "</td>",
  ]
  .concat();
  assert!(html.contains(&cell), "{cell}\n{html}");
  let line = [
    r#"<div id="lstnumberx1" class="ltx_listingline">"#,
    &span("ltx_text ltx_lst_identifier", "70", "0.7", "g"),
    "\n</div>",
  ]
  .concat();
  assert_eq!(raw_div(&html, " id=\"lstnumberx1\""), line, "{html}");
}
