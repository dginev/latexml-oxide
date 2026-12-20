//! Red/green guards for batch AMSTHMMARKS: a class the amsthm binding's signature routed (OXIDIZED_DESIGN_DIVERGENCES
//! #1279) defines its own proof end marks while it is read (`state::SignatureRoutedRead`, DG 2026-12-20): its
//! `\newcommand`/`\providecommand` of `\qedsymbol`, `\qed`, `\mathqed`, `\textsquare` define them, unless the mark takes
//! parameters or holds a `\par`. Our own amsthm `\qed` keeps Perl's ∎. Repros
//! `tools/perfect_kernel/repros/class-bindings/amsthm_inlined/`, `package-bindings/amsthm_document_qedsymbol_*`.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/class-bindings/amsthm_inlined/",
      $path
    ))
  };
}

/// The class's `\providecommand{\qedsymbol}` defines it: nyjm.cls:1822's `\textsquare` (1410.0062, univzil.cls:1286
/// math0511496; pdflatex "Proof. Clear from the axioms. □", 0 `!`), the preamble's `\providecommand` keeping it; its
/// `\newcommand{\mathqed}` (nyjm.cls:1697, icmart.cls:1195) a math `\qed`'s □ (pdflatex "x = 1 □ and text. □", 0 `!`;
/// c85c2264753: ∎). MAIN1407: ∎. No-regression: under `noamsfonts` (nyjm.cls:1819; icmart.cls:1361, math0512035) its
/// `\qedsymbol` is amsthm's own `\openbox`, which the binding owns: ∎ (Perl amsthm.sty.ltxml:133; pdflatex the drawn
/// box, row RULEBOX).
#[test]
fn routed_class_marks_are_its_own() {
  for (tex, proof) in [
    (
      repro!("copy_qedsymbol_textsquare_is_the_copys.tex"),
      TEXTSQUARE,
    ),
    (repro!("copy_mathqed_is_the_copys.tex"), MATHQED),
    (repro!("copy_qedsymbol_openbox_is_the_copys.tex"), OPENBOX),
  ] {
    let (log, xml) = convert_files_with(
      tex,
      &[("nyjmqed.cls", repro!("nyjmqed.cls"))],
      Some(PRELOAD),
    );
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_element(&xml, "proof", &["xml:id=\"id1\""], proof);
  }
}

const TEXTSQUARE: &str = r#"<proof xml:id="id1">
    <title class="ltx_runin" font="italic">Proof.</title>
    <para xml:id="p1">
      <p xml:id="p1.1"><text xml:id="p1.1.1">Clear from the axioms. <text xml:id="p1.1.1.1"/>  <text xml:id="p1.1.1.2">□</text></text></p>
    </para>
  </proof>"#;

const MATHQED: &str = r#"<proof xml:id="id1">
    <title class="ltx_runin" font="italic">Proof.</title>
    <para xml:id="p1">
      <p xml:id="p1.1"><text xml:id="p1.1.1">Inline <Math mode="inline" tex="x=1\quad\hbox{\char 3\relax}" text="fragments@(x = 1, [□])" xml:id="p1.m1">
            <XMath xml:id="p1.m1.3">
              <XMDual xml:id="p1.m1.3.1">
                <XMApp xml:id="p1.m1.3.1.1">
                  <XMTok meaning="fragments"/>
                  <XMRef idref="p1.m1.1" xml:id="p1.m1.3.1.1.2"/>
                  <XMRef idref="p1.m1.2" xml:id="p1.m1.3.1.1.3"/>
                </XMApp>
                <XMWrap xml:id="p1.m1.3.1.2">
                  <XMApp xml:id="p1.m1.1">
                    <XMTok meaning="equals" role="RELOP">=</XMTok>
                    <XMTok font="italic" role="UNKNOWN">x</XMTok>
                    <XMTok meaning="1" role="NUMBER">1</XMTok>
                  </XMApp>
                  <XMHint name="quad" role="PUNCT" width="10pt" xml:id="p1.m1.3.1.2.1"/>
                  <XMText xml:id="p1.m1.2">□</XMText>
                </XMWrap>
              </XMDual>
            </XMath>
          </Math> and text.
<text xml:id="p1.1.1.1"/>  <text xml:id="p1.1.1.2">□</text></text></p>
    </para>
  </proof>"#;

const OPENBOX: &str = r#"<proof xml:id="id1">
    <title class="ltx_runin" font="italic">Proof.</title>
    <para xml:id="p1">
      <p xml:id="p1.1"><text xml:id="p1.1.1">Clear from the axioms. <text xml:id="p1.1.1.1"/>  <text xml:id="p1.1.1.2">∎</text></text></p>
    </para>
  </proof>"#;

/// A routed class's mark taking parameters or holding a `\par` keeps the binding's ∎, with an Info (the A1 body check);
/// pdflatex prints "QED" for both, 0 `!`. No-regression of the refusal (MAIN1407: ∎, no Info).
#[test]
fn routed_class_mark_with_parameter_or_par_is_refused() {
  for (tex, refused) in [
    (
      repro!("copy_qedsymbol_with_parameter_is_refused.tex"),
      "parameters",
    ),
    (repro!("copy_qedsymbol_with_par_is_refused.tex"), "a \\par"),
  ] {
    let (log, xml) = convert_files_with(
      tex,
      &[("refusedqed.cls", repro!("refusedqed.cls"))],
      Some(PRELOAD),
    );
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_element(&xml, "proof", &["xml:id=\"id1\""], REFUSED);
    let info = format!(
      "Info:provide:\\qedsymbol \\qedsymbol keeps LaTeXML's definition: the paper's refusedqed.cls defines this mark \
       with {refused}"
    );
    assert_eq!(log.matches(info.as_str()).count(), 1, "{log}");
  }
}

const REFUSED: &str = r#"<proof xml:id="id1">
    <title class="ltx_runin" font="italic">Proof.</title>
    <para xml:id="p1">
      <p xml:id="p1.1"><text xml:id="p1.1.1">Clear from the axioms. <text xml:id="p1.1.1.1"/>  <text xml:id="p1.1.1.2">∎</text></text></p>
    </para>
  </proof>"#;

/// No-regression (DG 2026-12-20): an `article` + amsthm document's `\renewcommand{\qedsymbol}{QED}` leaves our proof's ∎
/// (Perl's, amsthm.sty.ltxml), where pdflatex prints "QED": the class marks are admitted only in a routed class's read.
#[test]
fn document_qedsymbol_keeps_perls_mark() {
  let (log, xml) = convert_files_with(
    include_str!(
      "../../../tools/perfect_kernel/repros/package-bindings/amsthm_document_qedsymbol_keeps_perls_mark.tex"
    ),
    &[],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "proof", &["xml:id=\"id1\""], DOCUMENT);
}

const DOCUMENT: &str = r#"<proof xml:id="id1">
    <title class="ltx_runin" font="italic">Proof.</title>
    <para xml:id="p1">
      <p xml:id="p1.1"><text xml:id="p1.1.1">Clear from the axioms. ∎</text></p>
    </para>
  </proof>"#;
