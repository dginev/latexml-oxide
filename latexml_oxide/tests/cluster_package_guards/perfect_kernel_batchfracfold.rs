//! Guards for batch FRACFOLD (FIGURE_MODEL.md §7 row 3b): pictures as sized things and scaled boxes that fold. The
//! shares are the `% row:` lines of `captions-floats/a_picture_in_a_float_states_its_width.tex`; here, what the
//! post-processor makes of them.
use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchoverpicsvg::html_of,
};

/// Each `svg` start tag of a clean conversion to HTML, whole.
fn svg_tags(tex: &str) -> Vec<String> {
  let (stderr, html) = html_of(tex);
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  html
    .match_indices("<svg")
    .map(|(at, _)| {
      let tag = &html[at..];
      tag[..=tag.find('>').expect("an open tag")].to_string()
    })
    .collect()
}

/// A `{picture}`'s svg has the id and class a pgf picture's has, its share, and its size as a `viewBox` (identity scale);
/// the pictures drawn at the 1px floor and those on an overlay's line, whose svgs keep one scale (1104.2983), have no
/// `viewBox` and no class. Red on MAIN1451: no svg but a pgf one had an id, a class or a `viewBox`.
#[test]
fn a_picture_environments_svg_can_scale() {
  let tags = svg_tags(
    r"\documentclass{article}
\begin{document}
\begin{figure}\setlength{\unitlength}{1mm}\begin{picture}(60,30)\put(0,0){\line(1,0){60}}\end{picture}\caption{A}\end{figure}
\begin{figure}\begin{picture}(100,0)\put(0,0){\line(1,0){100}}\end{picture}\caption{B}\end{figure}
\begin{figure}\begin{picture}(0,0)\put(0,0){\line(1,0){100}}\end{picture}\begin{picture}(100,50)\put(0,0){\line(1,0){100}}\end{picture}\caption{C}\end{figure}
\end{document}
",
  );
  assert_eq!(tags, [
    concat!(
      r#"<svg style="--ltx-panel-width:0.495;" class="ltx_picture" fill="none" height="113.44" overflow="visible""#,
      r#" stroke="none" version="1.1" viewBox="0 0 226.75 113.44" width="226.75" id="S0.F1.pic1">"#
    ),
    concat!(
      r#"<svg style="--ltx-panel-width:0.29;margin-top:-1.00px;" fill="none" height="1.00" overflow="visible""#,
      r#" stroke="none" version="1.1" width="132.84" id="S0.F2.pic1">"#
    ),
    concat!(
      r#"<svg style="margin-right:-1.00px;margin-top:-1.00px;" fill="none" height="1.00" overflow="visible""#,
      r#" stroke="none" version="1.1" width="1.00" id="S0.F3.pic1">"#
    ),
    concat!(
      r#"<svg fill="none" height="66.42" overflow="visible" stroke="none" version="1.1" width="132.84""#,
      r#" id="S0.F3.pic2">"#
    ),
  ]);
}

/// A folded box's drawings keep their `viewBox` and are drawn at the box's scale, so their words scale with them: a
/// `{picture}` by its image size, a pgf picture by its svg's own. Red on MAIN1451: both svgs at their natural size in a
/// `ltx_transformed_outer` box.
#[test]
fn a_folded_drawing_scales_by_its_view_box() {
  let tags = svg_tags(
    r"\documentclass{article}\usepackage{tikz}
\begin{document}
\begin{figure}\setlength{\unitlength}{1mm}\scalebox{0.5}{\begin{picture}(60,30)\put(5,5){text}\end{picture}}\caption{A}\end{figure}
\begin{figure}\resizebox{0.5\linewidth}{!}{\begin{tikzpicture}\draw (0,0) rectangle (3,1);\node at (1,.5) {text};\end{tikzpicture}}\caption{B}\end{figure}
\end{document}
",
  );
  assert_eq!(tags, [
    concat!(
      r#"<svg style="--ltx-panel-width:0.247;max-width:100%;height:auto;font-size:10pt;--svg-text-size:10pt" class="ltx_picture" fill="none""#,
      r#" height="57.00" overflow="visible" stroke="none" version="1.1" viewBox="0 0 226.75 113.44" width="113.00""#,
      r#" id="S0.F1.pic1">"#
    ),
    concat!(
      r#"<svg id="S0.F2.pic1" class="ltx_picture""#,
      r#" style="--ltx-panel-width:0.5;font-size:1rem;max-width:100%;height:auto" height="5.8031em""#,
      r#" overflow="visible" version="1.1" viewBox="0 0 118.66 39.92" width="17.2504em">"#
    ),
  ]);
}
