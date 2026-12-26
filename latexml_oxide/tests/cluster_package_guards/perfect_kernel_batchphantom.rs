//! Red/green guards for batch PHANTOM: a math phantom is a box of its content (DG ruling 2026-11-23), `<mphantom>` where
//! it stands, `\hphantom` without height and depth and `\vphantom` without width (`<mpadded>`); the parser still reads
//! it as space (OXIDIZED_DESIGN_DIVERGENCES #1141, KNOWN_PERL_ERRORS #1316). Witness 2603.21852 (`\sqrt{\phantom{x}}`).
//! Each guard converts a math-phantom repro (pdflatex: 0 errors) and asserts whole `<math>` elements, the conversion
//! free of errors and warnings but those named. Batch PHANTOMMID (DG ruling 2026-11-28) draws a phantom between two
//! items where it stands too (`phantom_between_items_is_drawn_where_it_stands`, its last four guards).
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

const REPRO: &str = include_str!(
  "../../../tools/perfect_kernel/repros/math-phantom/phantom_is_a_box_of_its_content.tex"
);

/// The repro converted to HTML by the binary in a directory of its own, free of errors and warnings.
fn html() -> String { html_of(REPRO) }

/// `source` converted to HTML as `html` does.
pub(super) fn html_of(source: &str) -> String { html_with_warnings(source, 0) }

/// …with as many warnings as `warnings` says (a formula the parser cannot read).
pub(super) fn html_with_warnings(source: &str, warnings: usize) -> String {
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), source).expect("write t.tex");
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "t.tex",
      "--dest",
      "t.html",
      "--nocomments",
      "--timeout=110",
      "--preload=ar5iv.sty",
    ])
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!(
    (error_count(&log), warning_count(&log)),
    (0, warnings),
    "{log}"
  );
  std::fs::read_to_string(workdir.path().join("t.html")).expect("read t.html")
}

pub(super) fn assert_math(html: &str, id: &str, alttext: &str, body: &str) {
  assert_element(
    html,
    "math",
    &[&format!("id=\"{id}\"")],
    &format!(
      "<math id=\"{id}\" class=\"ltx_Math\" alttext=\"{alttext}\" display=\"inline\" intent=\":literal\">{body}</math>"
    ),
  );
}

/// A slot holding only a phantom (the parser's `absent` content, `dual_of_absent`): the radical, a script, a
/// numerator, a pre-script and `\hphantom` (zero height and depth) keep the box. Red (INT081C): an empty
/// `<mphantom/>` each, Perl `<mi></mi>`.
#[test]
fn phantom_alone_in_a_slot_is_its_presentation() {
  let html = html();
  assert_math(
    &html,
    "p1.m1",
    r"\sqrt{\phantom{x}}",
    "<msqrt><mphantom><mi>x</mi></mphantom></msqrt>",
  );
  assert_math(
    &html,
    "p3.m1",
    r"\sqrt{\hphantom{x}}",
    "<msqrt><mpadded style=\"height:0pt;vertical-align:-0pt;\" depth=\"0pt\" height=\"0pt\"><mphantom><mi>x</mi></mphantom>\
     </mpadded></msqrt>",
  );
  assert_math(
    &html,
    "p6.m1",
    r"x^{\phantom{2}}y",
    "<mrow><msup><mi>x</mi><mphantom><mn>2</mn></mphantom></msup><mo>\u{2062}</mo><mi>y</mi></mrow>",
  );
  assert_math(
    &html,
    "p7.m1",
    r"\frac{\phantom{x}}{y}",
    "<mfrac><mphantom><mi>x</mi></mphantom><mi>y</mi></mfrac>",
  );
  assert_math(
    &html,
    "p8.m1",
    r"{}^{\phantom{a}}b",
    "<mmultiscripts><mi>b</mi><mprescripts></mprescripts><mrow></mrow><mphantom><mi>a</mi></mphantom></mmultiscripts>",
  );
}

/// A phantom at a list's edge (`edge_phantoms`, `wrap_presentation`): a matrix cell's `\phantom{-}` (its lone operator
/// unspaced, PHANTOMMID), a radicand's trailing `\phantom{x}`, a leading `\vphantom{\int}` strut (zero width). Between
/// two items a phantom is drawn beside one (PHANTOMMID: `a\phantom{x}b` was the `lspace` of its invisible times), and an
/// empty `\phantom{}` is nothing, as before. Red (INT081C): the edge phantoms lost.
#[test]
fn phantom_at_a_list_edge_keeps_its_place() {
  let html = html();
  let cell = "<mtd><mrow><mphantom><mo lspace=\"0em\" rspace=\"0em\">\u{2212}</mo></mphantom><mn>1</mn></mrow></mtd>";
  let minus_one = "<mtd><mrow><mo>\u{2212}</mo><mn>1</mn></mrow></mtd>";
  assert_math(
    &html,
    "p5.m1",
    r"\begin{pmatrix}\phantom{-}1&amp;-1\\ -1&amp;\phantom{-}1\end{pmatrix}",
    &format!(
      "<mrow><mo>(</mo><mtable columnspacing=\"5pt\"><mtr>{cell}{minus_one}</mtr><mtr>{minus_one}{cell}</mtr></mtable>\
       <mo>)</mo></mrow>"
    ),
  );
  assert_math(
    &html,
    "p4.m1",
    r"\sqrt{a\phantom{x}}",
    "<msqrt><mrow><mi>a</mi><mphantom><mi>x</mi></mphantom></mrow></msqrt>",
  );
  assert_math(
    &html,
    "p9.m1",
    r"\vphantom{\int}a",
    "<mrow><mpadded style=\"width:0pt;\" width=\"0pt\"><mphantom><mo lspace=\"0em\" rspace=\"0em\">\u{222b}</mo>\
     </mphantom></mpadded><mi>a</mi></mrow>",
  );
  assert_math(
    &html,
    "p10.m1",
    r"a\phantom{x}b",
    "<mrow><mrow><mi>a</mi><mphantom><mi>x</mi></mphantom></mrow><mo>\u{2062}</mo><mi>b</mi></mrow>",
  );
  assert_math(&html, "p11.m1", r"\phantom{}x", "<mi>x</mi>");
}

/// A formula of a phantom alone is math (`has_real_math`), no longer unwrapped to spaces; text mode's phantom is
/// unchanged. Red (INT081C): `B ` with no `<math>`.
#[test]
fn phantom_alone_is_a_formula() {
  let html = html();
  assert_math(
    &html,
    "p2.m1",
    r"\phantom{x}",
    "<mphantom><mi>x</mi></mphantom>",
  );
  assert_element(
    &html,
    "span",
    &["id=\"p11.1.1\""],
    "<span id=\"p11.1.1\" class=\"ltx_text ltx_phantom\"><span style=\"visibility:hidden\">text</span></span>",
  );
}

/// The core: content keeps ignoring the phantom. A slot of a phantom alone is an XMDual whose content branch is
/// `absent`; a slot with an item keeps its `XMArg`, the hint (with its parsed argument) beside the item, no XMDual,
/// XMRef or shifted id (PHANTOM round 4, `item_beside_phantoms`; round 3 wrapped it in an XMDual).
#[test]
fn phantom_is_presentation_only_in_the_core() {
  let (log, xml) = convert_with(REPRO, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "Math",
    &["xml:id=\"p1.m1\""],
    r#"<Math mode="inline" tex="\sqrt{\phantom{x}}" text="square-root@(absent)" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok meaning="square-root"/><XMDual xml:id="p1.m1.1.1.2"><XMTok meaning="absent"/><XMHint depth="0.0pt" height="4.3pt" name="phantom" width="5.7pt" xml:id="p1.m1.1.1.2.2"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMHint></XMDual></XMApp></XMath></Math>"#,
  );
  assert_element(
    &xml,
    "Math",
    &["xml:id=\"p4.m1\""],
    r#"<Math mode="inline" tex="\sqrt{a\phantom{x}}" text="square-root@(a)" xml:id="p4.m1"><XMath xml:id="p4.m1.1"><XMApp xml:id="p4.m1.1.1"><XMTok meaning="square-root"/><XMArg xml:id="p4.m1.1.1.2"><XMTok font="italic" role="UNKNOWN">a</XMTok><XMHint depth="0.0pt" height="4.3pt" name="phantom" width="5.7pt" xml:id="p4.m1.1.1.2.2"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMHint></XMArg></XMApp></XMath></Math>"#,
  );
}

