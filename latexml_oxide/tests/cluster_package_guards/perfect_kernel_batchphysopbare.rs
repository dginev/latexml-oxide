//! Red/green guards for batch PHYSOPBARE: physics.sty:269-273 declares `\trace`, `\Trace`, `\rank`, `\erf`, `\Residue`
//! with `\DeclareMathOperator` (plain operators, no argument); `\tr`, `\Tr`, `\Res` are `\opbraces{\trace}` etc.
//! (:353-355), `\trace` etc. under `notrig` (:371-373). Repros `tools/perfect_kernel/repros/parameter-conditional/
//! physics_{bare_operators_read_no_argument,bare_operators_take_scripts_and_limits,tr_is_opbraces_of_trace,
//! notrig_tr_is_trace,renewed_trace_reaches_tr,bare_tr_reverts_as_written,declared_operators_revert_as_written}.tex`.
//! OD #1263.
use latexml::util::test::{convert_with, normalize_markup, xml_elements};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batchphysopbraces::attr,
};

/// The conversion's XML and every formula's `(tex, text)`, after asserting no Fatal and 0 Errors, 0 Warnings.
fn convert_clean(tex: &str) -> (String, Vec<(String, String)>) {
  let (log, xml) = convert_with(tex, None);
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let readings = xml_elements(&xml, "Math", &[])
    .iter()
    .map(|math| {
      (
        attr(math, "tex").to_string(),
        attr(math, "text").to_string(),
      )
    })
    .collect();
  (xml, readings)
}

/// Some `<tag>` of `xml` is, whole, `expected` (the test conversion numbers no math nodes to select it by).
#[track_caller]
fn assert_some_element(xml: &str, tag: &str, expected: &str) {
  let want = normalize_markup(expected);
  assert!(
    xml_elements(xml, tag, &[]).contains(&want),
    "no {want}\n--- xml:\n{xml}"
  );
}

fn pairs(want: &[(&str, &str)]) -> Vec<(String, String)> {
  want
    .iter()
    .map(|(t, r)| (t.to_string(), r.to_string()))
    .collect()
}

/// Each of the five reads no argument: `(A)`, `[B]` are plain fences after it, `{C}` a group (pdflatex "tr C"; base
/// "tr{C}"), and the `&` of `\trace(\rho &(F+G))` ends the `align` cell (2307.12529; base 9 Errors, 2 Warnings).
/// `\Residue` is defined (base: undefined). The meaning stays for the content; each reverts as written (fa84127a3cb:
/// `\operatorname{tr}`).
#[test]
fn batchphysopbare_bare_operators_read_no_argument() {
  let (xml, readings) = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/parameter-conditional/physics_bare_operators_read_no_argument.tex"
  ));
  let want = [
    (
      r"\trace(A)+\trace[B]+\trace{C}+\trace D",
      "trace@(A) + trace@(B) + trace@(C) + trace@(D)",
    ),
    (
      r"\Trace(A)+\Trace[B]+\Trace{C}+\Trace D",
      "trace@(A) + trace@(B) + trace@(C) + trace@(D)",
    ),
    (
      r"\rank(A)+\rank[B]+\rank{C}+\rank D",
      "rank@(A) + rank@(B) + rank@(C) + rank@(D)",
    ),
    (
      r"\erf(A)+\erf[B]+\erf{C}+\erf D",
      "error-function@(A) + error-function@(B) + error-function@(C) + error-function@(D)",
    ),
    (
      r"\Residue(A)+\Residue[B]+\Residue{C}+\Residue D",
      "residue@(A) + residue@(B) + residue@(C) + residue@(D)",
    ),
    (r"\displaystyle a=\trace(\rho", "a = trace@(rho)"),
    (r"\displaystyle a", "a"),
    (r"\displaystyle=\trace(\rho", "absent = trace@(rho)"),
    (r"\displaystyle(F+G))", "delimited-)@(F + G)"),
    (r"\displaystyle(F+G))", "delimited-)@(F + G)"),
  ];
  assert_eq!(readings, pairs(&want), "{xml}");
  // `\trace{C}`: the operator applied to `C`, no brace fences.
  assert_some_element(
    &xml,
    "XMApp",
    r#"<XMApp><XMTok meaning="trace" role="OPFUNCTION" scriptpos="post">tr</XMTok><XMTok font="italic" role="UNKNOWN">C</XMTok></XMApp>"#,
  );
}

