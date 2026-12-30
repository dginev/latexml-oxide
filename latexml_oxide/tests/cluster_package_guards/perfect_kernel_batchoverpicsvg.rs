//! Red/green guards for batch OVERPICSVG: a picture's `svg:text` holds characters only (since PICLABELS, and font
//! runs as `tspan`s: `A \textbf{B}`). An `ltx:text` holding any other element (a graphic, a formula: overpic's
//! `\put(0,0){\makebox(0,0)[bl]{\usebox\OVP@box}}`, an `\mbox`/`\fbox` round a graphic) goes whole into a
//! `foreignObject` (latexml_post `svg.rs` `convert_node`): a browser draws no `foreignObject` or nested `svg:text`
//! inside an `svg:text`, so the overpic image was invisible. A label's `color` fills its `svg:text`. That
//! `foreignObject`'s span does not wrap (TeX never breaks an `\hbox`), and content outside a `\put` sits at the
//! picture's origin (round 1). Each guard converts its repro under
//! `tools/perfect_kernel/repros/graphics-post/` (pdflatex: 0 errors) to HTML, the image a 4x2 px PNG standing in for
//! `quadrants.pdf` (the same 2:1 box, no PDF converter needed), and asserts the picture's whole `svg`.
use std::process::Command;

use latexml::util::test::{assert_element, normalize_markup, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/graphics-post/",
      $path
    ))
  };
}

/// A 4x2 px red PNG (no density: a 4x2 bp natural box, 2:1 as `quadrants.pdf`'s 216x108 bp).
const PNG: &[u8] = &[
  137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 4, 0, 0, 0, 2, 8, 2, 0, 0,
  0, 240, 202, 234, 52, 0, 0, 0, 16, 73, 68, 65, 84, 120, 218, 99, 248, 207, 192, 0, 71, 12, 200,
  28, 0, 111, 170, 7, 249, 104, 221, 175, 167, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

/// `tex` to HTML under the ar5iv.sty preload (ids on every element, as on arXiv), `quadrants.png` beside it:
/// (stderr, html).
pub(super) fn html_of(tex: &str) -> (String, String) {
  let work = tempfile::tempdir().expect("tempdir");
  std::fs::write(work.path().join("t.tex"), tex).expect("write t.tex");
  std::fs::write(work.path().join("quadrants.png"), PNG).expect("write quadrants.png");
  let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "t.tex",
      "--dest",
      "t.html",
      "--timeout=110",
      "--nodefaultresources",
      "--preload=ar5iv.sty",
    ])
    .current_dir(work.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&out.stderr).replace('\u{1b}', "");
  let html = std::fs::read_to_string(work.path().join("t.html")).unwrap_or_default();
  (stderr, html)
}

