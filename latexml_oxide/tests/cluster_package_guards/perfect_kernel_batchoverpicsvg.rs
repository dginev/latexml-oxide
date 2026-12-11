//! Red/green guards for batch OVERPICSVG: a picture's `svg:text` holds characters only. An `ltx:text` holding an
//! element (a graphic, a formula, a nested text: overpic's `\put(0,0){\makebox(0,0)[bl]{\usebox\OVP@box}}`, an
//! `\mbox`/`\fbox` round a graphic, `A \textbf{B}`) goes whole into a `foreignObject` (latexml_post `svg.rs`
//! `convert_node`): a browser draws no `foreignObject` or nested `svg:text` inside an `svg:text`, so the overpic image
//! was invisible. A label's `color` fills its `svg:text`. Each guard converts its repro under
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
fn html_of(tex: &str) -> (String, String) {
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
      r##"<svg fill="none" height="132.84" overflow="visible" stroke="none" version="1.1""##,
      r##" width="265.67"><g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<g transform="translate(0,0)"><g class="makebox" transform="translate(0,0)">"##,
      r##"<g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="S0.F1.pic1.1"><img alt="Refer to caption""##,
      r##" class="ltx_graphics ltx_img_landscape" height="133" id="S0.F1.pic1.g1""##,
      r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
      r##"</foreignObject></g></g></g><g transform="translate(27.67,27.67)"><text fill="black""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1,-1)" x="0" y="0">A label</text></g>"##,
      r##"<g transform="translate(221.39,13.84)"><g transform="translate(0,10.76) scale(1,-1)">"##,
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
      r##"<svg fill="none" height="132.84" overflow="visible" stroke="none" version="1.1""##,
      r##" width="265.67"><g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<g transform="translate(0,0)"><g class="makebox" transform="translate(0,0)">"##,
      r##"<g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.1"><img alt="[Uncaptioned image]""##,
      r##" class="ltx_graphics ltx_img_landscape" height="133" id="p1.pic1.g1""##,
      r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
      r##"</foreignObject></g></g></g><g transform="translate(207.56,96.86)"><text fill="black""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1,-1)" x="0" y="0">P</text></g></g>"##,
      r##"</svg>"##,
    ),
    concat!(
      r##"<svg fill="none" height="132.84" overflow="visible" stroke="none" version="1.1""##,
      r##" width="265.67"><g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<g transform="translate(0,0)"><g class="makebox" transform="translate(0,0)">"##,
      r##"<g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p2.pic1.1"><img alt="[Uncaptioned image]""##,
      r##" class="ltx_graphics ltx_img_landscape" height="133" id="p2.pic1.g1""##,
      r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
      r##"</foreignObject></g></g></g><g transform="translate(207.56,96.86)"><text fill="black""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1,-1)" x="0" y="0">Q</text></g></g>"##,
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
      r##"<svg fill="none" height="132.84" overflow="visible" stroke="none" version="1.1""##,
      r##" width="265.67"><g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<g transform="translate(0,0)"><g class="makebox" transform="translate(0,0)">"##,
      r##"<g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.1"><img alt="[Uncaptioned image]""##,
      r##" class="ltx_graphics ltx_img_landscape" height="133" id="p1.pic1.g1""##,
      r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
      r##"</foreignObject></g></g></g><g transform="translate(166.04,110.7)"><text"##,
      r##" fill="#FFFFFF" style="--ltx-fill-color:#FFFFFF;" transform="scale(1,-1)" x="0" y="0">W"##,
      r##"</text></g><g transform="translate(221.39,27.67)"><text fill="#FF0000""##,
      r##" style="--ltx-fill-color:#FF0000;" transform="scale(1,-1)" x="0" y="0">R</text></g>"##,
      r##"<g transform="translate(27.67,27.67)"><text fill="black""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1,-1)" x="0" y="0">K</text></g></g>"##,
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
      r##"<svg fill="none" height="132.84" overflow="visible" stroke="none" version="1.1""##,
      r##" width="265.67"><g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<g transform="translate(0,0)"><g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.1"><img alt="[Uncaptioned image]""##,
      r##" class="ltx_graphics ltx_img_landscape" height="133" id="p1.pic1.g1""##,
      r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(166.04,83.02)">"##,
      r##"<g transform="translate(0,35.60) scale(1,-1)">"##,
      r##"<foreignObject height="31.08" overflow="visible" width="62.17">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text ltx_framed ltx_framed_rectangle" id="p1.pic1.2""##,
      r##" style="--ltx-border-color:#000000;padding:3.0pt;"><img alt="[Uncaptioned image]""##,
      r##" class="ltx_graphics ltx_img_landscape" height="27" id="p1.pic1.g2""##,
      r##" src="quadrants.png" style="aspect-ratio:54/27;" width="54"></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(27.67,27.67)"><text fill="black""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1,-1)" x="0" y="0">Label</text></g>"##,
      r##"</g></svg>"##,
    ),
  );
}

