//! Red/green guards for batch AMSTHMMARKUP: a class read raw (OD #444) that inlines amsthm 2.20 — icmart.cls:929-1375
//! (math0512035), emsprocart.cls (math0612455), ap-jnmp.cls:1109-1118's `{proof}` alone (1209.0223) — loads the amsthm
//! binding first (content.rs `route_inlined_bindings`), whose locks refuse the copy's `\newtheorem` (one calling
//! `\@xnthm`, state.rs `copies_locked_interface`) and `{proof}` (OD #596). Its theorems were trivlists, their labels
//! on the section, every `\ref` printing the section's number. Repros
//! `tools/perfect_kernel/repros/class-bindings/amsthm_inlined/`.
use latexml::util::test::{assert_element, convert_files_with, xml_elements};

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

const COPY: &str = repro!("amsthmcopy.cls");

/// The copy's `\newtheorem` is refused: the theorem is the binding's, its label its own, so `\ref` prints 1 (pdflatex
/// "Theorem 1. … By Theorem 1, done.", 0 `!`).
#[test]
fn copy_newtheorem_is_the_bindings() {
  let (log, xml) = convert_files_with(
    repro!("copy_newtheorem_is_the_bindings.tex"),
    &[("amsthmcopy.cls", COPY)],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "theorem",
    &["xml:id=\"Thmtheorem1\""],
    r#"<theorem class="ltx_theorem_theorem" inlist="thm theorem:theorem" labels="LABEL:t:a" xml:id="Thmtheorem1">
    <tags>
      <tag>Theorem 1</tag>
      <tag role="refnum">1</tag>
      <tag role="typerefnum">Theorem 1</tag>
    </tags>
    <title class="ltx_runin"><tag><text font="bold" xml:id="Thmtheorem1.1">Theorem 1</text></tag><text font="bold" xml:id="Thmtheorem1.2">.</text></title>
    <para xml:id="Thmtheorem1.p1">
      <p xml:id="Thmtheorem1.p1.1"><text font="italic" xml:id="Thmtheorem1.p1.1.1">Every even number is a sum.</text></p>
    </para>
  </theorem>"#,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">By Theorem\u{a0}<ref labelref=\"LABEL:t:a\"/>, done.</p>",
  );
}

/// The binding's `\newtheorem` takes every form the copy's did: numbered within a section, on another theorem's
/// counter, starred (math0612455's aigroupoids.tex:65-87). pdflatex: "Definition 1.1. … Lemma 1.2. … Remark. … See
/// 1.1 and 1.2.", 0 `!`. The body fonts are not asserted: the copy's `\theoremstyle` and `\th@definition` replace the
/// binding's style (typography, FIDELITY_CHARTER §5; the definition body stays italic).
#[test]
fn copy_newtheorem_takes_every_form() {
  let (log, xml) = convert_files_with(
    repro!("copy_newtheorem_forms.tex"),
    &[("amsthmcopy.cls", COPY)],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let theorems: Vec<(String, String, String)> = xml_elements(&xml, "theorem", &[])
    .iter()
    .map(|theorem| {
      let attribute = |name: &str| {
        theorem
          .split_once(&format!(" {name}=\""))
          .and_then(|(_, rest)| rest.split_once('"'))
          .map_or(String::new(), |(value, _)| value.to_string())
      };
      let tags = theorem
        .split_once("<tags>")
        .and_then(|(_, rest)| rest.split_once("</tags>"))
        .map_or(String::new(), |(tags, _)| tags.to_string());
      (attribute("class"), attribute("labels"), tags)
    })
    .collect();
  assert_eq!(
    theorems,
    [
      (
        "ltx_theorem_defn".to_string(),
        "LABEL:d:a".to_string(),
        r#"<tag>Definition 1.1</tag><tag role="refnum">1.1</tag><tag role="typerefnum">Definition 1.1</tag>"#
          .to_string()
      ),
      (
        "ltx_theorem_lem".to_string(),
        "LABEL:l:b".to_string(),
        r#"<tag>Lemma 1.2</tag><tag role="refnum">1.2</tag><tag role="typerefnum">Lemma 1.2</tag>"#.to_string()
      ),
      (
        "ltx_theorem_rem".to_string(),
        String::new(),
        r#"<tag>Remark</tag><tag role="typerefnum">Remark</tag>"#.to_string()
      ),
    ],
    "{xml}"
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S1.p1.1\""],
    r#"<p xml:id="S1.p1.1">See <ref labelref="LABEL:d:a"/> and <ref labelref="LABEL:l:b"/>.</p>"#,
  );
}

