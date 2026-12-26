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
/// separation: display style, so the 2em skip, a `\qquad` of its font, is 16.4pt, a PUNCT hint between two formulae rather
/// than padding of the token before it (2210.08663 S2.F3). The first rule's reading stays wrong: the premises are read
/// inside one colon chain, `fragments@(C _ 1, Gamma)` (row MPRPARSE).
#[test]
fn mathpartir_premises_keep_their_separation() {
  let xml = xml_of(repro!("mathpartir_layout_min"));
  assert_eq!(math_attr(&xml, "tex")[..2], [
    r"\frac{\displaystyle\Gamma\vdash a_{1}:C_{1}\qquad\Gamma\vdash a_{2}:C_{2}}{\displaystyle d}",
    r"\begin{array}[]{l}\displaystyle\frac{\displaystyle a_{1}:C_{1}\qquad\Gamma\vdash b}{\displaystyle c}\end{array}",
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

/// In a `{mathpar}`, `\par` in an `\mbox` of a rule is `\mpr@andcr` (two em spaces) also in the stub's own arrays, a
/// named rule's and the stacked premise rows', which are mathpartir's boxes (:179-199, :307-311), not tabulars; a
/// document's `{array}` in a premise restores `\par` (`\@array`), "aabb" (review of MPRLAYOUT; row MPRSTACKARRAY).
#[test]
fn mathpartir_own_arrays_keep_par() {
  let xml = xml_of(repro!("mathpartir_own_arrays_keep_par"));
  let em2 = "aa\u{2003}\u{2003}bb";
  assert_eq!(xml_elements(&xml, "XMText", &[]), [
    concat!(
      r#"<XMText xml:id="m1.1.1.1.1.1"><text font="smallcaps" fontsize="90%" xml:id="m1.1.1.1.1.1.1">Nm</text>"#,
      "</XMText>"
    ),
    format!(r#"<XMText xml:id="m1.1.1.2.1.1.2.3">{em2}</XMText>"#).as_str(),
    format!(r#"<XMText xml:id="m2.1.1.2.2.1.1">{em2}</XMText>"#).as_str(),
    concat!(
      r#"<XMText xml:id="m3.1.1.1.1.1"><text font="smallcaps" fontsize="90%" xml:id="m3.1.1.1.1.1.1">Mm</text>"#,
      "</XMText>"
    ),
    format!(r#"<XMText xml:id="m3.1.1.2.1.1.2.2.1.1">{em2}</XMText>"#).as_str(),
    concat!(
      r#"<XMText xml:id="m4.1.1.1.1.1"><text font="smallcaps" fontsize="90%" xml:id="m4.1.1.1.1.1.1">Ar</text>"#,
      "</XMText>"
    ),
    r#"<XMText xml:id="m4.1.1.2.1.1.2.1.1.1">aabb</XMText>"#,
    format!(r#"<XMText xml:id="m5.1.1.2.3">{em2}</XMText>"#).as_str(),
  ]);
}

/// `\mprset` sets mathpartir's keys (mathpartir.sty:318-335): `sep` the pieces' skip, `leftstyle`/`rightstyle` the
/// name hooks, in its group; the layout keys are taken without error (review of MPRLAYOUT, probe f1).
#[test]
fn mathpartir_mprset_keys_take_effect() {
  let xml = xml_of(repro!("mathpartir_mprset_keys"));
  assert_eq!(math_attr(&xml, "tex"), [
    r"\frac{\displaystyle a\enskip b}{\displaystyle c}",
    r"\begin{array}[b]{@{}l@{}}\hbox{\small{Lt}}\\&#10;\displaystyle\frac{\displaystyle d}{\displaystyle e}\end{array}",
    r"\frac{\displaystyle f}{\displaystyle g}\quad\hbox{\small{Rt}}",
    r"\begin{array}[b]{@{}l@{}}\hbox{\small\small{N}}\\&#10;\displaystyle\frac{\displaystyle h\enskip i}{\displaystyle j}\end{array}",
  ]);
  assert_eq!(xml_elements(&xml, "text", &[]), [
    r#"<text font="italic" fontsize="90%" xml:id="S0.Ex2.m1.1.1.1.1.1.1">Lt</text>"#,
    r#"<text font="bold" fontsize="90%" xml:id="S0.Ex3.m1.2.1">Rt</text>"#,
    r#"<text font="smallcaps" fontsize="90%" xml:id="S0.Ex4.m1.1.1.1.1.1.1">N</text>"#,
  ]);
}
