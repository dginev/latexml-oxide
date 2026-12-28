//! Guards for batch MATHSIZE (OXIDIZED_DESIGN_DIVERGENCES #1551): a formula in small text states its size once, on its
//! `<math>`, and a part of another size on the part, against the size CSS gives its parent, a
//! script's with `scriptlevel="+0"` (Firefox ignores the size otherwise). The XML was right before
//! (the repros' `% row:` lines), so these read the page; the repros' `% size:` lines hold the sizes TeX draws.
//! 2112.05664 (Figure 2's legend).
use super::perfect_kernel_batchphantom::html_with_warnings;

/// Each formula of the page: the `mathsize` of its `<math>`, and its content.
pub(super) fn formulas(repro: &str) -> Vec<(String, String)> { formulas_with_warnings(repro, 0) }

/// …of a page converted with as many warnings as `warnings` says.
pub(super) fn formulas_with_warnings(repro: &str, warnings: usize) -> Vec<(String, String)> {
  let html = html_with_warnings(repro, warnings)
    .split_whitespace()
    .collect::<Vec<_>>()
    .join(" ");
  let formula = |math: &str| {
    let (attributes, rest) = math.split_once('>')?;
    let size = attributes
      .split_once("mathsize=\"")
      .and_then(|(_, size)| size.split_once('"'));
    Some((
      size.map_or(String::new(), |(size, _)| size.to_string()),
      rest.split_once("</math>")?.0.to_string(),
    ))
  };
  html.split("<math ").skip(1).filter_map(formula).collect()
}

macro_rules! assert_formulas {
  ($repro:literal, [$(($size:literal, $body:expr)),* $(,)?]) => {
    let found = formulas(include_str!(concat!(
      "../../../tools/perfect_kernel/repros/",
      $repro,
      ".tex"
    )));
    let expected: Vec<(String, String)> = vec![$(($size.to_string(), $body.to_string())),*];
    assert_eq!(found, expected, "{}", $repro);
  };
}

const SQUARE: &str = "<msup><mi>x</mi><mn>2</mn></msup>";
const SUBSCRIPT: &str = r#"<mrow><mo stretchy="false">(</mo><msub><mi>a</mi><mi>i</mi></msub><mo stretchy="false">)</mo></mrow>"#;
const FRACTION: &str = "<mfrac><mn>1</mn><mi>S</mi></mfrac>";

/// A cell's formula has the content it has in running text, where the text's span states the size.
#[test]
fn a_formula_in_a_sized_cell_states_its_size_once() {
  assert_formulas!("fonts-nfss/formula_in_a_sized_table_cell_has_one_size", [
    ("0.700em", SQUARE),
    ("0.700em", SUBSCRIPT),
    ("0.700em", FRACTION),
    (
      "0.700em",
      "<mrow><mo>±</mo><msubsup><mi>x</mi><mn>1</mn><mn>2</mn></msubsup></mrow>"
    ),
    ("", "<mi>y</mi>"),
    ("", "<mi>z</mi>"),
    ("", SQUARE),
    ("", SUBSCRIPT),
    ("", FRACTION),
  ]);
}

/// Each script construct, and what does not follow the text: TeX's 5pt floor (`\sqrt[3]{x}`, `a^{b^c}`) and `\bigl`.
#[test]
fn the_constructs_of_a_sized_cell_take_its_size() {
  assert_formulas!("fonts-nfss/formula_in_a_sized_table_cell_constructs", [
    (
      "0.700em",
      "<mrow><msubsup><mo>∑</mo><mi>i</mi><mi>n</mi></msubsup><mi>x</mi></mrow>"
    ),
    (
      "0.700em",
      r#"<mrow><mo>(</mo><mfrac linethickness="0pt"><mi>n</mi><mi>k</mi></mfrac><mo>)</mo></mrow>"#
    ),
    (
      "0.700em",
      "<mrow><mo>(</mo><mfrac><mn>1</mn><mi>S</mi></mfrac><mo>)</mo></mrow>"
    ),
    (
      "0.700em",
      r#"<mroot><mi>x</mi><mn mathsize="0.714em" scriptlevel="+0">3</mn></mroot>"#
    ),
    (
      "0.700em",
      r#"<msup><mi>a</mi><msup><mi>b</mi><mi mathsize="1.020em" scriptlevel="+0">c</mi></msup></msup>"#
    ),
    ("0.700em", "<msub><mtext>max</mtext><mi>i</mi></msub>"),
    (
      "0.700em",
      r#"<mover accent="true"><msup><mi>x</mi><mn>2</mn></msup><mo stretchy="true">¯</mo></mover>"#
    ),
    (
      "0.700em",
      "<mrow><mo maxsize=\"1.710em\" minsize=\"1.710em\">(</mo><mi>x</mi>\
       <mo maxsize=\"1.710em\" minsize=\"1.710em\">)</mo></mrow>"
    ),
    ("1.200em", SQUARE),
    ("0.700em", SQUARE),
  ]);
}