/// The declared operators take scripts, and `\limits` (amsopn's `\nolimits` overridden) sets them under the operator in
/// display (scriptpos mid; base: beside, and `\Residue` undefined, 1 Error).
#[test]
fn batchphysopbare_bare_operators_take_scripts_and_limits() {
  let (xml, readings) = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/parameter-conditional/physics_bare_operators_take_scripts_and_limits.tex"
  ));
  let want = [
    (
      r"\trace_{A}\rho+\rank^{2}M+\erf^{-1}(x)+\Residue_{z=0}f+\Trace\limits_{B}\sigma",
      "(trace _ A)@(rho) + (rank ^ 2)@(M) + (error-function ^ (- 1))@(x) + (residue _ (z = 0))@(f) + (trace _ B)@(sigma)",
    ),
    (
      r"\trace\limits_{A}\rho+\Residue\limits_{z=0}f+\tr_{A}(\rho)+\Tr^{2}(x)",
      "(trace _ A)@(rho) + (residue _ (z = 0))@(f) + (trace _ A)@(rho) + (trace ^ 2)@(x)",
    ),
  ];
  assert_eq!(readings, pairs(&want), "{xml}");
  assert_some_element(
    &xml,
    "XMApp",
    r#"<XMApp><XMApp><XMTok role="SUBSCRIPTOP" scriptpos="mid1"/><XMTok meaning="trace" role="OPFUNCTION" scriptpos="mid1">tr</XMTok><XMTok font="italic" fontsize="70%" role="UNKNOWN">A</XMTok></XMApp><XMTok font="italic" name="rho" role="UNKNOWN">ρ</XMTok></XMApp>"#,
  );
}

/// `\tr`, `\Tr`, `\Res` read as `\opbraces`: a `[…]` is a bracket fence, not a power (`\tr[2](x)` "tr[2](x)"; base
/// `power@(trace, 2)`), what follows a fenced argument stays as written; the reversion stays `\tr…`, bare too.
#[test]
fn batchphysopbare_tr_is_opbraces_of_trace() {
  let (xml, readings) = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/parameter-conditional/physics_tr_is_opbraces_of_trace.tex"
  ));
  let want = [
    (
      r"\tr{A}+\tr(A)+\Tr[A]+\Res{f}+\tr\rho",
      "trace@(A) + trace@(A) + trace@(A) + residue@(f) + trace@(rho)",
    ),
    (
      r"\Tr(A)[B]+\tr{A}[B](C)+\tr[2](x)+\Res[f](z)+\Tr\quantity(\rho)",
      "trace@(A) * delimited-[]@(B) + trace@(A) * delimited-[]@(B) * C + trace@(2) * x + residue@(f) * z + trace@(rho)",
    ),
    (
      r"\displaystyle c=\tr(\rho)+\Tr[\sigma]",
      "c = trace@(rho) + trace@(sigma)",
    ),
    (r"\displaystyle c", "c"),
    (
      r"\displaystyle=\tr(\rho)+\Tr[\sigma]",
      "absent = trace@(rho) + trace@(sigma)",
    ),
    (r"\displaystyle\Res{f}=\tr{A}", "residue@(f) = trace@(A)"),
    (r"\displaystyle\Res{f}", "residue@(f)"),
    (r"\displaystyle=\tr{A}", "absent = trace@(A)"),
  ];
  assert_eq!(readings, pairs(&want), "{xml}");
  // `\tr[2]`: the operator applied to 2 between stretchy brackets (`\fbraces{\lbrack}{\rbrack}`).
  assert_some_element(
    &xml,
    "XMDual",
    r#"<XMDual><XMApp><XMRef idref="p2.m1.8"/><XMRef idref="p2.m1.9"/></XMApp><XMApp><XMTok meaning="trace" role="OPFUNCTION" scriptpos="post" xml:id="p2.m1.8">tr</XMTok><XMWrap><XMTok role="OPEN" stretchy="true">[</XMTok><XMTok meaning="2" role="NUMBER" xml:id="p2.m1.9">2</XMTok><XMTok role="CLOSE" stretchy="true">]</XMTok></XMWrap></XMApp></XMDual>"#,
  );
}

/// Under `notrig`, `\tr` is `\trace` itself: `\tr{A}` is "tr A" (base "tr{A}", the option ignored), written `\tr`
/// (a0469fd230e: `\operatorname{tr}`).
#[test]
fn batchphysopbare_notrig_tr_is_trace() {
  let (xml, readings) = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/parameter-conditional/physics_notrig_tr_is_trace.tex"
  ));
  assert_some_element(
    &xml,
    "XMApp",
    r#"<XMApp><XMTok meaning="trace" role="OPFUNCTION" scriptpos="post">tr</XMTok><XMTok font="italic" role="UNKNOWN">A</XMTok></XMApp>"#,
  );
  let want = [
    (
      r"\tr{A}+\tr(A)+\Tr[A]+\Res{f}+\trace(B)",
      "trace@(A) + trace@(A) + trace@(A) + residue@(f) + trace@(B)",
    ),
    (
      r"\Tr_{B}\rho+\tr\ln A+\Res f",
      "(trace _ B)@(rho) + trace@(natural-logarithm@(A)) + residue@(f)",
    ),
  ];
  assert_eq!(readings, pairs(&want), "{xml}");
}

