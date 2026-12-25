//! Red/green guards for batch SIUNITROBUST: the body of a `\DeclareSIUnit` unit is expanded partially when the unit
//! collapses to the units it names (Perl siunitx.sty.ltxml:1226-1230 `ExpandPartially`; siunitx.sty:6596-6613 tests it
//! with `\protected@edef`), so a protected command in it stays for typesetting instead of being read expand-only.
use latexml::util::test::assert_element;

use super::perfect_kernel_batch57::assert_elements;

/// acro's `\acl` (a document command) in a unit body: "10 × 400 Gbit/s" (pdflatex). Fully expanded, its
/// non-expandable internals raised 9 errors here and looped the whole papers to `Fatal:Timeout:PushbackLimit`
/// (2507.15382, 2606.10708). Distinct from the guard below: a real package's command, in math. Repro
/// package-bindings/siunitx_unit_body_acronym.
#[test]
fn batchsiunitrobust_unit_body_acronym() {
  if !super::perfect_kernel_batchsiuraw::siunitx_is_read_itself() {
    return;
  }
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_unit_body_acronym.tex"
  );
  let xml = assert_elements(tex, "ar5iv.sty", (0, 0), &[]);
  assert_element(
    &xml,
    "Math",
    &[r#"xml:id="p1.m1""#],
    r#"<Math mode="inline" tex="10\times 400\text{\,}\mathrm{G{bit}/s}" text="10 * (400 * gbps)" xml:id="p1.m1"><XMath xml:id="p1.m1.4"><XMApp xml:id="p1.m1.4.1"><XMTok meaning="times" role="MULOP">×</XMTok><XMTok meaning="10" role="NUMBER">10</XMTok><XMApp xml:id="p1.m1.4.1.3"><XMText meaning="times" role="MULOP" xml:id="p1.m1.1"> </XMText><XMTok meaning="400" role="NUMBER">400</XMTok><XMApp class="ltx_unit" meaning="gbps" role="ID" xml:id="p1.m1.3"><XMTok meaning="divide" role="MULOP">/</XMTok><XMTok role="UNKNOWN">Gbit</XMTok><XMTok role="UNKNOWN">s</XMTok></XMApp></XMApp></XMApp></XMath></Math>"#,
  );
}

/// A `\NewDocumentCommand` whose body defines a macro, in a unit body (the witnesses' generic shape): "400 Gbit/s",
/// and a unit naming that unit collapses to kilo over it, "7 kbit" (pdflatex). Red: `\tmp` undefined.
/// Distinct from the guard above: the generic protected command, in text, and the nested unit whose inner unit falls
/// back. Repro package-bindings/siunitx_unit_body_document_command.
#[test]
fn batchsiunitrobust_unit_body_document_command() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_unit_body_document_command.tex"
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