/// A class with amsthm's `{proof}` alone (ap-jnmp.cls:1109-1118, 1209.0223) gets the binding's proof, titled by its
/// optional argument (pdflatex "Proof. Clear from the axioms. QED Sketch. Count. QED", 0 `!`). The end mark is the
/// binding's `\qedsymbol`, which the copy's `\providecommand` leaves.
#[test]
fn copy_proof_is_the_bindings() {
  let (log, xml) = convert_files_with(
    repro!("copy_proof_is_the_bindings.tex"),
    &[("proofcopy.cls", repro!("proofcopy.cls"))],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    xml_elements(&xml, "proof", &[]),
    [
      concat!(
        r#"<proof xml:id="id1"><title class="ltx_runin" font="italic">Proof.</title>"#,
        r#"<para xml:id="p1"><p xml:id="p1.1"><text xml:id="p1.1.1">Clear from the axioms. ∎</text></p></para>"#,
        "</proof>"
      ),
      concat!(
        r#"<proof xml:id="id2"><title class="ltx_runin" font="italic">Sketch.</title>"#,
        r#"<para xml:id="p2"><p xml:id="p2.1"><text xml:id="p2.1.1">Count. ∎</text></p></para>"#,
        "</proof>"
      ),
    ],
    "{xml}"
  );
}

