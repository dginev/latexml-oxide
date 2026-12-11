//! Guards for MPRLAYOUT: a mathpartir rule is `\hbox{$\displaystyle{#1\mpr@over #2}$}` (mathpartir.sty:244-245), its
//! `\\` pieces `\mpr@item`s `\hskip\mpr@sep` = 2em apart (:176-177, :201-211), and a named rule
//! `\vbox{\hbox{\DefTirName{#1}}\box0}` (:307-311) through the name hooks of :411-421. Repros under
//! `tools/perfect_kernel/repros/package-bindings/` (pdflatex reference text in each header). Witnesses 2210.08663
//! (premises run together), 1808.02010 (the name above the rule).
use latexml::util::test::{convert_with, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $name,
      ".tex"
    ))
  };
}

/// The XML of a repro, which gives no Error and only the stub's one Warning.
fn xml_of(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  xml
}

/// The value of `attr` on each `<Math>` of `xml`, in order.
fn math_attr(xml: &str, attr: &str) -> Vec<String> {
  xml_elements(xml, "Math", &[])
    .iter()
    .map(|m| {
      let open = &m[..m.find('>').unwrap_or(m.len())];
      open
        .split(&format!(" {attr}=\""))
        .nth(1)
        .and_then(|t| t.split('"').next())
        .unwrap_or("")
        .to_string()
    })
    .collect()
}

/// Under `\scriptsize`, a rule's `\\` pieces (in display math) and its `\and` (in an array cell) keep mathpartir's
/// separation: display style, so the 2em skip is 16.4pt, a PUNCT hint between two formulae, not padding of the token
/// before it; the parser reads the premises apart, not `C _ 1 * Gamma` (2210.08663 S2.F3).
#[test]
fn mathpartir_premises_keep_their_separation() {
  let xml = xml_of(repro!("mathpartir_layout_min"));
  assert_eq!(math_attr(&xml, "tex")[..2], [
    r"\frac{\displaystyle\Gamma\vdash a_{1}:C_{1}\hskip 16.38895pt\Gamma\vdash a_{2}:C_{2}}{\displaystyle d}",
    r"\begin{array}[]{l}\displaystyle\frac{\displaystyle a_{1}:C_{1}\hskip 16.38895pt\Gamma\vdash b}{\displaystyle c}\end{array}",
  ]);
  assert_eq!(math_attr(&xml, "text")[..2], [
    "(Gamma proves a _ 1 colon fragments@(C _ 1, Gamma) proves a _ 2 colon C _ 2) / d",
    "Array[[fragments@(a _ 1 colon C _ 1, Gamma proves b) / c]]",
  ]);
  assert_eq!(xml_elements(&xml, "XMHint", &[]), [
    r#"<XMHint name="quad" role="PUNCT" width="16.4pt" xml:id="S0.Ex1.m1.3.1.2.6.2.1"/>"#,
    r#"<XMHint name="quad" role="PUNCT" width="16.4pt" xml:id="S0.Ex2.m1.4.1.1.1.1.2.2.1"/>"#,
  ]);
  assert!(!xml.contains("rpadding"), "{xml}");
}

