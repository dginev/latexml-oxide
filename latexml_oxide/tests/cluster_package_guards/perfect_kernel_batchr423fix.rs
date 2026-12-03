//! Red/green guards for batch R423FIX: four run-423 regressions, one mechanism each. Repros under
//! `tools/perfect_kernel/repros/`.
use latexml::util::test::{assert_element, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// A `\multicolumn` cell's group ends after the column's `<{…}` part (array.sty:146-148 `\d@llarend`, latex.ltx:16664-16676),
/// so collcell's `\collectcell\chk…\endcollectcell` hands `\chk` the cell's text alone: the end marker before the `<{…}`
/// part was collected into the argument, and `\ifdim #1pt` read it (2101.01603: 501 errors). RED on R423FIXBASE: 2 errors,
/// the one-column cell `(0.9)`.
#[test]
fn collcell_multicolumn_collects_to_endcollectcell() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/alignment-bindings/collcell_multicolumn_collects_to_endcollectcell.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "tbody",
    &[],
    r#"<tbody><tr xml:id="p1.1.1"><td align="left" thead="row" xml:id="p1.1.1.1">a</td><td align="center" xml:id="p1.1.1.2">[0.7]</td><td align="center" xml:id="p1.1.1.3">(0.1)</td></tr><tr xml:id="p1.1.2"><td align="left" thead="row" xml:id="p1.1.2.1">b</td><td align="center" colspan="2" xml:id="p1.1.2.2">(0.3)</td></tr><tr xml:id="p1.1.3"><td align="left" thead="row" xml:id="p1.1.3.1">c</td><td align="center" xml:id="p1.1.3.2">[0.9]</td><td align="center" xml:id="p1.1.3.3">(0.2)</td></tr></tbody>"#,
  );
}

/// hyperref reads its code under its own catcodes (hyperref.sty:55-80, :107 `\Hy@SetCatcodes`): a document's active `<`
/// and `>` made before `\usepackage{hyperref}` leave the binding's `\csname<>-…\endcsname` intact (2109.07098: 101
/// errors, a Fatal and 10 words kept). pdflatex fails on this file in NFSS, so the guard pins only what the binding owes.
/// RED on R423FIXBASE: 12 `\protect`-in-`\csname` errors.
#[test]
fn hyperref_code_reads_under_its_own_catcodes() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/hyperref_code_reads_under_its_own_catcodes.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  // Only the binding's own code is pinned: pdflatex itself errs on this file (at `\begin{document}`, from the active
  // `<`), so the total count is not an oracle; no error may come from hyperref's `\csname<>-…` read as active tokens.
  assert!(
    !log
      .lines()
      .any(|l| l.contains("Error:") && l.contains("\\csname")),
    "{log}"
  );
  assert_element(
    &xml,
    "Math",
    &[],
    r#"<Math mode="inline" tex="x\char 60\relax y" text="x &lt; y" xml:id="p1.m1"><XMath xml:id="p1.m1.1"><XMApp xml:id="p1.m1.1.1"><XMTok meaning="less-than" role="RELOP">&lt;</XMTok><XMTok font="italic" role="UNKNOWN">x</XMTok><XMTok role="UNKNOWN">y</XMTok></XMApp></XMath></Math>"#,
  );
}

/// AmS-TeX's `\comment` ends at the first chunk containing `\endcomment`, the rest of the `\comment` line read with the
/// next line as its first chunk (amstex.tex:293-298): `\endcomment %` ends it, and `\comment A \endcomment B` drops "B"
/// and the line after it, as pdftex does. Perl (KNOWN_PERL_ERRORS #1372) and base read on to the next line that is
/// exactly `\endcomment` (math0210278). RED on R423FIXBASE: "Before." alone.
#[test]
fn amstex_comment_ends_at_first_endcomment_in_a_line() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/amstex/amstex_comment_ends_at_first_endcomment_in_a_line.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "document",
    &[],
    r#"<document xmlns="http://dlmf.nist.gov/LaTeXML" class="ltx_leqno"><para xml:id="p1"><p xml:id="p1.1">Before.
Kept text.</p></para><para xml:id="p2"><p xml:id="p2.1">Third line.</p></para></document>"#,
  );
}

/// theapa.sty loads no natbib: the binding leaves natbib's `.bbl` label forms undefined, so the document's own
/// `\newcommand{\citename}` stands, where natbib's `\citename#1#2(@)(@)\@nil#3` read on past the paragraph (1708.02153:
/// 11 errors, ~2.7k words lost). The bibliography's `\citeauthoryear` label still reads (`\reset@natbib@cites`). The
/// binding loads with no theapa.sty in the tree, as here. RED on R423FIXBASE: 3 errors, "kept" lost.
#[test]
fn theapa_leaves_citename_to_the_document() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/theapa_leaves_citename_to_the_document.tex"
  );
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p xml:id="p1.1">As <cite class="ltx_citemacro_citeauthor"><bibref bibrefs="k1" separator="," show="Authors" yyseparator=","/></cite> (<cite class="ltx_citemacro_citeyearpar">(<bibref bibrefs="k1" separator="," show="Year" yyseparator=","/>)</cite>) show, kept.</p></para>"#,
  );
}