/// Display equations, whose table no text element sizes either.
#[test]
fn a_sized_display_states_its_size_once() {
  assert_formulas!("fonts-nfss/formula_in_a_sized_display_has_one_size", [
    ("0.800em", "<msup><mi>a</mi><mn>2</mn></msup>"),
    (
      "0.800em",
      "<mrow><mphantom><mi>\u{2060}</mi></mphantom><mo>=</mo><mstyle displaystyle=\"true\"><mfrac>\
       <mi>b</mi><mi>c</mi></mfrac></mstyle></mrow>"
    ),
    ("0.800em", "<msub><mi>d</mi><mi>i</mi></msub>"),
    (
      "0.800em",
      "<mrow><mphantom><mi>\u{2060}</mi></mphantom><mo>=</mo><mroot><mi>x</mi>\
       <mn mathsize=\"0.625em\" scriptlevel=\"+0\">3</mn></mroot></mrow>"
    ),
    (
      "0.900em",
      "<mrow><msup><mi>a</mi><mn>2</mn></msup><mo>=</mo><mfrac><mi>b</mi><mi>c</mi></mfrac></mrow>"
    ),
    (
      "0.700em",
      "<mrow><mrow><munderover><mo movablelimits=\"false\">∑</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn>\
       </mrow><mi>n</mi></munderover><msub><mi>x</mi><mi>i</mi></msub></mrow><mo>+</mo><mrow><mo>(\
       </mo><mfrac><mn>1</mn><mi>S</mi></mfrac><mo>)</mo></mrow></mrow>"
    ),
  ]);
}

/// Boxes, a `smallmatrix`, `\scriptstyle`, and text of the formula's own size in a script.
#[test]
fn a_part_of_another_size_states_it_once() {
  assert_formulas!(
    "fonts-nfss/symbol_of_another_size_in_a_formula_is_drawn_at_it",
    [
      (
        "",
        "<mrow><mrow mathsize=\"0.700em\"><mfrac><mn>1</mn><mi>S</mi></mfrac><mo>+</mo><msup><mi>x</mi>\
       <mn>2</mn></msup></mrow><mo>+</mo><msup mathsize=\"0.700em\"><mi>y</mi><mn>3</mn></msup></mrow>"
      ),
      (
        "",
        "<mrow><mo maxsize=\"1.200em\" minsize=\"1.200em\">(</mo>\
       <mtable class=\"ltx_scriptstyle_array\" mathsize=\"0.700em\"><mtr><mtd><msup><mi>a</mi><mn>2\
       </mn></msup></mtd></mtr><mtr><mtd><mi>b</mi></mtd></mtr></mtable>\
       <mo maxsize=\"1.200em\" minsize=\"1.200em\">)</mo></mrow>"
      ),
      (
        "",
        r#"<mrow><msup mathsize="0.700em"><mi>x</mi><mn>2</mn></msup><mo>+</mo><mi>b</mi></mrow>"#
      ),
      (
        "",
        "<msup><mi>a</mi><msup><mi>x</mi><mn>2</mn></msup></msup>"
      ),
      (
        "",
        r#"<msub><mi>x</mi><mi mathsize="1.000em" scriptlevel="+0">y</mi></msub>"#
      ),
    ]
  );
}