/// A label holding a nested text (`A \textbf{B}`) or a formula (`y = $x$`) is one `foreignObject`, sized by its `\put`
/// group; a plain-text label stays an `svg:text`.
#[test]
fn picture_text_label_with_inner_markup_is_one_foreign_object() {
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
      r##"<svg fill="none" height="132.84" overflow="visible" stroke="none" version="1.1""##,
      r##" width="265.67"><g transform="translate(0,132.84) scale(1,-1)">"##,
      r##"<g transform="translate(13.84,110.7)"><text fill="black""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1,-1)" x="0" y="0">Plain</text></g>"##,
      r##"<g transform="translate(13.84,69.19)"><g transform="translate(0,9.17) scale(1,-1)">"##,
      r##"<foreignObject height="9.17" overflow="visible" width="25.24">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.2">A "##,
      r##"<span class="ltx_text ltx_font_bold" id="p1.pic1.2.1">B</span></span></span></span>"##,
      r##"</foreignObject></g></g><g transform="translate(13.84,27.67)">"##,
      r##"<g transform="translate(0,8.24) scale(1,-1)">"##,
      r##"<foreignObject height="5.71" overflow="visible" width="33.74">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.3">y = "##,
      r##"<math alttext="x" class="ltx_Math" display="inline" id="p1.pic1.m1" intent=":literal">"##,
      r##"<mi>x</mi></math></span></span></span></foreignObject></g></g></g></svg>"##,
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
        r##"<svg fill="none" height="132.84" overflow="visible" stroke="none" version="1.1""##,
        r##" width="265.67"><g transform="translate(0,132.84) scale(1,-1)">"##,
        r##"<g transform="translate(0,0)"><g class="makebox" transform="translate(0,0)">"##,
        r##"<g transform="translate(0,132.84) scale(1,-1)">"##,
        r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
        r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
        r##"<span class="ltx_text" id="p1.pic1.1"><img alt="[Uncaptioned image]""##,
        r##" class="ltx_graphics ltx_img_landscape" height="133" id="p1.pic1.g1""##,
        r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
        r##"</foreignObject></g></g></g><g transform="translate(207.56,96.86)"><text"##,
        r##" fill="black" style="--ltx-fill-color:black;" transform="scale(1,-1)" x="0" y="0">Q"##,
        r##"</text></g></g></svg>"##,
      ),
      concat!(
        r##"<svg fill="none" height="132.84" overflow="visible" stroke="none" version="1.1""##,
        r##" width="265.67"><g transform="translate(0,132.84) scale(1,-1)">"##,
        r##"<g transform="translate(0,0)"><g class="makebox" transform="translate(0,0)">"##,
        r##"<g transform="translate(0,132.84) scale(1,-1)">"##,
        r##"<foreignObject height="132.84" overflow="visible" width="265.67">"##,
        r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
        r##"<span class="ltx_text" id="p2.pic1.1"><img alt="[Uncaptioned image]""##,
        r##" class="ltx_graphics ltx_img_landscape" height="133" id="p2.pic1.g1""##,
        r##" src="quadrants.png" style="aspect-ratio:266/133;" width="266"></span></span></span>"##,
        r##"</foreignObject></g></g></g><g transform="translate(207.56,96.86)"><text"##,
        r##" fill="black" style="--ltx-fill-color:black;" transform="scale(1,-1)" x="0" y="0">P"##,
        r##"</text></g></g></svg>"##,
      ),
    ]
    .map(normalize_markup),
    "{html}"
  );
}
