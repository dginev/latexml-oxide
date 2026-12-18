//! Red/green guards for batch SIUNITDRC: a declared unit's collapse expands its body partially with `\protect` let to
//! `\@unexpandable@protect`, as siunitx's own symbolic test, a `\protected@edef` (siunitx.sty:6596-6613), so a
//! `\DeclareRobustCommand` command or a `\newcommand` with an optional argument in the body stays for typesetting.
use latexml::util::test::{assert_element, xml_element};

use super::perfect_kernel_batch57::assert_elements;

/// A `\DeclareRobustCommand` whose body defines a macro, in a unit body: "400 Gbit/s", and kilo over a unit whose
/// body is that command, "7 kbit" (pdflatex). Red: `\tmp` undefined (`\protect` was `\relax`, so the collapse went on
/// into `\bitname␣`). Distinct: the `\protect\cmd␣` path. Repro package-bindings/siunitx_unit_body_robust_command.
#[test]
fn batchsiunitdrc_unit_body_robust_command() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_unit_body_robust_command.tex"
  );
  let xml = assert_elements(tex, "ar5iv.sty", (0, 0), &[]);
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">A rate of <Math mode="inline" tex="400\text{\,}\mathrm{Gbit/s}" text="400 * gbps" xml:id="p1.m1"><XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="400" role="NUMBER">400</XMTok><XMApp class="ltx_unit" meaning="gbps" role="ID" xml:id="p1.m1.3"><XMTok meaning="divide" role="MULOP">/</XMTok><XMTok role="UNKNOWN">Gbit</XMTok><XMTok role="UNKNOWN">s</XMTok></XMApp></XMApp></XMath></Math> here.</p>"#,
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p2.1""#],
    r#"<p xml:id="p2.1">A size of <Math mode="inline" tex="7\text{\,}\mathrm{kbit}" text="7 * kilobt" xml:id="p2.m1"><XMath xml:id="p2.m1.4"><XMApp xml:id="p2.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p2.m1.1"> </XMText><XMTok meaning="7" role="NUMBER">7</XMTok><XMTok class="ltx_unit" meaning="kilobt" role="ID">kbit</XMTok></XMApp></XMath></Math> here.</p>"#,
  );
}

/// A `\newcommand` with an optional argument in a unit body, the default and a given value: "400 Gbit/s and 3
/// Gbyte/s" (pdflatex). Red: `\tmp` undefined. Distinct from the guard above: no `\protect` in the body; latex.ltx's
/// `\@protected@testopt` tests `\protect` against `\@typeset@protect`. Repro
/// package-bindings/siunitx_unit_body_optional_argument.
#[test]
fn batchsiunitdrc_unit_body_optional_argument() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_unit_body_optional_argument.tex"
  );
  let xml = assert_elements(tex, "ar5iv.sty", (0, 0), &[]);
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">A rate of <Math mode="inline" tex="400\text{\,}\mathrm{Gbit/s}" text="400 * gbps" xml:id="p1.m1"><XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="400" role="NUMBER">400</XMTok><XMApp class="ltx_unit" meaning="gbps" role="ID" xml:id="p1.m1.3"><XMTok meaning="divide" role="MULOP">/</XMTok><XMTok role="UNKNOWN">Gbit</XMTok><XMTok role="UNKNOWN">s</XMTok></XMApp></XMApp></XMath></Math> and <Math mode="inline" tex="3\text{\,}\mathrm{Gbyte/s}" text="3 * gbyps" xml:id="p1.m2"><XMath xml:id="p1.m2.4"><XMApp xml:id="p1.m2.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m2.1"> </XMText><XMTok meaning="3" role="NUMBER">3</XMTok><XMApp class="ltx_unit" meaning="gbyps" role="ID" xml:id="p1.m2.3"><XMTok meaning="divide" role="MULOP">/</XMTok><XMTok role="UNKNOWN">Gbyte</XMTok><XMTok role="UNKNOWN">s</XMTok></XMApp></XMApp></XMath></Math> here.</p>"#,
  );
}

