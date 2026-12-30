//! Red/green guards for batch PICLABELS (ar5iv issues 28, 57, 293): a picture's lines, curves and frames stroke in
//! the current colour (TeX's line-font characters and rules take the colour special in force; latex_constructs
//! `sect13.rs`); a label of font runs is one `svg:text` of `tspan`s, sibling runs joined as they flow in the `\put`'s
//! `\hbox`, and a label holding any other element, or carrying a frame, background, class or a family SVG cannot name,
//! one `foreignObject` (latexml_post `svg.rs`); a label's own size or family is said on a `tspan`; a `\makebox[W][c|r]`
//! label is anchored at W/2 or W; pgfmath's bare-point `0.` is written as the number `0` in a pgf group's attributes
//! (`pgfsys_latexml_def.rs`). Each guard converts its repro (pdflatex: 0 errors) to HTML under the ar5iv.sty preload
//! and asserts the picture's whole `svg` (the pgf groups' whole start tags).
use latexml::util::test::{assert_element, normalize_markup, xml_elements};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchoverpicsvg::html_of,
};

macro_rules! repro {
  ($dir:literal, $path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/",
      $dir,
      "/",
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

/// `\line`, `\vector`, `\circle`, `\circle*`, `\oval`, `\qbezier`, a `\framebox`'s and a `\dashbox`'s frame take the
/// colour in force (`\color`, `\textcolor`, a `\color` between `\put`s, a picture inside `{\color{red}…}`); a line
/// with none set is black (2003.04321).
#[test]
fn picture_lines_take_the_current_colour() {
  let (stderr, html) = html_of(repro!(
    "graphics-post",
    "picture_lines_take_the_current_colour.tex"
  ));
  clean(&stderr);
  let expected = [
    concat!(
      r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 265.67 132.84" width="265.67">"##,
      r##"<g transform="translate(0,132.84) scale(0.96,-0.96)"><g transform="translate(0,0)">"##,
      r##"<path d="M 0,0 69.19,0" stroke="#000000" stroke-width="0.4" style="--ltx-stroke-color:#000000;"></path></g>"##,
      r##"<g transform="translate(0,13.84)">"##,
      r##"<path d="M 0,0 69.19,0" stroke="#FF0000" stroke-width="0.4" style="--ltx-stroke-color:#FF0000;"></path></g>"##,
      r##"<g transform="translate(0,27.67)">"##,
      r##"<g><path d="M 0,0 69.19,0" stroke="#0000FF" stroke-width="0.4" style="--ltx-stroke-color:#0000FF;"></path>"##,
      r##"<path d="M 69.19,0 Q 66.27,0.48 63.34,1.92 L 63.34,-1.92 Q 66.27,-0.48 69.19,0 z" fill="#0000FF""##,
      r##" stroke="none" style="--ltx-fill-color:#0000FF;"></path></g></g>"##,
      r##"<g transform="translate(110.7,27.67)">"##,
      r##"<circle cx="0" cy="0" fill="none" r="6.92" stroke="#FF0000" stroke-width="0.4""##,
      r##" style="--ltx-stroke-color:#FF0000;">"##,
      r##"</circle></g><g transform="translate(138.37,27.67)">"##,
      r##"<circle cx="0" cy="0" fill="#FF0000" r="6.92" stroke="none" stroke-width="0.4""##,
      r##" style="--ltx-fill-color:#FF0000;">"##,
      r##"</circle></g><g transform="translate(179.88,27.67)">"##,
      r##"<rect fill="none" height="13.84" rx="6.92" stroke="#0000FF" stroke-width="0.4""##,
      r##" style="--ltx-stroke-color:#0000FF;" width="27.67" x="-13.84" y="-6.92">"##,
      r##"</rect></g><g transform="translate(0,55.35)">"##,
      r##"<path d="M 0.00,0.00 Q 34.59,27.67 69.19,0.00" stroke="#FF0000" stroke-width="0.4""##,
      r##" style="--ltx-stroke-color:#FF0000;">"##,
      r##"</path></g><g transform="translate(110.7,55.35)">"##,
      r##"<rect fill="none" height="13.84" stroke="#0000FF" stroke-width="0.4" style="--ltx-stroke-color:#0000FF;""##,
      r##" width="41.51" x="0" y="0">"##,
      r##"</rect><g class="ltx_makebox" transform="translate(16.24,2.19)">"##,
      r##"<text fill="#0000FF" id="p1.pic1.1""##,
      r##" style="--ltx-fill-color:#0000FF;" transform="scale(1.041667,-1.041667)" x="0" y="0">F</text></g></g>"##,
      r##"<g transform="translate(179.88,55.35)">"##,
      r##"<rect fill="none" height="13.84" stroke="#FF0000" stroke-dasharray="2.0" stroke-width="0.4""##,
      r##" style="--ltx-stroke-color:#FF0000;" width="41.51" x="0" y="0">"##,
      r##"</rect><g class="ltx_makebox" transform="translate(15.47,2.19)">"##,
      r##"<text fill="#FF0000" id="p1.pic1.2""##,
      r##" style="--ltx-fill-color:#FF0000;" transform="scale(1.041667,-1.041667)" x="0" y="0">D</text></g></g>"##,
      r##"<g transform="translate(0,110.7)">"##,
      r##"<path d="M 0,0 69.19,0" stroke="#00FF00" stroke-width="0.4""##,
      r##" style="--ltx-stroke-color:#00FF00;"></path></g></g>"##,
      r##"</svg>"##,
    ),
    concat!(
      r##"<svg fill="none" height="13.28" id="p1.pic2" overflow="visible" stroke="none" version="1.1" viewBox="0 0 79.70 13.28" width="79.70">"##,
      r##"<g transform="translate(0,13.28) scale(0.96,-0.96)"><g transform="translate(0,6.92)">"##,
      r##"<path d="M 0,0 69.19,0" stroke="#FF0000" stroke-width="0.4""##,
      r##" style="--ltx-stroke-color:#FF0000;"></path></g></g>"##,
      r##"</svg>"##,
    ),
  ];
  assert_eq!(
    xml_elements(&html, "svg", &[]),
    expected.map(normalize_markup),
    "{html}"
  );
}

/// A label of font runs is one `svg:text` carrying the label's own id, the one its `foreignObject` had (`p1.pic1.1`):
/// a nested run a `tspan` with its id (`\small \textbf{(1)} Hashing`, 2201.05989
/// Fig. 3; the label's own size and bold on a `tspan` holding its content), no id twice in the page,
/// sibling runs one text of `tspan`s (`\textbf{A}\textit{B}\textup{C}`), a coloured run filled with its colour, the
/// space between runs kept; a label holding a frame (`\fbox`) or a formula (`\makebox[0pt]{$L=16$}`, 2003.04321 Fig. 9)
/// is one `foreignObject`, never inside an `svg:text` (the formula's 0 wide at its point, not yet centred on it: row
/// PICMAKEBOXMATH).
#[test]
fn picture_label_runs_are_tspans_of_one_text() {
  let (stderr, html) = html_of(repro!("graphics-post", "picture_label_runs_are_tspans.tex"));
  clean(&stderr);
  assert_element(
    &html,
    "svg",
    &["width=\"265.67\""],
    concat!(
      r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 265.67 132.84" width="265.67">"##,
      r##"<g transform="translate(0,132.84) scale(0.96,-0.96)"><g transform="translate(13.84,13.84)">"##,
      r##"<text fill="black" id="p1.pic1.1" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">"##,
      r##"<tspan font-size="90%" font-weight="bold">(1)<tspan font-weight="normal" id="p1.pic1.1.1"> Hashing</tspan>"##,
      r##"</tspan></text></g><g transform="translate(13.84,41.51)">"##,
      r##"<text fill="black" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">"##,
      r##"<tspan font-weight="bold" id="p1.pic1.2">A</tspan><tspan font-style="italic" id="p1.pic1.3">B</tspan>"##,
      r##"<tspan id="p1.pic1.4">C</tspan></text></g>"##,
      r##"<g transform="translate(13.84,69.19)">"##,
      r##"<text fill="black" id="p1.pic1.5" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">A "##,
      r##"<tspan fill="#FF0000" id="p1.pic1.5.1" style="--ltx-fill-color:#FF0000;">B</tspan> "##,
      r##"<tspan font-style="italic" id="p1.pic1.5.2">C"##,
      r##" </tspan>D</text>"##,
      r##"</g><g transform="translate(13.84,96.86)">"##,
      r##"<text fill="black" id="p1.pic1.6""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">Plain</text></g>"##,
      r##"<g transform="translate(138.37,13.84)"><g transform="translate(0,10.65) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="17.27" overflow="visible" width="24.04"><span class="ltx_foreignobject_container">"##,
      r##"<span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text ltx_font_bold" id="p1.pic1.7" style="white-space:nowrap;">x"##,
      r##"<span class="ltx_text ltx_font_medium ltx_framed ltx_framed_rectangle" id="p1.pic1.7.1""##,
      r##" style="--ltx-border-color:#000000;padding:3.0pt;">"##,
      r##"y</span></span></span></span></foreignObject></g></g><g transform="translate(138.37,55.35)">"##,
      r##"<g transform="translate(0,9.41) scale(1.041667,-1.041667)"><foreignObject height="9.03" overflow="visible" width="1">"##,
      r##"<span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text ltx_align_center ltx_inline-block" id="p1.pic1.8""##,
      r##" style="--ltx-box-width:0.0pt;white-space:nowrap;">"##,
      r##"<math alttext="L=16" class="ltx_Math" display="inline" id="p1.pic1.m1" intent=":literal"><mrow>"##,
      r##"<mi mathcolor="#FF0000" style="--ltx-fg-color:#FF0000;">L</mi>"##,
      r##"<mo mathcolor="#FF0000" style="--ltx-fg-color:#FF0000;">=</mo>"##,
      r##"<mn mathcolor="#FF0000" style="--ltx-fg-color:#FF0000;">16</mn></mrow></math></span></span></span>"##,
      r##"</foreignObject></g></g></g></svg>"##,
    ),
  );
  let ids: Vec<&str> = html
    .match_indices(" id=\"")
    .map(|(at, attr)| {
      html[at + attr.len()..]
        .split('"')
        .next()
        .unwrap_or_default()
    })
    .collect();
  let distinct: std::collections::HashSet<&&str> = ids.iter().collect();
  assert_eq!(distinct.len(), ids.len(), "{ids:?}");
}

/// `\makebox[W]{…}` is `\hbox to W{\hss …\hss}`: centred on W/2 (`[c]`, the default; `\makebox[0pt]{Centred}` on its
/// point, as pdflatex sets it from 82.6pt to 117.4pt), ending at W (`[r]`), from 0 (`[l]`); runs inside it anchor
/// together. W is in the label's own pixels, the page's 96 dpi since PICSVG (OD #1332; the groups' 100-dpi 27.67 and
/// 55.35 before): `[40pt]` centres at 26.57 (pdflatex +20pt), ends at 53.13 (+39.85pt).
#[test]
fn picture_makebox_text_is_anchored_on_its_width() {
  let (stderr, html) = html_of(repro!(
    "graphics-post",
    "picture_makebox_text_is_anchored.tex"
  ));
  clean(&stderr);
  assert_element(
    &html,
    "svg",
    &["width=\"265.67\""],
    concat!(
      r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 265.67 132.84" width="265.67">"##,
      r##"<g transform="translate(0,132.84) scale(0.96,-0.96)"><g transform="translate(138.37,13.84)">"##,
      r##"<text fill="black" id="p1.pic1.1""##,
      r##" style="--ltx-fill-color:black;" text-anchor="middle" transform="scale(1.041667,-1.041667)" x="0""##,
      r##" y="0">"##,
      r##"Centred</text></g><g transform="translate(138.37,41.51)">"##,
      r##"<text fill="black" id="p1.pic1.2""##,
      r##" style="--ltx-fill-color:black;" text-anchor="middle" transform="scale(1.041667,-1.041667)" x="26.57""##,
      r##" y="0">"##,
      r##"Mid</text></g><g transform="translate(138.37,69.19)">"##,
      r##"<text fill="black" id="p1.pic1.3""##,
      r##" style="--ltx-fill-color:black;" text-anchor="end" transform="scale(1.041667,-1.041667)" x="53.13""##,
      r##" y="0">"##,
      r##"Right</text></g><g transform="translate(138.37,96.86)">"##,
      r##"<text fill="black" id="p1.pic1.4""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">Left</text></g>"##,
      r##"<g transform="translate(138.37,124.53)">"##,
      r##"<text fill="black" id="p1.pic1.5""##,
      r##" style="--ltx-fill-color:black;" text-anchor="middle" transform="scale(1.041667,-1.041667)" x="0""##,
      r##" y="0">"##,
      r##"<tspan font-weight="bold" id="p1.pic1.5.1">C</tspan> d</text></g></g></svg>"##,
    ),
  );
}

/// A label's own frame, background or underline is drawn by the HTML of one `foreignObject`, whatever it holds: font
/// runs (`\fbox{F \textbf{B}}`, `\colorbox{yellow}{C \textbf{D}}`, `\underline{U \textbf{V}}`) or characters
/// (`\colorbox{white}{\textbf{(a)}}`, `\fbox{\textcolor{red}{(c)}}`, `\makebox[0pt]{\fbox{Fbx}}`); an `svg:text` says none
/// of them. The plain label beside them is an `svg:text`. The `\makebox[0pt]` frame is 0 wide and starts at its point,
/// where pdflatex centres it on the point (row PICMAKEBOXMATH).
#[test]
fn picture_decorated_label_is_one_foreign_object() {
  let (stderr, html) = html_of(repro!(
    "graphics-post",
    "picture_decorated_label_is_one_foreign_object.tex"
  ));
  clean(&stderr);
  assert_element(
    &html,
    "svg",
    &["width=\"265.67\""],
    concat!(
      r##"<svg fill="none" height="185.97" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 265.67 185.97" width="265.67">"##,
      r##"<g transform="translate(0,185.97) scale(0.96,-0.96)"><g transform="translate(13.84,13.84)">"##,
      r##"<g transform="translate(0,14.25) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="18.20" overflow="visible" width="32.94"><span class="ltx_foreignobject_container">"##,
      r##"<span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text ltx_framed ltx_framed_rectangle" id="p1.pic1.1""##,
      r##" style="--ltx-border-color:#000000;padding:3.0pt;white-space:nowrap;">F "##,
      r##"<span class="ltx_text ltx_font_bold" id="p1.pic1.1.1">B</span></span></span></span></foreignObject></g>"##,
      r##"</g><g transform="translate(13.84,41.51)"><g transform="translate(0,9.55) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="9.17" overflow="visible" width="25.77"><span class="ltx_foreignobject_container">"##,
      r##"<span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.2" style="--ltx-bg-color:#FFFF00;white-space:nowrap;">C "##,
      r##"<span class="ltx_text ltx_font_bold" id="p1.pic1.2.1">D</span></span></span></span></foreignObject></g>"##,
      r##"</g><g transform="translate(13.84,69.19)"><g transform="translate(0,9.55) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="9.17" overflow="visible" width="25.90"><span class="ltx_foreignobject_container">"##,
      r##"<span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text ltx_underline" id="p1.pic1.3" style="white-space:nowrap;">U "##,
      r##"<span class="ltx_text ltx_font_bold" id="p1.pic1.3.1">V</span></span></span></span></foreignObject></g>"##,
      r##"</g><g transform="translate(13.84,96.86)"><g transform="translate(0,10.38) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="13.28" overflow="visible" width="19.26"><span class="ltx_foreignobject_container">"##,
      r##"<span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text ltx_font_bold" id="p1.pic1.4" style="--ltx-bg-color:#FFFFFF;white-space:nowrap;">(a)"##,
      r##"</span></span></span></foreignObject></g></g><g transform="translate(13.84,124.53)">"##,
      r##"<g transform="translate(0,15.08) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="22.32" overflow="visible" width="25.24"><span class="ltx_foreignobject_container">"##,
      r##"<span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text ltx_framed ltx_framed_rectangle" id="p1.pic1.5""##,
      r##" style="--ltx-fg-color:#FF0000;--ltx-border-color:#000000;padding:3.0pt;white-space:nowrap;">(c)"##,
      r##"</span></span></span></foreignObject></g></g><g transform="translate(138.37,152.21)">"##,
      r##"<g transform="translate(0,14.25) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="18.20" overflow="visible" width="1"><span class="ltx_foreignobject_container">"##,
      r##"<span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text ltx_align_center ltx_inline-block" id="p1.pic1.6""##,
      r##" style="--ltx-box-width:0.0pt;white-space:nowrap;">"##,
      r##"<span class="ltx_text ltx_framed ltx_framed_rectangle" id="p1.pic1.6.1""##,
      r##" style="--ltx-border-color:#000000;padding:3.0pt;">Fbx"##,
      r##"</span></span></span></span></foreignObject></g></g><g transform="translate(13.84,179.88)">"##,
      r##"<text fill="black" id="p1.pic1.7""##,
      r##" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">Plain</text></g>"##,
      r##"</g></svg>"##,
    ),
  );
}

/// A run's family is its `tspan`'s `font-family` (`\texttt` monospace, `\textsf` sans-serif); a label's own size or
/// family is said on a `tspan` holding its content, where a stylesheet's `svg text` rule (ar5iv.css: size and family)
/// does not reach; a family SVG cannot name (`euf`, fraktur) keeps its label one `foreignObject`.
#[test]
fn picture_label_font_survives_a_stylesheet() {
  let (stderr, html) = html_of(repro!(
    "graphics-post",
    "picture_label_font_survives_a_stylesheet.tex"
  ));
  clean(&stderr);
  assert_element(
    &html,
    "svg",
    &["width=\"265.67\""],
    concat!(
      r##"<svg fill="none" height="132.84" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 265.67 132.84" width="265.67">"##,
      r##"<g transform="translate(0,132.84) scale(0.96,-0.96)"><g transform="translate(13.84,13.84)">"##,
      r##"<text fill="black" id="p1.pic1.1" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">call "##,
      r##"<tspan font-family="monospace" id="p1.pic1.1.1">foo()</tspan> now</text></g>"##,
      r##"<g transform="translate(13.84,41.51)">"##,
      r##"<text fill="black" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">"##,
      r##"<tspan font-family="sans-serif" id="p1.pic1.2">Sans</tspan><tspan id="p1.pic1.3">and roman</tspan></text>"##,
      r##"</g><g transform="translate(13.84,69.19)">"##,
      r##"<text fill="black" id="p1.pic1.4" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">"##,
      r##"<tspan font-family="monospace">tt</tspan></text></g><g transform="translate(13.84,96.86)">"##,
      r##"<text fill="black" id="p1.pic1.5" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">"##,
      r##"<tspan font-size="90%">small</tspan></text></g><g transform="translate(13.84,124.53)">"##,
      r##"<g transform="translate(0,9.41) scale(1.041667,-1.041667)">"##,
      r##"<foreignObject height="9.03" overflow="visible" width="30.82"><span class="ltx_foreignobject_container">"##,
      r##"<span class="ltx_foreignobject_content">"##,
      r##"<span class="ltx_text" id="p1.pic1.6" style="white-space:nowrap;">a "##,
      r##"<span class="ltx_text ltx_font_fraktur" id="p1.pic1.6.1">B</span> c</span></span></span></foreignObject>"##,
      r##"</g></g></g></svg>"##,
    ),
  );
}

/// `draw opacity=0.` and `fill opacity=1.` reach the group as pgfmath's `0.`/`1.`, which a browser drops (an opaque
/// frame, 2211.09760 Fig. 1): written `0` and `1`; `0.5` unchanged.
#[test]
fn tikz_bare_point_opacity_is_a_number() {
  let (stderr, html) = html_of(repro!("graphics-tikz", "draw_opacity_bare_point.tex"));
  clean(&stderr);
  let groups: Vec<String> = html
    .match_indices("<g ")
    .map(|(at, _)| &html[at..at + html[at..].find('>').unwrap() + 1])
    .filter(|tag| tag.contains("opacity"))
    .map(str::to_string)
    .collect();
  let expected = [
    r##"<g style="--ltx-stroke-color:#808080;" stroke="#808080" stroke-opacity="0">"##,
    concat!(
      r##"<g style="--ltx-stroke-color:#FF0000;--ltx-fill-color:#FF0000;--ltx-fg-color:#FF0000;" color="#FF0000""##,
      r##" fill="#FF0000" fill-opacity="1" stroke="#FF0000">"##,
    ),
    concat!(
      r##"<g style="--ltx-stroke-color:#0000FF;--ltx-fill-color:#0000FF;--ltx-fg-color:#0000FF;" color="#0000FF""##,
      r##" fill="#0000FF" stroke="#0000FF" stroke-opacity="0.5">"##,
    ),
  ];
  assert_eq!(groups, expected, "{html}");
}
