//! Red/green guards for batch SMALLREGR: a phantom's width in a script is written in the script's `em`
//! (PHANTOMSCRIPTEM); physics' `\opbraces` fences its `[…]` (PHYSEXPNEST); an author line's `{\em …}` affiliation keeps
//! its italic (EMIT; 0906.2789). Each converts a pdflatex-checked repro and asserts whole elements and exact counts.
use latexml::util::test::{assert_element, normalize_markup, xml_elements};

use super::{
  convert_with,
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchphantom::{assert_math, html_of},
};

/// A phantom whose items carry spacing takes TeX's width of its box, which TeX sets at the script size: in a script
/// it is written over the script scale (0.7; scriptscript 0.5), as MathML scales `em` there again — 8.3pt is
/// 1.186em of the script's 7pt. Red (MAIN1390): `0.830em` and `0.720em`, drawn 5.8pt and 3.6pt.
#[test]
fn batchsmallregr_phantom_width_in_a_script_is_in_its_em() {
  let html = html_of(include_str!(
    "../../../tools/perfect_kernel/repros/math-phantom/phantom_spacing_width_in_a_script.tex"
  ));
  let padded = |width: &str| {
    format!(
      r#"<mpadded style="width:{width};" width="{width}"><mphantom><mrow><mi>b</mi><mi>c</mi></mrow></mphantom></mpadded>"#
    )
  };
  assert_math(
    &html,
    "p1.m1",
    r"a\phantom{b\,c}d",
    &format!(
      r#"<mrow><mrow><mi>a</mi>{}</mrow><mo>⁢</mo><mi>d</mi></mrow>"#,
      padded("1.030em")
    ),
  );
  assert_math(
    &html,
    "p1.m2",
    r"x_{\phantom{b\,c}d}",
    &format!(
      "<msub><mi>x</mi><mrow>{}<mi>d</mi></mrow></msub>",
      padded("1.186em")
    ),
  );
  assert_math(
    &html,
    "p1.m3",
    r"x_{y_{\phantom{b\,c}d}}",
    &format!(
      "<msub><mi>x</mi><msub><mi>y</mi><mrow>{}<mi>d</mi></mrow></msub></msub>",
      padded("1.440em")
    ),
  );
}

/// The `<Math>` opening tag of each formula of `xml`, in order.
fn math_tags(xml: &str) -> Vec<&str> {
  xml
    .match_indices("<Math ")
    .map(|(at, _)| &xml[at..at + xml[at..].find('>').unwrap_or(0) + 1])
    .collect()
}

/// physics.sty:279-298 `\opbraces{ m g o d() }` (`\exp`, `\det`, `\Pr`, :348-352) fences its `o` argument
/// (`\fbraces{\lbrack}{\rbrack}`, :290), the `(…)` after it printed as written; `\trigbraces` (:300-305) still raises
/// `\sin[2](x)`'s as a power. Red (MAIN1390): `\exp[[a]b](y)`, `\exp[2](x)`, `\Pr[A](B)` and the nested `\exp`s each
/// "power@(…)" applied to the `(…)`.
#[test]
fn batchsmallregr_physics_opbraces_fences_its_bracket_argument() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/physics_exp_optional_argument_is_fenced.tex"
    ),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(math_tags(&xml), [
    r#"<Math mode="inline" tex="\exp[[a]b](y)" text="exponential@(delimited-[]@(a) * b) * y" xml:id="p1.m1">"#,
    r#"<Math mode="inline" tex="\exp[2](x)" text="exponential@(2) * x" xml:id="p1.m2">"#,
    r#"<Math mode="inline" tex="\det[M]" text="determinant@(M)" xml:id="p1.m3">"#,
    r#"<Math mode="inline" tex="\Pr[A](B)" text="probability@(A) * B" xml:id="p1.m4">"#,
    r#"<Math mode="inline" tex="\exp[\exp[a](b)](c)" text="exponential@(exponential@(a) * b) * c" xml:id="p1.m5">"#,
    r#"<Math mode="inline" tex="\sin[2](x)" text="(power@(sine, 2))@(x)" xml:id="p1.m6">"#,
  ]);
  // `\exp[2]` fenced by its own stretchy brackets, `(x)` a group of its own.
  assert_element(
    &xml,
    "Math",
    &[r#"xml:id="p1.m2""#],
    r#"<Math mode="inline" tex="\exp[2](x)" text="exponential@(2) * x" xml:id="p1.m2"><XMath xml:id="p1.m2.4">
    <XMApp xml:id="p1.m2.4.1"><XMTok meaning="times" role="MULOP">⁢</XMTok>
    <XMDual xml:id="p1.m2.4.1.2"><XMApp xml:id="p1.m2.4.1.2.1"><XMTok meaning="exponential"/>
    <XMRef idref="p1.m2.2" xml:id="p1.m2.4.1.2.1.2"/></XMApp>
    <XMApp xml:id="p1.m2.4.1.2.2"><XMTok role="OPFUNCTION" scriptpos="post">exp</XMTok>
    <XMWrap xml:id="p1.m2.4.1.2.2.1"><XMTok role="OPEN" stretchy="true">[</XMTok>
    <XMTok meaning="2" role="NUMBER" xml:id="p1.m2.2">2</XMTok><XMTok role="CLOSE" stretchy="true">]</XMTok></XMWrap>
    </XMApp></XMDual>
    <XMDual xml:id="p1.m2.4.1.3"><XMRef idref="p1.m2.3" xml:id="p1.m2.4.1.3.1"/>
    <XMWrap xml:id="p1.m2.4.1.3.2"><XMTok role="OPEN" stretchy="false">(</XMTok>
    <XMTok font="italic" role="UNKNOWN" xml:id="p1.m2.3">x</XMTok><XMTok role="CLOSE" stretchy="false">)</XMTok></XMWrap>
    </XMDual></XMApp></XMath></Math>"#,
  );
}

