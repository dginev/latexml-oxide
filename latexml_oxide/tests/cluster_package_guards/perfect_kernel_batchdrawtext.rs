//! Red/green guard for batch DRAWTEXT: what a `\put` holds is one line, and a rule in it a drawn rectangle (latexml_post
//! `svg/put_line.rs`). The batch's other guards are the `% row:` lines of graphics-tikz's repros.
use latexml::util::test::assert_element;

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchoverpicsvg::html_of,
};

#[test]
fn a_put_holds_one_line_and_its_rules_are_drawn() {
  let (stderr, html) = html_of(include_str!(
    "../../../tools/perfect_kernel/repros/graphics-post/put_holds_one_line_and_rules_are_drawn.tex"
  ));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  assert_element(
    &html,
    "svg",
    &["width=\"132.84\""],
    concat!(
      r##"<svg fill="none" height="79.70" id="p1.pic1" overflow="visible" stroke="none" style="font-size:10pt;--svg-text-size:10pt" version="1.1" viewBox="0 0 132.84 79.70" width="132.84">"##,
      r##"<g transform="translate(0,79.70) scale(0.96,-0.96)">"##,
      r##"<g transform="translate(0,55.35)">"##,
      r##"<g transform="translate(0,10.38) scale(1.041667,-1.041667)"><foreignObject height="13.28" overflow="visible" width="44.23"><span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content"><span class="ltx_text" style="white-space:nowrap;"><math alttext="x" class="ltx_Math" display="inline" id="p1.pic1.m1" intent=":literal"><mi>x</mi></math><span class="ltx_text" id="p1.pic1.1">(GeV)</span></span></span></span></foreignObject></g></g>"##,
      r##"<g transform="translate(69.19,55.35)">"##,
      r##"<g transform="translate(0,6.09) scale(1.041667,-1.041667)"><foreignObject height="5.84" overflow="visible" width="15.01"><span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content"><span class="ltx_text ltx_font_bold" id="p1.pic1.2" style="white-space:nowrap;">a<math alttext="x" class="ltx_Math" display="inline" id="p1.pic1.m2" intent=":literal"><mi>x</mi></math></span></span></span></foreignObject></g></g>"##,
      r##"<g transform="translate(0,27.67)"><rect fill="black" height="0.55" stroke="none" style="--ltx-fill-color:black;" width="41.51" x="0" y="0"></rect></g>"##,
      r##"<g transform="translate(0,27.67)"><rect fill="black" height="13.84" stroke="none" style="--ltx-fill-color:black;" width="0.55" x="0" y="-0.28"></rect></g>"##,
      r##"<g transform="translate(69.19,27.67)"><rect fill="#FF0000" height="4.15" stroke="none" style="--ltx-fill-color:#FF0000;" width="6.92" x="0" y="-2.77"></rect></g>"##,
      r##"<g transform="translate(96.86,27.67)"><rect fill="black" height="2.77" stroke="none" style="--ltx-fill-color:black;" width="2.77" x="0" y="0"></rect></g>"##,
      r##"<g transform="translate(0,0)">"##,
      r##"<g transform="translate(0,5.95) scale(1.041667,-1.041667)"><foreignObject height="8.24" overflow="visible" width="7.04"><span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content"><math alttext="y" class="ltx_Math" display="inline" id="p1.pic1.m3" intent=":literal"><mi>y</mi></math></span></span></foreignObject></g></g>"##,
      r##"<g transform="translate(69.19,0)"><text fill="black" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0"><tspan font-weight="bold" id="p1.pic1.3">b</tspan><tspan id="p1.pic1.4">c</tspan></text></g>"##,
      r##"<g transform="translate(96.86,55.35)"><text fill="black" font-weight="bold" id="p1.pic1.5" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">d</text><text fill="black" id="p1.pic1.6" style="--ltx-fill-color:black;" transform="scale(1.041667,-1.041667)" x="0" y="0">e</text>"##,
      r##"<g transform="translate(0,10.38) scale(1.041667,-1.041667)"><foreignObject height="13.28" overflow="visible" width="43.44"><span class="ltx_foreignobject_container"><span class="ltx_foreignobject_content"><span class="ltx_text" style="white-space:nowrap;"><math alttext="z" class="ltx_Math" display="inline" id="p1.pic1.m4" intent=":literal"><mi>z</mi></math><span class="ltx_text" id="p1.pic1.7">(GeV)</span></span></span></span></foreignObject></g></g></g></svg>"##,
    ),
  );
}

/// In a 12pt paper's picture 100pt, 48pt and 24pt are 8 1/3, 4 and 2 ems of its words; in the text a kern counts the
/// engine's 10pt em (math0606725 Fig. 2).
#[test]
fn a_kern_in_a_picture_has_its_length() {
  let (stderr, html) = html_of(include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/a_kern_in_a_picture_has_its_length.tex"
  ));
  assert_eq!(
    (error_count(&stderr), warning_count(&stderr)),
    (0, 0),
    "{stderr}"
  );
  let spaces_before = |word: char| -> String {
    let end = html
      .find(&format!("\u{2003}{word}<"))
      .or_else(|| html.find(&format!("\u{2004}{word}<")))
      .or_else(|| html.find(&format!("\u{2005}{word}<")))
      .unwrap_or_else(|| panic!("no spaces before {word}: {html}"));
    let before = html[..end].trim_end_matches(char::is_whitespace);
    html[before.len()..]
      .chars()
      .take_while(|c| c.is_whitespace())
      .collect()
  };
  assert_eq!(['x', 'y', 'z'].map(spaces_before), [
    "\u{2003}".repeat(8) + "\u{2004}",
    "\u{2003}".repeat(4),
    "\u{2003}".repeat(2)
  ]);
  assert!(
    html.contains("A\u{2003}\u{2003}\u{2003}\u{2003}\u{2002}\u{2005}B"),
    "{html}"
  );
}
