//! Red/green guards for batch CJKBOX: CJK.sty's `{CJK}`/`{CJK*}` (CJK.sty:1084-1096) switch fonts and byte meanings
//! and make no box; the binding passes the body through as the ar5iv binding does (CJK.sty.ltxml:17-18). It was an
//! `\hsize`-wide vbox (`internal_vertical` after `leave_horizontal`): an `\hbox` around it 345pt wide, a sentence
//! split before every `\begin{CJK}`, the space after `\end{CJK}` lost. Each guard is one consumer of the environment's
//! mode: a measured box, a line of text, paragraphs at paragraph level, a tikz matrix's cells.
use latexml::util::test::{assert_element, convert_files_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

fn convert(source: &str) -> (String, String) { convert_files_with(source, &[], Some("ar5iv.sty")) }

/// A box measures its text: `{CJK}`, `{CJK*}`, nested and with the optional argument, as pdflatex's 15.27782pt (base:
/// 345.0pt, the `\hsize` vbox).
#[test]
fn batchcjkbox_hbox_is_as_wide_as_its_cjk_text() {
  let (log, xml) = convert(include_str!(
    "../../../tools/perfect_kernel/repros/boxes-groups/cjk_env_box_is_its_text_width.tex"
  ));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    "<p xml:id=\"p1.1\">W:15.27782pt.\nS:15.27782pt.\nN:15.27782pt.\nO:15.27782pt.\nR:15.27782pt.</p>",
  );
}

/// Inside a line the body stays in the line: one paragraph per source paragraph, the spaces around the environment
/// kept, the optional argument read (KNOWN_PERL_ERRORS 1489), and the group scoping a `\def` and `\small` (pdflatex's
/// "[out,10] 文字[in,9] D [out,10]").
#[test]
fn batchcjkbox_inline_cjk_stays_in_its_paragraph() {
  let (log, xml) = convert(include_str!(
    "../../../tools/perfect_kernel/repros/boxes-groups/cjk_env_inline_stays_in_the_line.tex"
  ));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "document",
    &[],
    r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><para xml:id="p1"><p xml:id="p1.1">Alpha 中文 omega.</p></para><para xml:id="p2"><p xml:id="p2.1">A <text xml:id="p2.1.1">中文</text> B <text font="bold" xml:id="p2.1.2">粗体</text> C [out,10] <text fontsize="90%" xml:id="p2.1.3">文字[in,9]</text> D [out,10] E.</p></para><para xml:id="p3"><p xml:id="p3.1">Second 字 para.</p></para></document>"#,
  );
}

/// At paragraph level its `\par`s make paragraphs: the paragraph open before it goes on into its first line, its last
/// line goes on after it, a `\small` in `{CJK*}` scoped to it (1705.06031's shape), a list and a float inside as
/// outside.
#[test]
fn batchcjkbox_block_cjk_pars_are_paragraphs() {
  let (log, xml) = convert(include_str!(
    "../../../tools/perfect_kernel/repros/boxes-groups/cjk_env_block_pars_are_paragraphs.tex"
  ));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "document",
    &[],
    r#"<document xmlns="http://dlmf.nist.gov/LaTeXML"><para xml:id="p1"><p xml:id="p1.1">Before. 第一段。</p></para><para xml:id="p2"><p xml:id="p2.1">第二段。</p></para><para xml:id="p3"><p xml:id="p3.1">第三段。 After.</p></para><para xml:id="p4"><p xml:id="p4.1"><text fontsize="90%" xml:id="p4.1.1">甲段。</text></p></para><para xml:id="p5"><p xml:id="p5.1"><text fontsize="90%" xml:id="p5.1.1">乙段。</text></p></para><para xml:id="p6"><itemize xml:id="S0.I1"><item xml:id="S0.I1.i1"><tags><tag>•</tag><tag role="typerefnum">1st item</tag></tags><para xml:id="S0.I1.i1.p1"><p xml:id="S0.I1.i1.p1.1">一</p></para></item><item xml:id="S0.I1.i2"><tags><tag>•</tag><tag role="typerefnum">2nd item</tag></tags><para xml:id="S0.I1.i2.p1"><p xml:id="S0.I1.i2.p1.1">二</p></para></item></itemize></para><figure inlist="lof" placement="h" xml:id="S0.F1"><tags><tag>Figure 1</tag><tag role="refnum">1</tag><tag role="typerefnum">Figure 1</tag></tags><p align="center" xml:id="S0.F1.1">图</p><toccaption class="ltx_centering"><tag close=" ">1</tag>标题</toccaption><caption class="ltx_centering"><tag close=": ">Figure 1</tag>标题</caption></figure></document>"#,
  );
}