const BESIDE_A_QUAD: &str = include_str!(
  "../../../tools/perfect_kernel/repros/math-phantom/phantom_beside_a_quad_is_padding.tex"
);

/// A phantom beside a `\quad` (`filter_hints_beside`), witness astro-ph0111392: a failed parse keeps the phantoms as
/// padding, the quad's width with theirs (A lpadding 23.3pt, its `{}={}` TeX's 13.33pt; B rpadding 15.7pt, as INT081C);
/// a parsed one keeps the quad its neighbour's padding, never a PUNCT (C). Red (PHANTOM round 2): A 7.8pt, B and C a
/// PUNCT quad. The two warnings are A's and B's unparsed math (the lone `\biggr]`).
#[test]
fn phantom_beside_a_quad_is_padding() {
  let (log, xml) = convert_with(BESIDE_A_QUAD, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 2), "{log}");
  assert_element(
    &xml,
    "Math",
    &["xml:id=\"p1.m1\""],
    r#"<Math class="ltx_math_unparsed" mode="inline" tex="\phantom{{}={}}\quad{}+c\biggr]" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMTok lpadding="23.3pt" meaning="plus" role="ADDOP">+</XMTok><XMTok font="italic" role="UNKNOWN">c</XMTok><XMTok fontsize="210%" role="CLOSE" stretchy="false">]</XMTok></XMath></Math>"#,
  );
  assert_element(
    &xml,
    "Math",
    &["xml:id=\"p2.m1\""],
    r#"<Math class="ltx_math_unparsed" mode="inline" tex="c\biggr]\quad\phantom{x}" xml:id="p2.m1"><XMath xml:id="p2.m1.1"><XMTok font="italic" role="UNKNOWN">c</XMTok><XMTok fontsize="210%" role="CLOSE" rpadding="15.7pt" stretchy="false">]</XMTok></XMath></Math>"#,
  );
  assert_element(
    &xml,
    "Math",
    &["xml:id=\"p3.m1\""],
    r#"<Math mode="inline" tex="a\quad\phantom{x}" text="a" xml:id="p3.m1"><XMath xml:id="p3.m1.1"><XMTok font="italic" role="UNKNOWN" rpadding="10.0pt">a</XMTok><XMHint depth="0.0pt" height="4.3pt" name="phantom" width="5.7pt" xml:id="p3.m1.1.2"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMHint></XMath></Math>"#,
  );
}

/// A phantom of several items takes the kludge's structure (`in_phantom`: its fence wrapped, its script attached), not
/// the grammar's, and the formula stays parsed. Distinct from the guards above: their phantoms hold one item.
#[test]
fn phantom_of_several_items_is_kludged() {
  let (log, xml) = convert_with(BESIDE_A_QUAD, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 2), "{log}");
  assert_element(
    &xml,
    "Math",
    &["xml:id=\"p4.m1\""],
    r#"<Math mode="inline" tex="\sqrt{a\phantom{x+(y)^{2}}}" text="square-root@(a)" xml:id="p4.m1"><XMath xml:id="p4.m1.1"><XMApp xml:id="p4.m1.1.1"><XMTok meaning="square-root"/><XMArg xml:id="p4.m1.1.1.2"><XMTok font="italic" role="UNKNOWN">a</XMTok><XMHint depth="2.5pt" height="8.1pt" name="phantom" width="31.0pt" xml:id="p4.m1.1.1.2.2"><XMArg xml:id="p4.m1.1.1.2.2.1"><XMTok font="italic" role="UNKNOWN">x</XMTok><XMTok meaning="plus" role="ADDOP">+</XMTok><XMApp xml:id="p4.m1.1.1.2.2.1.3"><XMTok role="SUPERSCRIPTOP" scriptpos="post2"/><XMWrap xml:id="p4.m1.1.1.2.2.1.3.2"><XMTok role="OPEN" stretchy="false">(</XMTok><XMTok font="italic" role="UNKNOWN">y</XMTok><XMTok role="CLOSE" stretchy="false">)</XMTok></XMWrap><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMArg></XMHint></XMArg></XMApp></XMath></Math>"#,
  );
}

/// `\mathstrut` is TeX's `\vphantom(` (latex.ltx:15602, plain.tex:1034; DG ruling 2026-11-23): a zero-width phantom of
/// a parenthesis beside a radicand (A) and alone in a radical (B, `dual_of_absent`), its alttext still `\mathstrut`.
/// Distinct from the guards above: a macro reaching the phantom through `\lx@mathstrut`, not `\vphantom` itself. Red
/// (PHANTOM round 3): an empty `XMHint name="mathstrut"`, `<msqrt><mi>a</mi></msqrt>`.
#[test]
fn mathstrut_is_a_vphantom_of_a_parenthesis() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/math-phantom/mathstrut_is_a_vphantom_of_a_parenthesis.tex"
    ),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for id in ["p1.m1", "p2.m1"] {
    let expected = match id {
      "p1.m1" => {
        r#"<Math mode="inline" tex="\sqrt{\mathstrut a}\sqrt{\mathstrut b}" text="square-root@(a) * square-root@(b)" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMApp xml:id="p1.m1.1.1.2"><XMTok meaning="square-root"/><XMArg xml:id="p1.m1.1.1.2.2"><XMHint depth="2.5pt" height="7.5pt" name="vphantom" xml:id="p1.m1.1.1.2.2.1"><XMTok role="OPEN" stretchy="false">(</XMTok></XMHint><XMTok font="italic" role="UNKNOWN">a</XMTok></XMArg></XMApp><XMApp xml:id="p1.m1.1.1.3"><XMTok meaning="square-root"/><XMArg xml:id="p1.m1.1.1.3.2"><XMHint depth="2.5pt" height="7.5pt" name="vphantom" xml:id="p1.m1.1.1.3.2.1"><XMTok role="OPEN" stretchy="false">(</XMTok></XMHint><XMTok font="italic" role="UNKNOWN">b</XMTok></XMArg></XMApp></XMApp></XMath></Math>"#
      },
      _ => {
        r#"<Math mode="inline" tex="\sqrt{\mathstrut}" text="square-root@(absent)" xml:id="p2.m1"><XMath xml:id="p2.m1.1"><XMApp xml:id="p2.m1.1.1"><XMTok meaning="square-root"/><XMDual xml:id="p2.m1.1.1.2"><XMTok meaning="absent"/><XMHint depth="2.5pt" height="7.5pt" name="vphantom" xml:id="p2.m1.1.1.2.2"><XMTok role="OPEN" stretchy="false">(</XMTok></XMHint></XMDual></XMApp></XMath></Math>"#
      },
    };
    assert_element(&xml, "Math", &[&format!("xml:id=\"{id}\"")], expected);
  }
}

const WRAPPED_ITEM: &str = include_str!(
  "../../../tools/perfect_kernel/repros/math-phantom/wrapped_item_beside_a_phantom_keeps_its_role.tex"
);