/// Markup that states sizes of its own, a table in a script, TeX's 5pt scripts under `\tiny`, sizes nested in
/// text, `\scriptstyle` three scripts deep (1002.1482).
#[test]
fn markup_in_a_sized_formula_keeps_its_size() {
  assert_formulas!("fonts-nfss/markup_in_a_sized_formula_keeps_its_size", [
    (
      "0.700em",
      "<mrow><mi>x</mi><mo>+</mo><mrow><mtext>ab </mtext><mtext mathsize=\"1.429em\">\
       <a href=\"#S1\" title=\"1 A\" class=\"ltx_ref\" style=\"font-size:70%;--ltx-font-scale:0.7;\">\
       <span class=\"ltx_text ltx_ref_tag\">1</span></a></mtext></mrow></mrow>"
    ),
    (
      "",
      "<msub><mi>x</mi><mtext class=\"ltx_mathvariant_italic\" mathsize=\"1.000em\" scriptlevel=\"+0\">\
       <em id=\"S1.p1.m2.1.1.3.1nest\" class=\"ltx_emph ltx_font_italic\" style=\"font-size:70%;--ltx-font-scale:0.7;\">abc</em>\
       </mtext></msub>"
    ),
    (
      "",
      "<msub><mi>x</mi><mtable mathsize=\"1.000em\" scriptlevel=\"+0\"><mtr><mtd><mi>a</mi></mtd></mtr><mtr><mtd><mi>b\
       </mi></mtd></mtr></mtable></msub>"
    ),
    (
      "0.500em",
      "<mrow><msup><mi>x</mi><mn mathsize=\"1.000em\" scriptlevel=\"+0\">2</mn></msup><mo>+</mo><msup><mi>c</mi>\
       <msup mathsize=\"1.000em\" scriptlevel=\"+0\"><mi>d</mi><mi mathsize=\"1.000em\" scriptlevel=\"+0\">e</mi></msup></msup></mrow>"
    ),
    ("", "<msup><mi>z</mi><mn>2</mn></msup>"),
    (
      "",
      "<mrow><mo maxsize=\"1.200em\" minsize=\"1.200em\">(</mo><mrow><msup mathsize=\"0.700em\"><mi>y\
       </mi><mn>2</mn></msup><mo>+</mo><mi>z</mi></mrow><mo maxsize=\"1.200em\" minsize=\"1.200em\">)\
       </mo></mrow>"
    ),
    (
      "",
      "<msub><mi>a</mi><msub><mi>b</mi><msub><mi>c</mi>\
       <mi mathsize=\"1.400em\" scriptlevel=\"+0\">d</mi></msub></msub></msub>"
    ),
  ]);
}

/// A TikZ node's `font=`; its `scale=` is a transform and states none.
#[test]
fn a_node_s_formula_states_the_node_s_font_size() {
  if !latexml::util::test::check_requirements(&["tikz.sty"]) {
    return;
  }
  // (the first node's place states its 7pt, batch DRAWTEXT)
  assert_formulas!("graphics-tikz/node_font_size_is_its_formulas_size", [
    (
      "",
      "<mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mfrac><mn>1</mn><mi>S</mi></mfrac></mrow>"
    ),
    (
      "",
      "<mrow><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mfrac><mn>1</mn><mi>S</mi></mfrac></mrow>"
    ),
  ]);
}

/// 2205.00680: a scaled operator first in its row, the prefix form.
#[test]
fn a_scaled_operator_first_in_its_row_keeps_its_size() {
  assert_formulas!("boxes-groups/scaled_relation_keeps_its_size", [
    (
      "",
      r#"<mrow><mi>a</mi><mo lspace="0.222em" mathsize="1.300em" rspace="0.222em">∣</mo><mi>b</mi></mrow>"#
    ),
    ("", "<mi>H</mi>"),
    (
      "",
      r#"<mrow><mo mathsize="1.300em" rspace="0em">∣</mo><mi>b</mi></mrow>"#
    ),
    ("0.900em", "<mi>G</mi>"),
    (
      "",
      r#"<mrow><mo mathsize="1.170em" rspace="0em">∣</mo><mi mathsize="0.900em">b</mi></mrow>"#
    ),
  ]);
}

