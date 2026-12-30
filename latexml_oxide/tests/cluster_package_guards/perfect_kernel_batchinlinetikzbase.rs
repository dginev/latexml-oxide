//! Red/green guards for batch INLINETIKZBASE: a picture that is one token of a larger formula becomes an `m:mtext`
//! holding the picture NODE (Perl `pmml_text_aux`, Post/MathML.pm L1061-1063, `convertXMTextContent($doc, 1, $node)`),
//! so the XSLT's `ltx:picture` template wraps its svg (`span.ltx_inline-block > svg.ltx_picture`,
//! LaTeXML-picture-xhtml.xsl:91-108) and drops the picture's own whitespace, which as NBSPs around a bare svg broke the
//! line (ar5iv issues 369/370/371/373: 2210.04202, 2307.09497, 2202.12012, 2210.05420). A nested formula in that
//! mtext keeps its `ltx:Math` around the converted `m:math` (Post.pm L466-470), which both XSLT modes render as a
//! `<math>` (OXIDIZED_DESIGN #101). Each guard converts its repro under `tools/perfect_kernel/repros/graphics-tikz/`
//! (pdflatex: 0 errors) to HTML in-process.
//!
//! PICFOLABEL: inside that mtext, the indentation the core serializer puts between the children of an element-only
//! model (`Document::serialize_to_string`) stays whitespace; made an NBSP (Post.pm:463, which Perl `latexmlc`'s
//! in-memory tree never meets) it was a line of its own around a box's paragraph, lifting a node label out of its
//! shape (2001.07488 ar5iv issue 30, 2404.07016; OXIDIZED_DESIGN_DIVERGENCES #1295).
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

