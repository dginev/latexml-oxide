//! Guards for MATHKLUDGEHINT: a space of 10pt or more between two items is a virtual PUNCT (MathParser.pm:476-487),
//! which stays in the list when the formula does not parse, as Perl's `parse_kludge` re-filters the list and appends it
//! (:530-566). Repros under `tools/perfect_kernel/repros/`; witnesses 1808.02010 (S8.F6, S8.F7: mathpartir premises
//! glued), 2210.05420 (S4.SS1).
use latexml::util::test::{convert_with, xml_elements};

use super::perfect_kernel_batch46::{convert_html_with, error_count, warning_count};

macro_rules! repro {
  ($dir:literal, $name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/",
      $dir,
      "/",
      $name,
      ".tex"
    ))
  };
}

/// An unparsed formula keeps its `\qquad`s (R1) and its `\quad` (R3), at the threshold, as PUNCT hints where they
/// stood; a 9pt space is the padding of the item before it (R4), as in Perl. R2 parses (a no-regression row).
#[test]
fn wide_space_stays_in_an_unparsed_formula() {
  let (log, xml) = convert_with(
    repro!("math-parse", "wide_space_in_an_unparsed_formula"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 3), "{log}");
  let xmath = xml_elements(&xml, "XMath", &[]);
  assert_eq!(xmath.len(), 4, "{xml}");
  assert_eq!([&xmath[0], &xmath[2], &xmath[3]], [
    concat!(
      r#"<XMath xml:id="S0.Ex1.m1.1"><XMTok name="Sigma" role="UNKNOWN">Σ</XMTok>"#,
      r#"<XMTok meaning="proves" name="vdash" role="METARELOP">⊢</XMTok>"#,
      r#"<XMTok name="Gamma" role="UNKNOWN">Γ</XMTok>"#,
      r#"<XMHint name="qquad" role="PUNCT" width="20pt" xml:id="S0.Ex1.m1.1.4"/>"#,
      r#"<XMTok name="Gamma" role="UNKNOWN">Γ</XMTok><XMTok role="PUNCT">;</XMTok>"#,
      r#"<XMTok name="Sigma" role="UNKNOWN">Σ</XMTok>"#,
      r#"<XMTok meaning="proves" name="vdash" role="METARELOP">⊢</XMTok>"#,
      r#"<XMTok font="italic" name="tau" role="UNKNOWN">τ</XMTok>"#,
      r#"<XMTok name="colon" role="METARELOP">:</XMTok><XMTok name="colon" role="METARELOP">:</XMTok>"#,
      r#"<XMTok name="star" role="MULOP">⋆</XMTok>"#,
      r#"<XMHint name="qquad" role="PUNCT" width="20pt" xml:id="S0.Ex1.m1.1.13"/>"#,
      r#"<XMTok font="italic" role="UNKNOWN">x</XMTok>"#,
      r#"<XMTok meaning="not-element-of" name="not-in" role="RELOP">∉</XMTok>"#,
      r#"<XMTok name="Gamma" role="UNKNOWN">Γ</XMTok></XMath>"#,
    ),
    concat!(
      r#"<XMath xml:id="S0.Ex3.m1.1"><XMTok name="Sigma" role="UNKNOWN">Σ</XMTok>"#,
      r#"<XMTok meaning="proves" name="vdash" role="METARELOP">⊢</XMTok>"#,
      r#"<XMTok name="Gamma" role="UNKNOWN">Γ</XMTok>"#,
      r#"<XMHint name="quad" role="PUNCT" width="10pt" xml:id="S0.Ex3.m1.1.4"/>"#,
      r#"<XMTok name="Gamma" role="UNKNOWN">Γ</XMTok><XMTok role="PUNCT">;</XMTok>"#,
      r#"<XMTok name="Sigma" role="UNKNOWN">Σ</XMTok>"#,
      r#"<XMTok meaning="proves" name="vdash" role="METARELOP">⊢</XMTok>"#,
      r#"<XMTok font="italic" name="tau" role="UNKNOWN">τ</XMTok>"#,
      r#"<XMTok name="colon" role="METARELOP">:</XMTok><XMTok name="colon" role="METARELOP">:</XMTok>"#,
      r#"<XMTok name="star" role="MULOP">⋆</XMTok></XMath>"#,
    ),
    concat!(
      r#"<XMath xml:id="S0.Ex4.m1.1"><XMTok name="Sigma" role="UNKNOWN">Σ</XMTok>"#,
      r#"<XMTok meaning="proves" name="vdash" role="METARELOP">⊢</XMTok>"#,
      r#"<XMTok name="Gamma" role="UNKNOWN" rpadding="9.0pt">Γ</XMTok>"#,
      r#"<XMTok name="Gamma" role="UNKNOWN">Γ</XMTok><XMTok role="PUNCT">;</XMTok>"#,
      r#"<XMTok name="Sigma" role="UNKNOWN">Σ</XMTok>"#,
      r#"<XMTok meaning="proves" name="vdash" role="METARELOP">⊢</XMTok>"#,
      r#"<XMTok font="italic" name="tau" role="UNKNOWN">τ</XMTok>"#,
      r#"<XMTok name="colon" role="METARELOP">:</XMTok><XMTok name="colon" role="METARELOP">:</XMTok>"#,
      r#"<XMTok name="star" role="MULOP">⋆</XMTok></XMath>"#,
    ),
  ]);
  assert_eq!(xml_elements(&xml, "XMHint", &[]), [
    r#"<XMHint name="qquad" role="PUNCT" width="20pt" xml:id="S0.Ex1.m1.1.4"/>"#,
    r#"<XMHint name="qquad" role="PUNCT" width="20pt" xml:id="S0.Ex1.m1.1.13"/>"#,
    r#"<XMHint name="qquad" role="PUNCT" width="20pt" xml:id="S0.Ex2.m1.3.1.2.1"/>"#,
    r#"<XMHint name="quad" role="PUNCT" width="10pt" xml:id="S0.Ex3.m1.1.4"/>"#,
  ]);
}