/// A named rule is a bottom-attached one-column array, the name above the rule at its left edge, no name after it
/// (mathpartir.sty:307-311; 1808.02010 S6.F3).
#[test]
fn mathpartir_rule_name_above_flush_left() {
  let xml = xml_of(repro!("mathpartir_layout_min"));
  assert_eq!(
    math_attr(&xml, "tex")[2],
    concat!(
      r"\displaystyle\begin{array}[b]{@{}l@{}}\hbox{\small\small{Eq-Sym}}\\&#10;",
      r"\displaystyle\frac{\displaystyle\chi\equiv\gamma}{\displaystyle\gamma\equiv\chi}\end{array}"
    )
  );
  assert_eq!(xml_elements(&xml, "XMArray", &[r#"vattach="bottom""#]), [
    concat!(
      r#"<XMArray role="ARRAY" vattach="bottom" xml:id="p1.m1.1.1"><XMRow xml:id="p1.m1.1.1.1">"#,
      r#"<XMCell align="left" xml:id="p1.m1.1.1.1.1"><XMText xml:id="p1.m1.1.1.1.1.1">"#,
      r#"<text font="smallcaps" fontsize="90%" xml:id="p1.m1.1.1.1.1.1.1">Eq-Sym</text></XMText></XMCell></XMRow>"#,
      r#"<XMRow xml:id="p1.m1.1.1.2"><XMCell align="left" xml:id="p1.m1.1.1.2.1"><XMApp xml:id="p1.m1.1.1.2.1.1">"#,
      r#"<XMTok mathstyle="display" meaning="divide" role="FRACOP"/><XMApp xml:id="p1.m1.1.1.2.1.1.2">"#,
      r#"<XMTok meaning="equivalent-to" name="equiv" role="RELOP">≡</XMTok>"#,
      r#"<XMTok font="italic" name="chi" role="UNKNOWN">χ</XMTok>"#,
      r#"<XMTok font="italic" name="gamma" role="UNKNOWN">γ</XMTok></XMApp><XMApp xml:id="p1.m1.1.1.2.1.1.3">"#,
      r#"<XMTok meaning="equivalent-to" name="equiv" role="RELOP">≡</XMTok>"#,
      r#"<XMTok font="italic" name="gamma" role="UNKNOWN">γ</XMTok>"#,
      r#"<XMTok font="italic" name="chi" role="UNKNOWN">χ</XMTok></XMApp></XMApp></XMCell></XMRow></XMArray>"#
    )
  ]);
}

/// The name hooks take effect (mathpartir.sty:411-421): a document's `\TirNameStyle` (bold) and `\LabTirName`
/// (italic, the `lab` key, :346), `rightstyle` (:350); `left`/`right`/`LEFT`/`RIGHT` (:358-370) and `sep` (:344);
/// an inline rule is in display style; `\TirName` in text.
#[test]
fn mathpartir_name_hooks_take_effect() {
  let xml = xml_of(repro!("mathpartir_name_hooks"));
  assert_eq!(math_attr(&xml, "tex"), [
    r"\begin{array}[b]{@{}l@{}}\hbox{\small{Name}}\\&#10;\displaystyle\frac{\displaystyle a}{\displaystyle b}\end{array}",
    r"\displaystyle\frac{\displaystyle c}{\displaystyle d}",
    r"\displaystyle\begin{array}[b]{@{}l@{}}\hbox{X}\\&#10;\displaystyle\frac{\displaystyle e}{\displaystyle f}\end{array}",
    r"\displaystyle\hbox{\small{L}}\quad\frac{\displaystyle g}{\displaystyle h}",
    r"\displaystyle\frac{\displaystyle i}{\displaystyle j}\quad\hbox{\small{R}}",
    r"\displaystyle{LL}\quad\frac{\displaystyle k}{\displaystyle l}\quad{RR}",
    r"\displaystyle\frac{\displaystyle p\hskip 40.00006ptq}{\displaystyle r}",
  ]);
  assert_eq!(math_attr(&xml, "text"), [
    "Array[[[Name]], [a / b]]",
    "c / d",
    "Array[[[X]], [e / f]]",
    "fragments@([L], g / h)",
    "fragments@(i / j, [R])",
    "fragments@(L * L, k / l, R * R)",
    "fragments@(p, q) / r",
  ]);
  assert_eq!(xml_elements(&xml, "text", &[]), [
    r#"<text font="bold" fontsize="90%" xml:id="S0.Ex1.m1.1.1.1.1.1.1">Name</text>"#,
    r#"<text font="italic" xml:id="p1.m2.1.1.1.1.1.1">X</text>"#,
    r#"<text font="bold" fontsize="90%" xml:id="p1.m3.1.1">L</text>"#,
    r#"<text font="italic" fontsize="90%" xml:id="p1.m4.2.1">R</text>"#,
    r#"<text font="bold" fontsize="90%" xml:id="p1.3.1">Rule</text>"#,
  ]);
  assert_eq!(xml_elements(&xml, "XMHint", &[r#"width="40pt""#]), [
    r#"<XMHint name="qqqquad" role="PUNCT" width="40pt" xml:id="p1.m6.3.1.2.2.1"/>"#
  ]);
}
