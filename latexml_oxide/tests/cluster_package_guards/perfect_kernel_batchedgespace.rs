//! Red/green guards for batch EDGESPACE: a space at the edge of a math list (a formula, a cell, a script, a slot, what a
//! bar covers) is an `<mspace>` beside the list, and one beside a repeated operator is set once (KNOWN_PERL_ERRORS #1684).
//! Each guard converts a `math-mathml` repro (pdflatex: 0 errors) to HTML and compares every formula's whole MathML, in
//! order, with `~N~` for an `<mspace>` of `N`em and `∅` for the absent operand's placeholder.
use latexml::util::test::{normalize_markup, xml_elements};

use super::perfect_kernel_batchphantom::html_with_warnings;

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/math-mathml/",
      $name,
      ".tex"
    ))
  };
}

/// Asserts the formulas of `source`, converted with `warnings` warnings, by their bodies.
#[track_caller]
fn assert_formulas(source: &str, warnings: usize, expected: &[&str]) {
  let html = html_with_warnings(source, warnings);
  let space =
    regex::Regex::new(r#"<mspace style="width:[0-9.]+em;" width="([0-9.]+\.[0-9]+)em"></mspace>"#)
      .expect("a pattern");
  let found: Vec<String> = xml_elements(&html, "math", &[])
    .iter()
    .map(|math| {
      let math = normalize_markup(math);
      let body = &math[math.find('>').expect("a tag") + 1..math.len() - "</math>".len()];
      space
        .replace_all(body, "~$1~")
        .replace("<mphantom><mi>\u{2060}</mi></mphantom>", "∅")
    })
    .collect();
  assert_eq!(found, expected, "{html}");
}

/// A formula's first and last item: before a unit or a word, a lone operator, a whole script, a sign (which would turn
/// infix after an `<mspace>` in its own row), a formula in a box of a formula, a display, one that does not parse. Red
/// (MAIN1607): no `~…~` anywhere, `<mo>−</mo>` without `rspace`.
#[test]
fn space_at_the_edge_of_a_formula_is_set_beside_it() {
  assert_formulas(repro!("space_at_the_edge_of_a_formula"), 1, &[
    "<mrow><mrow>∅<mo>≤</mo><mn>700</mn></mrow>~0.170~</mrow>",
    "<mrow><mn>5</mn>~0.330~</mrow>",
    "<mrow>~0.330~<mi>x</mi></mrow>",
    "<mrow><mi>x</mi>~0.330~</mrow>",
    "<mrow>~0.330~<mo>=</mo>~0.330~</mrow>",
    r#"<mrow>~0.170~<mrow><mo lspace="0em">∫</mo><mi>f</mi></mrow>~0.170~</mrow>"#,
    "<mrow>~0.170~<msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup>~0.170~</mrow>",
    "<mrow>~0.330~<mmultiscripts><mi>X</mi><mprescripts></mprescripts><mrow></mrow><mi>A</mi></mmultiscripts></mrow>",
    "<mrow>~1.000~<mrow><mo>−</mo><mn>1</mn></mrow></mrow>",
    r#"<mrow><mo rspace="0.170em">−</mo><mi>x</mi></mrow>"#,
    "<mrow>~0.170~<mrow><mi>x</mi><mo>\u{2062}</mo><mi>y</mi></mrow></mrow>",
    r#"<mrow><mrow><mi>x</mi><mo rspace="0em">,</mo></mrow>~4.000~</mrow>"#,
    concat!(
      r#"<mrow>~0.330~<mrow><mi mathvariant="normal">Γ</mi><mo rspace="0em">⊢</mo><mo>;</mo><mo>;</mo>"#,
      r#"<mo lspace="0em" rspace="0em">⊢</mo></mrow>~0.330~</mrow>"#
    ),
  ]);
}

/// A slot (a script, a fraction's, a root's index) becomes one `<mrow>`, a cell and a radicand take the `<mspace>` beside
/// the one `<mrow>` their items stand in, several items too. Red (MAIN1607): no `~…~` anywhere.
#[test]
fn space_at_the_edge_of_a_slot_keeps_its_arity() {
  assert_formulas(repro!("space_at_the_edge_of_a_slot"), 0, &[
    concat!(
      r#"<msubsup><mi mathvariant="normal">Γ</mi><mrow>~0.340~<mrow><mi>μ</mi><mo>⁢</mo><mi>σ</mi></mrow></mrow>"#,
      "<mi>λ</mi></msubsup>"
    ),
    "<msub><mi>T</mi><mrow>~0.330~<mi>i</mi></mrow></msub>",
    "<msup><mi>x</mi><mrow><mi>a</mi>~0.170~</mrow></msup>",
    "<msup><mi>e</mi><mrow>~0.170~<mrow><mo>−</mo><mi>x</mi></mrow></mrow></msup>",
    "<mfrac><mrow>~0.170~<mi>K</mi>~0.330~</mrow><mrow>~0.170~<mi>b</mi></mrow></mfrac>",
    "<msqrt>~0.170~<mrow><mo>−</mo><mi>a</mi></mrow>~0.170~</msqrt>",
    "<mroot><mi>a</mi><mrow><mi>n</mi>~0.170~</mrow></mroot>",
    concat!(
      r#"<mrow><mo>{</mo><mtable columnspacing="5pt"><mtr><mtd class="ltx_align_left" columnalign="left"><mrow>"#,
      r#"<mn>0</mn><mo>,</mo></mrow></mtd><mtd class="ltx_align_left" columnalign="left">~1.000~<mrow><mi>x</mi>"#,
      r#"<mo>&gt;</mo><mn>0</mn></mrow></mtd></mtr><mtr><mtd class="ltx_align_left" columnalign="left"><mrow>"#,
      r#"<mn>1</mn><mo>,</mo></mrow></mtd><mtd class="ltx_align_left" columnalign="left">~1.000~<mtext>else</mtext>"#,
      "</mtd></mtr></mtable></mrow>"
    ),
    concat!(
      r#"<mtable columnspacing="5pt"><mtr><mtd><mi>a</mi>~0.280~</mtd><mtd>~0.330~<mi>b</mi></mtd></mtr>"#,
      "<mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable>"
    ),
    concat!(
      r#"<mrow><msub><mo>∑</mo><mtable class="ltx_scriptstyle_array"><mtr><mtd>~0.330~<mi>i</mi>~0.330~</mtd></mtr>"#,
      "<mtr><mtd><mi>j</mi></mtd></mtr></mtable></msub><mi>x</mi></mrow>"
    ),
    concat!(
      r#"<mtable><mtr><mtd>~0.330~<mrow><mo lspace="0em" rspace="0em">−</mo><mi mathvariant="normal">Γ</mi>"#,
      r#"<mo rspace="0em">⊢</mo><mo>;</mo><mo>;</mo><mo lspace="0em" rspace="0em">⊢</mo></mrow>~0.330~</mtd></mtr></mtable>"#
    ),
  ]);
}

/// TeX boxes what an accent, a bar or a brace covers: its space is under the mark, the one beside the mark outside, and an
/// operator beside the mark has only the latter. Red (MAIN1607): no `~…~`, `x\,\overline{\,b\,}\,y` 0.340em each side.
#[test]
fn space_under_a_bar_is_under_it() {
  assert_formulas(repro!("space_under_a_bar_or_an_accent"), 0, &[
    r#"<mover accent="true"><mrow>~0.170~<mi>a</mi>~0.170~</mrow><mo stretchy="true">¯</mo></mover>"#,
    r#"<mrow>~0.170~<mover accent="true"><mi>a</mi><mo stretchy="true">¯</mo></mover>~0.170~</mrow>"#,
    concat!(
      r#"<munder><munder accentunder="true"><mrow>~0.170~<mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow>~0.170~</mrow>"#,
      r#"<mo stretchy="true">⏟</mo></munder><mi>c</mi></munder>"#
    ),
    concat!(
      r#"<mover accent="true"><mover accent="true"><mrow>~0.170~<mi>a</mi></mrow><mo>¯</mo></mover>"#,
      "<mo>^</mo></mover>"
    ),
    concat!(
      "<mrow><mi>x</mi><mo lspace=\"0.170em\">\u{2062}</mo>",
      r#"<mover accent="true"><mrow>~0.170~<mi>b</mi>~0.170~</mrow><mo stretchy="true">¯</mo></mover>"#,
      "<mo lspace=\"0.170em\">\u{2062}</mo><mi>y</mi></mrow>"
    ),
  ]);
}

/// One token stands for every operator of a sum: its space is set beside the first, and one after an operator the sum
/// absorbed beside that (before a pre-script or a differential's `d`, made anew, too). Red (MAIN1607): every `+` of the
/// first two formulas with the space, none in `a+b+\,c`; `a\;+\;b\;+\;c` was right, by the copies.
#[test]
fn space_beside_a_repeated_operator_is_set_once() {
  let prescripted = |base: &str| {
    format!(
      "<mmultiscripts><mi>{base}</mi><mprescripts></mprescripts><mrow></mrow><mn>3</mn></mmultiscripts>"
    )
  };
  let wedge = r#"<mo lspace="0.502em" rspace="0.502em">∧</mo>"#;
  assert_formulas(repro!("space_beside_a_repeated_operator"), 0, &[
    r#"<mrow><mi>a</mi><mo rspace="0.392em">+</mo><mi>b</mi><mo>+</mo><mi>c</mi><mo>+</mo><mi>d</mi></mrow>"#,
    concat!(
      r#"<mtable columnspacing="0pt"><mtr><mtd class="ltx_align_right" columnalign="right"><mi>a</mi></mtd>"#,
      r#"<mtd class="ltx_align_left" columnalign="left"><mrow>∅<mo>=</mo><mi>b</mi></mrow></mtd></mtr><mtr><mtd></mtd>"#,
      r#"<mtd class="ltx_align_left" columnalign="left"><mrow>∅<mo lspace="2.222em">+</mo><mi>c</mi><mo>+</mo>"#,
      "<mi>d</mi><mo>+</mo><mi>e</mi></mrow></mtd></mtr></mtable>"
    ),
    concat!(
      r#"<mrow><mi>a</mi><mo lspace="0.502em" rspace="0.502em">+</mo><mi>b</mi>"#,
      r#"<mo lspace="0.502em" rspace="0.502em">+</mo><mi>c</mi></mrow>"#
    ),
    r#"<mrow><mi>a</mi><mo>+</mo><mi>b</mi><mo rspace="0.392em">+</mo><mi>c</mi></mrow>"#,
    &format!(
      "<mrow><mi>a</mi>{wedge}{}{wedge}{}</mrow>",
      prescripted("b"),
      prescripted("c")
    ),
    concat!(
      r#"<mrow><mi>a</mi><mo lspace="0.392em" rspace="0.114em">∧</mo><mrow><mo rspace="0em">𝑑</mo><mi>x</mi></mrow>"#,
      r#"<mo lspace="0.392em" rspace="0.114em">∧</mo><mrow><mo rspace="0em">𝑑</mo><mi>y</mi></mrow></mrow>"#
    ),
  ]);
}

/// The space inside a repeated operator's own `\mathbin{…}` stands on both sides of each: positive, negative, in a script and
/// nested, in an operator of several symbols; the sign that ends a shifted box keeps its space for the `\mathrel` around it.
/// Green on MAIN1607, whose copies drew it; red (EDGESPACE's first round): `lspace="0.222em"` from the second on, (its
/// third): the second `[⟂]` and `++` without theirs, `=` in the box with `rspace="0em"`.
#[test]
fn space_inside_a_repeated_operator_is_on_both_its_sides() {
  let row = |items: [&str; 4], operator: &str, space: &str, tag: &str| {
    let operator = format!(r#"<mo lspace="{space}em" rspace="{space}em">{operator}</mo>"#);
    let items = items.map(|item| format!("<{tag}>{item}</{tag}>"));
    format!("<mrow>{}</mrow>", items.join(&operator))
  };
  let between = |items: [&str; 3], operator: &str| {
    let items = items.map(|item| format!("<mi>{item}</mi>"));
    format!("<mrow>{}</mrow>", items.join(operator))
  };
  let letters = ["a", "b", "c", "d"];
  let circles = row(letters, "∘", "0.502", "mi");
  assert_formulas(repro!("space_inside_a_repeated_operator"), 0, &[
    &circles,
    &row(letters, "⋅", "0.052", "mi"),
    &row(["2", "3", "4", "5"], "×", "0.392", "mn"),
    &format!("<msup><mi>x</mi>{circles}</msup>"),
    concat!(
      r#"<mrow><mrow><mo stretchy="false">(</mo><mrow><mi>a</mi><mo lspace="0.502em" rspace="0.502em">∘</mo><mi>b</mi>"#,
      r#"<mo lspace="0.502em" rspace="0.502em">∘</mo><mi>c</mi></mrow><mo rspace="0.335em" stretchy="false">)</mo></mrow>"#,
      r#"<mo rspace="0.502em">∘</mo><mi>d</mi></mrow>"#
    ),
    &between(
      ["R", "S", "T"],
      concat!(
        r#"<mrow><mo lspace="0.280em" stretchy="false">[</mo><mo lspace="0em" rspace="0em">⟂</mo>"#,
        r#"<mo rspace="0.280em" stretchy="false">]</mo></mrow>"#
      ),
    ),
    &between(
      ["a", "b", "c"],
      concat!(
        "<mrow><mo lspace=\"0.502em\">+</mo><mo lspace=\"0.052em\">\u{2063}</mo>",
        r#"<mo lspace="0em" rspace="0.280em">+</mo></mrow>"#
      ),
    ),
    r#"<mrow><mi>a</mi><mpadded voffset="1.0pt"><mi>x</mi><mo>=</mo>∅</mpadded><mi>b</mi></mrow>"#,
  ]);
}

/// TeX spaces two noads of one list, so an operator has no space of its own towards the end of its list: before an absent
/// operand, and beside an edge space in a cell, a slot, under a bar. An empty box is an operand, the `{}` before `&=b` too;
/// a formula that is one operator keeps its spaces, and a style change ends no list. Red (MAIN1607): no `rspace="0em"`, no `~…~`.
#[test]
fn operator_at_the_end_of_its_list_has_no_space_of_its_own() {
  let cells = |left: &str, right: &str| {
    format!(
      r#"<mtr><mtd class="ltx_align_right" columnalign="right"><mrow><mi>R</mi>{left}</mrow></mtd><mtd class="ltx_align_left" columnalign="left">{right}</mtd></mtr>"#
    )
  };
  let lone = r#"<mo lspace="0em" rspace="0em">+</mo>"#;
  assert_formulas(repro!("space_beside_an_operator_at_the_end"), 0, &[
    &format!(
      r#"<mtable columnspacing="0pt">{}{}{}<mtr><mtd></mtd><mtd class="ltx_align_left" columnalign="left"><mrow>∅<mo>=</mo><mi>b</mi></mrow></mtd></mtr></mtable>"#,
      cells(r#"<mo rspace="0em">=</mo>∅"#, "~0.280~<mi>x</mi>"),
      cells(r#"<mo rspace="0em">=</mo>~0.280~∅"#, "<mi>x</mi>"),
      cells(r#"<mo rspace="0em">=</mo>∅"#, "<mi>x</mi>"),
    ),
    concat!(
      r#"<mrow><mo stretchy="false">(</mo><mrow><mi>a</mi><mo rspace="0em">=</mo>∅</mrow>"#,
      r#"<mo stretchy="false">)</mo></mrow>"#
    ),
    r#"<mtable><mtr><mtd>~0.280~<mo lspace="0em" rspace="0em">=</mo>~0.280~</mtd></mtr></mtable>"#,
    concat!(
      r#"<mtable><mtr><mtd>~0.280~<mover><mo lspace="0em" rspace="0em">=</mo><mi>x</mi></mover></mtd></mtr>"#,
      "</mtable>"
    ),
    concat!(
      r#"<mtable><mtr><mtd>~1.000~<mrow><mo lspace="0em" rspace="0em" stretchy="false">→</mo>"#,
      r#"<mspace style="width:1em;" width="1em"></mspace></mrow></mtd></mtr></mtable>"#
    ),
    &format!("<mfrac><mrow>~0.170~{lone}~0.170~</mrow><mi>b</mi></mfrac>"),
    &format!("<msqrt>~0.170~{lone}~0.170~</msqrt>"),
    &format!(
      r#"<mover accent="true"><mrow>~0.170~{lone}~0.170~</mrow><mo stretchy="true">¯</mo></mover>"#
    ),
    r#"<mrow><mrow><mi>x</mi><mo rspace="0em">,</mo></mrow>~0.330~</mrow>"#,
    "<mrow>~0.330~<mo>=</mo>~0.330~</mrow>",
    "<mrow><mi>R</mi><mo>=</mo>∅</mrow>",
    concat!(
      r#"<mrow><mstyle displaystyle="true">~0.330~<munder><mo movablelimits="false">∑</mo><mi>a</mi></munder></mstyle>"#,
      "<mi>c</mi></mrow>"
    ),
  ]);
}

/// The space that ends a right-aligned cell of amsmath's is content, as the one that begins a cell; an `@{…}`'s is the column gap
/// (row ARRAYCELLEND). Red (MAIN1607): no `~…~`.
#[test]
fn space_that_ends_a_right_aligned_cell_is_set() {
  let right = r#"<mtd class="ltx_align_right" columnalign="right">"#;
  let left = r#"<mtd class="ltx_align_left" columnalign="left">"#;
  assert_formulas(repro!("space_at_the_end_of_a_right_aligned_cell"), 0, &[
    &format!(
      r#"<mtable columnspacing="0pt"><mtr>{right}<mi>x</mi>~0.280~</mtd>{left}<mrow>∅<mo>=</mo><mi>y</mi></mrow></mtd></mtr></mtable>"#
    ),
    &format!(
      r#"<mtable columnspacing="0pt"><mtr>{right}<mrow><mi>x</mi><mo lspace="0em" rspace="0em">+</mo></mrow>~0.170~</mtd>{left}<mi>y</mi></mtd></mtr></mtable>"#
    ),
    &format!(
      r#"<mtable columnspacing="5pt"><mtr>{right}<mi>x</mi></mtd>{left}<mi>y</mi></mtd></mtr></mtable>"#
    ),
    &format!(
      r#"<mtable columnspacing="0pt" displaystyle="true"><mtr>{right}<mi>x</mi>~0.330~</mtd>{left}<mrow>∅<mo>=</mo><mi>y</mi></mrow></mtd></mtr></mtable>"#
    ),
  ]);
}

/// What a bar, a brace, an accent or an `\operatorname` holds is walked as the list it is: its space and its sign's stay there.
/// `\overset` and a wrapper with a class of its own keep that class's space, which an embellished `<mo>` draws; an accent has
/// none. Red (this batch's second round): `<mo lspace="0.558em">` beside the bar, `lspace="0em"` on `\overset`'s sign.
#[test]
fn nucleus_is_a_list_of_its_own() {
  let after = |nucleus: &str| format!("<mrow>{nucleus}<mo>\u{2062}</mo><mi>b</mi></mrow>");
  let ended = |item: &str, sign: &str| {
    format!(r#"<mrow><mi{item}>a</mi><mo rspace="0em">{sign}</mo>~0.280~∅</mrow>"#)
  };
  let marked = |tag: &str, under: &str, nucleus: &str, mark: &str| {
    after(&format!(
      r#"<mi>a</mi><mo>⁢</mo><{tag} accent{under}="true"><mrow>{nucleus}</mrow>{mark}</{tag}>"#
    ))
  };
  let small = |mark: &str| format!(r#"<mo mathsize="0.700em" scriptlevel="+0">{mark}</mo>"#);
  let bar = r#"<mo stretchy="true">¯</mo>"#;
  assert_formulas(repro!("a_nucleus_is_a_list_of_its_own"), 0, &[
    &after(&format!(
      r#"<mover accent="true">{}{bar}</mover>"#,
      ended("", "=")
    )),
    &after(&format!(
      r#"<munder><munder accentunder="true">{}<mo stretchy="true">⏟</mo></munder><mi>x</mi></munder>"#,
      ended("", "≤")
    )),
    &format!(
      r#"<mrow><mover accent="true">{}<mo>~</mo></mover><mo lspace="0.170em">⁢</mo><mi>b</mi></mrow>"#,
      ended("", "=")
    ),
    &format!(
      "<mrow>{}<mo lspace=\"0.167em\">\u{2061}</mo><mi>b</mi></mrow>",
      ended(r#" mathvariant="normal""#, "=")
    ),
    &marked("mover", "", "~0.280~<mo>=</mo>~0.280~", &small("𝑥")),
    &marked(
      "mover",
      "",
      r#"~0.170~<mo stretchy="false">→</mo>~0.170~"#,
      &small("∼"),
    ),
    &marked("munder", "under", "<mo>=</mo>~0.280~", &small("𝑛")),
    r#"<mrow><mi>a</mi><mover accent="true"><mrow>~0.170~<mo>=</mo>~0.170~</mrow><mo>˙</mo></mover><mi>b</mi></mrow>"#,
    &format!(
      r#"<mrow><mi>a</mi><munder accentunder="true"><mrow>~0.170~<mo>+</mo>~0.170~</mrow>{bar}</munder><mi>b</mi></mrow>"#
    ),
    &marked(
      "mover",
      "",
      r#"~0.280~<mo lspace="0em" rspace="0em">+</mo>~0.280~"#,
      bar,
    ),
    &marked(
      "mover",
      "",
      r#"~0.170~<mo lspace="0em" rspace="0em">+</mo>~0.170~"#,
      "<mo>~</mo>",
    ),
    &marked(
      "munder",
      "under",
      r#"<mo lspace="0em" rspace="0em">=</mo>~0.280~"#,
      bar,
    ),
    &marked(
      "mover",
      "",
      r#"~0.280~<mo lspace="0em">=</mo>~0.280~"#,
      &small("𝑥"),
    )
    .replace("<mi>a</mi><mo>⁢</mo>", ""),
    // (the class on a dual, red in this batch's third round: both without their spaces)
    &format!(
      concat!(
        "<mrow><mi>a</mi><mo lspace=\"0.278em\">\u{2062}</mo><mover accent=\"true\">",
        r#"<mrow><mo lspace="0em" rspace="0em">=</mo><mspace style="width:1em;" width="1em"></mspace></mrow>{}</mover>"#,
        "<mo lspace=\"0.278em\">\u{2062}</mo><mi>b</mi></mrow>"
      ),
      small("𝑥")
    ),
    concat!(
      r#"<mrow><msub><munder accentunder="true"><mi>lim</mi><mo>→</mo></munder><mi>n</mi></msub>"#,
      "<mo lspace=\"0.167em\">\u{2061}</mo><mi>X</mi></mrow>"
    ),
    &marked(
      "mover",
      "",
      &format!(
        concat!(
          r#"<mover accent="true"><mrow><mo lspace="0em" rspace="0em">=</mo>"#,
          r#"<mspace style="width:1em;" width="1em"></mspace></mrow>{}</mover>"#
        ),
        bar
      ),
      &small("𝑥"),
    )
    .replacen("<mrow><mover", "<mover", 1)
    .replacen("</mover></mrow><mo mathsize", "</mover><mo mathsize", 1),
  ]);
}

/// TeX sets a space between the empty Ord amsmath begins a second cell with, `{{}##}` (amsmath.sty:1486, 2425), and a sign, an
/// Op or a `\left`; the browser none, so the relation before it keeps its own. Red (this batch's second round):
/// `rspace="0em"` on the `=` of the rows `true`, where `R =−x` touched.
#[test]
fn relation_keeps_its_space_before_an_amsmath_cell_that_begins_with_one() {
  let row = |left: &str, kept: bool, right: &str| {
    let closed = if kept { "" } else { r#" rspace="0em""# };
    format!(
      r#"<mtr><mtd class="ltx_align_right" columnalign="right"><mrow>{left}<mo{closed}>=</mo>∅</mrow></mtd><mtd class="ltx_align_left" columnalign="left">{right}</mtd></mtr>"#
    )
  };
  let table = |gap: &str, rows: &[(bool, &str)]| {
    let rows: String = rows
      .iter()
      .map(|(kept, right)| row("<mi>R</mi>", *kept, right))
      .collect();
    format!(r#"<mtable columnspacing="{gap}">{rows}</mtable>"#)
  };
  let minus = "<mrow><mo>−</mo><mi>x</mi></mrow>";
  let displayed = |body: &str| format!(r#"<mstyle displaystyle="true">{body}</mstyle>"#);
  assert_formulas(
    repro!("relation_before_the_second_cell_of_an_amsmath_pair"),
    0,
    &[
      &table("0pt", &[
        (true, minus),
        (true, minus),
        (true, &format!("~0.280~{minus}")),
        (false, ""),
        (false, "<mo>−</mo>"),
      ])
      .replace(
        &row("<mi>R</mi>", false, ""),
        &row("<mrow><mo>−</mo><mi>R</mi></mrow>", false, "<mi>x</mi>"),
      ),
      &table("0pt", &[
        (
          true,
          "<mrow><mi>sin</mi><mo lspace=\"0.167em\">\u{2061}</mo><mi>x</mi></mrow>",
        ),
        (true, "<mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow>"),
        (false, &displayed("<mfrac><mi>a</mi><mi>b</mi></mfrac>")),
        (
          false,
          &displayed(r#"~0.280~<mrow><mo movablelimits="false">∑</mo><mi>x</mi></mrow>"#),
        ),
        (
          false,
          concat!(
            r#"<mrow><mo maxsize="1.200em" minsize="1.200em">(</mo><mi>x</mi>"#,
            r#"<mo maxsize="1.200em" minsize="1.200em">)</mo></mrow>"#
          ),
        ),
        (
          false,
          r#"<mrow><mo rspace="0.167em">¬</mo><mi>x</mi></mrow>"#,
        ),
      ]),
      &table("5pt", &[(false, minus)]),
    ],
  );
}

/// No second space where a neighbour already sets it: a fence, an absent operand's relation, a trailing quad's own
/// `<mspace>`, a text's characters; a space alone is no formula, a negative one at an edge is dropped (row NEGSCRIPT).
/// Green on the base: the control the four guards above need, as each case has its space on an item at an edge.
#[test]
fn space_a_neighbour_already_sets_is_not_set_again() {
  assert_formulas(repro!("space_a_neighbour_already_sets"), 0, &[
    concat!(
      r#"<mrow><mo rspace="0.170em" stretchy="false">(</mo><mi>a</mi><mo>,</mo><mi>b</mi>"#,
      r#"<mo lspace="0.170em" stretchy="false">)</mo></mrow>"#
    ),
    r#"<mrow><mi>x</mi><mo rspace="0em">=</mo>~0.330~∅</mrow>"#,
    r#"<mrow><mi>x</mi><mspace style="width:1em;" width="1em"></mspace></mrow>"#,
    r#"<mrow><mrow><mi>x</mi><mo>=</mo><mi>y</mi></mrow><mspace style="width:2em;" width="2em"></mspace></mrow>"#,
    "<mrow><mtext>\u{a0}if\u{a0}</mtext><mo>\u{2062}</mo><mi>x</mi></mrow>",
    "<mi>x</mi>",
    r#"<mrow><mi>a</mi><mo rspace="0.108em">=</mo><mrow><mo>−</mo><mi>x</mi></mrow></mrow>"#,
  ]);
}