/// An XMWrap's item beside an edge phantom (`wrap_presentation`, an XMDual whose content is an XMRef) keeps the item's
/// grammatical role on the dual: a relation (A), a binary operator (C), a sum (D) and the arrow of witness math0004098
/// (E) read as INT081C, the phantom drawn beside the item. Distinct from the guards above: the XMWrap path, where the
/// dual stands in its parent's list. Red (PHANTOM round 4): a dual read as an atom, `a * = * b`, `a * + * b`,
/// `f * sum * x`, `V _ 2 * searrow`, an invisible times around the item and `∑⁡x`.
#[test]
fn wrapped_item_beside_a_phantom_keeps_its_role() {
  let (log, xml) = convert_with(WRAPPED_ITEM, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for (id, expected) in [
    (
      "p1.m1",
      r#"<Math mode="inline" tex="a\raisebox{1.0pt}{$=\phantom{x}$}b" text="a = b" xml:id="p1.m1"><XMath xml:id="p1.m1.2"><XMApp xml:id="p1.m1.2.1"><XMDual role="RELOP" yoffset="1.0pt" xml:id="p1.m1.2.1.1"><XMRef idref="p1.m1.1" xml:id="p1.m1.2.1.1.1"/><XMWrap xml:id="p1.m1.2.1.1.2"><XMTok meaning="equals" role="RELOP" xml:id="p1.m1.1">=</XMTok><XMHint depth="0.0pt" height="4.3pt" name="phantom" width="5.7pt" xml:id="p1.m1.2.1.1.2.1"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMHint></XMWrap></XMDual><XMTok font="italic" role="UNKNOWN">a</XMTok><XMTok font="italic" role="UNKNOWN">b</XMTok></XMApp></XMath></Math>"#,
    ),
    (
      "p3.m1",
      r#"<Math mode="inline" tex="a\mathbin{+\phantom{x}}b" text="a + b" xml:id="p3.m1"><XMath xml:id="p3.m1.2"><XMApp xml:id="p3.m1.2.1"><XMDual role="ADDOP" xml:id="p3.m1.2.1.1"><XMRef idref="p3.m1.1" xml:id="p3.m1.2.1.1.1"/><XMWrap xml:id="p3.m1.2.1.1.2"><XMTok meaning="plus" role="ADDOP" xml:id="p3.m1.1">+</XMTok><XMHint depth="0.0pt" height="4.3pt" name="phantom" width="5.7pt" xml:id="p3.m1.2.1.1.2.1"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMHint></XMWrap></XMDual><XMTok font="italic" role="UNKNOWN">a</XMTok><XMTok font="italic" role="UNKNOWN">b</XMTok></XMApp></XMath></Math>"#,
    ),
    (
      "p4.m1",
      r#"<Math mode="inline" tex="f\mathop{\vphantom{X}\sum}x" text="f * sum@(x)" xml:id="p4.m1"><XMath xml:id="p4.m1.2"><XMApp xml:id="p4.m1.2.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok font="italic" role="UNKNOWN">f</XMTok><XMApp xml:id="p4.m1.2.1.3"><XMDual role="SUMOP" scriptpos="post" xml:id="p4.m1.2.1.3.1"><XMRef idref="p4.m1.1" xml:id="p4.m1.2.1.3.1.1"/><XMWrap xml:id="p4.m1.2.1.3.1.2"><XMHint depth="0.0pt" height="6.8pt" name="vphantom" xml:id="p4.m1.2.1.3.1.2.1"><XMTok font="italic" role="UNKNOWN">X</XMTok></XMHint><XMTok mathstyle="text" meaning="sum" role="SUMOP" scriptpos="post" xml:id="p4.m1.1">∑</XMTok></XMWrap></XMDual><XMTok font="italic" role="UNKNOWN">x</XMTok></XMApp></XMApp></XMath></Math>"#,
    ),
    (
      "p5.m1",
      r#"<Math mode="inline" tex="\mathcal{V}_{2}\raisebox{-12.0pt}{$\searrow\vphantom{\raisebox{-2.0pt}{$\searrow$}}$\hskip-8.0pt}" text="V _ 2 searrow absent" xml:id="p5.m1"><XMath xml:id="p5.m1.2"><XMApp xml:id="p5.m1.2.1"><XMDual role="ARROW" yoffset="-12.0pt" xml:id="p5.m1.2.1.1"><XMRef idref="p5.m1.1" xml:id="p5.m1.2.1.1.1"/><XMWrap xml:id="p5.m1.2.1.1.2"><XMTok name="searrow" role="ARROW" xml:id="p5.m1.1">↘</XMTok><XMHint depth="3.9pt" height="4.9pt" name="vphantom" xml:id="p5.m1.2.1.1.2.1"><XMTok name="searrow" role="ARROW" yoffset="-2.0pt">↘</XMTok></XMHint></XMWrap></XMDual><XMApp xml:id="p5.m1.2.1.2"><XMTok role="SUBSCRIPTOP" scriptpos="post1"/><XMTok font="caligraphic" role="UNKNOWN">V</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp><XMTok meaning="absent"/></XMApp></XMath></Math>"#,
    ),
  ] {
    assert_element(&xml, "Math", &[&format!("xml:id=\"{id}\"")], expected);
  }
  let html = html_of(WRAPPED_ITEM);
  assert_math(
    &html,
    "p1.m1",
    r"a\raisebox{1.0pt}{$=\phantom{x}$}b",
    "<mrow><mi>a</mi><mpadded voffset=\"1.0pt\"><mo>=</mo><mphantom><mi>x</mi></mphantom></mpadded><mi>b</mi></mrow>",
  );
  assert_math(
    &html,
    "p3.m1",
    r"a\mathbin{+\phantom{x}}b",
    "<mrow><mi>a</mi><mrow><mo>+</mo><mphantom><mi>x</mi></mphantom></mrow><mi>b</mi></mrow>",
  );
  assert_math(
    &html,
    "p4.m1",
    r"f\mathop{\vphantom{X}\sum}x",
    // (the thin space an Op has on both sides, tex.web §766: 15.56pt over `fx`)
    "<mrow><mi>f</mi><mo lspace=\"0.167em\">\u{2062}</mo><mrow><mrow><mpadded style=\"width:0pt;\" width=\"0pt\"><mphantom>\
     <mi>X</mi></mphantom></mpadded><mo>∑</mo></mrow><mspace style=\"width:0.167em;\" width=\"0.167em\"></mspace>\
     <mi>x</mi></mrow></mrow>",
  );
}

const BETWEEN_ITEMS: &str = include_str!(
  "../../../tools/perfect_kernel/repros/math-phantom/phantom_between_items_is_drawn_where_it_stands.tex"
);

/// The repro of between-items phantoms converted to HTML with content MathML (`--cmml`), its one Warning the
/// unparsed `a\phantom{x}b\biggr]` (T).
fn between_items_html() -> String { cmml_html_of(BETWEEN_ITEMS, 1) }

/// `source` converted to HTML with content MathML (`--cmml`), free of errors, its Warnings `warnings`.
pub(super) fn cmml_html_of(source: &str, warnings: usize) -> String {
  let workdir = tempfile::tempdir().expect("create tempdir");
  std::fs::write(workdir.path().join("t.tex"), source).expect("write t.tex");
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "t.tex",
      "--dest",
      "t.html",
      "--nocomments",
      "--cmml",
      "--timeout=110",
      "--preload=ar5iv.sty",
    ])
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!(
    (error_count(&log), warning_count(&log)),
    (0, warnings),
    "{log}"
  );
  std::fs::read_to_string(workdir.path().join("t.html")).expect("read t.html")
}