/// The operator's layout states only `displaystyle`: its level is its place's, and a style by hand (`\textstyle`) needs its size said.
/// 1404.0011, 2008.06638, 2502.21304.
#[test]
fn an_operator_with_limits_in_a_script_has_the_script_s_size() {
  assert_formulas!(
    "fonts-nfss/operator_with_limits_in_a_script_keeps_its_size",
    [
      (
        "",
        r#"<msup><mi>e</mi><mrow><mstyle displaystyle="false"><msub><mo>∑</mo><mi>i</mi></msub></mstyle><msub><mi>x</mi><mi>i</mi></msub></mrow></msup>"#
      ),
      (
        "",
        r#"<msub><mi>x</mi><mrow><mstyle displaystyle="false"><msubsup><mo>∫</mo><mi>a</mi><mi>b</mi></msubsup></mstyle><mi>f</mi></mrow></msub>"#
      ),
      (
        "",
        r#"<mfrac><mrow><mstyle displaystyle="false"><msub><mo>∑</mo><mi>i</mi></msub></mstyle><msub><mi>x</mi><mi>i</mi></msub></mrow><mi>y</mi></mfrac>"#
      ),
      (
        "",
        r#"<msup><mi>x</mi><msup><mi>y</mi><mstyle mathsize="0.714em" scriptlevel="+0"><mrow><mo>⋃</mo><mi>z</mi></mrow></mstyle></msup></msup>"#
      ),
      (
        "",
        r#"<msub><mi>x</mi><mrow mathsize="1.000em" scriptlevel="+0"><mstyle displaystyle="false"><msub><mo>∑</mo><mi>i</mi></msub></mstyle><mi>y</mi></mrow></msub>"#
      ),
      (
        "",
        r#"<mfrac><mrow mathsize="1.000em" scriptlevel="+0"><mstyle displaystyle="true"><munder><mo movablelimits="false">∑</mo><mi>i</mi></munder></mstyle><msub><mi>x</mi><mi>i</mi></msub></mrow><mi>y</mi></mfrac>"#
      ),
      (
        "",
        "<msub><mi>x</mi><mrow><msub><mo rspace=\"0.167em\">lim</mo><mi>n</mi></msub><mi>a</mi></mrow></msub>"
      ),
      (
        "0.700em",
        r#"<msup><mi>x</mi><mrow><mstyle displaystyle="false"><msub><mo>∑</mo><mi mathsize="1.020em" scriptlevel="+0">i</mi></msub></mstyle><mi>y</mi></mrow></msup>"#
      ),
      (
        "",
        "<mrow><msub><mo>∑</mo><mi>i</mi></msub><mi>x</mi></mrow>"
      ),
      (
        "",
        "<mrow><msub><mo>∑</mo><mi>i</mi></msub><mrow><mi>x</mi><mo>\u{2062}</mo><mroot><mi>y</mi><mn>3</mn></mroot></mrow></mrow>"
      ),
    ]
  );
}

