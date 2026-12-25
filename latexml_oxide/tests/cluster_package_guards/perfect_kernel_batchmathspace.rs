//! Guards for batch HINTSPACE (KNOWN_PERL_ERRORS #1619): the space an author writes in a formula (`~`, `\,`, `\;`)
//! stands on the page beside items that are no operators, and after a script. Witnesses 1505.02579, 2210.00758 (ar5iv
//! issues 29, 372), 1808.02010, 0802.3137, 2605.01755; more in the repros.
use super::perfect_kernel_batchmathsize::formulas_with_warnings;

/// The content of each formula of the repro's page, converted with so many warnings.
fn contents(repro: &str, warnings: usize) -> Vec<String> {
  formulas_with_warnings(repro, warnings)
    .into_iter()
    .map(|(_, content)| content)
    .collect()
}

fn space(width: &str) -> String {
  format!(r#"<mspace style="width:{width}em;" width="{width}em"></mspace>"#)
}

/// The invisible times that carries a space of `width`.
fn times(width: &str) -> String { format!("<mo lspace=\"{width}em\">\u{2062}</mo>") }

/// The content of `$\{ … ) )$`, which does not parse.
fn unparsed(content: String) -> String {
  format!(
    r#"<mrow><mrow><mo stretchy="false">{{</mo>{content}<mo stretchy="false">)</mo></mrow><mo stretchy="false">)</mo></mrow>"#
  )
}

/// Letters, scripts, a fraction, an accent, a subscripted group and a root, with a space after each.
#[test]
fn a_space_between_letters_stays_in_an_unparsed_formula() {
  let (tie, thick, thin) = (space("0.330"), space("0.280"), space("0.170"));
  let product = times("0.280");
  assert_eq!(
    contents(
      include_str!(
        "../../../tools/perfect_kernel/repros/math-parse/space_between_letters_in_an_unparsed_formula.tex"
      ),
      4
    ),
    [
      format!("<mi>𝐮𝐧𝐩𝐚𝐜𝐤</mi>{tie}<mi>u</mi>{tie}<mi>𝐚𝐬</mi>"),
      format!(
        "<msub><mi>x</mi><mn>1</mn></msub>{thick}<msup><mi>y</mi><mn>2</mn></msup>{thin}<mi>z</mi>"
      ),
      format!(
        "<mfrac><mrow><mi>a</mi>{product}<mi>b</mi></mrow><mi>c</mi></mfrac>{thick}\
         <mover accent=\"true\"><mi>d</mi><mo>^</mo></mover>{thick}<mi>e</mi>"
      ),
      format!(
        "<mi>a</mi><msub><mi>b</mi><mn>1</mn></msub>{thick}\
         <msqrt><mrow><mi>x</mi>{product}<mi>y</mi></mrow></msqrt>"
      ),
    ]
    .map(unparsed)
  );
}

/// Every factor of a product keeps the space after its script, and a sum the space after its limits.
#[test]
fn a_space_after_a_script_stays() {
  let thin = times("0.170");
  assert_eq!(
    contents(
      include_str!(
        "../../../tools/perfect_kernel/repros/math-parse/space_after_a_script_is_kept.tex"
      ),
      0
    ),
    [
      format!(
        "<mrow><msub><mi>a</mi><mi>i</mi></msub>{thin}<msub><mi>b</mi><mi>i</mi></msub>{thin}\
         <msub><mi>c</mi><mi>i</mi></msub></mrow>"
      ),
      format!(
        "<mrow><msub><mi>a</mi><mi>i</mi></msub>{thin}<msup><mi>b</mi><mn>2</mn></msup>{thin}\
         <mfrac><mn>1</mn><mn>2</mn></mfrac>{thin}<mi>c</mi></mrow>"
      ),
      String::from(
        r#"<mrow><msub><mo rspace="0.447em">∑</mo><mi>i</mi></msub><msub><mi>x</mi><mi>i</mi></msub></mrow>"#
      ),
    ]
  );
}

/// A phantom in a `\text` of a formula is its box (KNOWN_PERL_ERRORS #1622): its text was printed (2003.02320).
#[test]
fn a_phantom_in_a_text_of_a_formula_is_not_printed() {
  let text = |item: &str| format!("<mrow><mi>x</mi><mo>=</mo><mrow>{item}</mrow></mrow>");
  assert_eq!(
    contents(
      include_str!(
        "../../../tools/perfect_kernel/repros/math-phantom/phantom_in_a_text_of_a_formula.tex"
      ),
      0
    ),
    [
      r#"<mpadded style="width:0pt;" width="0pt"><mphantom><mtext>yI</mtext></mphantom></mpadded><mtext>lat</mtext>"#,
      "<mtext>a</mtext><mphantom><mtext>Q</mtext></mphantom><mtext>b</mtext>",
      "<mphantom><mtext>R</mtext></mphantom><mtext>b</mtext>",
    ]
    .map(text)
  );
}

/// A `\!` after a script leaves its base alone (a narrowed base drew the script on the letter, a narrowed fence stopped
/// stretching); a `∇` with a script and an array are Ords, and the placeholder of an absent operand sets no space.
#[test]
fn a_script_base_keeps_its_width() {
  let row = |content: &str| format!("<mrow>{content}</mrow>");
  let array = "<mtable><mtr><mtd><mi>a</mi></mtd></mtr></mtable>";
  let expected: Vec<String> = [
    "<msub><mi>f</mi><mi>i</mi></msub><mo>\u{2062}</mo><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow>",
    "<msup><mrow><mo>(</mo><mfrac><mi>a</mi><mi>b</mi></mfrac><mo>)</mo></mrow><mn>2</mn></msup><mo>\u{2062}</mo><mi>c</mi>",
    "<msub><mi>W</mi><mrow><mi>μ</mi><mo>\u{2062}</mo><mi>ν</mi></mrow></msub><mo>\u{2062}</mo><mi>B</mi>",
    "<msubsup><mo rspace=\"0em\">∫</mo><mi>a</mi><mi>b</mi></msubsup><mi>f</mi>",
    "<msub><mo>∇</mo><mi>μ</mi></msub><msup><mi>A</mi><mi>μ</mi></msup>",
    "<msup><mo>∇</mo><mn>2</mn></msup><mi>f</mi>",
  ]
  .into_iter()
  .map(row)
  .chain([
    unparsed(format!("{array}<mi>b</mi>")),
    unparsed(format!("{array}{}<mi>b</mi>", space("0.280"))),
    row(&format!(
      "<mo stretchy=\"false\">(</mo><mrow><mphantom><mi>\u{2060}</mi></mphantom><mtext>o</mtext>{}<mi>b</mi></mrow>\
       <mo stretchy=\"false\">)</mo>",
      space("0.278")
    )),
  ])
  .collect();
  assert_eq!(
    contents(
      include_str!(
        "../../../tools/perfect_kernel/repros/math-parse/space_around_a_script_base_and_an_array.tex"
      ),
      1
    ),
    expected
  );
}

/// The empty base of a script is an Ord: the operator after it has TeX's space on both sides, as in `AdS$_5\times S^5$`.
#[test]
fn a_script_without_a_base_is_an_operand() {
  let bin = |left: &str, sign: &str, right: &str| {
    format!("<mo lspace=\"{left}em\" rspace=\"{right}em\">{sign}</mo>")
  };
  let sub = |script: &str| format!("<msub><mrow></mrow>{script}</msub>");
  let sup = |script: &str| format!("<msup><mrow></mrow>{script}</msup>");
  let (five, l) = (sub("<mn>5</mn>"), sub("<mi>L</mi>"));
  let expected: Vec<String> = [
    format!(
      "{five}{}<mi>S</mi>{}",
      bin("0.222", "×", "0.222"),
      sup("<mn>5</mn>")
    ),
    format!("{l}{}", bin("0", "×", "0")),
    format!(
      "{}{}<mi>f</mi>",
      sup("<mrow><mo>−</mo><mn>1</mn></mrow>"),
      bin("0.222", "∘", "0.222")
    ),
    format!("{five}{}<mi>S</mi>", bin("0.392", "×", "0.222")),
    format!(
      "{five}{}{}<mi>S</mi>",
      sup("<mn>6</mn>"),
      bin("0.222", "×", "0.222")
    ),
    format!(
      "<mi>a</mi><mo>=</mo>{l}{}<mi>V</mi>",
      bin("0.222", "⊗", "0.222")
    ),
    format!(
      "<mi>a</mi><mo>+</mo><mrow><msub>{}<mi>x</mi></msub><mi>f</mi></mrow>",
      bin("0", "lim", "0")
    ),
    "<msub><mi>x</mi><mi>i</mi></msub><mo lspace=\"0em\">=</mo><msub><mi>y</mi><mi>i</mi></msub>"
      .to_string(),
    "<msub><mrow><mo stretchy=\"false\">‖</mo><mi>f</mi><mo stretchy=\"false\">‖</mo></mrow><mn>1</mn></msub><mo>≤</mo><mi>c</mi>"
      .to_string(),
    "<msub><mrow><mo stretchy=\"false\">|</mo><mi>a</mi><mo stretchy=\"false\">|</mo></mrow><mi>p</mi></msub><mo>+</mo><mi>b</mi>"
      .to_string(),
  ]
  .into_iter()
  .map(|content| format!("<mrow>{content}</mrow>"))
  .collect();
  assert_eq!(
    contents(
      include_str!(
        "../../../tools/perfect_kernel/repros/math-parse/space_beside_a_script_without_a_base.tex"
      ),
      6
    ),
    expected
  );
}

/// A word set as an operator has TeX's space around it; text that begins with its own space (siunitx's `\,`, ` to `) and the
/// `/` of `m/s` have no other (2603.08366).
#[test]
fn an_operator_of_text_has_its_class_space_unless_it_brings_its_own() {
  if !super::perfect_kernel_batchsiuraw::siunitx_is_read_itself() {
    return;
  }
  let spaces: Vec<Vec<String>> = contents(
    include_str!(
      "../../../tools/perfect_kernel/repros/math-parse/space_beside_an_operator_of_text.tex"
    ),
    0,
  )
  .iter()
  .map(|content| {
    let widths = content.split(r#"em;" width=""#).skip(1);
    widths
      .map(|rest| rest.split("em").next().unwrap_or_default().to_string())
      .collect()
  })
  .collect();
  let none: [&str; 0] = [];
  assert_eq!(spaces, [
    &none[..],
    &none,
    &none,
    &["0.167"],
    &none, // siunitx's `\times` is TeX's own operator, whose `<mo>` holds the space
    &["0.222", "0.222"],
    &["0.278", "0.278"]
  ]);
}
