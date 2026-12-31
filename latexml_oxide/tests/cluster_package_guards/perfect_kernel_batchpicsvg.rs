//! Red/green guards for batch PICSVG (rows PICDPI, PICSVGDPI, PICFODEPTH, PICVBOXHSIZE, PICVBOXMIXED). The engine
//! writes a LaTeX picture's coordinates at 100 dpi (`pxValue`) and `svg.rs` sizes its `svg` at the page's 96 (OD #1189):
//! the drawing goes in a `scale(0.96,-0.96)` group, its `pt` shapes in its pixels, and each label (`svg:text`,
//! `foreignObject`) scales back to the page's pixels. A label's `foreignObject` spans TeX's box (top at its height above
//! the `\put` point, bottom at its depth below); a `\vbox` of paragraphs wraps at its recorded `\hsize`, one holding
//! an `\hbox` stays unbroken. Each guard converts its repro under `tools/perfect_kernel/repros/graphics-post/`
//! (pdflatex: 0 errors) and asserts the picture's whole `svg`.
use latexml::util::test::{assert_element, xml_elements};

use super::{
  perfect_kernel_batch46::{convert_html_with, error_count, warning_count},
  perfect_kernel_batchoverpicsvg::html_of,
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/graphics-post/",
      $path
    ))
  };
}

fn clean(stderr: &str) {
  assert_eq!(
    (error_count(stderr), warning_count(stderr)),
    (0, 0),
    "{stderr}"
  );
}

/// The `\put(200,0)` line sits on the frame's right edge and "A" at TeX's x (132.84 px at 96 dpi): the drawing's
/// 100-dpi pixels scaled by 0.96 in the 96-dpi `svg`; the frame's `200.0pt` is 276.74 of them, where SVG read a CSS
/// `pt` (266.67 px, KNOWN_PERL_ERRORS #1486). The oval and circle, written in pixels, keep them. Rows PICDPI,
/// PICSVGDPI.
#[test]
fn picture_is_drawn_in_one_basis() {
  let (stderr, html) = html_of(repro!("picture_drawing_one_basis.tex"));
  clean(&stderr);
  assert_element(
    &html,
    "svg",
    &["width=\"265.67\""],
    concat!(
      r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 265.67 132.84" width="265.67">"##,
      r##"<g transform="translate(0,132.84) scale(0.96,-0.96)"><g transform="translate(0,0)">"##,
      r##"<rect fill="none" height="138.37" stroke="#000000" stroke-width="0.4""##,
      r##" style="--ltx-stroke-color:#000000;" width="276.74" x="0" y="0"></rect>"##,
      r##"<g class="ltx_makebox" transform="translate(138.37,69.19)"></g></g><g transform="translate(276.74,0)">"##,
      r##"<path d="M 0,0 0,138.37" stroke="#000000" stroke-width="0.4" style="--ltx-stroke-color:#000000;">"##,
      r##"</path></g><g transform="translate(138.37,69.19)">"##,
      r##"<text fill="black" id="p1.pic1.1" style="--ltx-fill-color:black;""##,
      r##" transform="scale(1.041667,-1.041667)" x="0" y="0">A</text></g>"##,
      r##"<g transform="translate(27.67,27.67)">"##,
      r##"<path d="M -13.84 0 A 6.92 6.92 0 0 0 -6.92 6.92 L 6.91 6.92 A 6.92 6.92 0 0 0 13.83 0" fill="none" stroke="#000000" stroke-width="0.4""##,
      r##" style="--ltx-stroke-color:#000000;"></path></g>"##,
      r##"<g transform="translate(207.56,27.67)">"##,
      r##"<circle cx="0" cy="0" fill="none" r="6.92" stroke="#000000" stroke-width="0.4""##,
      r##" style="--ltx-stroke-color:#000000;"></circle></g></g></svg>"##,
    ),
  );
}

