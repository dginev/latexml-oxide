//! Red/green guard for batch PHYSOPBRACES: physics.sty's public `\fbraces`, `\opbraces` and `\trigbraces`
//! (physics.sty:158-305), which a document wraps its own operator in. Repro
//! `tools/perfect_kernel/repros/parameter-conditional/physics_opbraces_wraps_the_documents_operator.tex`.
use latexml::util::test::{assert_element, convert_with, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The value of attribute `name` in `element`'s start tag.
pub(crate) fn attr<'a>(element: &'a str, name: &str) -> &'a str {
  let start_tag = &element[..element.find('>').unwrap()];
  let key = format!(" {name}=\"");
  let from = start_tag.find(&key).map(|i| i + key.len()).unwrap();
  &start_tag[from..from + start_tag[from..].find('"').unwrap()]
}

/// `\opbraces{ m g o d() }` fences a `{…}`, else a `[…]`, else a `(…)` argument and leaves what follows it as written;
/// `\trigbraces{ m o d() }` raises its operator to a `[…]` power before a `(…)` argument; `\fbraces` sizes as
/// `\lx@physics@operatorP` does. Each applies the document's operator with no meaning, reads its fenced argument
/// align-safe, is `\protected` (the `\edef`), and a document's `\renewcommand` replaces it (witnesses 1806.11511,
/// 2001.00032, 2212.05351, 2408.08948, 2511.15350, 2604.24399, 2607.27313; base: 3 `undefined` Errors).
#[test]
fn physics_opbraces_trigbraces_fbraces_apply_the_documents_operator() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/parameter-conditional/physics_opbraces_wraps_the_documents_operator.tex"
    ),
    None,
  );
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let readings: Vec<(String, String)> = xml_elements(&xml, "Math", &[])
    .iter()
    .map(|math| {
      (
        attr(math, "tex").to_string(),
        attr(math, "text").to_string(),
      )
    })
    .collect();
  let want = [
    (
      r"\opbraces{\operatorname{sgn}}(x)+\opbraces{\operatorname{sgn}}[\frac{a}{b}]+\opbraces{\operatorname{sgn}}{y}+\trigbraces{\operatorname{sinc}}(x)+\trigbraces{\operatorname{sinc}}[2](x)+\operatorname{sgn}z",
      "sgn@(x) + sgn@(a / b) + sgn@(y) + sinc@(x) + (power@(sinc, 2))@(x) + sgn@(z)",
    ),
    (
      r"\opbraces{\operatorname{sgn}}[2](x)+\opbraces{\operatorname{sgn}}{a}[b](c)",
      "sgn@(2) * x + sgn@(a) * delimited-[]@(b) * c",
    ),
    (
      r"\operatorname{sinc}[2]x+\operatorname{sinc}{y}",
      "sinc@(2) * x + sinc@(y)",
    ),
    (
      r"\opbraces{\mathbb{E}}[X]+\trigbraces{\delta}(x)",
      "E@(X) + delta@(x)",
    ),
    (
      r"\fbraces{(}{)}{f}{x}+\fbraces*{\lbrace}{\rbrace}{g}{y}+\fbraces\big{[}{]}{h}{z}",
      "f@(x) + g@(y) + h@(z)",
    ),
    (
      r"\displaystyle a=\opbraces{\operatorname{sgn}}[\begin{matrix} p &amp; q \end{matrix}]",
      "a = sgn@(matrix@(Array[[p, q]]))",
    ),
    (r"\displaystyle a", "a"),
    (
      r"\displaystyle=\opbraces{\operatorname{sgn}}[\begin{matrix} p &amp; q \end{matrix}]",
      "absent = sgn@(matrix@(Array[[p, q]]))",
    ),
    (
      r"\displaystyle c=\trigbraces{\operatorname{sinc}}(\begin{matrix} p &amp; q \end{matrix})",
      "c = sinc@(matrix@(Array[[p, q]]))",
    ),
    (r"\displaystyle c", "c"),
    (
      r"\displaystyle=\trigbraces{\operatorname{sinc}}(\begin{matrix} p &amp; q \end{matrix})",
      "absent = sinc@(matrix@(Array[[p, q]]))",
    ),
    (
      r"\opbraces{\sin^2}(x)+\opbraces{\operatorname{sgn}^2}(x)+\opbraces{\operatorname{sgn}_k}[y]",
      "(sine ^ 2)@(x) + (sgn ^ 2)@(x) + (sgn _ k)@(y)",
    ),
    (
      r"\fbraces\Bigg{|}{|}{h}{z}+\opbraces{\mathop{\omega\m}\nolimits^{2}}(x)+\opbraces{{z}^\ast}(t)+\fbraces*\big{(}{)}{f}{x}+\opbraces{\nabla}(f)",
      "h@(z) + (omega ^ 2)@(x) + (z ^ ast)@(t) + f@(x) + nabla@(f)",
    ),
    (r"\opbraces{\operatorname{sgn}}(x)", "sgn@(x)"),
    (r"\operatorname{sgn}(x)", "sgn@(x)"),
  ];
  let want: Vec<(String, String)> = want
    .iter()
    .map(|(t, r)| (t.to_string(), r.to_string()))
    .collect();
  assert_eq!(readings, want, "{xml}");
  assert_element(
    &xml,
    "Math",
    &[r#"xml:id="p1.m8""#],
    r#"<Math mode="inline" tex="\opbraces{\operatorname{sgn}}(x)" text="sgn@(x)" xml:id="p1.m8"><XMath><XMDual><XMApp><XMRef idref="p1.m8.1"/><XMRef idref="p1.m8.2"/></XMApp><XMApp><XMTok role="OPFUNCTION" scriptpos="post" xml:id="p1.m8.1">sgn</XMTok><XMWrap><XMTok role="OPEN" stretchy="true">(</XMTok><XMTok font="italic" role="UNKNOWN" xml:id="p1.m8.2">x</XMTok><XMTok role="CLOSE" stretchy="true">)</XMTok></XMWrap></XMApp></XMDual></XMath></Math>"#,
  );
  // The presentation applies the operator (`&#x2061;`) as the content does: a scripted or role-less one is an OPFUNCTION
  // (`\sin^2`, `S_k`, `\mathop…\nolimits^2`, `{z}^\ast`, `h` before `|z|`), `\nabla` keeps its own role; it was
  // multiplied (`&#x2062;`). `\fbraces*\big`: the star wins, plain fences (physics.sty:161-162), the reversion keeps both.
  let html = latexml::util::test::convert_to_html_page(include_str!(
    "../../../tools/perfect_kernel/repros/parameter-conditional/physics_opbraces_wraps_the_documents_operator.tex"
  ))
  .expect("HTML");
  let af = "\u{2061}";
  let apply = |op: &str, open: &str, arg: &str, close: &str| {
    format!("<mrow>{op}<mo>{af}</mo><mrow>{open}{arg}{close}</mrow></mrow>")
  };
  let paren = |arg: &str| ("<mo>(</mo>", arg.to_string(), "<mo>)</mo>");
  let (o, x, c) = paren("<mi>x</mi>");
  let scripted = [
    apply("<msup><mi>sin</mi><mn>2</mn></msup>", o, &x, c),
    apply("<msup><mi>sgn</mi><mn>2</mn></msup>", o, &x, c),
    apply(
      "<msub><mi>sgn</mi><mi>k</mi></msub>",
      "<mo>[</mo>",
      "<mi>y</mi>",
      "<mo>]</mo>",
    ),
  ];
  assert_element(
    &html,
    "math",
    &[r#"id="p1.m6""#],
    &format!(
      r#"<math id="p1.m6" class="ltx_Math" alttext="\opbraces{{\sin^2}}(x)+\opbraces{{\operatorname{{sgn}}^2}}(x)+\opbraces{{\operatorname{{sgn}}_k}}[y]" display="inline"><mrow>{}</mrow></math>"#,
      scripted.join("<mo>+</mo>")
    ),
  );
  let bigg = r#"<mo maxsize="2.600em" minsize="2.600em" stretchy="true">|</mo>"#;
  let others = [
    apply("<mi>h</mi>", bigg, "<mi>z</mi>", bigg),
    "<mrow><msup><mo lspace=\"0em\" rspace=\"0em\">\u{1d714}</mo><mn>2</mn></msup><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></mrow>"
      .to_string(),
    apply("<msup><mi>z</mi><mo>\u{2217}</mo></msup>", o, "<mi>t</mi>", c),
    apply("<mi>f</mi>", r#"<mo stretchy="false">(</mo>"#, "<mi>x</mi>", r#"<mo stretchy="false">)</mo>"#),
    "<mrow><mo>\u{2207}</mo><mrow><mo>(</mo><mi>f</mi><mo>)</mo></mrow></mrow>".to_string(),
  ];
  assert_element(
    &html,
    "math",
    &[r#"id="p1.m7""#],
    &format!(
      r#"<math id="p1.m7" class="ltx_Math" alttext="\fbraces\Bigg{{|}}{{|}}{{h}}{{z}}+\opbraces{{\mathop{{\omega\m}}\nolimits^{{2}}}}(x)+\opbraces{{{{z}}^\ast}}(t)+\fbraces*\big{{(}}{{)}}{{f}}{{x}}+\opbraces{{\nabla}}(f)" display="inline"><mrow>{}</mrow></math>"#,
      others.join("<mo>+</mo>")
    ),
  );
}
