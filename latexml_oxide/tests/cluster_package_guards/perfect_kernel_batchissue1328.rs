//! Issue 1328: apxproof's `\section` wrapper (apxproof.sty:476-477, `\let\axp@oldsection\section`,
//! `\def\section{\@ifstar\@section\@@section}`) was refused by the kernel's lock on `\section` (Perl too,
//! latex_constructs.pool.ltxml:566; KNOWN_PERL_ERRORS #1448), so `\axp@writesection` (:493-513) wrote no
//! "Proofs for Section N (title)" heading to the `.axp` and the appendix's proofs followed the last body section
//! (2411.16612). apxproof_sty.rs re-issues the file's definition in the deferring branch. Repros
//! `package-bindings/apxproof_section_wrapper*`, each pdflatex 0 `!`. The `.axp`'s blocks, now read after the heading's
//! `\makeatother`, keep their declared Unicode characters: apxproof_sty.rs extends the file's eight-bit loop
//! (apxproof.sty:215-226) to the native mouth's active characters above U+00FF (the last four guards).
use latexml::util::test::{assert_element, convert_files_with, element_count};

use super::perfect_kernel_batch46::{error_count, warning_count};

fn convert(tex: &str) -> String {
  let (log, xml) = convert_files_with(tex, &[], Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml
}

/// One section, one deferred proof: the appendix section A is titled "Proofs for Section 1 (A section)", its number a
/// reference to the label the wrapper puts on section 1, and holds the restated theorem and the proof; section 1 holds
/// neither (pdflatex "A Proofs for Section 1 (A section) / Theorem 1. A theorem. / Proof. A proof for a theorem.").
/// Red (MAIN1325): one section, the proof inside it.
#[test]
fn apxproof_writes_the_proofs_section_heading() {
  let xml = convert(include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/apxproof_section_wrapper.tex"
  ));
  assert_eq!(element_count(&xml, "section", &[]), 2, "{xml}");
  assert_element(
    &xml,
    "section",
    &[r#"xml:id="S1""#],
    r#"<section inlist="toc" labels="LABEL:axp@si" xml:id="S1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">§1</tag></tags><title><tag close=" ">1</tag>A section</title><theorem class="ltx_theorem_theorem" inlist="thm theorem:theorem" labels="LABEL:axp@ri" xml:id="Thmtheorem1"><tags><tag>Theorem 1</tag><tag role="refnum">1</tag><tag role="typerefnum">Theorem 1</tag></tags><title class="ltx_runin"><tag><text font="bold" xml:id="Thmtheorem1.1">Theorem 1</text></tag><text font="bold" xml:id="Thmtheorem1.2">.</text></title><para xml:id="Thmtheorem1.p1"><p xml:id="Thmtheorem1.p1.1"><text font="italic" xml:id="Thmtheorem1.p1.1.1">A theorem.</text></p></para></theorem><pagination role="newpage"/></section>"#,
  );
  assert_element(
    &xml,
    "section",
    &[r#"xml:id="A1""#],
    r#"<section inlist="toc" xml:id="A1"><tags><tag>A</tag><tag role="refnum">A</tag><tag role="typerefnum">§A</tag></tags><title><tag close=" ">A</tag>Proofs for Section <ref labelref="LABEL:axp@si"/> (A section)</title><theorem class="ltx_theorem_axptheoremrp" inlist="thm theorem:axp@theoremrp" xml:id="Thmaxptheoremrpx1"><tags><tag>Theorem</tag><tag role="typerefnum">Theorem</tag></tags><title class="ltx_runin"><tag><text font="bold" xml:id="Thmaxptheoremrpx1.1">Theorem</text></tag><text font="bold" xml:id="Thmaxptheoremrpx1.2"> </text>(<ref labelref="LABEL:axp@ri"/>)<text font="bold" xml:id="Thmaxptheoremrpx1.3">.</text></title><para xml:id="Thmaxptheoremrpx1.p1"><p xml:id="Thmaxptheoremrpx1.p1.1"><text font="italic" xml:id="Thmaxptheoremrpx1.p1.1.1">A theorem.</text></p></para></theorem><proof xml:id="A1.1"><title class="ltx_runin" font="italic">Proof.</title><para xml:id="A1.p1"><p xml:id="A1.p1.1"><text xml:id="A1.p1.1.1">A proof for a theorem. ∎</text></p></para></proof></section>"#,
  );
}

/// The issue's example, two sections with a deferred proof and `toappendix` text each: the wrapper's counter labels
/// each section, and each appendix group gets its own heading (pdflatex "A Proofs for Section 1 (A section)",
/// "B Proofs for Section 2 (Another section)", each with its theorem, proof and text). Red (MAIN1325): two sections,
/// both proofs and texts inside the second.
#[test]
fn apxproof_titles_each_sections_appendix_group() {
  let xml = convert(include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/apxproof_section_wrapper_two_sections.tex"
  ));
  assert_eq!(element_count(&xml, "section", &[]), 4, "{xml}");
  assert_element(
    &xml,
    "section",
    &[r#"xml:id="A1""#],
    r#"<section inlist="toc" xml:id="A1"><tags><tag>A</tag><tag role="refnum">A</tag><tag role="typerefnum">§A</tag></tags><title><tag close=" ">A</tag>Proofs for Section <ref labelref="LABEL:axp@si"/> (A section)</title><theorem class="ltx_theorem_axptheoremrp" inlist="thm theorem:axp@theoremrp" xml:id="Thmaxptheoremrpx1"><tags><tag>Theorem</tag><tag role="typerefnum">Theorem</tag></tags><title class="ltx_runin"><tag><text font="bold" xml:id="Thmaxptheoremrpx1.1">Theorem</text></tag><text font="bold" xml:id="Thmaxptheoremrpx1.2"> </text>(<ref labelref="LABEL:axp@ri"/>)<text font="bold" xml:id="Thmaxptheoremrpx1.3">.</text></title><para xml:id="Thmaxptheoremrpx1.p1"><p xml:id="Thmaxptheoremrpx1.p1.1"><text font="italic" xml:id="Thmaxptheoremrpx1.p1.1.1">A theorem.</text></p></para></theorem><proof xml:id="A1.1"><title class="ltx_runin" font="italic">Proof.</title><para xml:id="A1.p1"><p xml:id="A1.p1.1"><text xml:id="A1.p1.1.1">A proof for a theorem. ∎</text></p></para></proof><para xml:id="A1.p2"><p xml:id="A1.p2.1">Some text.</p></para></section>"#,
  );
  assert_element(
    &xml,
    "section",
    &[r#"xml:id="A2""#],
    r#"<section inlist="toc" xml:id="A2"><tags><tag>B</tag><tag role="refnum">B</tag><tag role="typerefnum">§B</tag></tags><title><tag close=" ">B</tag>Proofs for Section <ref labelref="LABEL:axp@sii"/> (Another section)</title><theorem class="ltx_theorem_axptheoremrp" inlist="thm theorem:axp@theoremrp" xml:id="Thmaxptheoremrpx2"><tags><tag>Theorem</tag><tag role="typerefnum">Theorem</tag></tags><title class="ltx_runin"><tag><text font="bold" xml:id="Thmaxptheoremrpx2.1">Theorem</text></tag><text font="bold" xml:id="Thmaxptheoremrpx2.2"> </text>(<ref labelref="LABEL:axp@rii"/>)<text font="bold" xml:id="Thmaxptheoremrpx2.3">.</text></title><para xml:id="Thmaxptheoremrpx2.p1"><p xml:id="Thmaxptheoremrpx2.p1.1"><text font="italic" xml:id="Thmaxptheoremrpx2.p1.1.1">Another theorem.</text></p></para></theorem><proof xml:id="A2.1"><title class="ltx_runin" font="italic">Proof.</title><para xml:id="A2.p1"><p xml:id="A2.p1.1"><text xml:id="A2.p1.1.1">A proof for another theorem. ∎</text></p></para></proof><para xml:id="A2.p2"><p xml:id="A2.p2.1">Some more text.</p></para></section>"#,
  );
}

/// The wrapper's other branches (apxproof.sty:478-486): `\section[Short]{Long title}` keeps its short title for the
/// contents and gives the appendix heading the long one; `\section*` is titled too, its label naming no number of its
/// own (pdflatex "A Proofs for Section 1 (Long title)", "B Proofs for Section 1 (Unnumbered)"). The XML's `ref` is
/// TeX's; the page renders it "Unnumbered" where pdflatex prints "1" (row APXSTARLABEL, still red). Red (MAIN1325): two
/// sections, the proof and the text inside the starred one.
#[test]
fn apxproof_wrapper_takes_star_and_short_title() {
  let xml = convert(include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/apxproof_section_wrapper_starred_short.tex"
  ));
  assert_eq!(element_count(&xml, "section", &[]), 4, "{xml}");
  assert_element(
    &xml,
    "section",
    &[r#"xml:id="S1""#],
    r#"<section inlist="toc" labels="LABEL:axp@si" xml:id="S1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">§1</tag></tags><title><tag close=" ">1</tag>Long title</title><toctitle><tag close=" ">1</tag>Short</toctitle><theorem class="ltx_theorem_lemma" inlist="thm theorem:lemma" labels="LABEL:axp@ri" xml:id="Thmlemma1"><tags><tag>Lemma 1</tag><tag role="refnum">1</tag><tag role="typerefnum">Lemma 1</tag></tags><title class="ltx_runin"><tag><text font="bold" xml:id="Thmlemma1.1">Lemma 1</text></tag><text font="bold" xml:id="Thmlemma1.2">.</text></title><para xml:id="Thmlemma1.p1"><p xml:id="Thmlemma1.p1.1"><text font="italic" xml:id="Thmlemma1.p1.1.1">A lemma.</text></p></para></theorem></section>"#,
  );
  assert_element(
    &xml,
    "section",
    &[r#"xml:id="Sx1""#],
    r#"<section labels="LABEL:axp@sii" xml:id="Sx1"><title>Unnumbered</title><pagination role="newpage"/></section>"#,
  );
  assert_element(
    &xml,
    "section",
    &[r#"xml:id="A1""#],
    r#"<section inlist="toc" xml:id="A1"><tags><tag>A</tag><tag role="refnum">A</tag><tag role="typerefnum">§A</tag></tags><title><tag close=" ">A</tag>Proofs for Section <ref labelref="LABEL:axp@si"/> (Long title)</title><theorem class="ltx_theorem_axplemmarp" inlist="thm theorem:axp@lemmarp" xml:id="Thmaxplemmarpx1"><tags><tag>Lemma</tag><tag role="typerefnum">Lemma</tag></tags><title class="ltx_runin"><tag><text font="bold" xml:id="Thmaxplemmarpx1.1">Lemma</text></tag><text font="bold" xml:id="Thmaxplemmarpx1.2"> </text>(<ref labelref="LABEL:axp@ri"/>)<text font="bold" xml:id="Thmaxplemmarpx1.3">.</text></title><para xml:id="Thmaxplemmarpx1.p1"><p xml:id="Thmaxplemmarpx1.p1.1"><text font="italic" xml:id="Thmaxplemmarpx1.p1.1.1">A lemma.</text></p></para></theorem><proof xml:id="A1.1"><title class="ltx_runin" font="italic">Proof.</title><para xml:id="A1.p1"><p xml:id="A1.p1.1"><text xml:id="A1.p1.1.1">Its proof. ∎</text></p></para></proof></section>"#,
  );
  assert_element(
    &xml,
    "section",
    &[r#"xml:id="A2""#],
    r#"<section inlist="toc" xml:id="A2"><tags><tag>B</tag><tag role="refnum">B</tag><tag role="typerefnum">§B</tag></tags><title><tag close=" ">B</tag>Proofs for Section <ref labelref="LABEL:axp@sii"/> (Unnumbered)</title><para xml:id="A2.p1"><p xml:id="A2.p1.1">Deferred text.</p></para></section>"#,
  );
}

/// No-regression guard (the brief's control row): `appendix=inline` (apxproof.sty:179-199) defines no wrapper and
/// writes no appendix, so the binding re-issues nothing and the proof stays after its theorem (pdflatex "1 A section /
/// Theorem 1. A theorem. / Proof. A proof for a theorem."). Passes on MAIN1325.
#[test]
fn apxproof_inline_keeps_the_proof_in_place() {
  let xml = convert(include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/apxproof_section_wrapper_inline.tex"
  ));
  assert_eq!(element_count(&xml, "section", &[]), 1, "{xml}");
  assert_element(
    &xml,
    "section",
    &[r#"xml:id="S1""#],
    r#"<section inlist="toc" xml:id="S1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">§1</tag></tags><title><tag close=" ">1</tag>A section</title><theorem class="ltx_theorem_theorem" inlist="thm theorem:theorem" xml:id="Thmtheorem1"><tags><tag>Theorem 1</tag><tag role="refnum">1</tag><tag role="typerefnum">Theorem 1</tag></tags><title class="ltx_runin"><tag><text font="bold" xml:id="Thmtheorem1.1">Theorem 1</text></tag><text font="bold" xml:id="Thmtheorem1.2">.</text></title><para xml:id="Thmtheorem1.p1"><p xml:id="Thmtheorem1.p1.1"><text font="italic" xml:id="Thmtheorem1.p1.1.1">A theorem.</text></p></para></theorem><proof xml:id="S1.1"><title class="ltx_runin" font="italic">Proof.</title><para xml:id="S1.p1"><p xml:id="S1.p1.1"><text xml:id="S1.p1.1.1">A proof for a theorem. ∎</text></p></para></proof></section>"#,
  );
}

/// The witnesses' shape: a `toappendix` block written to the `.axp` and read back after the restored heading's
/// `\makeatother` (apxproof.sty:457), with characters declared as `\ensuremath{\mathbf{V}}` and `\mydots` (pdflatex
/// "A Proofs for Section 1 (Intro) / Appendix (V, a) and V; (X0 ,..., Xn ) and a...b."). Red (ISSUE1328 r1):
/// `({}ensuremath{\mathbf{V}},a)`, "ensuremath" as text, `{}makebox`. Witnesses 2504.12846, 2410.10627, 2410.10643,
/// 2507.18238.
#[test]
fn apxproof_appendix_keeps_declared_unicode_characters() {
  let xml = convert(include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/apxproof_appendix_declared_unicode_characters.tex"
  ));
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="A1.p1.1""#],
    r#"<p xml:id="A1.p1.1">Appendix <Math mode="inline" tex="(\mathbf{V},a)" text="vector@(V, a)" xml:id="A1.p1.m1"><XMath xml:id="A1.p1.m1.3"><XMDual xml:id="A1.p1.m1.3.1"><XMApp xml:id="A1.p1.m1.3.1.1"><XMTok meaning="vector"/><XMRef idref="A1.p1.m1.1" xml:id="A1.p1.m1.3.1.1.2"/><XMRef idref="A1.p1.m1.2" xml:id="A1.p1.m1.3.1.1.3"/></XMApp><XMWrap xml:id="A1.p1.m1.3.1.2"><XMTok role="OPEN" stretchy="false">(</XMTok><XMTok font="bold" role="UNKNOWN" xml:id="A1.p1.m1.1">V</XMTok><XMTok role="PUNCT">,</XMTok><XMTok font="italic" role="UNKNOWN" xml:id="A1.p1.m1.2">a</XMTok><XMTok role="CLOSE" stretchy="false">)</XMTok></XMWrap></XMDual></XMath></Math> and <Math mode="inline" tex="\mathbf{V}" text="V" xml:id="A1.p1.m2"><XMath xml:id="A1.p1.m2.1"><XMTok font="bold" role="UNKNOWN">V</XMTok></XMath></Math>; <Math mode="inline" tex="(X_{0},\makebox[6.00006pt][c]{.\hfil.\hfil.},X_{n})" text="vector@(X _ 0, [. . .], X _ n)" xml:id="A1.p1.m3"><XMath xml:id="A1.p1.m3.4"><XMDual xml:id="A1.p1.m3.4.1"><XMApp xml:id="A1.p1.m3.4.1.1"><XMTok meaning="vector"/><XMRef idref="A1.p1.m3.1" xml:id="A1.p1.m3.4.1.1.2"/><XMRef idref="A1.p1.m3.2" xml:id="A1.p1.m3.4.1.1.3"/><XMRef idref="A1.p1.m3.3" xml:id="A1.p1.m3.4.1.1.4"/></XMApp><XMWrap xml:id="A1.p1.m3.4.1.2"><XMTok role="OPEN" stretchy="false">(</XMTok><XMApp xml:id="A1.p1.m3.1"><XMTok role="SUBSCRIPTOP" scriptpos="post1"/><XMTok font="italic" role="UNKNOWN">X</XMTok><XMTok fontsize="70%" meaning="0" role="NUMBER">0</XMTok></XMApp><XMTok role="PUNCT">,</XMTok><XMText align="center" width="6.0pt" xml:id="A1.p1.m3.2">. . .</XMText><XMTok role="PUNCT">,</XMTok><XMApp xml:id="A1.p1.m3.3"><XMTok role="SUBSCRIPTOP" scriptpos="post1"/><XMTok font="italic" role="UNKNOWN">X</XMTok><XMTok font="italic" fontsize="70%" role="UNKNOWN">n</XMTok></XMApp><XMTok role="CLOSE" stretchy="false">)</XMTok></XMWrap></XMDual></XMath></Math> and a<text align="center" width="6.0pt" xml:id="A1.p1.1.1">. . .</text>b.</p>"#,
  );
}

/// A deferred proof and its restated theorem: `α` declared as `\ifmmode\alpha\else$\alpha$\fi` must not be
/// evaluated at the write (pdflatex "Proof. Proof α + V → x ... y."). Distinct from the `toappendix` guard: the proof's
/// path (`\appendixproof`, apxproof.sty:368-391) and a declaration whose expansion errs when written. Red (MAIN1337 and
/// ISSUE1328 r1): 3 Errors, the proof's body lost.
#[test]
fn apxproof_deferred_proof_keeps_declared_characters() {
  let xml = convert(include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/apxproof_appendix_proof_declared_characters.tex"
  ));
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="Thmaxptheoremrpx1.p1.1""#],
    r#"<p xml:id="Thmaxptheoremrpx1.p1.1"><text font="italic" xml:id="Thmaxptheoremrpx1.p1.1.1">Statement <Math mode="inline" tex="\alpha+\mathbf{V}" text="alpha + V" xml:id="Thmaxptheoremrpx1.p1.m1"><XMath xml:id="Thmaxptheoremrpx1.p1.m1.1"><XMApp xml:id="Thmaxptheoremrpx1.p1.m1.1.1"><XMTok meaning="plus" role="ADDOP">+</XMTok><XMTok font="italic" name="alpha" role="UNKNOWN">α</XMTok><XMTok font="bold" role="UNKNOWN">V</XMTok></XMApp></XMath></Math> → x <text align="center" width="6.1pt" xml:id="Thmaxptheoremrpx1.p1.1.1.1">. . .</text> y.</text></p>"#,
  );
  assert_element(
    &xml,
    "proof",
    &[r#"xml:id="A1.1""#],
    r#"<proof xml:id="A1.1"><title class="ltx_runin" font="italic">Proof.</title><para xml:id="A1.p1"><p xml:id="A1.p1.1"><text xml:id="A1.p1.1.1">Proof <Math mode="inline" tex="\alpha+\mathbf{V}" text="alpha + V" xml:id="A1.p1.m1"><XMath xml:id="A1.p1.m1.1"><XMApp xml:id="A1.p1.m1.1.1"><XMTok meaning="plus" role="ADDOP">+</XMTok><XMTok font="italic" name="alpha" role="UNKNOWN">α</XMTok><XMTok font="bold" role="UNKNOWN">V</XMTok></XMApp></XMath></Math> → x <text align="center" width="6.0pt" xml:id="A1.p1.1.1.1">. . .</text> y. ∎</text></p></para></proof>"#,
  );
}

/// The wrapper's scope: its catcodes end with the block's group (apxproof.sty:225-237), so the paragraph after the
/// block still means the declared character, here declared after apxproof (pdflatex "After V → x." and "Appendix (V,
/// a) and V → x."). Red (MAIN1337): "→x", the written `\textrightarrow` eating its space; (ISSUE1328 r1): the
/// `{}ensuremath` garble.
#[test]
fn apxproof_wrapper_ends_with_the_block() {
  let xml = convert(include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/apxproof_appendix_declared_characters_scope.tex"
  ));
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="S1.p1.1""#],
    r#"<p xml:id="S1.p1.1">After <Math mode="inline" tex="\mathbf{V}" text="V" xml:id="S1.p1.m1"><XMath xml:id="S1.p1.m1.1"><XMTok font="bold" role="UNKNOWN">V</XMTok></XMath></Math> → x.</p>"#,
  );
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="A1.p1.1""#],
    r#"<p xml:id="A1.p1.1">Appendix <Math mode="inline" tex="(\mathbf{V},a)" text="vector@(V, a)" xml:id="A1.p1.m1"><XMath xml:id="A1.p1.m1.3"><XMDual xml:id="A1.p1.m1.3.1"><XMApp xml:id="A1.p1.m1.3.1.1"><XMTok meaning="vector"/><XMRef idref="A1.p1.m1.1" xml:id="A1.p1.m1.3.1.1.2"/><XMRef idref="A1.p1.m1.2" xml:id="A1.p1.m1.3.1.1.3"/></XMApp><XMWrap xml:id="A1.p1.m1.3.1.2"><XMTok role="OPEN" stretchy="false">(</XMTok><XMTok font="bold" role="UNKNOWN" xml:id="A1.p1.m1.1">V</XMTok><XMTok role="PUNCT">,</XMTok><XMTok font="italic" role="UNKNOWN" xml:id="A1.p1.m1.2">a</XMTok><XMTok role="CLOSE" stretchy="false">)</XMTok></XMWrap></XMDual></XMath></Math> and <Math mode="inline" tex="\mathbf{V}" text="V" xml:id="A1.p1.m2"><XMath xml:id="A1.p1.m2.1"><XMTok font="bold" role="UNKNOWN">V</XMTok></XMath></Math> → x.</p>"#,
  );
}