/// latexml.sty's `dpi=150` is the engine's `DPI` too (Perl latexml.sty.ltxml:89), so the drawing and the `svg` share
/// it: no scale, the line on the frame at 415.11.
#[test]
fn picture_dpi_option_is_both_bases() {
  let (stderr, html) = convert_html_with(
    repro!("picture_dpi_option_one_basis.tex"),
    "--nodefaultresources",
  );
  clean(&stderr);
  assert_element(
    &html,
    "svg",
    &["width=\"415.11\""],
    concat!(
      r##"<svg fill="none" height="207.56" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 415.11 207.56" width="415.11">"##,
      r##"<g transform="translate(0,207.56) scale(1,-1)"><g transform="translate(0,0)">"##,
      r##"<rect fill="none" height="207.56" stroke="#000000" stroke-width="0.4""##,
      r##" style="--ltx-stroke-color:#000000;" width="415.11" x="0" y="0"></rect>"##,
      r##"<g class="ltx_makebox" transform="translate(207.56,103.78)"></g></g><g transform="translate(415.11,0)">"##,
      r##"<path d="M 0,0 0,207.56" stroke="#000000" stroke-width="0.4" style="--ltx-stroke-color:#000000;">"##,
      r##"</path></g><g transform="translate(207.56,103.78)">"##,
      r##"<text fill="black" style="--ltx-fill-color:black;" transform="scale(1,-1)" x="0" y="0">A</text></g>"##,
      r##"</g></svg>"##,
    ),
  );
}

/// `\fbox{Xg}` (10.23pt high, 5.34pt deep) and `\parbox[t]{40pt}{top\\gy}` (6.15pt, 13.94pt): each
/// `foreignObject` is h+d high, its top h above the `\put` point; Perl put the top at h+d (SVG.pm:175-181,
/// KNOWN_PERL_ERRORS #1487). Row PICFODEPTH.
#[test]
fn picture_label_box_spans_its_depth() {
  let (stderr, html) = html_of(repro!("picture_label_box_spans_its_depth.tex"));
  clean(&stderr);
  assert_element(
    &html,
    "svg",
    &["width=\"132.84\""],
    concat!(
      r##"<svg fill="none" height="79.70" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 132.84 79.70" width="132.84">"##,
      r##"<g transform="translate(0,79.70) scale(0.96,-0.96)"><g transform="translate(13.84,13.84)">"##,
      r##"<g transform="translate(0,14.11) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="20.59" overflow="visible" width="25.64">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text ltx_framed ltx_framed_rectangle" id="p1.pic1.1""##,
      r##" style="--ltx-border-color:#000000;padding:3.0pt;white-space:nowrap;">Xg</span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(69.19,41.51)">"##,
      r##"<g transform="translate(0,8.58) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="26.70" overflow="visible" width="53.13">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_inline-block ltx_parbox ltx_align_top" id="p1.pic1.2""##,
      r##" style="--ltx-box-width:40.0pt;"><span class="ltx_p" id="p1.pic1.2.1">top</span>"##,
      r##"<span class="ltx_p" id="p1.pic1.2.2">gy</span></span></span></span></foreignObject></g></g></g>"##,
      r##"</svg>"##,
    ),
  );
}

/// A `\vbox` holding a paragraph is `\hsize` wide and records it: alone in a `\put` it wraps at its 60pt (no
/// `nowrap`), beside "V" at its own 50pt (`white-space:normal` in the one-line label), and in a `\scalebox` at its
/// 60pt, which the transform scales. Rows PICVBOXHSIZE, PICVBOXMIXED.
#[test]
fn picture_vbox_label_wraps_at_its_width() {
  let (stderr, html) = html_of(repro!("picture_vbox_label_wraps.tex"));
  clean(&stderr);
  assert_element(
    &html,
    "svg",
    &["width=\"265.67\""],
    concat!(
      r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 265.67 132.84" width="265.67">"##,
      r##"<g transform="translate(0,132.84) scale(0.96,-0.96)"><g transform="translate(13.84,13.84)">"##,
      r##"<g transform="translate(0,42.76) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="41.05" overflow="visible" width="79.70">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_inline-block ltx_align_bottom" id="p1.pic1.1" style="--ltx-box-width:60.0pt;">"##,
      r##"<span class="ltx_p" id="p1.pic1.1.1">a long vbox text that TeX breaks</span></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(0,110.7)">"##,
      r##"<g transform="translate(0,42.76) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="41.05" overflow="visible" width="80.76">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.2" style="white-space:nowrap;">V"##,
      r##"<span class="ltx_inline-block ltx_align_bottom" id="p1.pic1.2.1""##,
      r##" style="--ltx-box-width:50.0pt;white-space:normal;">"##,
      r##"<span class="ltx_p" id="p1.pic1.2.1.1">a long vbox text that TeX breaks</span></span></span></span>"##,
      r##"</span></foreignObject></g></g><g transform="translate(138.37,13.84)">"##,
      r##"<g transform="translate(0,7.75) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="7.44" overflow="visible" width="63.76">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<div class="ltx_inline-block ltx_transformed_outer" id="p1.pic1.3""##,
      r##" style="--ltx-box-width:48.0pt;--ltx-box-height:5.6pt;--ltx-box-depth:0.0pt;white-space:nowrap;">"##,
      r##"<span class="ltx_transformed_inner" style="transform:translate(-6.0pt,0.7pt) scale(0.8,0.8) ;">"##,
      r##"<p class="ltx_p ltx_align_bottom" id="p1.pic1.3.1" style="--ltx-box-width:60.0pt;white-space:normal;">"##,
      r##"short</p></span>"##,
      r##"</div></span></span></foreignObject></g></g></g></svg>"##,
    ),
  );
}