/// The lock refuses only a copy of amsthm's `\newtheorem`: a class's own (IEEEtran.cls:5612, 1911.01952; asme2ej,
/// 2210.14434) goes through beside an inlined `{proof}` that loads the binding (pdflatex "Claim. Two is even. Proof.
/// Clear. QED", 0 `!`).
#[test]
fn class_own_newtheorem_goes_through() {
  let (log, xml) = convert_files_with(
    repro!("class_own_newtheorem_goes_through.tex"),
    &[("ownthm.cls", repro!("ownthm.cls"))],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(xml_elements(&xml, "theorem", &[]).is_empty(), "{xml}");
  assert_element(
    &xml,
    "para",
    &["xml:id=\"p1\""],
    r#"<para class="ltx_noindent" xml:id="p1">
    <p xml:id="p1.1"><text font="bold" xml:id="p1.1.1">Claim.</text>  Two is even.</p>
  </para>"#,
  );
  assert_element(
    &xml,
    "proof",
    &["xml:id=\"id1\""],
    r#"<proof xml:id="id1">
    <title class="ltx_runin" font="italic">Proof.</title>
    <para xml:id="p2">
      <p xml:id="p2.1"><text xml:id="p2.1.1">Clear. ∎</text></p>
    </para>
  </proof>"#,
  );
}

/// The theorem every refused copy leaves: the binding's, its `\ref` printing 1.
const THEOREM_ONE: &str = r#"<theorem class="ltx_theorem_theorem" inlist="thm theorem:theorem" labels="LABEL:t:a" xml:id="Thmtheorem1">
    <tags>
      <tag>Theorem 1</tag>
      <tag role="refnum">1</tag>
      <tag role="typerefnum">Theorem 1</tag>
    </tags>
    <title class="ltx_runin"><tag><text font="bold" xml:id="Thmtheorem1.1">Theorem 1</text></tag><text font="bold" xml:id="Thmtheorem1.2">.</text></title>
    <para xml:id="Thmtheorem1.p1">
      <p xml:id="Thmtheorem1.p1.1"><text font="italic" xml:id="Thmtheorem1.p1.1.1">Every even number is a sum.</text></p>
    </para>
  </theorem>"#;

/// The theorem a wrapper numbering within the section makes: "Theorem 1.1", its `\ref` printing 1.1.
const THEOREM_ONE_ONE: &str = r#"<theorem class="ltx_theorem_theorem" inlist="thm theorem:theorem" labels="LABEL:t:a" xml:id="S1.Thmtheorem1">
      <tags>
        <tag>Theorem 1.1</tag>
        <tag role="refnum">1.1</tag>
        <tag role="typerefnum">Theorem 1.1</tag>
      </tags>
      <title class="ltx_runin"><tag><text font="bold" xml:id="S1.Thmtheorem1.1">Theorem 1.1</text></tag><text font="bold" xml:id="S1.Thmtheorem1.2">.</text></title>
      <para xml:id="S1.Thmtheorem1.p1">
        <p xml:id="S1.Thmtheorem1.p1.1"><text font="italic" xml:id="S1.Thmtheorem1.p1.1.1">Every even number is a sum.</text></p>
      </para>
    </theorem>"#;

/// The lock refuses a package's copy of amsthm's `\newtheorem` after `\usepackage{amsthm}`, as it refuses a class's
/// (the lock is set whenever the binding loads, not only for a routed class; row AMSTHMCOPYSTY's `.sty` copies). Base:
/// 20 Errors: the kernel's `\@xnthm#1#2[#3]` (latex.ltx:17176), which the binding does not replace, reads the copy's
/// call. pdflatex "Theorem 1. … By Theorem 1, done.", 0 `!`.
#[test]
fn sty_copy_after_amsthm_is_refused() {
  let (log, xml) = convert_files_with(
    repro!("sty_copy_after_amsthm.tex"),
    &[("thmcall.sty", repro!("thmcall.sty"))],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "theorem", &["xml:id=\"Thmtheorem1\""], THEOREM_ONE);
  assert_element(
    &xml,
    "p",
    &["xml:id=\"p1.1\""],
    "<p xml:id=\"p1.1\">By Theorem\u{a0}<ref labelref=\"LABEL:t:a\"/>, done.</p>",
  );
}

/// A class's `\let\newtheorem` to a copy of amsthm's definer is refused as its `\renewcommand` is (state.rs `let_i`,
/// `copies_locked_interface`). Base: 20 Errors, the kernel's `\@xnthm#1#2[#3]` (latex.ltx:17176) reading the copy's
/// call. pdflatex "Theorem 1. … By Theorem 1, done.", 0 `!`.
#[test]
fn let_copy_is_refused() {
  let (log, xml) = convert_files_with(
    repro!("let_copy_is_refused.tex"),
    &[("letcopy.cls", repro!("letcopy.cls"))],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(&xml, "theorem", &["xml:id=\"Thmtheorem1\""], THEOREM_ONE);
}

/// A package wrapping the binding's `\newtheorem` (`\let` it, then `\renewcommand` adding `[section]`) beside a routed
/// class goes through: its body calls no `\@xnthm`, so it is no copy (a file's definition, decided by
/// `copies_locked_interface`). Base: a trivlist. pdflatex "Theorem 1.1. … By Theorem 1.1, done.", 0 `!`.
#[test]
fn sty_wrapper_goes_through() {
  let (log, xml) = convert_files_with(
    repro!("sty_wrapper_goes_through.tex"),
    &[
      ("amsthmcopy.cls", COPY),
      ("sectionwrap.sty", repro!("sectionwrap.sty")),
    ],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "theorem",
    &["xml:id=\"S1.Thmtheorem1\""],
    THEOREM_ONE_ONE,
  );
  assert_element(
    &xml,
    "p",
    &["xml:id=\"S1.p1.1\""],
    "<p xml:id=\"S1.p1.1\">By Theorem\u{a0}<ref labelref=\"LABEL:t:a\"/>, done.</p>",
  );
}

/// The document's own wrapper of `\newtheorem` beside a routed class goes through: the lock never holds against the
/// document (`redefinition_locked`'s origin test). Base: a trivlist. pdflatex "Theorem 1.1. … By Theorem 1.1, done.",
/// 0 `!`.
#[test]
fn document_wrapper_goes_through() {
  let (log, xml) = convert_files_with(
    repro!("document_wrapper_goes_through.tex"),
    &[("amsthmcopy.cls", COPY)],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "theorem",
    &["xml:id=\"S1.Thmtheorem1\""],
    THEOREM_ONE_ONE,
  );
}

/// RED (row AMSTHMCOPYQED): a routed class's own end mark (asl.cls:5200 `\newcommand{\qedsymbol}{\mbox{$\dashv$}}`,
/// 0705.0395) is the binding's ∎, as the binding loads first; pdflatex "Proof. Clear from the axioms. ⊣", 0 `!`. The
/// copy may supply it once the amsthm binding declares `\qedsymbol` a text name a signature-routed copy may supply
/// (FIDELITY_CHARTER §5).
#[test]
#[ignore = "RED: row AMSTHMCOPYQED (a routed copy's \\qedsymbol is the binding's)"]
fn copy_qedsymbol_is_the_copys_red() {
  let (log, xml) = convert_files_with(
    repro!("copy_qedsymbol_is_the_copys.tex"),
    &[("aslqed.cls", repro!("aslqed.cls"))],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "proof",
    &["xml:id=\"id1\""],
    r#"<proof xml:id="id1">
    <title class="ltx_runin" font="italic">Proof.</title>
    <para xml:id="p1">
      <p xml:id="p1.1"><text xml:id="p1.1.1">Clear from the axioms. <text xml:id="p1.1.1.1"/>  <text xml:id="p1.1.1.2"><Math mode="inline" tex="\dashv" text="does-not-prove" xml:id="p1.m1">
              <XMath xml:id="p1.m1.1">
                <XMTok meaning="does-not-prove" name="dashv" role="METARELOP">⊣</XMTok>
              </XMath>
            </Math></text></text></p>
    </para>
  </proof>"#,
  );
}