/// Every `ltx_foreignobject_content` of `html`, whole: the spans, then the divs (of the labels that hold a table,
/// OXIDIZED_DESIGN_DIVERGENCES #1568).
fn label_contents(html: &str) -> Vec<String> {
  let wrapper = ["class=\"ltx_foreignobject_content\""];
  [
    xml_elements(html, "span", &wrapper),
    xml_elements(html, "div", &wrapper),
  ]
  .concat()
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
/// formula is a whole `<math>` (MAIN1211: a bare `<msub>`), keeping its `'nest'`-suffixed id (`MTEXTIDDROP`).
#[test]
fn picture_label_in_formula_is_a_math() {
  let html = html_clean(repro!("picture_env_label_math_in_formula.tex"));
  assert_eq!(picture_mtexts(&html), ["svg.[g.]"]);
  assert_eq!(label_contents(&html), [
    "<span class=\"ltx_foreignobject_content\"><math alttext=\"x_{1}\" class=\"ltx_Math\" display=\"inline\" id=\"p1.m1.pic1.m1\"><msub><mi>x</mi><mn>1</mn></msub></math></span>",
  ]);
}

/// A display inside a `\parbox` in a formula keeps its math and its `'nest'`-suffixed id (`MTEXTIDDROP`): the
/// equation cell's `ltx:Math` holds the converted `m:math` (MAIN1211: a bare `m:math` in the equation, which its
/// cell's template drops: y² lost).
#[test]
fn parbox_display_in_formula_keeps_its_math() {
  let html = html_clean(repro!("parbox_display_in_formula_keeps_its_math.tex"));
  assert_eq!(
    xml_elements(&html, "span", &["class=\"ltx_eqn_cell ltx_align_center\""]),
    [
      "<span class=\"ltx_eqn_cell ltx_align_center\"><math alttext=\"y^{2}\" class=\"ltx_Math\" display=\"block\" id=\"S0.Ex2.m1\"><msup><mi>y</mi><mn>2</mn></msup></math></span>"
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

/// The text nodes of `html` inside a `<math>` (at any depth: a label's formula nests in its picture's) that are
/// whitespace holding an NBSP, read from the raw page: `xml_elements` normalizes a whitespace run holding a newline away,
/// and Rust's whitespace includes the NBSP, so the whole-element asserts below cannot see one (PICFOLABEL).
fn nbsp_only_texts_in_formulas(html: &str) -> usize {
  let mut depth = 0usize;
  let mut count = 0;
  for segment in html.split('<').skip(1) {
    if segment.starts_with("math ") || segment.starts_with("math>") {
      depth += 1;
    } else if segment.starts_with("/math>") {
      depth = depth.saturating_sub(1);
    }
    let text = segment.split_once('>').map_or("", |(_, text)| text);
    if depth > 0 && text.contains('\u{a0}') && text.chars().all(char::is_whitespace) {
      count += 1;
    }
  }
  count
}

/// A node label in a box (`\scalebox`, with `\tiny`, `\parbox`, `\rotatebox`, `\resizebox`, a tabular) in a picture
/// inside a formula: each label's box is whole, its paragraph alone (INLINETIKZBASE: NBSP, paragraph, NBSP, three
/// lines, the label ~19 px above its shape's centre; the tabular's NBSPs fostered before the table). A transformed one
/// states its size or takes its content's, with no translation (OXIDIZED_DESIGN_DIVERGENCES #1543).
#[test]
fn boxed_node_label_in_formula_sits_in_its_shape() {
  let html = html_clean(repro!("boxed_node_label_in_formula_sits_in_its_shape.tex"));
  assert_eq!(nbsp_only_texts_in_formulas(&html), 0, "{html}");
  assert_eq!(label_contents(&html), [
    "<span class=\"ltx_foreignobject_content\"><div class=\"ltx_inline-block ltx_transformed_outer\" style=\"--ltx-box-width:0.540em;--ltx-box-height:0.410em;--ltx-box-depth:0.060em;\"><span class=\"ltx_transformed_inner\" style=\"transform:scale(0.7,0.7) ;\"><p class=\"ltx_p\"><math alttext=\"+\" class=\"ltx_Math ltx_lone_formula\" display=\"inline\"><mo lspace=\"0em\" rspace=\"0em\">+</mo></math></p></span></div></span>",
    "<span class=\"ltx_foreignobject_content\"><div class=\"ltx_inline-block ltx_transformed_outer\"><span class=\"ltx_transformed_inner\" style=\"transform:scale(1.0,1.0) ;\"><p class=\"ltx_p\"><math alttext=\"\\mathsf{L}\" class=\"ltx_Math ltx_lone_formula\" display=\"inline\"><mi>𝖫</mi></math></p></span></div></span>",
    "<span class=\"ltx_foreignobject_content\"><span class=\"ltx_inline-block ltx_parbox ltx_align_middle\" style=\"--ltx-box-width:2.85em;\"><span class=\"ltx_p\">p q</span></span></span>",
    "<span class=\"ltx_foreignobject_content\"><div class=\"ltx_inline-block ltx_transformed_outer\" style=\"--ltx-box-width:0.630em;--ltx-box-height:0.560em;--ltx-box-depth:0.000em;\"><span class=\"ltx_transformed_inner\" style=\"transform:rotate(-90deg) ;\"><p class=\"ltx_p\">p</p></span></div></span>",
    "<span class=\"ltx_foreignobject_content\"><div class=\"ltx_inline-block ltx_transformed_outer\"><span class=\"ltx_transformed_inner\" style=\"transform:scale(1,1) ;\"><p class=\"ltx_p\">r</p></span></div></span>",
    "<div class=\"ltx_foreignobject_content\"><table class=\"ltx_tabular ltx_align_middle\"><tbody class=\"ltx_tbody\"><tr class=\"ltx_tr\"><td class=\"ltx_td ltx_align_center\"><span class=\"ltx_text\">p</span></td></tr><tr class=\"ltx_tr\"><td class=\"ltx_td ltx_align_center\"><span class=\"ltx_text\">q</span></td></tr></tbody></table></div>"
  ]);
}

/// The raw-markup sibling: a `minipage` boxed directly in a formula is the minipage with its two paragraphs
/// (INLINETIKZBASE: an NBSP before, between and after them, doubling the box's width).
#[test]
fn minipage_in_formula_gains_no_spaces() {
  let html = html_clean(repro!("minipage_in_formula_gains_no_spaces.tex"));
  assert_eq!(nbsp_only_texts_in_formulas(&html), 0, "{html}");
  assert_eq!(xml_elements(&html, "mtext", &["class=\"ltx_minipage\""]), [
    "<mtext class=\"ltx_minipage\"><span class=\"ltx_inline-block ltx_minipage ltx_align_middle\" id=\"p1.m1.1.1.3.1\" style=\"--ltx-box-width:28.5pt;\"><span class=\"ltx_p\" id=\"p1.m1.1.1.3.1.1\">p</span><span class=\"ltx_p\" id=\"p1.m1.1.1.3.1.2\">q</span></span></mtext>",
    "<mtext class=\"ltx_minipage\"><span class=\"ltx_inline-block ltx_minipage ltx_align_middle ltx_framed ltx_framed_rectangle\" id=\"p1.m2.1.1.3.1\" style=\"--ltx-box-width:28.5pt;\"><span class=\"ltx_p\" id=\"p1.m2.1.1.3.1.1\">p</span><span class=\"ltx_p\" id=\"p1.m2.1.1.3.1.2\">q</span></span></mtext>"
  ]);
}

/// Control: an authored space at the edge of text in a formula, and between two boxes of a node label in a formula,
/// stays one NBSP (Perl Post.pm:463, MathML.pm:1036), as INLINETIKZBASE and Perl `latexmlc`: a space, a line end (Perl's
/// "\n" space token, Mouth.pm:230), `~` before a line end, a line end before `\ `: a line end is not the serializer's
/// indentation; `~` and `\ ` in a formula stay an `lspace`.
#[test]
fn authored_edge_space_in_formula_text_stays_nbsp() {
  let html = html_clean(repro!(
    "authored_edge_space_in_formula_text_is_nbsp_CONTROL.tex"
  ));
  // The NBSP-only texts: each label's authored space between its two boxes.
  assert_eq!(nbsp_only_texts_in_formulas(&html), 5, "{html}");
  let formulas: Vec<String> = xml_elements(&html, "math", &[])
    .into_iter()
    .filter(|m| !m.contains("<svg"))
    .collect();
  assert_eq!(formulas, [
    "<math alttext=\"a\\text{ and }b\" class=\"ltx_Math\" display=\"inline\" id=\"p1.m1\" intent=\":literal\"><mrow><mi>a</mi><mo>\u{2062}</mo><mtext>\u{a0}and\u{a0}</mtext><mo>\u{2062}</mo><mi>b</mi></mrow></math>",
    "<math alttext=\"a~b\" class=\"ltx_Math\" display=\"inline\" id=\"p1.m2\" intent=\":literal\"><mrow><mi>a</mi><mo lspace=\"0.330em\">\u{2062}</mo><mi>b</mi></mrow></math>",
    "<math alttext=\"a\\ b\" class=\"ltx_Math\" display=\"inline\" id=\"p1.m3\" intent=\":literal\"><mrow><mi>a</mi><mo lspace=\"0.330em\">\u{2062}</mo><mi>b</mi></mrow></math>",
    "<math alttext=\"a\\text{x\\ }b\" class=\"ltx_Math\" display=\"inline\" id=\"p1.m4\" intent=\":literal\"><mrow><mi>a</mi><mo>\u{2062}</mo><mtext>x\u{a0}</mtext><mo>\u{2062}</mo><mi>b</mi></mrow></math>"
  ]);
  assert_eq!(label_contents(&html), [
    "<span class=\"ltx_foreignobject_content\"><span class=\"ltx_text ltx_framed ltx_framed_rectangle\" style=\"--ltx-border-color:#000000;padding:3.0pt;\">f</span><span class=\"ltx_text\">\u{a0}<span class=\"ltx_text ltx_framed ltx_framed_rectangle\" style=\"--ltx-border-color:#000000;padding:3.0pt;\">g</span></span></span>",
    "<span class=\"ltx_foreignobject_content\"><span class=\"ltx_text ltx_font_bold\">P<span class=\"ltx_text ltx_font_medium\">\u{a0}<span class=\"ltx_text ltx_font_italic\">Q</span></span></span></span>",
    "<span class=\"ltx_foreignobject_content\"><span class=\"ltx_text ltx_framed ltx_framed_rectangle\" style=\"--ltx-border-color:#000000;padding:3.0pt;\">p</span><span class=\"ltx_text\">\u{a0}<span class=\"ltx_text ltx_framed ltx_framed_rectangle\" style=\"--ltx-border-color:#000000;padding:3.0pt;\">q</span></span></span>",
    "<span class=\"ltx_foreignobject_content\"><span class=\"ltx_text ltx_framed ltx_framed_rectangle\" style=\"--ltx-border-color:#000000;padding:3.0pt;\">r</span><span class=\"ltx_text\">\u{a0}<span class=\"ltx_text ltx_framed ltx_framed_rectangle\" style=\"--ltx-border-color:#000000;padding:3.0pt;\">s</span></span></span>",
    "<span class=\"ltx_foreignobject_content\"><span class=\"ltx_text ltx_framed ltx_framed_rectangle\" style=\"--ltx-border-color:#000000;padding:3.0pt;\">t</span><span class=\"ltx_text\">\u{a0}<span class=\"ltx_text ltx_framed ltx_framed_rectangle\" style=\"--ltx-border-color:#000000;padding:3.0pt;\">u</span></span></span>"
  ]);
}

/// Each `<mpadded>` of `html`: its `width` in em, and its child's tag and class with its grandchild's, as
/// `mtext.[svg.]`.
fn mpadded_boxes(html: &str) -> Vec<(f64, String)> {
  xml_elements(html, "mpadded", &[])
    .into_iter()
    .map(|mpadded| {
      let doc = roxmltree::Document::parse(&mpadded).expect("a well-formed mpadded");
      let root = doc.root_element();
      let width = root
        .attribute("width")
        .and_then(|w| w.strip_suffix("em")?.parse().ok());
      let shape = |n: roxmltree::Node| {
        format!(
          "{}.{}",
          n.tag_name().name(),
          n.attribute("class").unwrap_or("")
        )
      };
      let child = root.first_element_child().expect("a child");
      let below: Vec<String> = child
        .children()
        .filter(|n| n.is_element())
        .map(shape)
        .collect();
      (
        width.expect("an em width"),
        format!("{}[{}]", shape(child), below.join(" ")),
      )
    })
    .collect()
}

/// A picture, a `\tikz` and a rule followed by negative space in a formula: the `<mpadded>` holding each is its box
/// less the space, by the svg's or the rule's declared width (pdflatex 16.66699pt for the picture's 30pt less eight
/// `\!`, here with the Bin space before `\otimes`). INLINETIKZBASE: 0em, 0em, 0em; Perl `latexmlc` 882.794em
/// (KNOWN_PERL_ERRORS #1446). A text atom's mpadded is unchanged (no-regression rows, byte-identical to INLINETIKZBASE).
#[test]
fn picture_before_negative_space_in_formula_keeps_its_width() {
  let html = html_clean(repro!(
    "picture_before_negative_space_in_formula_keeps_its_width.tex"
  ));
  let boxes = mpadded_boxes(&html);
  let shapes: Vec<&str> = boxes.iter().map(|(_, shape)| shape.as_str()).collect();
  assert_eq!(shapes, [
    "mtext.[svg.]",
    "mtext.[span.ltx_inline-block]",
    "mtext.[span.ltx_rule]",
    "mi.[]",
    "mi.[]"
  ]);
  let in_range = |i: usize, lo: f64, hi: f64| (lo..=hi).contains(&boxes[i].0);
  assert!(in_range(0, 1.80, 1.95), "the picture: {boxes:?}");
  assert!(in_range(1, 2.50, 2.80), "the tikz line: {boxes:?}");
  assert!(in_range(2, 2.45, 2.60), "the rule: {boxes:?}");
  assert_eq!(xml_elements(&html, "mpadded", &[])[3..], [
    "<mpadded style=\"width:0.089em;\" width=\"0.089em\"><mi>b</mi></mpadded>",
    "<mpadded style=\"width:1.051em;\" width=\"1.051em\"><mi>abc</mi></mpadded>"
  ]);
}

/// MTEXTIDDROP: a labelled equation in a `\parbox` of an inline formula keeps its id, which its `\ref` links to
/// (Perl's link is dead, KNOWN_PERL_ERRORS #1705); the copy beside it in the annotation of `--cmml` has its own.
#[test]
fn parbox_labelled_equation_in_inline_math_keeps_id_and_ref() {
  let tex = "\\documentclass{article}\n\\begin{document}\n\
             Text $a=b\\quad\\parbox{6em}{\\begin{equation}\\label{eq:inner}c=d\\end{equation}}$ \
             more. See \\ref{eq:inner}.\n\\end{document}\n";
  for options in [&[][..], &["--pmml", "--cmml"]] {
    let (log, pages) = super::glossary_refs_post::convert_html_pages(tex, options, &["t.html"]);
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    let html = &pages[0];
    let refs = xml_elements(html, "a", &["class=\"ltx_ref\""]);
    assert_eq!(refs.len(), 1, "expected resolved ref link:\n{html}");
    let target = (refs[0].split("href=\"#").nth(1)).and_then(|rest| rest.split('"').next());
    let tables = xml_elements(html, "table", &["class=\"ltx_equation ltx_eqn_table\""]);
    let ids: Vec<Option<String>> = (tables.iter())
      .map(|table| {
        roxmltree::Document::parse(table)
          .ok()?
          .root_element()
          .attribute("id")
          .map(String::from)
      })
      .collect();
    assert!(refs[0].contains(">1<"), "{}", refs[0]);
    assert_eq!(ids[0].as_deref(), target, "the link's target:\n{html}");
    assert!(tables[0].contains("id=\"S0.E1.m1\""), "{}", tables[0]);
    let copy = target.map(|id| format!("{id}nest"));
    assert!(
      ids[1..].iter().all(|id| *id == copy),
      "each copy has an id of its own: {ids:?}\n{html}"
    );
  }
}

/// A bibliography entry cited in an aligned row is cited by the row, once: a page shows one half of the row's
/// `ltx:MathFork` (KNOWN_PERL_ERRORS #1705), and every link of the page has its target, the index's too.
#[test]
fn a_citation_in_an_aligned_row_is_the_row_s() {
  let tex = r"\documentclass{article}
\usepackage{amsmath,makeidx}\makeindex
\begin{filecontents}{t.bib}
@article{k, author={A. Alpha}, title={Title}, journal={J}, year=2001}
\end{filecontents}
\begin{document}
\section{S}
\begin{align} a&=b\\ c&=\text{d \cite{k}\index{alpha}} \end{align}
\bibliographystyle{unsrt}\bibliography{t}
\printindex
\end{document}
";
  let (log, pages) = super::glossary_refs_post::convert_html_pages(tex, &[], &["t.html"]);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let html = &pages[0];
  let cited_by = xml_elements(html, "span", &["class=\"ltx_bibblock ltx_bib_cited\""]);
  assert_eq!(cited_by.len(), 1, "{html}");
  assert_eq!(cited_by[0].matches("<a ").count(), 1, "{}", cited_by[0]);
  assert!(html.contains("ltx_indexentry"), "{html}");
  for link in html.split("href=\"#").skip(1) {
    let target = link.split('"').next().unwrap_or_default();
    assert!(
      html.contains(&format!("id=\"{target}\"")),
      "no {target}:\n{html}"
    );
  }
}