/// A `\vbox` or `\vtop` of `\hbox` lines is as wide as its widest line (tex.web §668), and an `\hbox` never breaks:
/// it records no `width`, so it and its lines keep `nowrap`, alone, in a `\makebox(0,0)[l]` and beside "V". A
/// `\vbox` holding a paragraph records its `\hsize` (60pt) and wraps. Rows PICVBOXHSIZE, PICVBOXMIXED.
#[test]
fn picture_vbox_of_hbox_lines_stays_unbroken() {
  let (stderr, html) = html_of(repro!("picture_vbox_of_hbox_lines_unbroken.tex"));
  clean(&stderr);
  assert_element(
    &html,
    "svg",
    &["width=\"318.80\""],
    concat!(
      r##"<svg fill="none" height="159.40" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 318.80 159.40" width="318.80">"##,
      r##"<g transform="translate(0,159.40) scale(0.96,-0.96)"><g transform="translate(13.84,110.7)">"##,
      r##"<g transform="translate(0,26.15) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="28.43" overflow="visible" width="113.84">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_inline-block ltx_align_bottom" id="p1.pic1.1" style="white-space:nowrap;">"##,
      r##"<span class="ltx_p" id="p1.pic1.1.1" style="white-space:nowrap;">Input layer neurons</span>"##,
      r##"<span class="ltx_p" id="p1.pic1.1.2" style="white-space:nowrap;">(n=10)</span></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(179.88,110.7)">"##,
      r##"<g transform="translate(0,9.55) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="25.11" overflow="visible" width="100.42">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_inline-block ltx_align_top" id="p1.pic1.2" style="white-space:nowrap;">"##,
      r##"<span class="ltx_p" id="p1.pic1.2.1" style="white-space:nowrap;">Top aligned label</span>"##,
      r##"<span class="ltx_p" id="p1.pic1.2.2" style="white-space:nowrap;">x</span></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(179.88,41.51)">"##,
      r##"<g class="ltx_makebox" transform="translate(0,-4.8)"><g transform="translate(0,9.55) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="9.17" overflow="visible" width="87.54">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_inline-block ltx_align_bottom" id="p1.pic1.3" style="white-space:nowrap;">"##,
      r##"<span class="ltx_p" id="p1.pic1.3.1" style="white-space:nowrap;">two words here</span></span></span></span>"##,
      r##"</foreignObject></g></g></g><g transform="translate(13.84,41.51)">"##,
      r##"<g transform="translate(0,59.36) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="56.99" overflow="visible" width="79.70">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_inline-block ltx_align_bottom" id="p1.pic1.4" style="--ltx-box-width:60.0pt;">"##,
      r##"<span class="ltx_p" id="p1.pic1.4.1">Some words in a paragraph here</span></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(179.88,0)">"##,
      r##"<g transform="translate(0,26.15) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="25.11" overflow="visible" width="73.19">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.5" style="white-space:nowrap;">V"##,
      r##"<span class="ltx_inline-block ltx_align_bottom" id="p1.pic1.5.1">"##,
      r##"<span class="ltx_p" id="p1.pic1.5.1.1" style="white-space:nowrap;">two words</span>"##,
      r##"<span class="ltx_p" id="p1.pic1.5.1.2" style="white-space:nowrap;">c</span></span></span></span></span>"##,
      r##"</foreignObject></g></g></g></svg>"##,
    ),
  );
}