/// Overpic's base image (`\usebox` of an `\hbox`, an `ltx:text` given an id) is a `foreignObject` under the makebox
/// group, the labels over it: the plain label an `svg:text`, the formula its own `foreignObject`. Witnesses 2201.05136
/// (A1.F12), 2003.04321, 2406.16860, 2405.00666.
#[test]
fn overpic_image_is_drawn_under_its_labels() {
  let (stderr, html) = html_of(repro!("overpic_image_under_its_labels.tex"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_element(
    &html,
    "svg",
    &["width=\"265.67\""],
    concat!(
      r##"<svg class="ltx_picture" fill="none" height="132.84" id="S0.F1.pic1" overflow="visible" stroke="none""##,
      r##" style="--ltx-panel-width:0.58;font-size:10pt;--svg-text-size:10pt" version="1.1""##,
      r##" viewBox="0 0 265.67 132.84" width="265.67"><g transform="translate(0,132.84) scale(0.96,-0.96)">"##,
      r##"<g transform="translate(0,0)"><g class="ltx_makebox" transform="translate(0,0)">"##,
      r##"<g transform="translate(0,138.37) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="S0.F1.pic1.1" style="white-space:nowrap;"><img alt="Refer to caption""##,
      r##" class="ltx_graphics ltx_img_landscape" height="133" id="S0.F1.pic1.g1""##,
      r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
      r##"</foreignObject></g></g></g><g transform="translate(27.67,27.67)"><text fill="black" id="S0.F1.pic1.2""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">A label</text></g>"##,
      r##"<g transform="translate(221.39,13.84)"><g transform="translate(0,11.21) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="10.76" overflow="visible" width="13.55">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<math alttext="x^{2}" class="ltx_Math" display="inline" id="S0.F1.pic1.m1""##,
      r##" intent=":literal"><msup><mi>x</mi><mn>2</mn></msup></math></span></span>"##,
      r##"</foreignObject></g></g></g></svg>"##,
    ),
  );
}

/// Overpic's coordinate modes: `percent` (the longer side 100 units) and `abs` (`unit=1pt`) place P and Q at one
/// point, and the OVP keys reach `\includegraphics` without a keyval Warning (overpic.sty's `\OVP@setkeys@relaxed`).
#[test]
fn overpic_percent_and_abs_place_labels_alike() {
  let (stderr, html) = html_of(repro!("overpic_percent_and_abs_modes.tex"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  let pictures = xml_elements(&html, "svg", &["width=\"265.67\""]);
  let expected = [
    concat!(
      r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1""##,
      r##" viewBox="0 0 265.67 132.84" width="265.67"><g transform="translate(0,132.84) scale(0.96,-0.96)">"##,
      r##"<g transform="translate(0,0)"><g class="ltx_makebox" transform="translate(0,0)">"##,
      r##"<g transform="translate(0,138.37) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.1" style="white-space:nowrap;"><img alt="[Uncaptioned image]""##,
      r##" class="ltx_graphics ltx_img_landscape" height="133" id="p1.pic1.g1""##,
      r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
      r##"</foreignObject></g></g></g><g transform="translate(207.56,96.86)"><text fill="black" id="p1.pic1.2""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">P</text></g></g>"##,
      r##"</svg>"##,
    ),
    concat!(
      r##"<svg fill="none" height="132.84" id="p2.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1""##,
      r##" viewBox="0 0 265.67 132.84" width="265.67"><g transform="translate(0,132.84) scale(0.96,-0.96)">"##,
      r##"<g transform="translate(0,0)"><g class="ltx_makebox" transform="translate(0,0)">"##,
      r##"<g transform="translate(0,138.37) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p2.pic1.1" style="white-space:nowrap;"><img alt="[Uncaptioned image]""##,
      r##" class="ltx_graphics ltx_img_landscape" height="133" id="p2.pic1.g1""##,
      r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
      r##"</foreignObject></g></g></g><g transform="translate(207.56,96.86)"><text fill="black" id="p2.pic1.2""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">Q</text></g></g>"##,
      r##"</svg>"##,
    ),
  ];
  assert_eq!(pictures, expected.map(normalize_markup), "{html}");
}

/// A label's colour fills its `svg:text`: white, red (`\textcolor`), and black for an uncoloured one (audit #28).
#[test]
fn picture_label_colour_fills_its_text() {
  let (stderr, html) = html_of(repro!("picture_label_colour_fills_its_text.tex"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_element(
    &html,
    "svg",
    &["width=\"265.67\""],
    concat!(
      r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1""##,
      r##" viewBox="0 0 265.67 132.84" width="265.67"><g transform="translate(0,132.84) scale(0.96,-0.96)">"##,
      r##"<g transform="translate(0,0)"><g class="ltx_makebox" transform="translate(0,0)">"##,
      r##"<g transform="translate(0,138.37) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.1" style="white-space:nowrap;"><img alt="[Uncaptioned image]""##,
      r##" class="ltx_graphics ltx_img_landscape" height="133" id="p1.pic1.g1""##,
      r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
      r##"</foreignObject></g></g></g><g transform="translate(166.04,110.7)"><text"##,
      r##" fill="#FFFFFF" id="p1.pic1.2" style="--ltx-fill-color:#FFFFFF;" transform="scale(1.041667,-1.041667)" x="0" y="0">W"##,
      r##"</text></g><g transform="translate(221.39,27.67)"><text fill="#FF0000" id="p1.pic1.3""##,
      r##" style="--ltx-fill-color:#FF0000;" transform="scale(1.041667,-1.041667)" x="0" y="0">R</text></g>"##,
      r##"<g transform="translate(27.67,27.67)"><text fill="black" id="p1.pic1.4""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">K</text></g></g>"##,
      r##"</svg>"##,
    ),
  );
}

/// The general class: a graphic in an `\mbox` (an `ltx:text` with an id) or an `\fbox` (an `ltx:text` with a frame)
/// in a `\put` is a `foreignObject` holding that text's span; a plain label stays an `svg:text`.
#[test]
fn picture_boxed_graphic_in_put_is_drawn() {
  let (stderr, html) = html_of(repro!("picture_boxed_graphic_in_put.tex"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_element(
    &html,
    "svg",
    &["width=\"265.67\""],
    concat!(
      r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1""##,
      r##" viewBox="0 0 265.67 132.84" width="265.67"><g transform="translate(0,132.84) scale(0.96,-0.96)">"##,
      r##"<g transform="translate(0,0)"><g transform="translate(0,138.37) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.1" style="white-space:nowrap;"><img alt="[Uncaptioned image]""##,
      r##" class="ltx_graphics ltx_img_landscape" height="133" id="p1.pic1.g1""##,
      r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(166.04,83.02)">"##,
      r##"<g transform="translate(0,32.38) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="35.60" overflow="visible" width="62.17">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text ltx_framed ltx_framed_rectangle" id="p1.pic1.2""##,
      r##" style="--ltx-border-color:#000000;padding:3.0pt;white-space:nowrap;"><img alt="[Uncaptioned image]""##,
      r##" class="ltx_graphics ltx_img_landscape" height="27" id="p1.pic1.g2""##,
      r##" src="quadrants.png" style="aspect-ratio:54/27;" width="54"></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(27.67,27.67)"><text fill="black" id="p1.pic1.3""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">Label</text></g>"##,
      r##"</g></svg>"##,
    ),
  );
}

/// A label holding a formula (`y = $x$`) is one `foreignObject`, sized by its `\put` group; a plain-text label stays an
/// `svg:text`, and so does one holding a nested font run (`A \textbf{B}`, its run a `tspan`, PICLABELS).
#[test]
fn picture_text_label_with_inner_markup_is_drawn() {
  let (stderr, html) = html_of(repro!("picture_text_label_with_inner_markup.tex"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_element(
    &html,
    "svg",
    &["width=\"265.67\""],
    concat!(
      r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 265.67 132.84" width="265.67">"##,
      r##"<g transform="translate(0,132.84) scale(0.96,-0.96)"><g transform="translate(13.84,110.7)">"##,
      r##"<text fill="black" id="p1.pic1.1""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">Plain</text></g>"##,
      r##"<g transform="translate(13.84,69.19)">"##,
      r##"<text fill="black" id="p1.pic1.2" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">A "##,
      r##"<tspan font-weight="bold" id="p1.pic1.2.1">B</tspan></text></g><g transform="translate(13.84,27.67)">"##,
      r##"<g transform="translate(0,5.95) scale(1.041667,-1.041667)"><foreignObject height="8.24" overflow="visible" width="33.74">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.3" style="white-space:nowrap;">y = "##,
      r##"<math alttext="x" class="ltx_Math" display="inline" id="p1.pic1.m1""##,
      r##" intent=":literal"><mi>x</mi></math></span>"##,
      r##"</span></span></foreignObject></g></g></g></svg>"##,
    ),
  );
}

/// The package's own mode: `\usepackage[abs]{overpic}` reads `\put(150,70)` in points, and `\setOverpic{percent}`
/// switches the next environment back (overpic.sty's options and user command). Witness 2406.16860 (`[abs]`, Figure 2).
#[test]
fn overpic_package_option_and_setoverpic_set_the_mode() {
  let (stderr, html) = html_of(repro!("overpic_package_abs_option.tex"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  let pictures = xml_elements(&html, "svg", &["width=\"265.67\""]);
  assert_eq!(
    pictures,
    [
      concat!(
        r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1""##,
        r##" viewBox="0 0 265.67 132.84" width="265.67"><g transform="translate(0,132.84) scale(0.96,-0.96)">"##,
        r##"<g transform="translate(0,0)"><g class="ltx_makebox" transform="translate(0,0)">"##,
        r##"<g transform="translate(0,138.37) scale(1.041667,-1.041667)">"##,
        r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
        r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
        r##"<span class="ltx_text" id="p1.pic1.1" style="white-space:nowrap;"><img alt="[Uncaptioned image]""##,
        r##" class="ltx_graphics ltx_img_landscape" height="133" id="p1.pic1.g1""##,
        r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
        r##"</foreignObject></g></g></g><g transform="translate(207.56,96.86)"><text"##,
        r##" fill="black" id="p1.pic1.2" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">Q"##,
        r##"</text></g></g></svg>"##,
      ),
      concat!(
        r##"<svg fill="none" height="132.84" id="p2.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1""##,
        r##" viewBox="0 0 265.67 132.84" width="265.67"><g transform="translate(0,132.84) scale(0.96,-0.96)">"##,
        r##"<g transform="translate(0,0)"><g class="ltx_makebox" transform="translate(0,0)">"##,
        r##"<g transform="translate(0,138.37) scale(1.041667,-1.041667)">"##,
        r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
        r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
        r##"<span class="ltx_text" id="p2.pic1.1" style="white-space:nowrap;"><img alt="[Uncaptioned image]""##,
        r##" class="ltx_graphics ltx_img_landscape" height="133" id="p2.pic1.g1""##,
        r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
        r##"</foreignObject></g></g></g><g transform="translate(207.56,96.86)"><text"##,
        r##" fill="black" id="p2.pic1.2" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">P"##,
        r##"</text></g></g></svg>"##,
      ),
    ]
    .map(normalize_markup),
    "{html}"
  );
}

/// A `\put` label is an `\hbox`, which TeX never breaks: a label holding an element says `white-space:nowrap` inline
/// (any stylesheet), and so does each `ltx_p`/`ltx_td` in it, which the stylesheets set `normal` (a `\scalebox`'s
/// line, a `\shortstack`'s, a cell); a box set at a measure inside it (a `\parbox`, a `p{}` cell's block: `width` and
/// `vattach`, no transform) breaks at that width (`white-space:normal`); a `\parbox` put on its own carries neither, a
/// `\scalebox` put on its own is a label. A `\\` in the label's own `\hbox` breaks no line in TeX (`\@gnewline`'s
/// `\break` in restricted horizontal mode; its `\hfil` stretches only in a wider box): no `br`, the `foreignObject` at the one line's place; inside the parbox it breaks. Witnesses
/// 2405.00666 (58 labels on two or more lines in Chrome), 2003.04321 (S3.F8).
#[test]
fn picture_label_stays_on_one_line() {
  let (stderr, html) = html_of(repro!("picture_label_stays_on_one_line.tex"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_element(
    &html,
    "svg",
    &["height=\"159.40\""],
    concat!(
      r##"<svg fill="none" height="159.40" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 318.80 159.40" width="318.80">"##,
      r##"<g transform="translate(0,159.40) scale(0.96,-0.96)"><g transform="translate(13.84,138.37)">"##,
      r##"<text fill="black" id="p1.pic1.1""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">Centered "##,
      r##"<tspan font-weight="bold" id="p1.pic1.1.1">Bold</tspan> mid</text></g>"##,
      r##"<g transform="translate(13.84,103.78)">"##,
      r##"<g transform="translate(0,9.55) scale(1.041667,-1.041667)"><foreignObject height="11.69" overflow="visible""##,
      r##" width="83.15">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.2" style="white-space:nowrap;">Ag "##,
      r##"<em class="ltx_emph ltx_font_italic" id="p1.pic1.2.1">gy</em>"##,
      r##" descend</span></span></span></foreignObject></g>"##,
      r##"</g><g transform="translate(13.84,69.19)"><g transform="translate(0,9.55) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="43.57" overflow="visible" width="80.76"><span class="ltx_foreignobject_container">"##,
      r##"<span class="ltx_foreignobject_content"><span class="ltx_text" id="p1.pic1.3" style="white-space:nowrap;">A"##,
      r##"<span class="ltx_inline-block ltx_parbox ltx_align_top" id="p1.pic1.3.1""##,
      r##" style="--ltx-box-width:50.0pt;white-space:normal;">"##,
      r##"<span class="ltx_p" id="p1.pic1.3.1.1">long parbox text that wraps</span></span></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(179.88,69.19)"><g transform="translate(0,9.55)"##,
      r##" scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="43.57" overflow="visible" width="66.42"><span class="ltx_foreignobject_container">"##,
      r##"<span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_inline-block ltx_parbox ltx_align_top" id="p1.pic1.4" style="--ltx-box-width:50.0pt;">"##,
      r##"<span class="ltx_p" id="p1.pic1.4.1">direct parbox text that"##,
      r##" wraps</span></span></span></span></foreignObject>"##,
      r##"</g></g><g transform="translate(179.88,138.37)"><g transform="translate(0,28.37) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="47.82" overflow="visible" width="83.42"><div class="ltx_foreignobject_container">"##,
      r##"<div class="ltx_foreignobject_content"><div class="ltx_text" id="p1.pic1.5" style="white-space:nowrap;">X"##,
      r##"<table class="ltx_tabular ltx_align_middle" id="p1.pic1.5.1"><tbody class="ltx_tbody">"##,
      r##"<tr class="ltx_tr" id="p1.pic1.5.1.1">"##,
      r##"<td class="ltx_td ltx_align_left ltx_align_top" id="p1.pic1.5.1.1.1" style="white-space:nowrap;">"##,
      r##"<span class="ltx_inline-block ltx_align_top" id="p1.pic1.5.1.1.1.1""##,
      r##" style="--ltx-box-width:40.0pt;white-space:normal;">"##,
      r##"<span class="ltx_p" id="p1.pic1.5.1.1.1.1.1">long cell text wraps</span></span></td></tr></tbody></table>"##,
      r##"</div></div></div></foreignObject></g></g></g></svg>"##,
    ),
  );
  assert_element(
    &html,
    "svg",
    &["height=\"112.91\""],
    concat!(
      r##"<svg fill="none" height="112.91" id="p2.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 318.80 112.91" width="318.80">"##,
      r##"<g transform="translate(0,112.91) scale(0.96,-0.96)"><g transform="translate(13.84,83.02)">"##,
      r##"<g transform="translate(0,9.41) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="11.16" overflow="visible" width="110.52">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p2.pic1.1" style="white-space:nowrap;">S"##,
      r##"<span class="ltx_inline-block ltx_transformed_outer" id="p2.pic1.1.1""##,
      r##" style="--ltx-box-width:74.3pt;--ltx-box-height:5.6pt;--ltx-box-depth:1.6pt;">"##,
      r##"<span class="ltx_transformed_inner" style="transform:translate(-9.3pt,0.9pt) scale(0.8,0.8) ;">"##,
      r##"<span class="ltx_p" id="p2.pic1.1.1.1" style="white-space:nowrap;">scaled long label text</span>"##,
      r##"</span></span></span></span></span></foreignObject></g></g><g transform="translate(179.88,83.02)">"##,
      r##"<g transform="translate(0,26.01) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="24.97" overflow="visible" width="109.32">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p2.pic1.2" style="white-space:nowrap;">T"##,
      r##"<span class="ltx_inline-block" id="p2.pic1.2.1">"##,
      r##"<span class="ltx_p" id="p2.pic1.2.1.1" style="white-space:nowrap;">a longer top line</span>"##,
      r##"<span class="ltx_p" id="p2.pic1.2.1.2" style="white-space:nowrap;">bottom line</span>"##,
      r##"</span></span></span></span></foreignObject></g></g><g transform="translate(13.84,48.43)">"##,
      r##"<g transform="translate(0,7.75) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="7.44" overflow="visible" width="109.06">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<div class="ltx_inline-block ltx_transformed_outer" id="p2.pic1.3""##,
      r##" style="--ltx-box-width:82.1pt;--ltx-box-height:5.6pt;--ltx-box-depth:0.0pt;white-space:nowrap;">"##,
      r##"<span class="ltx_transformed_inner" style="transform:translate(-10.3pt,0.7pt) scale(0.8,0.8) ;">"##,
      r##"<p class="ltx_p" id="p2.pic1.3.1" style="white-space:nowrap;">direct scaled "##,
      r##"<span class="ltx_text ltx_font_bold" id="p2.pic1.3.1.1">label</span> text</p></span></div>"##,
      r##"</span></span></foreignObject></g></g><g transform="translate(179.88,48.43)">"##,
      r##"<g transform="translate(0,9.41) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="24.97" overflow="visible" width="79.83">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p2.pic1.4" style="white-space:nowrap;">P"##,
      r##"<span class="ltx_inline-block ltx_parbox ltx_align_top" id="p2.pic1.4.1""##,
      r##" style="--ltx-box-width:50.0pt;white-space:normal;"><span class="ltx_p" id="p2.pic1.4.1.1">one "##,
      r##"<span class="ltx_text ltx_font_bold" id="p2.pic1.4.1.1.1">two<br class="ltx_break">three</span>"##,
      r##"</span></span></span></span></span></foreignObject></g></g><g transform="translate(13.84,13.84)">"##,
      r##"<g transform="translate(0,9.41) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="9.03" overflow="visible" width="38.79">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p2.pic1.5" style="white-space:nowrap;">Twolines "##,
      r##"<span class="ltx_text ltx_font_bold" id="p2.pic1.5.1">bb</span></span></span></span>"##,
      r##"</foreignObject></g></g></g></svg>"##,
    ),
  );
}

/// Text or a formula typed in a picture outside any `\put` sits at the picture's origin, TeX's current point there,
/// with its own size (none recorded: 1pt), not the picture's (which drew it at the top-left).
#[test]
fn picture_stray_text_and_formula_sit_at_the_origin() {
  let (stderr, html) = html_of(repro!("picture_stray_text_at_origin.tex"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  let pictures = xml_elements(&html, "svg", &["width=\"265.67\""]);
  let expected = [
    concat!(
      r##"<svg fill="none" height="79.70" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 265.67 79.70" width="265.67">"##,
      r##"<g transform="translate(0,79.70) scale(0.96,-0.96)"><g transform="translate(138.37,41.51)">"##,
      r##"<text fill="black" id="p1.pic1.1""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">a</text></g>"##,
      r##"<text fill="black" id="p1.pic1.2""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">Stray "##,
      r##"<tspan font-weight="bold" id="p1.pic1.2.1">x</tspan></text></g></svg>"##,
    ),
    concat!(
      r##"<svg fill="none" height="79.70" id="p1.pic2" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 265.67 79.70" width="265.67">"##,
      r##"<g transform="translate(0,79.70) scale(0.96,-0.96)"><g transform="translate(138.37,41.51)">"##,
      r##"<text fill="black" id="p1.pic2.1""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">b</text></g>"##,
      r##"<g transform="translate(0,1.38) scale(1.041667,-1.041667)"><foreignObject height="1.33" overflow="visible" width="1.33">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<math alttext="y^{2}" class="ltx_Math" display="inline" id="p1.pic2.m1""##,
      r##" intent=":literal"><msup><mi>y</mi><mn>2"##,
      r##"</mn></msup></math></span></span></foreignObject></g></g></svg>"##,
    ),
  ];
  assert_eq!(pictures, expected.map(normalize_markup), "{html}");
}

/// `\setOverpic` is overpic.sty's strict `\setkeys{OVP}` (overpic.sty:128-130): an unknown key is reported (keyval's
/// unknown-key Warning, as for any strict `\setkeys`; pdflatex errs); the document goes on.
#[test]
fn setoverpic_reports_an_unknown_key() {
  let (stderr, html) = html_of(repro!("overpic_setoverpic_unknown_key.tex"));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 1),
    "{stderr}"
  );
  assert!(
    stderr.contains("Warning:undefined:Encountered unknown KeyVals key 'bogus'"),
    "{stderr}"
  );
  assert_element(&html, "p", &[], r##"<p class="ltx_p" id="p1.1">Text.</p>"##);
}
