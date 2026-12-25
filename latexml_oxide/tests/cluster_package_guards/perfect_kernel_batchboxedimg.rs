//! Guard for batch BOXEDIMG (FIGURE_MODEL.md section 4, `--ltx-panel-weight`): the HTML cells of a row of unequal images
//! state their weights. The batch's XML is rows of its repros (`guard_rows`), its pages `browser_render_images` in
//! `cluster_cli`.
use super::{
  perfect_kernel_batchphantom::html_of, perfect_kernel_batchsvgsize::draws_a_pdf_as_svg,
};

/// The style of each flex cell, row by row, in document order.
fn cell_styles(html: &str) -> Vec<Vec<String>> {
  let mut rows: Vec<Vec<String>> = Vec::new();
  for (at, _) in html.match_indices("<div class=\"ltx_flex_") {
    let tag = html[at..].split('>').next().expect("a closed tag");
    if tag.contains("ltx_flex_figure") || tag.contains("ltx_flex_break") {
      rows.push(Vec::new());
    } else {
      let style = tag
        .split_once("style=\"")
        .map_or("", |(_, style)| style.trim_end_matches('"'));
      rows.last_mut().expect("a row").push(style.to_string());
    }
  }
  rows
}

/// Red on the base, where no cell has a style: a stated image beside a scaled one, sub-figures with captions, minipages,
/// a row of its own after an equal one (2010.00654, 0912.2287, 2310.12216). An equal row states nothing, nor one with
/// words, with two images in a cell or with an image a drawing sizes.
#[test]
fn unequal_panels_state_their_weights() {
  if !latexml::util::test::check_requirements(&["example-image.pdf", "subcaption.sty"])
    || !draws_a_pdf_as_svg()
  {
    return;
  }
  let html = html_of(include_str!(
    "../../../tools/perfect_kernel/repros/captions-floats/unequal_panels_state_their_weights.tex"
  ));
  let weights = |widths: [&str; 2]| widths.map(|w| format!("--ltx-panel-weight:{w};")).to_vec();
  let none = vec![String::new(); 2];
  assert_eq!(cell_styles(&html), [
    weights(["57", "214.1"]),
    weights(["114", "341"]),
    weights(["38", "363"]),
    none.clone(),
    weights(["76", "303"]),
    none.clone(),
    none.clone(),
    none,
  ]);
}