/// A `\vbox` or `\vtop` holding an `\hbox` besides its paragraph, before it (Perl's `repackHorizontal` packs it into
/// the paragraph) or after, or in its line after `\noindent`, records no `width` and keeps `nowrap`: an `\hbox` never
/// breaks (tex.web §1076), where the browser's wider font broke "Input layer neurons" at 60pt. In
/// `\vbox{\hbox{outer}\vbox{…}}` the inner paragraph box alone records its 60pt. Row PICVBOXMIXED.
#[test]
fn picture_vbox_holding_an_hbox_stays_unbroken() {
  let (stderr, html) = html_of(repro!("picture_vbox_mixed_lines_unbroken.tex"));
  clean(&stderr);
  assert_element(
    &html,
    "svg",
    &["width=\"398.51\""],
    concat!(
      r##"<svg fill="none" height="265.67" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 398.51 265.67" width="398.51">"##,
      r##"<g transform="translate(0,265.67) scale(0.96,-0.96)"><g transform="translate(0,249.07)">"##,
      r##"<g transform="translate(0,9.55) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="25.11" overflow="visible" width="79.70">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span id="p1.pic1.1" class="ltx_inline-block ltx_align_top" style="white-space:nowrap;">"##,
      r##"<span id="p1.pic1.1.1" class="ltx_p" style="white-space:nowrap;">Input layer neurons</span>"##,
      r##"<span id="p1.pic1.1.2" class="ltx_p" style="white-space:nowrap;">Para text here</span></span></span>"##,
      r##"</span></foreignObject></g></g><g transform="translate(207.56,249.07)">"##,
      r##"<g transform="translate(0,10.38) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="13.28" overflow="visible" width="79.70">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span id="p1.pic1.2" class="ltx_inline-block ltx_align_bottom" style="white-space:nowrap;">"##,
      r##"<span id="p1.pic1.2.1" class="ltx_p" style="white-space:nowrap;">Output layer values</span>"##,
      r##"<span id="p1.pic1.2.2" class="ltx_p" style="white-space:nowrap;">(n=10)</span>"##,
      r##"<span id="p1.pic1.2.3" class="ltx_p" style="white-space:nowrap;">words</span></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(0,138.37)">"##,
      r##"<g transform="translate(0,42.76) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="41.05" overflow="visible" width="79.70">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span id="p1.pic1.3" class="ltx_inline-block ltx_align_bottom" style="white-space:nowrap;">"##,
      r##"<span id="p1.pic1.3.1" class="ltx_p" style="white-space:nowrap;">Para first words</span>"##,
      r##"<span id="p1.pic1.3.2" class="ltx_p" style="white-space:nowrap;">Hidden units</span></span></span>"##,
      r##"</span></foreignObject></g></g><g transform="translate(207.56,138.37)">"##,
      r##"<g transform="translate(0,52.30) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="50.21" overflow="visible" width="79.70">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span id="p1.pic1.4" class="ltx_inline-block ltx_align_bottom" style="white-space:nowrap;">"##,
      r##"<span id="p1.pic1.4.1" class="ltx_p" style="white-space:nowrap;">outer</span>"##,
      r##"<span id="p1.pic1.4.2" class="ltx_p ltx_align_bottom" style="--ltx-box-width:60.0pt;white-space:normal;">inner paragraph text here"##,
      r##"</span></span></span></span></foreignObject></g></g><g transform="translate(0,27.67)">"##,
      r##"<g transform="translate(0,42.76) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="41.05" overflow="visible" width="79.70">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span id="p1.pic1.5" class="ltx_inline-logical-block ltx_align_bottom" style="white-space:nowrap;">"##,
      r##"<span id="p1.pic1.p1" class="ltx_para ltx_noindent">"##,
      r##"<span id="p1.pic1.p1.1" class="ltx_p" style="white-space:nowrap;">"##,
      r##"<span id="p1.pic1.p1.1.1" class="ltx_text">Lead box</span>Para text words here</span></span></span>"##,
      r##"</span></span></foreignObject></g></g></g></svg>"##,
    ),
  );
}