/// A failed argument keeps its `\qquad`: one its formula's lexer reads again (a subscript, A) and one kludged at the
/// formula's end (a numerator, B).
#[test]
fn wide_space_stays_in_a_failed_argument() {
  let (log, xml) = convert_with(
    repro!("math-parse", "wide_space_in_a_failed_argument"),
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 3), "{log}");
  assert_eq!(xml_elements(&xml, "XMArg", &[]), [
    concat!(
      r#"<XMArg rule="Subscript" xml:id="S0.Ex1.m1.1.2.1">"#,
      r#"<XMTok fontsize="70%" name="Sigma" role="UNKNOWN">Σ</XMTok>"#,
      r#"<XMTok fontsize="70%" meaning="proves" name="vdash" role="METARELOP">⊢</XMTok>"#,
      r#"<XMTok fontsize="70%" name="Gamma" role="UNKNOWN">Γ</XMTok>"#,
      r#"<XMHint name="quad" role="PUNCT" width="16.4pt" xml:id="S0.Ex1.m1.1.2.1.4"/>"#,
      r#"<XMTok fontsize="70%" name="Gamma" role="UNKNOWN">Γ</XMTok>"#,
      r#"<XMTok fontsize="70%" role="PUNCT">;</XMTok>"#,
      r#"<XMTok fontsize="70%" name="Sigma" role="UNKNOWN">Σ</XMTok>"#,
      r#"<XMTok fontsize="70%" meaning="proves" name="vdash" role="METARELOP">⊢</XMTok>"#,
      r#"<XMTok font="italic" fontsize="70%" name="tau" role="UNKNOWN">τ</XMTok>"#,
      r#"<XMTok fontsize="70%" name="colon" role="METARELOP">:</XMTok>"#,
      r#"<XMTok fontsize="70%" name="colon" role="METARELOP">:</XMTok>"#,
      r#"<XMTok fontsize="70%" name="star" role="MULOP">⋆</XMTok></XMArg>"#,
    ),
    concat!(
      r#"<XMArg xml:id="S0.Ex2.m1.1.1.2"><XMTok name="Sigma" role="UNKNOWN">Σ</XMTok>"#,
      r#"<XMTok meaning="proves" name="vdash" role="METARELOP">⊢</XMTok>"#,
      r#"<XMTok name="Gamma" role="UNKNOWN">Γ</XMTok>"#,
      r#"<XMHint name="qquad" role="PUNCT" width="20pt" xml:id="S0.Ex2.m1.1.1.2.4"/>"#,
      r#"<XMTok name="Gamma" role="UNKNOWN">Γ</XMTok><XMTok role="PUNCT">;</XMTok>"#,
      r#"<XMTok name="Sigma" role="UNKNOWN">Σ</XMTok>"#,
      r#"<XMTok meaning="proves" name="vdash" role="METARELOP">⊢</XMTok>"#,
      r#"<XMTok font="italic" name="tau" role="UNKNOWN">τ</XMTok>"#,
      r#"<XMTok name="colon" role="METARELOP">:</XMTok><XMTok name="colon" role="METARELOP">:</XMTok>"#,
      r#"<XMTok name="star" role="MULOP">⋆</XMTok></XMArg>"#,
    ),
  ]);
}

/// The premises of an unparsed mathpartir rule, `\hskip\mpr@sep` apart (mathpartir.sty:177, :201-211), are 2em
/// `<mspace>`s apart on the page (1808.02010 S8.F6.m3 WF-Val).
#[test]
fn mathpartir_premises_stay_apart_when_unparsed() {
  let (log, html) = convert_html_with(
    repro!(
      "package-bindings",
      "mathpartir_premises_apart_when_unparsed"
    ),
    "--preload=ar5iv.sty",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 2), "{log}");
  assert_eq!(xml_elements(&html, "mspace", &[]), [
    r#"<mspace style="width:1em;" width="1em"></mspace>"#,
    r#"<mspace style="width:2em;" width="2em"></mspace>"#,
    r#"<mspace style="width:2em;" width="2em"></mspace>"#,
  ]);
}