/// No-regression guard (the brief's control row): under CJKutf8's byte mouth the file's loop already covers every
/// byte and the wrapper does nothing. pdflatex prints "Theorem 1. 定理 café. / Proof. 证明 naïve – done. / Appendix
/// 附录 café – x."; CJKBOX made the appendix line one paragraph with its spaces and the proof line "证明 naïve" (was
/// "证明naïve"), both = pdflatex; CJKPARSTART kept the space after a `{CJK}` that starts the theorem's paragraph
/// ("定理 café.", was "定理café."; KNOWN_PERL_ERRORS 1489).
#[test]
fn apxproof_cjkutf8_appendix_text_unchanged() {
  let xml = convert(include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/apxproof_appendix_cjkutf8_text.tex"
  ));
  assert_element(
    &xml,
    "section",
    &[r#"xml:id="A1""#],
    r#"<section inlist="toc" xml:id="A1"><tags><tag>A</tag><tag role="refnum">A</tag><tag role="typerefnum">§A</tag></tags><title><tag close=" ">A</tag>Proofs for Section <ref labelref="LABEL:axp@si"/> (Intro)</title><theorem class="ltx_theorem_axptheoremrp" inlist="thm theorem:axp@theoremrp" xml:id="Thmaxptheoremrpx1"><tags><tag>Theorem</tag><tag role="typerefnum">Theorem</tag></tags><title class="ltx_runin"><tag><text font="bold" xml:id="Thmaxptheoremrpx1.1">Theorem</text></tag><text font="bold" xml:id="Thmaxptheoremrpx1.2"> </text>(<ref labelref="LABEL:axp@ri"/>)<text font="bold" xml:id="Thmaxptheoremrpx1.3">.</text></title><para xml:id="Thmaxptheoremrpx1.p1"><p xml:id="Thmaxptheoremrpx1.p1.1"><text font="italic" xml:id="Thmaxptheoremrpx1.p1.1.1">定理 café.</text></p></para></theorem><proof xml:id="A1.1"><title class="ltx_runin" font="italic">Proof.</title><para xml:id="A1.p1"><p xml:id="A1.p1.1"><text xml:id="A1.p1.1.1">证明 naïve – done. ∎</text></p></para></proof><para xml:id="A1.p2"><p xml:id="A1.p2.1">Appendix 附录 café – x.</p></para></section>"#,
  );
}