/// A label is an `accent`, whose size CSS inherits: scripts, a fraction, a sum and text in it; and accents proper.
/// 2409.02265, 2112.02394, 2106.12500, 1407.3238.
#[test]
fn a_label_s_scripts_are_smaller_than_the_label() {
  assert_formulas!("fonts-nfss/label_of_an_arrow_shrinks_its_scripts", [
    (
      "",
      r#"<mrow><mi>A</mi><mover accent="true"><mo>→</mo><msub mathsize="0.700em" scriptlevel="+0"><mi>f</mi><msub><mi>a</mi><mi mathsize="1.020em" scriptlevel="+0">b</mi></msub></msub></mover><mi>B</mi></mrow>"#
    ),
    (
      "",
      r#"<mover accent="true"><mi>B</mi><msub mathsize="0.700em" scriptlevel="+0"><mi>f</mi><msub><mi>a</mi><mi mathsize="1.020em" scriptlevel="+0">b</mi></msub></msub></mover>"#
    ),
    (
      "",
      r#"<mrow><mi>A</mi><mover accent="true"><mo>→</mo><mstyle mathsize="0.500em" scriptlevel="+0"><mfrac><mi mathsize="1.000em" scriptlevel="+0">a</mi><mi mathsize="1.000em" scriptlevel="+0">b</mi></mfrac></mstyle></mover><mi>B</mi></mrow>"#
    ),
    (
      "",
      r#"<mrow><mi>A</mi><mover accent="true"><mo>→</mo><mrow mathsize="0.700em" scriptlevel="+0"><msub><mo>∑</mo><mi>i</mi></msub><mi>a</mi></mrow></mover><mi>B</mi></mrow>"#
    ),
    (
      "",
      r#"<mrow><mi>A</mi><munderover accent="true" accentunder="true"><mo>→</mo><msub mathsize="0.700em" scriptlevel="+0"><mi>g</mi><mi>a</mi></msub><mo mathsize="0.700em" scriptlevel="+0">𝑓</mo></munderover><mi>B</mi></mrow>"#
    ),
    (
      "",
      r#"<mrow><mi>A</mi><mover accent="true"><mo>→</mo><mrow mathsize="0.700em" scriptlevel="+0"><mtext>a </mtext><msub><mi>c</mi><mi>d</mi></msub></mrow></mover><mi>B</mi></mrow>"#
    ),
    (
      "",
      "<mrow><mover accent=\"true\"><mi>x</mi><mo>^</mo></mover><mo>\u{2062}</mo><msub><mover accent=\"true\"><mi>y</mi><mo>¯</mo></mover><mover accent=\"true\"><mi>x</mi><mo>^</mo></mover></msub></mrow>"
    ),
  ]);
}

/// `scriptlevel` on a script's own element replaces its +1 (MathML Core §2.1.6); 5pt is not stated in the text's own size.
/// quant-ph0611214.
#[test]
fn a_style_by_hand_in_a_script_counts_from_the_text() {
  assert_formulas!(
    "fonts-nfss/style_by_hand_in_a_script_counts_from_the_text",
    [
      (
        "",
        r#"<msup><mi>x</mi><mstyle displaystyle="true" scriptlevel="+0"><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle></msup>"#
      ),
      (
        "",
        r#"<msub><mi>x</mi><mstyle displaystyle="true" scriptlevel="+0"><mrow><mo movablelimits="false">∑</mo><mi>y</mi></mrow></mstyle></msub>"#
      ),
      (
        "",
        "<msup><mi>x</mi><mrow><mi>a</mi><mo>\u{2062}</mo><mstyle displaystyle=\"true\" scriptlevel=\"-1\"><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle></mrow></msup>"
      ),
      (
        "",
        r#"<mfrac><mstyle displaystyle="true" scriptlevel="+0"><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle><mn>3</mn></mfrac>"#
      ),
      (
        "",
        r#"<msub><mi>x</mi><mstyle mathsize="0.700em" scriptlevel="+0"><mo>∫</mo></mstyle></msub>"#
      ),
      (
        "",
        "<mrow><mrow><mo maxsize=\"1.600em\" minsize=\"1.600em\">(</mo><msup><mi>Q</mi><mfrac><msup><mi>q</mi><mi>d</mi></msup><mi>t</mi></mfrac></msup><mo maxsize=\"1.600em\" minsize=\"1.600em\">)</mo></mrow><mo>\u{2062}</mo><msup><mi>Q</mi><mfrac><msup><mi>q</mi><mi>d</mi></msup><mi>t</mi></mfrac></msup></mrow>"
      ),
      (
        "",
        r#"<mrow><mo>(</mo><mfrac linethickness="0pt"><mstyle displaystyle="true" scriptlevel="+0"><mfrac><mn>1</mn><mn>2</mn></mfrac></mstyle><mi>b</mi></mfrac><mo>)</mo></mrow>"#
      ),
    ]
  );
}