/// Partial `\oval(w,h)[part]` keeps `part` on `ltx:rect` (SCHEMA_EXTENSIONS S18, OXIDIZED_DESIGN #1595) and renders as
/// `<svg:path>` with Y-up outward arcs (KNOWN_PERL_ERRORS #1703), while full ovals (`\oval(w,h)` and `\oval(w,h)[]`)
/// stay `<svg:rect>` and conflicting `[tb]` draws nothing. Row OVALPART.
#[test]
fn oval_partial_arcs_render_as_paths() {
  let (stderr, html) = html_of(repro!("oval_partial_arcs.tex"));
  clean(&stderr);
  let svgs = xml_elements(&html, "svg", &[]);
  assert_eq!(svgs.len(), 1, "expected 1 svg element: {html}");
  let doc = roxmltree::Document::parse(&svgs[0]).expect("valid SVG XML");
  let paths: Vec<(String, bool)> = doc
    .descendants()
    .filter(|n| n.has_tag_name("path"))
    .map(|n| {
      let has_rect_geom = ["x", "y", "width", "height", "rx", "ry", "part"]
        .iter()
        .any(|attr| n.has_attribute(*attr));
      (
        n.attribute("d").unwrap_or_default().to_string(),
        has_rect_geom,
      )
    })
    .collect();
  assert!(
    paths.iter().all(|(_, geom)| !geom),
    "svg:path must not carry rect geometry or part attributes: {paths:?}"
  );
  let ds: Vec<&str> = paths.iter().map(|(d, _)| d.as_str()).collect();
  assert_eq!(
    ds,
    [
      // [t], [b], [l], [r] on (40,20): x∈[-27.67,27.68], y∈[-13.84,13.83], r=13.835
      "M -27.67 0 A 13.84 13.84 0 0 0 -13.84 13.83 L 13.84 13.83 A 13.84 13.84 0 0 0 27.68 0",
      "M 27.68 0 A 13.84 13.84 0 0 0 13.84 -13.84 L -13.84 -13.84 A 13.84 13.84 0 0 0 -27.67 0",
      "M 0 -13.84 L -13.84 -13.84 A 13.84 13.84 0 0 0 -27.67 0 A 13.84 13.84 0 0 0 -13.84 13.83 L 0 13.83",
      "M 0 13.83 L 13.84 13.83 A 13.84 13.84 0 0 0 27.68 0 A 13.84 13.84 0 0 0 13.84 -13.84 L 0 -13.84",
      // [tl], [lt], [tr], [br], [bl] on (40,20)
      "M -27.67 0 A 13.84 13.84 0 0 0 -13.84 13.83 L 0 13.83",
      "M -27.67 0 A 13.84 13.84 0 0 0 -13.84 13.83 L 0 13.83",
      "M 0 13.83 L 13.84 13.83 A 13.84 13.84 0 0 0 27.68 0",
      "M 27.68 0 A 13.84 13.84 0 0 0 13.84 -13.84 L 0 -13.84",
      "M 0 -13.84 L -13.84 -13.84 A 13.84 13.84 0 0 0 -27.67 0",
      // tall (20,40)[t]
      "M -13.84 0 L -13.84 13.84 A 13.84 13.84 0 0 0 0 27.68 A 13.84 13.84 0 0 0 13.83 13.84 L 13.83 0",
      // circular (20,20)[t]
      "M -13.84 0 A 13.84 13.84 0 0 0 0 13.83 A 13.84 13.84 0 0 0 13.83 0",
      // explicit small radius [3](40,20)[t]: r=4.15
      "M -27.67 0 L -27.67 9.68 A 4.15 4.15 0 0 0 -23.52 13.83 L 23.53 13.83 A 4.15 4.15 0 0 0 27.68 9.68 L 27.68 0",
    ],
    "{html}"
  );
  // Full ovals `(40,20)` and `(40,20)[]` stay `<svg:rect>` without `part`; `[tb]` emits neither rect nor path.
  let rects: Vec<_> = doc
    .descendants()
    .filter(|n| n.has_tag_name("rect"))
    .collect();
  assert_eq!(rects.len(), 2, "expected 2 full oval rects: {html}");
  assert!(rects.iter().all(|r| !r.has_attribute("part")), "{html}");
}