/// tikz-dependency words in `\begin{CJK}` (1608.00293's `\Ja`): each matrix cell is as wide as its word, so the edges
/// between them measure (base: 2 Errors "Dimension too large" at `\depedge{9}{3}` and `\depedge{9}{5}`), and a word
/// in `\Ja` is as wide as pdflatex's (base 345.0pt).
#[test]
fn batchcjkbox_depedge_over_cjk_words_measures() {
  if !latexml::util::test::check_requirements(&["tikz-dependency.sty"]) {
    return;
  }
  let (log, xml) = convert(include_str!(
    "../../../tools/perfect_kernel/repros/graphics-tikz/cjk_env_depedge_words_measure.tex"
  ));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_element(
    &xml,
    "p",
    &[r#"xml:id="p1.1""#],
    r#"<p xml:id="p1.1">W:51.66678pt.</p>"#,
  );
}

/// An authblk minipage name with a `{CJK*}` part keeps it whole, as pdflatex prints "Ann Able (张嘉)" (base: the name cut
/// at "(", the CJK part dropped with 1 Warning, when the environment's `\par` split the minipage's line).
#[test]
fn batchcjkbox_authblk_minipage_cjk_name_is_whole() {
  let (log, xml) = convert(include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/author_one_block/authblk_minipage_cjk_name_cut_at_the_parenthesis_red.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    super::perfect_kernel_batch84b::creators(&xml),
    vec![vec![
      "Ann Able (张嘉)".to_string(),
      "email=ann@x.org".to_string(),
      "affiliation=Univ X".to_string(),
    ]],
    "{xml}"
  );
}

/// A paragraph the environment starts goes on after it (a group keeps no mode, tex.web §1091), so the space after
/// `\end{CJK}` stays: paragraph start, `{CJK*}`, an `\item`, a footnote, `\CJK…\endCJK`, `{center}`, as pdflatex's
/// "首 first." … "中 center." (base: "首first.", the space dropped in vertical mode), with two controls.
#[test]
fn batchcjkbox_cjk_starting_a_paragraph_keeps_it_open() {
  let (log, xml) = convert(include_str!(
    "../../../tools/perfect_kernel/repros/boxes-groups/cjk_env_starting_a_paragraph_keeps_the_space_after_red.tex"
  ));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for (id, para) in [
    ("p1.1", r#"<p xml:id="p1.1">首 first.</p>"#),
    ("p2.1", r#"<p xml:id="p2.1">星 star.</p>"#),
    ("S0.I1.i1.p1.1", r#"<p xml:id="S0.I1.i1.p1.1">项 item.</p>"#),
    (
      "p4.1",
      r#"<p xml:id="p4.1">Foot<note mark="1" role="footnote" xml:id="footnote1"><tags><tag>1</tag><tag role="refnum">1</tag><tag role="typerefnum">footnote 1</tag></tags>注 note.</note> x.</p>"#,
    ),
    ("p5.1", r#"<p xml:id="p5.1">名 csname.</p>"#),
    ("p6.1", r#"<p align="center" xml:id="p6.1">中 center.</p>"#),
    ("p7.1", r#"<p xml:id="p7.1">Lead 中 and.</p>"#),
    ("p8.1", r#"<p xml:id="p8.1">A and.</p>"#),
  ] {
    assert_element(&xml, "p", &[&format!(r#"xml:id="{id}""#)], para);
  }
}
