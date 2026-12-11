//! Red/green guards for batch INLINETIKZBASE: a picture that is one token of a larger formula becomes an `m:mtext`
//! holding the picture NODE (Perl `pmml_text_aux`, Post/MathML.pm L1061-1063, `convertXMTextContent($doc, 1, $node)`),
//! so the XSLT's `ltx:picture` template wraps its svg (`span.ltx_inline-block > svg.ltx_picture`,
//! LaTeXML-picture-xhtml.xsl:91-108) and drops the picture's own whitespace, which as NBSPs around a bare svg broke the
//! line (ar5iv issues 369/370/371/373: 2210.04202, 2307.09497, 2202.12012, 2210.05420). A nested formula in that
//! mtext keeps its `ltx:Math` around the converted `m:math` (Post.pm L466-470), which both XSLT modes render as a
//! `<math>` (OXIDIZED_DESIGN #101). Each guard converts its repro under `tools/perfect_kernel/repros/graphics-tikz/`
//! (pdflatex: 0 errors) to HTML in-process.
use latexml::util::test::{convert_with, xml_elements};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch64::post_with,
};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/graphics-tikz/",
      $path
    ))
  };
}

/// The HTML page of `tex` (ar5iv.sty preload), with no Error or Warning in conversion or post.
fn html_clean(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  post_with(&xml, "resources/XSLT/LaTeXML-html5.xsl")
}

/// Each `<mtext>` of `html` holding an svg, reduced to its shape: the mtext's children, each an element's start tag
/// name and class or a text's characters, and the same one level down for every element child (the svg's own content
/// is pgf's geometry, which a TeX Live year may move).
fn picture_mtexts(html: &str) -> Vec<String> {
  xml_elements(html, "mtext", &[])
    .into_iter()
    .filter(|mtext| mtext.contains("<svg"))
    .map(|mtext| {
      let doc = roxmltree::Document::parse(&mtext).expect("a well-formed mtext");
      let shape = |n: roxmltree::Node| -> String {
        if n.is_text() {
          format!("{:?}", n.text().unwrap_or(""))
        } else {
          format!(
            "{}.{}",
            n.tag_name().name(),
            n.attribute("class").unwrap_or("")
          )
        }
      };
      doc
        .root_element()
        .children()
        .map(|child| {
          let below: Vec<String> = child.children().map(shape).collect();
          format!("{}[{}]", shape(child), below.join(" "))
        })
        .collect::<Vec<_>>()
        .join(" ")
    })
    .collect()
}

/// Every `ltx_foreignobject_content` span of `html`, whole.
fn label_contents(html: &str) -> Vec<String> {
  xml_elements(html, "span", &["class=\"ltx_foreignobject_content\""])
}

/// An inline `\tikz` between other tokens of a formula: its mtext is the wrapped svg alone, with no NBSP beside it
/// (MAIN1211: `"\u{a0}" svg. "\u{a0}"`), and each node label is a whole `<math>` (MAIN1211: a bare `<mi>`, HTML).
#[test]
fn inline_tikz_in_formula_is_the_wrapped_picture() {
  let html = html_clean(repro!("inline_tikz_in_formula_sits_on_the_line.tex"));
  assert_eq!(picture_mtexts(&html), [
    "span.ltx_inline-block[svg.ltx_picture]"
  ]);
  // The picture's depth below its `baseline=(Y.base)` reaches the page as the svg's `vertical-align`; its value moves
  // with the TeX Live year, so only its presence is asserted.
  for mtext in xml_elements(&html, "mtext", &[])
    .into_iter()
    .filter(|m| m.contains("<svg"))
  {
    let doc = roxmltree::Document::parse(&mtext).expect("a well-formed mtext");
    let svg = doc
      .descendants()
      .find(|n| n.tag_name().name() == "svg")
      .expect("an svg");
    assert!(
      svg
        .attribute("style")
        .is_some_and(|s| s.contains("vertical-align:-")),
      "{mtext}"
    );
  }
  assert_eq!(label_contents(&html), [
    "<span class=\"ltx_foreignobject_content\"><math alttext=\"A\" class=\"ltx_Math\" display=\"inline\"><mi>A</mi></math></span>",
    "<span class=\"ltx_foreignobject_content\"><math alttext=\"B\" class=\"ltx_Math\" display=\"inline\"><mi>B</mi></math></span>",
  ]);
}

/// A LaTeX `picture` in a formula, whose svg the SVG pass makes after math (bare in its mtext, as Perl's): its label's
/// formula is a whole `<math>` (MAIN1211: a bare `<msub>`).
#[test]
fn picture_label_in_formula_is_a_math() {
  let html = html_clean(repro!("picture_env_label_math_in_formula.tex"));
  assert_eq!(picture_mtexts(&html), ["svg.[g.]"]);
  assert_eq!(label_contents(&html), [
    "<span class=\"ltx_foreignobject_content\"><math alttext=\"x_{1}\" class=\"ltx_Math\" display=\"inline\"><msub><mi>x</mi><mn>1</mn></msub></math></span>",
  ]);
}

/// A display inside a `\parbox` in a formula keeps its math: the equation cell's `ltx:Math` holds the converted
/// `m:math` (MAIN1211: a bare `m:math` in the equation, which its cell's template drops: y² lost).
#[test]
fn parbox_display_in_formula_keeps_its_math() {
  let html = html_clean(repro!("parbox_display_in_formula_keeps_its_math.tex"));
  assert_eq!(
    xml_elements(&html, "span", &["class=\"ltx_eqn_cell ltx_align_center\""]),
    [
      "<span class=\"ltx_eqn_cell ltx_align_center\"><math alttext=\"y^{2}\" class=\"ltx_Math\" display=\"block\"><msup><mi>y</mi><mn>2</mn></msup></math></span>"
    ]
  );
}

/// The controls and the tikzcd sibling: a `\tikz` as the whole formula and in text make no mtext and keep their
/// labels' `<math>`, and a LaTeX picture in a formula stays a bare svg in its mtext, as Perl's (these three byte for
/// byte as MAIN1211); an inline tikzcd in a formula reaches the `\tikz` arm and is the wrapped picture alone
/// (MAIN1211: NBSP, svg, NBSP).
#[test]
fn inline_picture_controls_and_tikzcd() {
  let html = html_clean(repro!("inline_picture_controls_and_tikzcd.tex"));
  assert_eq!(picture_mtexts(&html), [
    "svg.[g.]",
    "span.ltx_inline-block[svg.ltx_picture]"
  ]);
  assert_eq!(label_contents(&html), [
    "<span class=\"ltx_foreignobject_content\"><math alttext=\"A\" class=\"ltx_Math\" display=\"inline\" id=\"p1.m1.pic1.m1\" intent=\":literal\"><mi>A</mi></math></span>",
    "<span class=\"ltx_foreignobject_content\"><math alttext=\"A\" class=\"ltx_Math\" display=\"inline\" id=\"p1.pic1.m1\" intent=\":literal\"><mi>A</mi></math></span>",
    "<span class=\"ltx_foreignobject_content\"><math alttext=\"{A}\" class=\"ltx_Math\" display=\"inline\"><mi>A</mi></math></span>",
    "<span class=\"ltx_foreignobject_content\"><math alttext=\"{B}\" class=\"ltx_Math\" display=\"inline\"><mi>B</mi></math></span>",
  ]);
}