/// hepunits' `\eVc` and `\MeVcsq` under siunitx v2, prefixed and declared with a prefix: "1 GeV/c", "3 GeV/c", "2
/// MeV/c2" (pdflatex). Red: 11 errors (`\equal` undefined, an incomplete `\ifthenelse`); in 2211.02491 a
/// PushbackLimit Fatal and no output. Distinct: a real package's command (hepunits.sty:112-120 `\@eVoverc`, an
/// `\ensuremath` with `\ifthenelse`), reached through a prefix's collapse. The warning is siunitx's removed
/// `detect-display-math` (hepunits.sty:36). The units read "GeV/c" and "MeV/c²" (SIUNITPRESCAT: the presentation
/// kept as Tokens; `\eV` inside `\@eVoverc` a unit under v2, SIUNITFALLBACKUNITS). Repro
/// package-bindings/hepunits_v2_unit_optional_argument_command.
#[test]
fn batchsiunitdrc_hepunits_unit_optional_argument_command() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/hepunits_v2_unit_optional_argument_command.tex"
  );
  let xml = assert_elements(tex, "ar5iv.sty", (0, 1), &[]);
  assert_eq!(
    without_tex(&xml_element(&xml, "p", &[r#"xml:id="p1.1""#]).expect("the paragraph")),
    r#"<p xml:id="p1.1">A momentum of <Math mode="inline" text="1 * gigaeVc" xml:id="p1.m1"><XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="1" role="NUMBER">1</XMTok><XMApp class="ltx_unit" meaning="gigaeVc" role="ID" xml:id="p1.m1.3"><XMTok meaning="divide" role="MULOP" rpadding="-1.7pt">/</XMTok><XMApp xml:id="p1.m1.3.2"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN">G</XMTok><XMText rpadding="-2.2pt" xml:id="p1.m1.3.2.3">eV</XMText></XMApp><XMTok font="italic" role="UNKNOWN">c</XMTok></XMApp></XMApp></XMath></Math> here.</p>"#,
  );
  assert_eq!(
    without_tex(&xml_element(&xml, "p", &[r#"xml:id="p2.1""#]).expect("the paragraph")),
    r#"<p xml:id="p2.1">Masses of <Math mode="inline" text="3 * gigaeVc" xml:id="p2.m1"><XMath xml:id="p2.m1.4"><XMApp xml:id="p2.m1.4.1"><XMText meaning="times" role="MULOP" xml:id="p2.m1.1"> </XMText><XMTok meaning="3" role="NUMBER">3</XMTok><XMApp class="ltx_unit" meaning="gigaeVc" role="ID" xml:id="p2.m1.3"><XMTok meaning="divide" role="MULOP" rpadding="-1.7pt">/</XMTok><XMApp xml:id="p2.m1.3.2"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN">G</XMTok><XMText rpadding="-2.2pt" xml:id="p2.m1.3.2.3">eV</XMText></XMApp><XMTok font="italic" role="UNKNOWN">c</XMTok></XMApp></XMApp></XMath></Math> and <Math mode="inline" text="2 * megaeVcsq" xml:id="p2.m2"><XMath xml:id="p2.m2.4"><XMApp xml:id="p2.m2.4.1"><XMText meaning="times" role="MULOP" xml:id="p2.m2.1"> </XMText><XMTok meaning="2" role="NUMBER">2</XMTok><XMApp class="ltx_unit" meaning="megaeVcsq" role="ID" xml:id="p2.m2.3"><XMTok meaning="divide" role="MULOP" rpadding="-1.7pt">/</XMTok><XMApp xml:id="p2.m2.3.2"><XMTok meaning="times" role="MULOP">⁢</XMTok><XMTok role="UNKNOWN">M</XMTok><XMText rpadding="-2.2pt" xml:id="p2.m2.3.2.3">eV</XMText></XMApp><XMApp xml:id="p2.m2.3.3"><XMTok role="SUPERSCRIPTOP" scriptpos="post1"/><XMTok font="italic" role="UNKNOWN">c</XMTok><XMTok fontsize="70%" meaning="2" role="NUMBER">2</XMTok></XMApp></XMApp></XMApp></XMath></Math> here.</p>"#,
  );
}

/// `element` without its `tex` attributes: the reversion of hepunits' expanded `\@eVoverc` (its `\mkern` glue) is not
/// pinned, the unit's content is.
fn without_tex(element: &str) -> String {
  let mut out = String::new();
  let mut rest = element;
  while let Some(at) = rest.find(" tex=\"") {
    out.push_str(&rest[..at]);
    let value = &rest[at + 6..];
    rest = &value[value.find('"').map_or(value.len(), |end| end + 1)..];
  }
  out.push_str(rest);
  out
}