/// `\tr` looks `\trace` up at use, so a document's `\renewcommand\trace` reaches it (base: `\tr` a copy of the old one).
#[test]
fn batchphysopbare_renewed_trace_reaches_tr() {
  let (xml, readings) = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/parameter-conditional/physics_renewed_trace_reaches_tr.tex"
  ));
  let want = [(
    r"\tr(A)+\operatorname{TR}B+\Res{f}+\operatorname{RES}g+\Tr(C)",
    "TR@(A) + TR@(B) + RES@(f) + RES@(g) + trace@(C)",
  )];
  assert_eq!(readings, pairs(&want), "{xml}");
}

/// With no argument, `\tr`, `\Tr`, `\Res` are the operator written as the document wrote it (2412.08690 `\tr\ln`,
/// 1906.04693 `\Tr_{A}`; a0469fd230e: `\operatorname{tr}\ln A`, content-tex `\trace\ln A`; Perl `\tr\ln A`), and a
/// `\limits` after the command reaches the operator. The argument form is unchanged.
#[test]
fn batchphysopbare_bare_tr_reverts_as_written() {
  let (xml, readings) = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/parameter-conditional/physics_bare_tr_reverts_as_written.tex"
  ));
  let want = [
    (r"\tr\ln A", "trace@(natural-logarithm@(A))"),
    (r"\Tr_{A}\rho", "(trace _ A)@(rho)"),
    (r"\Res f", "residue@(f)"),
    (r"\tr(A)", "trace@(A)"),
    (r"\tr\limits_{A}\rho", "(trace _ A)@(rho)"),
  ];
  assert_eq!(readings, pairs(&want), "{xml}");
  assert!(
    // No `content-tex`: the content reverts as the presentation does (a0469fd230e: `\trace\ln A`).
    xml_elements(&xml, "Math", &[])
      .iter()
      .all(|math| !math[..math.find('>').unwrap()].contains(" content-tex=")),
    "{xml}"
  );
  assert_some_element(
    &xml,
    "XMApp",
    r#"<XMApp><XMTok role="SUBSCRIPTOP" scriptpos="mid1"/><XMTok meaning="trace" role="OPFUNCTION" scriptpos="mid1">tr</XMTok><XMTok font="italic" fontsize="70%" role="UNKNOWN">A</XMTok></XMApp>"#,
  );
}

/// `\trace`, `\Trace`, `\rank`, `\erf`, `\Residue` revert as the document wrote them (2307.12529; fa84127a3cb:
/// `\operatorname{tr}\rho`, content-tex `\trace\rho`; Perl `\tr\rho`, physics.sty.ltxml:318), with a script and with a
/// `\limits` that reaches the operator; the document's own `\DeclareMathOperator` still reverts `\operatorname{…}`.
/// Distinct from `\tr`'s guard: the declared operators' own path, not `\opbraces`.
#[test]
fn batchphysopbare_declared_operators_revert_as_written() {
  let (xml, readings) = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/parameter-conditional/physics_declared_operators_revert_as_written.tex"
  ));
  let want = [
    (r"\trace\rho", "trace@(rho)"),
    (r"\Trace\rho", "trace@(rho)"),
    (r"\rank M", "rank@(M)"),
    (r"\erf(x)", "error-function@(x)"),
    (r"\Residue f", "residue@(f)"),
    (r"\rank_{k}M", "(rank _ k)@(M)"),
    (r"\Trace\limits_{A}\rho", "(trace _ A)@(rho)"),
    (r"\operatorname{foo}x", "foo@(x)"),
  ];
  assert_eq!(readings, pairs(&want), "{xml}");
  let maths = xml_elements(&xml, "Math", &[]);
  let content_tex: Vec<&str> = maths
    .iter()
    .filter(|math| math[..math.find('>').unwrap()].contains(" content-tex="))
    .map(|math| attr(math, "content-tex"))
    .collect();
  // Only the document's own operator keeps a content branch of its own.
  assert_eq!(content_tex, [r"\foo x"], "{xml}");
  assert_some_element(
    &xml,
    "XMApp",
    r#"<XMApp><XMTok role="SUBSCRIPTOP" scriptpos="mid1"/><XMTok meaning="trace" name="Trace" role="OPFUNCTION" scriptpos="mid1">Tr</XMTok><XMTok font="italic" fontsize="70%" role="UNKNOWN">A</XMTok></XMApp>"#,
  );
}
