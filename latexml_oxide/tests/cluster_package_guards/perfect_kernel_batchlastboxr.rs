//! Red/green guard for batch LASTBOX: how a box 0pt wide is written in the HTML page (its core XML rows stand in the
//! repros' headers).
use latexml::util::test::{convert_with, xml_elements};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch64::post_with,
};

/// boxes-groups/zero_width_box_never_breaks (0705.0608, 1705.10408, 1807.01378, 2011.08062): an `\hbox` 0pt wide says
/// `nowrap`, in a formula and in text, and so does a paragraph in it; a box set at a measure in it, a note's
/// paragraphs, or a box of another width, does not.
#[test]
fn zero_width_boxes_never_break() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/boxes-groups/zero_width_box_never_breaks.tex"
    ),
    Some("latexml.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let html = post_with(&xml, "resources/XSLT/LaTeXML-html5.xsl");
  // Each box that says a width, or a paragraph that says how its lines break: its class and style.
  let article = &xml_elements(&html, "article", &[])[0];
  let page = roxmltree::Document::parse(article).expect("a well-formed page");
  let styles: Vec<String> = page
    .descendants()
    .filter_map(|node| {
      let style = node.attribute("style")?;
      let class = node.attribute("class").unwrap_or("");
      let name = node.tag_name().name();
      (class != "ltx_rule").then(|| format!("{name}.{class} {style}"))
    })
    .collect();
  assert_eq!(styles, [
    "mpadded. width:0.0pt;white-space:nowrap;",
    "span.ltx_p white-space:nowrap;",
    "span.ltx_p white-space:nowrap;",
    "mpadded. width:0.0pt;white-space:nowrap;",
    "span.ltx_text ltx_inline-block --ltx-box-width:0.0pt;white-space:nowrap;",
    "span.ltx_text ltx_align_center ltx_inline-block --ltx-box-width:0.0pt;white-space:nowrap;",
    "span.ltx_inline-block ltx_minipage ltx_align_middle --ltx-box-width:60.0pt;white-space:normal;",
    "div.ltx_text ltx_align_left ltx_inline-block --ltx-box-width:0.0pt;white-space:nowrap;",
    "span.ltx_inline-block ltx_align_top --ltx-box-width:40.0pt;white-space:normal;",
    "span.ltx_text ltx_inline-block --ltx-box-width:0.0pt;white-space:nowrap;",
    "span.ltx_inline-logical-block ltx_align_bottom --ltx-box-width:60.0pt;white-space:normal;",
    "span.ltx_text ltx_inline-block --ltx-box-width:20.0pt;",
    "span.ltx_inline-block ltx_parbox ltx_align_middle --ltx-box-width:0.0pt;",
    "span.ltx_text ltx_inline-block --ltx-box-width:0.0pt;white-space:nowrap;"
  ]);
}