/// An author line's run is digested in the font in effect where the writer's cut of it starts (the reading's
/// `Event::lead_font`), so the switches it opens with change it once, as TeX's do: `{\em …}` italic, `{\itshape\em …}`
/// upright, a nested `{\em Place}` upright, `{\small\em …}` and `{\em\small …}` small italic, the affiliation before an
/// e-mail and an unscoped `\em Univ D` italic. Red (MAIN1390): every `\em` line upright but "Second University" and
/// "Place", silently (the run digested under its first character's italic, which its own `\em` toggled back).
#[test]
fn batchsmallregr_author_line_em_affiliation_keeps_its_italic() {
  let (log, xml) = convert_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/sectioning-frontmatter/author_line_em_affiliation_keeps_its_italic.tex"
    ),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  // (the line labels end in a no-break space; a creator after `\and` opens with two em spaces)
  let line = |role: &str, label: &str, body: &str| {
    format!(
      "<contact class=\"ltx_author_line\" name=\"{label}:\u{a0}\" role=\"{role}\">{body}</contact>"
    )
  };
  let aff = |body: &str| line("affiliation", "Affiliation", body);
  let creator = |first: bool, name: &str, lines: &[String]| {
    let before = if first {
      ""
    } else {
      " before=\"\u{2003}\u{2003}\""
    };
    format!(
      "<creator{before} role=\"author\"><personname>{name}</personname>{}</creator>",
      lines.concat()
    )
  };
  let expected = [
    creator(true, "Ann Smith", &[
      aff(r#"<text font="italic" xml:id="id1">Some University, Town</text>"#),
      aff("Second University"),
      aff(
        r#"<text font="italic" xml:id="id2">Third </text>Place<text font="italic" xml:id="id3"> Inst</text>"#,
      ),
    ]),
    creator(false, "Cy Cole", &[
      aff(r#"<text font="italic" fontsize="90%" xml:id="id4">Univ J</text>"#),
      aff(r#"<text font="italic" fontsize="90%" xml:id="id5">Univ M</text>"#),
    ]),
    creator(false, "Eve Ernst", &[
      aff(r#"<text font="italic" xml:id="id6">Univ H</text>"#),
      line(
        "email",
        "Email",
        r#"<text font="italic" xml:id="id7">eve@x.org</text>"#,
      ),
    ]),
    creator(false, "Bob Baker", &[aff(
      r#"<text font="italic" xml:id="id8">Univ D</text>"#,
    )]),
  ];
  assert_eq!(
    xml_elements(&xml, "creator", &[r#"role="author""#]),
    expected.map(|creator| normalize_markup(&creator)),
    "{xml}"
  );
}