/// The repro's XML, its one Warning as `between_items_html`'s.
fn between_items_xml() -> String {
  let (log, xml) = convert_with(BETWEEN_ITEMS, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  xml
}

/// Each whole `<tag xml:id=…>` (XML) or `<tag id=…>` (HTML) element of `doc`, by id.
fn assert_elements(doc: &str, tag: &str, id_attr: &str, expected: &[(&str, &str)]) {
  for (id, element) in expected {
    assert_element(doc, tag, &[&format!("{id_attr}=\"{id}\"")], element);
  }
}

/// A phantom between items beside an item of a row presentation draws (`place_between_phantoms`, PHANTOMMID): a
/// fence's XMWrap gets it as a sibling, so the fences grow to a `\vphantom` strut (A, B), a `\phantom` replaces the
/// closer's padding (C), as an `\hphantom` the item's after an opener (D), an evaluation bar's (E); padding left on its
/// side moves to it, a unary minus keeps its own row and a `\Bigl` its fixed size (F). Content MathML and `text=`
/// unchanged. Red (PHANTOM): no phantom, `<mo rspace="0.800em">(</mo>` (C), `<mo rspace="0.420em">(</mo>` (D).
#[test]
fn phantom_between_items_in_a_row_is_its_sibling() {
  let html = between_items_html();
  assert_elements(&html, "math", "id", &[
    (
      "p1.m1",
      r#"<math id="p1.m1" class="ltx_Math" alttext="\left(\vphantom{\int}x\right)" display="inline" intent=":literal"><semantics><mrow><mo>(</mo><mpadded style="width:0pt;" width="0pt"><mphantom><mo lspace="0em" rspace="0em">∫</mo></mphantom></mpadded><mi>x</mi><mo>)</mo></mrow><annotation-xml encoding="MathML-Content"><ci>𝑥</ci></annotation-xml></semantics></math>"#,
    ),
    (
      "p2.m1",
      r#"<math id="p2.m1" class="ltx_Math" alttext="\left(x\vphantom{\int}\right)" display="inline" intent=":literal"><semantics><mrow><mo>(</mo><mi>x</mi><mpadded style="width:0pt;" width="0pt"><mphantom><mo lspace="0em" rspace="0em">∫</mo></mphantom></mpadded><mo>)</mo></mrow><annotation-xml encoding="MathML-Content"><ci>𝑥</ci></annotation-xml></semantics></math>"#,
    ),
    (
      "p3.m1",
      r#"<math id="p3.m1" class="ltx_Math" alttext="\left(\phantom{\frac{1}{2}}\right)" display="inline" intent=":literal"><semantics><mrow><mo>(</mo><mphantom><mfrac><mn>1</mn><mn>2</mn></mfrac></mphantom><mo>)</mo></mrow><annotation-xml encoding="MathML-Content"><list></list></annotation-xml></semantics></math>"#,
    ),
    (
      "p4.m1",
      r#"<math id="p4.m1" class="ltx_Math" alttext="\left(\hphantom{\int}x\right)" display="inline" intent=":literal"><semantics><mrow><mo>(</mo><mpadded style="height:0pt;vertical-align:-0pt;" depth="0pt" height="0pt"><mphantom><mo lspace="0em" rspace="0em">∫</mo></mphantom></mpadded><mi>x</mi><mo>)</mo></mrow><annotation-xml encoding="MathML-Content"><ci>𝑥</ci></annotation-xml></semantics></math>"#,
    ),
    (
      "p5.m1",
      r#"<math id="p5.m1" class="ltx_Math" alttext="\left.f\vphantom{\frac{a}{b}}\right|_{0}" display="inline" intent=":literal"><semantics><msub><mrow><mi>f</mi><mpadded style="width:0pt;" width="0pt"><mphantom><mfrac><mi>a</mi><mi>b</mi></mfrac></mphantom></mpadded><mo>|</mo></mrow><mn>0</mn></msub><annotation-xml encoding="MathML-Content"><apply><csymbol cd="latexml">evaluated-at</csymbol><ci>𝑓</ci><cn type="integer">0</cn></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p6.m1",
      r#"<math id="p6.m1" class="ltx_Math" alttext="\left(x\,\vphantom{\int}\right)" display="inline" intent=":literal"><semantics><mrow><mo>(</mo><mi>x</mi><mpadded style="width:0pt;" width="0pt"><mphantom><mo lspace="0em" rspace="0em">∫</mo></mphantom></mpadded><mo lspace="0.170em">)</mo></mrow><annotation-xml encoding="MathML-Content"><ci>𝑥</ci></annotation-xml></semantics></math>"#,
    ),
    (
      "p6.m2",
      r#"<math id="p6.m2" class="ltx_Math" alttext="\left(\vphantom{\int}-x\right)" display="inline" intent=":literal"><semantics><mrow><mo>(</mo><mpadded style="width:0pt;" width="0pt"><mphantom><mo lspace="0em" rspace="0em">∫</mo></mphantom></mpadded><mrow><mo>−</mo><mi>x</mi></mrow><mo>)</mo></mrow><annotation-xml encoding="MathML-Content"><apply><minus></minus><ci>𝑥</ci></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p6.m3",
      r#"<math id="p6.m3" class="ltx_Math" alttext="\Bigl(\vphantom{\int}x\Bigr)" display="inline" intent=":literal"><semantics><mrow><mo maxsize="1.600em" minsize="1.600em">(</mo><mpadded style="width:0pt;" width="0pt"><mphantom><mo lspace="0em" rspace="0em">∫</mo></mphantom></mpadded><mi>x</mi><mo maxsize="1.600em" minsize="1.600em">)</mo></mrow><annotation-xml encoding="MathML-Content"><ci>𝑥</ci></annotation-xml></semantics></math>"#,
    ),
  ]);
  // A `\frac` phantom is TeX's width, 6.38612pt with a null delimiter each side (OD 1508; Perl 3.98613pt), and Perl's
  // fracSizer height and depth, 6.76666pt + 2.25555pt (TeX 8.44843pt + 3.44841pt).
  let xml = between_items_xml();
  assert_elements(&xml, "Math", "xml:id", &[
    (
      "p1.m1",
      r#"<Math mode="inline" tex="\left(\vphantom{\int}x\right)" text="x" xml:id="p1.m1"><XMath xml:id="p1.m1.2"><XMDual xml:id="p1.m1.2.1"><XMRef idref="p1.m1.1" xml:id="p1.m1.2.1.1"/><XMWrap xml:id="p1.m1.2.1.2"><XMTok role="OPEN" stretchy="true">(</XMTok><XMHint depth="1.9pt" height="6.9pt" name="vphantom" xml:id="p1.m1.2.1.2.2"><XMTok mathstyle="text" meaning="integral" name="int" role="INTOP">∫</XMTok></XMHint><XMTok font="italic" role="UNKNOWN" xml:id="p1.m1.1">x</XMTok><XMTok role="CLOSE" stretchy="true">)</XMTok></XMWrap></XMDual></XMath></Math>"#,
    ),
    (
      "p3.m1",
      r#"<Math mode="inline" tex="\left(\phantom{\frac{1}{2}}\right)" text="list@()" xml:id="p3.m1"><XMath xml:id="p3.m1.1"><XMDual xml:id="p3.m1.1.1"><XMApp xml:id="p3.m1.1.1.1"><XMTok meaning="list"/></XMApp><XMWrap xml:id="p3.m1.1.1.2"><XMTok role="OPEN" stretchy="true">(</XMTok><XMHint depth="3.4pt" height="8.4pt" name="phantom" width="6.4pt" xml:id="p3.m1.1.1.2.2"><XMApp xml:id="p3.m1.1.1.2.2.1"><XMTok mathstyle="text" meaning="divide" role="FRACOP"/><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMHint><XMTok role="CLOSE" stretchy="true">)</XMTok></XMWrap></XMDual></XMath></Math>"#,
    ),
    (
      "p6.m1",
      r#"<Math mode="inline" tex="\left(x\,\vphantom{\int}\right)" text="x" xml:id="p6.m1"><XMath xml:id="p6.m1.2"><XMDual xml:id="p6.m1.2.1"><XMRef idref="p6.m1.1" xml:id="p6.m1.2.1.1"/><XMWrap xml:id="p6.m1.2.1.2"><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok font="italic" role="UNKNOWN" xml:id="p6.m1.1">x</XMTok><XMHint depth="1.9pt" height="6.9pt" name="vphantom" rpadding="1.7pt" xml:id="p6.m1.2.1.2.2"><XMTok mathstyle="text" meaning="integral" name="int" role="INTOP">∫</XMTok></XMHint><XMTok role="CLOSE" stretchy="true">)</XMTok></XMWrap></XMDual></XMath></Math>"#,
    ),
  ]);
}

/// A phantom beside an operand of an application joins it in an `<XMArg>` (`<mrow>`): before or after an atom (G, I,
/// J, K), after an operator its next operand (H, the `+`'s rspace gone), a script's base, the padding left on its side
/// with it (L); a scripted `\sum` keeps its operator form, the phantom beside its operand (M); two phantoms keep their
/// order (N). Content MathML, `text=` and every other id unchanged. Red (PHANTOM): no phantom, the width as padding
/// (`<mo rspace="1.832em">+</mo>`, `<mo lspace="0.570em">⁢</mo>`).
#[test]
fn phantom_beside_an_operand_joins_it_in_an_xmarg() {
  let html = between_items_html();
  assert_elements(&html, "math", "id", &[
    (
      "p7.m1",
      r#"<math id="p7.m1" class="ltx_Math" alttext="a\vphantom{\frac{1}{2}}b" display="inline" intent=":literal"><semantics><mrow><mrow><mi>a</mi><mpadded style="width:0pt;" width="0pt"><mphantom><mfrac><mn>1</mn><mn>2</mn></mfrac></mphantom></mpadded></mrow><mo>⁢</mo><mi>b</mi></mrow><annotation-xml encoding="MathML-Content"><apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p8.m1",
      r#"<math id="p8.m1" class="ltx_Math" alttext="a+\phantom{xyz}b" display="inline" intent=":literal"><semantics><mrow><mi>a</mi><mo>+</mo><mrow><mphantom><mrow><mi>x</mi><mi>y</mi><mi>z</mi></mrow></mphantom><mi>b</mi></mrow></mrow><annotation-xml encoding="MathML-Content"><apply><plus></plus><ci>𝑎</ci><ci>𝑏</ci></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p9.m1",
      r#"<math id="p9.m1" class="ltx_Math" alttext="\sqrt{a\phantom{x}b}" display="inline" intent=":literal"><semantics><msqrt><mrow><mrow><mi>a</mi><mphantom><mi>x</mi></mphantom></mrow><mo>⁢</mo><mi>b</mi></mrow></msqrt><annotation-xml encoding="MathML-Content"><apply><root></root><apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p10.m1",
      r#"<math id="p10.m1" class="ltx_Math" alttext="\left(a\mathstrut b\right)" display="inline" intent=":literal"><semantics><mrow><mo>(</mo><mrow><mrow><mi>a</mi><mpadded style="width:0pt;" width="0pt"><mphantom><mo lspace="0em" rspace="0em" stretchy="false">(</mo></mphantom></mpadded></mrow><mo>⁢</mo><mi>b</mi></mrow><mo>)</mo></mrow><annotation-xml encoding="MathML-Content"><apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p11.m1",
      r#"<math id="p11.m1" class="ltx_Math" alttext="x^{a\vphantom{2}b}" display="inline" intent=":literal"><semantics><msup><mi>x</mi><mrow><mrow><mi>a</mi><mpadded style="width:0pt;" width="0pt"><mphantom><mn>2</mn></mphantom></mpadded></mrow><mo>⁢</mo><mi>b</mi></mrow></msup><annotation-xml encoding="MathML-Content"><apply><csymbol cd="ambiguous">superscript</csymbol><ci>𝑥</ci><apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p12.m1",
      r#"<math id="p12.m1" class="ltx_Math" alttext="a\,\phantom{x}b" display="inline" intent=":literal"><semantics><mrow><mrow><mi>a</mi><mphantom><mi>x</mi></mphantom></mrow><mo lspace="0.170em">⁢</mo><mi>b</mi></mrow><annotation-xml encoding="MathML-Content"><apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p13.m1",
      r#"<math id="p13.m1" class="ltx_Math" alttext="\sum_{i}\phantom{x}b" display="inline" intent=":literal"><semantics><mrow><msub><mo>∑</mo><mi>i</mi></msub><mrow><mphantom><mi>x</mi></mphantom><mi>b</mi></mrow></mrow><annotation-xml encoding="MathML-Content"><apply><apply><csymbol cd="ambiguous">subscript</csymbol><sum></sum><ci>𝑖</ci></apply><ci>𝑏</ci></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p13.m2",
      r#"<math id="p13.m2" class="ltx_Math" alttext="a\phantom{x}\sum_{i}b" display="inline" intent=":literal"><semantics><mrow><mrow><mi>a</mi><mphantom><mi>x</mi></mphantom></mrow><mo>⁢</mo><mrow><msub><mo>∑</mo><mi>i</mi></msub><mi>b</mi></mrow></mrow><annotation-xml encoding="MathML-Content"><apply><times></times><ci>𝑎</ci><apply><apply><csymbol cd="ambiguous">subscript</csymbol><sum></sum><ci>𝑖</ci></apply><ci>𝑏</ci></apply></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p14.m1",
      r#"<math id="p14.m1" class="ltx_Math" alttext="a\phantom{x}\vphantom{y}b" display="inline" intent=":literal"><semantics><mrow><mrow><mi>a</mi><mphantom><mi>x</mi></mphantom><mpadded style="width:0pt;" width="0pt"><mphantom><mi>y</mi></mphantom></mpadded></mrow><mo>⁢</mo><mi>b</mi></mrow><annotation-xml encoding="MathML-Content"><apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply></annotation-xml></semantics></math>"#,
    ),
  ]);
  let xml = between_items_xml();
  assert_elements(&xml, "Math", "xml:id", &[
    (
      "p7.m1",
      r#"<Math mode="inline" tex="a\vphantom{\frac{1}{2}}b" text="a * b" xml:id="p7.m1"><XMath xml:id="p7.m1.1"><XMApp xml:id="p7.m1.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMArg xml:id="p7.m1.1.1.2"><XMTok font="italic" role="UNKNOWN">a</XMTok><XMHint depth="3.4pt" height="8.4pt" name="vphantom" xml:id="p7.m1.1.1.2.2"><XMApp xml:id="p7.m1.1.1.2.2.1"><XMTok mathstyle="text" meaning="divide" role="FRACOP"/><XMTok fontsize="70%" meaning="1" role="NUMBER">1</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMHint></XMArg><XMTok font="italic" role="UNKNOWN">b</XMTok></XMApp></XMath></Math>"#,
    ),
    (
      "p8.m1",
      r#"<Math mode="inline" tex="a+\phantom{xyz}b" text="a + b" xml:id="p8.m1"><XMath xml:id="p8.m1.1"><XMApp xml:id="p8.m1.1.1"><XMTok meaning="plus" role="ADDOP">+</XMTok><XMTok font="italic" role="UNKNOWN">a</XMTok><XMArg xml:id="p8.m1.1.1.3"><XMHint depth="1.9pt" height="4.3pt" name="phantom" width="16.1pt" xml:id="p8.m1.1.1.3.1"><XMArg xml:id="p8.m1.1.1.3.1.1"><XMTok font="italic" role="UNKNOWN">x</XMTok><XMTok font="italic" role="UNKNOWN">y</XMTok><XMTok font="italic" role="UNKNOWN">z</XMTok></XMArg></XMHint><XMTok font="italic" role="UNKNOWN">b</XMTok></XMArg></XMApp></XMath></Math>"#,
    ),
    (
      "p12.m1",
      r#"<Math mode="inline" tex="a\,\phantom{x}b" text="a * b" xml:id="p12.m1"><XMath xml:id="p12.m1.1"><XMApp xml:id="p12.m1.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMArg xml:id="p12.m1.1.1.2"><XMTok font="italic" role="UNKNOWN">a</XMTok><XMHint depth="0.0pt" height="4.3pt" name="phantom" rpadding="1.7pt" width="5.7pt" xml:id="p12.m1.1.1.2.2"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMHint></XMArg><XMTok font="italic" role="UNKNOWN">b</XMTok></XMApp></XMath></Math>"#,
    ),
    (
      "p13.m1",
      r#"<Math mode="inline" tex="\sum_{i}\phantom{x}b" text="(sum _ i)@(b)" xml:id="p13.m1"><XMath xml:id="p13.m1.1"><XMApp xml:id="p13.m1.1.1"><XMApp xml:id="p13.m1.1.1.1"><XMTok role="SUBSCRIPTOP" scriptpos="post1"/><XMTok mathstyle="text" meaning="sum" role="SUMOP" scriptpos="post">∑</XMTok><XMTok font="italic" fontsize="70%" role="UNKNOWN">i</XMTok></XMApp><XMArg xml:id="p13.m1.1.1.2"><XMHint depth="0.0pt" height="4.3pt" name="phantom" width="5.7pt" xml:id="p13.m1.1.1.2.1"><XMTok font="italic" role="UNKNOWN">x</XMTok></XMHint><XMTok font="italic" role="UNKNOWN">b</XMTok></XMArg></XMApp></XMath></Math>"#,
    ),
  ]);
}

/// A phantom of a lone operator is an embellished operator (MathML Core §3.2.4) that browsers space by the operator's
/// `lspace`/`rspace` around its zero width and, a fence, stretch; TeX's box of it is an Ord. The core `<mo>` takes zero
/// spacing, a stretchy one `stretchy="false"` (`quiet_phantom_operator`), at a list's edge too (P, a cell's
/// `\phantom{-}`). Red (PHANTOM): `<mphantom><mo>=</mo></mphantom>` (O, then not drawn), `<mo>∫</mo>` (P).
#[test]
fn phantom_of_a_lone_operator_is_unspaced() {
  let html = between_items_html();
  assert_elements(&html, "math", "id", &[
    (
      "p15.m1",
      r#"<math id="p15.m1" class="ltx_Math" alttext="a\vphantom{=}b" display="inline" intent=":literal"><semantics><mrow><mrow><mi>a</mi><mpadded style="width:0pt;" width="0pt"><mphantom><mo lspace="0em" rspace="0em">=</mo></mphantom></mpadded></mrow><mo>⁢</mo><mi>b</mi></mrow><annotation-xml encoding="MathML-Content"><apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p16.m1",
      r#"<math id="p16.m1" class="ltx_Math" alttext="\sqrt{\vphantom{\int}x}" display="inline" intent=":literal"><semantics><msqrt><mrow><mpadded style="width:0pt;" width="0pt"><mphantom><mo lspace="0em" rspace="0em">∫</mo></mphantom></mpadded><mi>x</mi></mrow></msqrt><annotation-xml encoding="MathML-Content"><apply><root></root><ci>𝑥</ci></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p17.m1",
      r#"<math id="p17.m1" class="ltx_Math" alttext="\left(\mathstrut\frac{1}{2}\right)" display="inline" intent=":literal"><semantics><mrow><mo>(</mo><mpadded style="width:0pt;" width="0pt"><mphantom><mo lspace="0em" rspace="0em" stretchy="false">(</mo></mphantom></mpadded><mfrac><mn>1</mn><mn>2</mn></mfrac><mo>)</mo></mrow><annotation-xml encoding="MathML-Content"><apply><divide></divide><cn type="integer">1</cn><cn type="integer">2</cn></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p17.m2",
      r#"<math id="p17.m2" class="ltx_Math" alttext="\begin{array}[]{c}\phantom{-}1\end{array}" display="inline" intent=":literal"><semantics><mtable><mtr><mtd><mrow><mphantom><mo lspace="0em" rspace="0em">−</mo></mphantom><mn>1</mn></mrow></mtd></mtr></mtable><annotation-xml encoding="MathML-Content"><matrix><matrixrow><cn type="integer">1</cn></matrixrow></matrix></annotation-xml></semantics></math>"#,
    ),
  ]);
}

/// A phantom with no place stays the padding it was (Perl's output): between two operators (R, the second `+`'s
/// rpadding), before an opening parenthesis whose form it would change (S), in a formula that fails to parse (T, `a`'s
/// rpadding). Distinct from the guards above: `place_between_phantoms` finds no host, the phantom is not parsed. A
/// phantom of spacing alone is that spacing between items (U, V: `holds_more_than_space`), and beside a slot's item it
/// is still no item (`\sqrt{\phantom{\quad}x}`, `item_beside_phantoms`): content and `text=` as without it. Red
/// (PHANTOMMID round 0): `text="aphantom * b"`, `<cerror><csymbol cd="ambiguous">fragments</csymbol>…`.
#[test]
fn phantom_without_a_place_stays_padding() {
  let html = between_items_html();
  assert_elements(&html, "math", "id", &[
    (
      "p18.m1",
      r#"<math id="p18.m1" class="ltx_Math" alttext="f(x)+\phantom{g(x)}+h(x)" display="inline" intent=":literal"><semantics><mrow><mrow><mrow><mi>f</mi><mo>⁡</mo><mrow><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo></mrow></mrow><mo rspace="2.082em">+</mo></mrow><mo lspace="0em" rspace="0em">+</mo><mrow><mi>h</mi><mo>⁡</mo><mrow><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo></mrow></mrow></mrow><annotation-xml encoding="MathML-Content"><apply><plus></plus><apply><csymbol cd="latexml">limit-from</csymbol><apply><ci>𝑓</ci><ci>𝑥</ci></apply><plus></plus></apply><apply><ci>ℎ</ci><ci>𝑥</ci></apply></apply></annotation-xml></semantics></math>"#,
    ),
    (
      "p19.m1",
      r#"<math id="p19.m1" class="ltx_Math" alttext="f\vphantom{X}(x)" display="inline" intent=":literal"><semantics><mrow><mi>f</mi><mo>⁡</mo><mrow><mo stretchy="false">(</mo><mi>x</mi><mo stretchy="false">)</mo></mrow></mrow><annotation-xml encoding="MathML-Content"><apply><ci>𝑓</ci><ci>𝑥</ci></apply></annotation-xml></semantics></math>"#,
    ),
  ]);
  let xml = between_items_xml();
  assert_elements(&xml, "Math", "xml:id", &[
    (
      "p18.m1",
      r#"<Math mode="inline" tex="f(x)+\phantom{g(x)}+h(x)" text="limit-from@(f@(x), +) + h@(x)" xml:id="p18.m1"><XMath xml:id="p18.m1.3"><XMApp xml:id="p18.m1.3.1"><XMTok meaning="plus" role="ADDOP">+</XMTok><XMApp xml:id="p18.m1.3.1.2"><XMTok meaning="limit-from"/><XMApp xml:id="p18.m1.3.1.2.2"><XMTok font="italic" role="UNKNOWN">f</XMTok><XMDual xml:id="p18.m1.3.1.2.2.2"><XMRef idref="p18.m1.1" xml:id="p18.m1.3.1.2.2.2.1"/><XMWrap xml:id="p18.m1.3.1.2.2.2.2"><XMTok role="OPEN" stretchy="false">(</XMTok><XMTok font="italic" role="UNKNOWN" xml:id="p18.m1.1">x</XMTok><XMTok role="CLOSE" stretchy="false">)</XMTok></XMWrap></XMDual></XMApp><XMTok meaning="plus" role="ADDOP" rpadding="18.6pt">+</XMTok></XMApp><XMApp xml:id="p18.m1.3.1.3"><XMTok font="italic" role="UNKNOWN">h</XMTok><XMDual xml:id="p18.m1.3.1.3.2"><XMRef idref="p18.m1.2" xml:id="p18.m1.3.1.3.2.1"/><XMWrap xml:id="p18.m1.3.1.3.2.2"><XMTok role="OPEN" stretchy="false">(</XMTok><XMTok font="italic" role="UNKNOWN" xml:id="p18.m1.2">x</XMTok><XMTok role="CLOSE" stretchy="false">)</XMTok></XMWrap></XMDual></XMApp></XMApp></XMath></Math>"#,
    ),
    (
      "p20.m1",
      r#"<Math class="ltx_math_unparsed" mode="inline" tex="a\phantom{x}b\biggr]" xml:id="p20.m1"><XMath xml:id="p20.m1.1"><XMTok font="italic" role="UNKNOWN" rpadding="5.7pt">a</XMTok><XMTok font="italic" role="UNKNOWN">b</XMTok><XMTok fontsize="210%" role="CLOSE" stretchy="false">]</XMTok></XMath></Math>"#,
    ),
  ]);
  let spacing = [
    (
      "p21.m1",
      r"a\phantom{\quad}b",
      r#"<mrow><mi>a</mi><mo lspace="1.000em">⁢</mo><mi>b</mi></mrow>"#,
      "<apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply>",
      "a * b",
    ),
    (
      "p21.m2",
      r"a\hphantom{\;\;}b",
      r#"<mrow><mi>a</mi><mo lspace="0.560em">⁢</mo><mi>b</mi></mrow>"#,
      "<apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply>",
      "a * b",
    ),
    (
      "p21.m3",
      r"a\phantom{\,}b",
      r#"<mrow><mi>a</mi><mo lspace="0.170em">⁢</mo><mi>b</mi></mrow>"#,
      "<apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply>",
      "a * b",
    ),
    (
      "p21.m4",
      r"a\phantom{\quad}+b",
      r#"<mrow><mi>a</mi><mo lspace="1.222em">+</mo><mi>b</mi></mrow>"#,
      "<apply><plus></plus><ci>𝑎</ci><ci>𝑏</ci></apply>",
      "a + b",
    ),
    (
      "p21.m5",
      r"a+\phantom{\quad}b",
      r#"<mrow><mi>a</mi><mo rspace="1.222em">+</mo><mi>b</mi></mrow>"#,
      "<apply><plus></plus><ci>𝑎</ci><ci>𝑏</ci></apply>",
      "a + b",
    ),
    (
      "p22.m1",
      r"a\phantom{\hskip 10.00002pt}b",
      r#"<mrow><mi>a</mi><mo lspace="1.000em">⁢</mo><mi>b</mi></mrow>"#,
      "<apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply>",
      "a * b",
    ),
    (
      "p22.m2",
      r"a\phantom{~}b",
      r#"<mrow><mi>a</mi><mo lspace="0.330em">⁢</mo><mi>b</mi></mrow>"#,
      "<apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply>",
      "a * b",
    ),
    (
      "p22.m3",
      r"\sqrt{\phantom{\quad}x}",
      r#"<msqrt><mrow><mspace style="width:1em;" width="1em"></mspace><mi>x</mi></mrow></msqrt>"#,
      "<apply><root></root><ci>𝑥</ci></apply>",
      "square-root@(x)",
    ),
  ];
  for (id, tex, pmml, cmml, _) in spacing {
    assert_math(
      &html,
      id,
      tex,
      &format!(
        "<semantics>{pmml}<annotation-xml encoding=\"MathML-Content\">{cmml}</annotation-xml></semantics>"
      ),
    );
  }
  for (id, tex, _, _, text) in spacing {
    let math = format!(r#"<Math mode="inline" tex="{tex}" text="{text}" xml:id="{id}">"#);
    assert!(xml.contains(&math), "{math}\n{xml}");
  }
}

const BOX_WIDTH: &str = include_str!(
  "../../../tools/perfect_kernel/repros/math-phantom/phantom_width_is_its_box_spacing_included.tex"
);

/// Each `(id, alttext, semantics)` of `html` (`--cmml`) a whole inline `<math>` of that `<semantics>`.
fn assert_semantics(html: &str, expected: &[(&str, &str, &str)]) {
  for (id, alttext, semantics) in expected {
    assert_math(
      html,
      id,
      alttext,
      &format!("<semantics>{semantics}</semantics>"),
    );
  }
}

/// An empty group beside a phantom's operator is TeX's Ord (`phantom_empty_groups_as_ords`: an `absent` token, drawn as
/// the invisible operand), so the operator keeps the spacing TeX's box has, a relation its thick spaces: the alignment
/// idiom `&\phantom{{}={}} z` lines `z` up with the row above's `y`, whose `=` has the cell's `{}` before it (A). A lone
/// operator stays unspaced (`\phantom{=}`). Content and `text=` unchanged. Red (PHANTOMMID round 0): `{}={}` and `=`
/// alike, `<mphantom><mo lspace="0em" rspace="0em">=</mo></mphantom>`.
#[test]
fn phantom_of_an_operator_between_empty_groups_keeps_its_spacing() {
  let html = cmml_html_of(BOX_WIDTH, 0);
  let times = r#"<annotation-xml encoding="MathML-Content"><apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply></annotation-xml>"#;
  let ord = "<mphantom><mi>\u{2060}</mi></mphantom>";
  assert_semantics(&html, &[
    (
      "p1.m1",
      r"a\phantom{{}={}}b",
      &format!(
        "<mrow><mrow><mi>a</mi><mphantom><mrow>{ord}<mo>=</mo>{ord}</mrow></mphantom></mrow><mo>⁢</mo><mi>b</mi></mrow>{times}"
      ),
    ),
    (
      "p1.m2",
      r"a\phantom{{}+{}}b",
      &format!(
        "<mrow><mrow><mi>a</mi><mphantom><mrow>{ord}<mo>+</mo>{ord}</mrow></mphantom></mrow><mo>⁢</mo><mi>b</mi></mrow>{times}"
      ),
    ),
    (
      "p1.m3",
      r"a\phantom{=}b",
      &format!(
        r#"<mrow><mrow><mi>a</mi><mphantom><mo lspace="0em" rspace="0em">=</mo></mphantom></mrow><mo>⁢</mo><mi>b</mi></mrow>{times}"#
      ),
    ),
    (
      "p1.m4",
      r"a\hphantom{{}={}}b",
      &format!(
        r#"<mrow><mrow><mi>a</mi><mpadded style="height:0pt;vertical-align:-0pt;" depth="0pt" height="0pt"><mphantom><mrow>{ord}<mo>=</mo>{ord}</mrow></mphantom></mpadded></mrow><mo>⁢</mo><mi>b</mi></mrow>{times}"#
      ),
    ),
    (
      "S0.Ex1.m2",
      r"\displaystyle=y",
      &format!(
        r#"<mrow>{ord}<mo>=</mo><mi>y</mi></mrow><annotation-xml encoding="MathML-Content"><apply><eq></eq><csymbol cd="latexml">absent</csymbol><ci>𝑦</ci></apply></annotation-xml>"#
      ),
    ),
    (
      "S0.Ex2.m1",
      r"\displaystyle\phantom{{}={}}z",
      &format!(
        r#"<mrow><mphantom><mrow>{ord}<mo>=</mo>{ord}</mrow></mphantom><mi>z</mi></mrow><annotation-xml encoding="MathML-Content"><ci>𝑧</ci></annotation-xml>"#
      ),
    ),
  ]);
  let (log, xml) = convert_with(BOX_WIDTH, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_elements(&xml, "Math", "xml:id", &[(
    "p1.m1",
    r#"<Math mode="inline" tex="a\phantom{{}={}}b" text="a * b" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMArg xml:id="p1.m1.1.1.2"><XMTok font="italic" role="UNKNOWN">a</XMTok><XMHint depth="0.0pt" height="3.7pt" name="phantom" width="13.3pt" xml:id="p1.m1.1.1.2.2"><XMArg xml:id="p1.m1.1.1.2.2.1"><XMTok meaning="absent"/><XMTok meaning="equals" role="RELOP">=</XMTok><XMTok meaning="absent"/></XMArg></XMHint></XMArg><XMTok font="italic" role="UNKNOWN">b</XMTok></XMApp></XMath></Math>"#,
  )]);
}

/// A phantom whose items carry spacing takes TeX's width of its box (`phantom_spacing_as_width`: `<mpadded width>`
/// from the hint's width): a thin space inside (B, 10.29pt), a phantom inside folded into its neighbour's padding
/// (13.82pt), a negative space (4.05pt), a trailing thin space (12.94pt). Content unchanged. Red (PHANTOMMID round 0):
/// `<mphantom><mrow><mi>b</mi><mi>c</mi></mrow></mphantom>`, the spacing lost.
#[test]
fn phantom_with_spacing_inside_takes_its_tex_width() {
  let html = cmml_html_of(BOX_WIDTH, 0);
  let content = |a: &str, b: &str| {
    format!(
      r#"<annotation-xml encoding="MathML-Content"><apply><times></times><ci>{a}</ci><ci>{b}</ci></apply></annotation-xml>"#
    )
  };
  let row = |width: &str, inner: &str, last: &str| {
    format!(
      r#"<mrow><mrow><mi>a</mi><mpadded style="width:{width};" width="{width}"><mphantom>{inner}</mphantom></mpadded></mrow><mo>⁢</mo><mi>{last}</mi></mrow>"#
    )
  };
  assert_semantics(&html, &[
    (
      "p2.m1",
      r"a\phantom{b\,c}d",
      &(row("1.030em", "<mrow><mi>b</mi><mi>c</mi></mrow>", "d") + content("𝑎", "𝑑").as_str()),
    ),
    (
      "p2.m2",
      r"a\phantom{b\phantom{c}d}e",
      &(row("1.380em", "<mrow><mi>b</mi><mi>d</mi></mrow>", "e") + content("𝑎", "𝑒").as_str()),
    ),
    (
      "p2.m3",
      r"a\phantom{x\!}b",
      &(row("0.400em", "<mi>x</mi>", "b") + content("𝑎", "𝑏").as_str()),
    ),
    (
      "p2.m4",
      r"a\phantom{\mathrm{d}x\,}b",
      &(row(
        "1.290em",
        r#"<mrow><mi mathvariant="normal">d</mi><mi>x</mi></mrow>"#,
        "b",
      ) + content("𝑎", "𝑏").as_str()),
    ),
  ]);
}

/// A phantom's lone operator under `<mstyle>` (`\displaystyle`, which every alignment cell starts with) is still an
/// embellished operator (MathML Core §3.2.4), unspaced as a bare one (`is_phantom_operator`): inline (C), in an `align*`
/// cell's fence and between items, an `eqnarray*` cell's `\sum`. Content unchanged. Red (PHANTOMMID round 0):
/// `<mstyle displaystyle="true"><mo>∫</mo></mstyle>`, the integral's spacing around the strut.
#[test]
fn phantom_of_a_styled_operator_is_unspaced() {
  let html = cmml_html_of(BOX_WIDTH, 0);
  let int = r#"<mpadded style="width:0pt;" width="0pt"><mphantom><mstyle displaystyle="true"><mo lspace="0em" rspace="0em">∫</mo></mstyle></mphantom></mpadded>"#;
  let ord = "<mphantom><mi>\u{2060}</mi></mphantom>";
  assert_semantics(&html, &[
    (
      "p3.m1",
      r"a\vphantom{\displaystyle\int}b",
      &format!(
        r#"<mrow><mrow><mi>a</mi>{int}</mrow><mo>⁢</mo><mi>b</mi></mrow><annotation-xml encoding="MathML-Content"><apply><times></times><ci>𝑎</ci><ci>𝑏</ci></apply></annotation-xml>"#
      ),
    ),
    (
      "S0.Ex3.m2",
      r"\displaystyle=\left(\vphantom{\int}y\right)",
      &format!(
        r#"<mrow>{ord}<mo>=</mo><mrow><mo>(</mo>{int}<mi>y</mi><mo>)</mo></mrow></mrow><annotation-xml encoding="MathML-Content"><apply><eq></eq><csymbol cd="latexml">absent</csymbol><ci>𝑦</ci></apply></annotation-xml>"#
      ),
    ),
    (
      "S0.Ex4.m2",
      r"\displaystyle=u\vphantom{\int}v",
      &format!(
        r#"<mrow>{ord}<mo>=</mo><mrow><mrow><mi>u</mi>{int}</mrow><mo>⁢</mo><mi>v</mi></mrow></mrow><annotation-xml encoding="MathML-Content"><apply><eq></eq><csymbol cd="latexml">absent</csymbol><apply><times></times><ci>𝑢</ci><ci>𝑣</ci></apply></apply></annotation-xml>"#
      ),
    ),
    (
      "S0.Ex5.m1",
      r"\displaystyle s\vphantom{\sum}t",
      r#"<mrow><mrow><mi>s</mi><mpadded style="width:0pt;" width="0pt"><mphantom><mstyle displaystyle="true"><mo lspace="0em" movablelimits="false" rspace="0em">∑</mo></mstyle></mphantom></mpadded></mrow><mo>⁢</mo><mi>t</mi></mrow><annotation-xml encoding="MathML-Content"><apply><times></times><ci>𝑠</ci><ci>𝑡</ci></apply></annotation-xml>"#,
    ),
  ]);
}

/// A phantom's sized delimiter (`\Bigl(`, `\big(`: `minsize`/`maxsize`) keeps its size, but follows U+2060 in an
/// `<mrow>`, so the phantom is no embellished stretchy operator, which a row's fences leave out of the height they grow
/// to (MathML Core §3.3.1.2): `\left(\vphantom{\Bigl(}x\right)`'s fences grow (D). Red (PHANTOMMID round 0): a bare
/// `<mo maxsize="1.600em">(</mo>` in the phantom, the fences x's height.
#[test]
fn phantom_of_a_sized_delimiter_lets_the_fences_grow() {
  let html = cmml_html_of(BOX_WIDTH, 0);
  let fenced = |size: &str| {
    format!(
      r#"<mrow><mo>(</mo><mpadded style="width:0pt;" width="0pt"><mphantom><mrow><mi>{}</mi><mo lspace="0em" maxsize="{size}" minsize="{size}" rspace="0em">(</mo></mrow></mphantom></mpadded><mi>x</mi><mo>)</mo></mrow><annotation-xml encoding="MathML-Content"><ci>𝑥</ci></annotation-xml>"#,
      '\u{2060}'
    )
  };
  assert_semantics(&html, &[
    (
      "p4.m1",
      r"\left(\vphantom{\Bigl(}x\right)",
      &fenced("1.600em"),
    ),
    (
      "p4.m2",
      r"\left(\vphantom{\big(}x\right)",
      &fenced("1.200em"),
    ),
  ]);
}

const BOXED_SCRIPT: &str = include_str!(
  "../../../tools/perfect_kernel/repros/math-phantom/phantom_beside_a_boxed_script_keeps_its_ids.tex"
);

/// A box of a phantom and a script on an empty base (`\hbox{$\phantom{|}{}^{F}$}X`): an XMWrap whose item its list's
/// grammar takes apart gets no XMDual, its phantoms join the list beside the item (`parse_single`, PHANTOMIDS). Every
/// formula reads as v0.8.0 (D and E unparsed there too), every idref names a node, and each phantom is drawn where it
/// stood: leading (A-C, G), trailing (F), in a script (I); J, an application's slot, keeps the dual. Distinct from
/// `wrapped_item_beside_a_phantom_keeps_its_role`: a script, not an atom. Red (main 9386004dca0): A-I unparsed
/// (`FLOATSUPERSCRIPT:|F`), A's and H's XMRef dangling (`Warning:expected:node`, post `Error:expected:id`). Witnesses
/// math9909071, math0210427, 1712.06512, 1712.07932, 1903.09742, 1905.11733, 2208.10383, 2310.04690.
#[test]
fn phantom_beside_a_boxed_script_keeps_its_ids() {
  let (log, xml) = convert_with(BOXED_SCRIPT, Some("ar5iv.sty"));
  assert_eq!(
    (
      error_count(&log),
      warning_count(&log),
      log.matches("Warning:unparsed_math:").count()
    ),
    (0, 2, 2),
    "{log}"
  );
  let doc = roxmltree::Document::parse(&xml).expect("well-formed XML");
  const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";
  let ids: std::collections::HashSet<&str> = doc
    .descendants()
    .filter_map(|node| node.attribute((XML_NS, "id")))
    .collect();
  let dangling: Vec<&str> = doc
    .descendants()
    .filter_map(|node| node.attribute("idref"))
    .filter(|idref| !ids.contains(idref))
    .collect();
  assert_eq!(dangling, Vec::<&str>::new(), "{xml}");
  let readings: Vec<(&str, Option<&str>)> = doc
    .descendants()
    .filter(|node| node.has_tag_name("Math"))
    .map(|math| {
      (
        math.attribute((XML_NS, "id")).unwrap_or(""),
        math.attribute("text"),
      )
    })
    .collect();
  assert_eq!(readings, [
    (
      "p1.m1",
      Some("^ F X assign Bbbk@(h) tensor-product _ (Bbbk@(delimited-[]@(delimited-[]@(h)))) X")
    ),
    ("p2.m1", Some("^ F X = 1")),
    ("p3.m1", Some("(^ v (product _ (i = 1)) ^ k)@(a _ i) = b")),
    ("p4.m1", None),
    ("p5.m1", None),
    ("p6.m1", Some("^ F X = 1")),
    ("p7.m1", Some("^ F X + ^ G Y = 1")),
    ("p8.m1", Some("absent subset-of-or-equals ^ F H")),
    ("p9.m1", Some("Y ^ ^ F X = 1")),
    ("p10.m1", Some("^F@(=)")),
  ]);
  let html = cmml_html_of(BOXED_SCRIPT, 2);
  // H's one is its absent operand's (`<mphantom><mi>⁠</mi></mphantom>`, as v0.8.0); its phantom stays ⊆'s padding.
  let phantoms: Vec<(String, usize)> = (1..=10)
    .map(|n| {
      let id = format!("p{n}.m1");
      let start = html
        .find(&format!("<math id=\"{id}\""))
        .expect("the formula");
      let end = start + html[start..].find("</math>").expect("its end");
      let count = html[start..end].matches("<mphantom").count();
      (id, count)
    })
    .collect();
  let expected: Vec<(String, usize)> = [1, 1, 1, 0, 0, 1, 1, 1, 1, 1]
    .iter()
    .enumerate()
    .map(|(n, count)| (format!("p{}.m1", n + 1), *count))
    .collect();
  assert_eq!(phantoms, expected);
  for (id, alttext, body) in [
    (
      "p6.m1",
      r"\hbox{${}^{F}\phantom{x}$}X=1",
      "<mrow><mmultiscripts><mrow><mphantom><mi>x</mi></mphantom><mi>X</mi></mrow><mprescripts></mprescripts><mrow>\
       </mrow><mi>F</mi></mmultiscripts><mo>=</mo><mn>1</mn></mrow><annotation-xml encoding=\"MathML-Content\"><apply>\
       <eq></eq><apply><csymbol cd=\"ambiguous\">superscript</csymbol><ci>𝑋</ci><ci>𝐹</ci></apply><cn type=\"integer\">\
       1</cn></apply></annotation-xml>",
    ),
    (
      "p9.m1",
      r"Y^{\hbox{$\phantom{x}{}^{F}$}X}=1",
      "<mrow><msup><mi>Y</mi><mrow><mphantom mathsize=\"1.429em\"><mi>x</mi></mphantom><mmultiscripts><mi>X</mi><mprescripts></mprescripts>\
       <mrow></mrow><mi mathsize=\"1.000em\" scriptlevel=\"+0\">F</mi></mmultiscripts></mrow></msup><mo>=</mo><mn>1</mn></mrow>\
       <annotation-xml encoding=\"MathML-Content\"><apply><eq></eq><apply><csymbol cd=\"ambiguous\">superscript</csymbol>\
       <ci>𝑌</ci><apply><csymbol cd=\"ambiguous\">superscript</csymbol><ci>𝑋</ci><ci>𝐹</ci></apply></apply><cn \
       type=\"integer\">1</cn></apply></annotation-xml>",
    ),
    (
      "p10.m1",
      r"\underset{\hbox{$\phantom{x}{}^{F}$}}{=}",
      "<munder accentunder=\"true\"><mo>=</mo><mrow>\
       <mphantom><mi>x</mi></mphantom><msup><mrow></mrow><mi>F</mi></msup></mrow></munder><annotation-xml encoding=\"MathML-Content\"><apply>\
       <apply><ci>𝐹</ci></apply><eq></eq></apply></annotation-xml>",
    ),
  ] {
    assert_math(
      &html,
      id,
      alttext,
      &format!("<semantics>{body}</semantics>"),
    );
  }
}
