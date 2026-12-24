//! PSTNODE: what a pstricks drawing looks like in the page. The XML side is guarded by the `graphics-tikz/` rows `psclip_*`,
//! `pstnode_*`, `psmatrix_*`, `pstpdf_*`, `psdot_*`, `pst_plot_*`.
use latexml::util::test::{check_requirements, convert_to_html_page};

fn page(body: &str) -> String {
  convert_to_html_page(&format!(
    "\\documentclass{{article}}\\usepackage{{pstricks}}\\begin{{document}}{body}\\end{{document}}"
  ))
  .expect("HTML")
}

/// What the page's one drawing holds, inside the group that turns TeX's y axis up.
fn drawing(html: &str) -> &str {
  const UP: &str = r#"<g transform="translate(0,75.60) scale(0.96,-0.96)">"#;
  let start = html.find(UP).expect("the drawing") + UP.len();
  let end = html[start..].find("</g></svg>").expect("its end") + start;
  &html[start..end]
}

/// `\psclip`'s frame is drawn, and clips the line and not the circle after `\endpsclip` (0901.4824; pst-code-box.tex:121-155).
/// Base: "`<ltx:line>` isn't allowed in `<ltx:clip>`", no `clipPath`.
#[test]
fn psclip_clips_its_body_in_the_page() {
  if !check_requirements(&["pstricks.sty"]) {
    return;
  }
  let html = page(
    r"\begin{pspicture}(2,2)\begin{psclip}{\psframe(0,0)(1,1)}\psline(0,0)(2,2)\end{psclip}\pscircle(1,1){.5}\end{pspicture}",
  );
  assert_eq!(
    drawing(&html),
    concat!(
      r##"<g>"##,
      r##"<rect style="--ltx-stroke-color:black;" fill="none" height="39.37" stroke="black" stroke-width="0.8" width="39.37" x="0" y="0"></rect>"##,
      r##"<clipPath id="ltx_clip1">"##,
      r##"<rect height="39.37" width="39.37" x="0" y="0"></rect>"##,
      r##"</clipPath>"##,
      r##"<g clip-path="url(#ltx_clip1)">"##,
      r##"<path style="--ltx-stroke-color:black;" d="M 0,0 78.74,78.74" fill="none" stroke="black" stroke-width="0.8"></path>"##,
      r##"</g></g>"##,
      r##"<circle style="--ltx-stroke-color:black;" cx="39.37" cy="39.37" fill="none" r="19.69" stroke="black" stroke-width="0.8"></circle>"##
    )
  );
}

/// A path that draws no shape clips nothing: an empty `clipPath` would hide the body (math0508349).
#[test]
fn psclip_with_an_empty_path_hides_nothing() {
  if !check_requirements(&["pstricks.sty"]) {
    return;
  }
  let html = page(r"\begin{pspicture}(2,2)\psclip{}\psline(0,0)(2,2)\endpsclip\end{pspicture}");
  assert_eq!(
    drawing(&html),
    concat!(
      r##"<g>"##,
      r##"<path style="--ltx-stroke-color:black;" d="M 0,0 78.74,78.74" fill="none" stroke="black" stroke-width="0.8"></path>"##,
      r##"</g>"##
    )
  );
}

/// Dots are filled: the picture's own `fill` is `none` (Perl SVG.pm's `convertDots` copies the dots' attributes).
#[test]
fn psdots_are_filled_in_the_page() {
  if !check_requirements(&["pstricks.sty"]) {
    return;
  }
  let html = page(r"\begin{pspicture}(2,2)\psdots(0,0)(1,1)\end{pspicture}");
  assert_eq!(
    drawing(&html),
    concat!(
      r##"<g style="--ltx-fill-color:black;" fill="black">"##,
      r##"<circle cx="0.00" cy="0.00" r="2"></circle>"##,
      r##"<circle cx="39.37" cy="39.37" r="2"></circle>"##,
      r##"</g>"##
    )
  );
}
