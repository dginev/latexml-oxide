//! Red/green guards for batch CLASSCITESTYLE: a class binding that loads natbib applies the class's own citation style,
//! as the real class does after or around its natbib load. Each guard converts its repro under
//! `tools/perfect_kernel/repros/index-bib/` to HTML with no Error or Warning and asserts the paragraph whole, against
//! pdflatex.
use latexml::util::test::assert_element;

use super::perfect_kernel_batch78j::{html_of, html_of_with};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!("../../../tools/perfect_kernel/repros/", $path))
  };
}

/// Every AAS class turns natbib's sorting off before `\@citestyle{aas}` (emulateapj.cls:184-185, aastex701.cls:6905-6906
/// `\def\NAT@sort{0}\def\NAT@cmprs{0}`) over REVTeX's `sort&compress`: a citation's keys in source order, author-year
/// and under a document's numeric `\bibpunct` (aastex701). Red (NATEXLABNUMPR): "(Ahmad et al. 2025a; Zed 2020; Brown &
/// Green 2019)", "[1, 3] and [1–4]". Witness 1006.0775. Repros index-bib/aas_citations_keep_source_order,
/// index-bib/aas_bibpunct_numbers_keep_source_order.
#[test]
fn aas_citations_keep_source_order() {
  let html = html_of(repro!("index-bib/aas_citations_keep_source_order.tex"));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p class="ltx_p" id="p1.1">See <cite class="ltx_cite ltx_citemacro_citep">(Zed <a class="ltx_ref" href="#bib.bib3" title="">2020</a>; Ahmad et al. <a class="ltx_ref" href="#bib.bib1" title="">2025a</a>; Brown &amp; Green <a class="ltx_ref" href="#bib.bib4" title="">2019</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citep">Brown &amp; Green <a class="ltx_ref" href="#bib.bib4" title="">2019</a>; Zed <a class="ltx_ref" href="#bib.bib3" title="">2020</a></cite>.</p>"##,
  );
  let html = html_of(repro!(
    "index-bib/aas_bibpunct_numbers_keep_source_order.tex"
  ));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p class="ltx_p" id="p1.1">See <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[<a class="ltx_ref" href="#bib.bib3" title="">3</a>, <a class="ltx_ref" href="#bib.bib1" title="">1</a>]</cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[<a class="ltx_ref" href="#bib.bib4" title="">4</a>, <a class="ltx_ref" href="#bib.bib2" title="">2</a>, <a class="ltx_ref" href="#bib.bib1" title="">1</a>, <a class="ltx_ref" href="#bib.bib3" title="">3</a>]</cite>.</p>"##,
  );
}

/// An emulateapj copy before 2009 turns only REVTeX's sorting off (`\def\NAT@sort{0}`, no `\def\NAT@cmprs{0}`:
/// astro-ph/0310062's :183-185, 1006.0775's :343-344), so natbib still compresses a run of numbers in source order:
/// pdflatex "[1–3] and [3, 1]" with the stand-in class beside (index-bib/aas_copy_classcitestyle/emulateapj.cls). Red
/// (CLASSCITESTYLE r0): "See [1, 2, 3] and [3, 1].". Repro
/// index-bib/aas_copy_classcitestyle/emulateapj_old_copy_keeps_compression.
#[test]
fn aas_old_emulateapj_copy_keeps_compression() {
  let html = html_of_with(
    repro!("index-bib/aas_copy_classcitestyle/emulateapj_old_copy_keeps_compression.tex"),
    &[(
      "emulateapj.cls",
      repro!("index-bib/aas_copy_classcitestyle/emulateapj.cls"),
    )],
  );
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p class="ltx_p" id="p1.1">See <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[<a class="ltx_ref" href="#bib.bib1" title="">1</a>–<a class="ltx_ref" href="#bib.bib3" title="">3</a>]</cite> and <cite class="ltx_cite ltx_cite_numeric ltx_citemacro_citep">[<a class="ltx_ref" href="#bib.bib3" title="">3</a>, <a class="ltx_ref" href="#bib.bib1" title="">1</a>]</cite>.</p>"##,
  );
}

/// jfm.cls:104-109 `\AtBeginDocument{\@ifpackageloaded{natbib}{\bibpunct{(}{)}{;}{a}{}{,}…}{\relax}}`: author-year over
/// a paper's `\usepackage[numbers]{natbib}`, so the `.bbl`'s `\natexlab` letter prints (2410.01932). Red
/// (NATEXLABNUMPR): "See Han et al. [1] and [2], 2022.". Repro index-bib/jfm_class_cites_authoryear_over_numbers.
#[test]
fn jfm_class_cites_authoryear_over_numbers() {
  let html = html_of(repro!(
    "index-bib/jfm_class_cites_authoryear_over_numbers.tex"
  ));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p class="ltx_p" id="p1.1">See <cite class="ltx_cite ltx_citemacro_citet">Han et al. (<a class="ltx_ref" href="#bib.bib1" title="">2022a</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citep">(Han et al. <a class="ltx_ref" href="#bib.bib2" title="">2022b</a>)</cite>, <cite class="ltx_cite ltx_citemacro_citeyear"><a class="ltx_ref" href="#bib.bib2" title="">2022b</a></cite>.</p>"##,
  );
  assert_element(
    &html,
    "span",
    &["class=\"ltx_bibblock\""],
    "<span class=\"ltx_bibblock\"> A. Han. First, 2022a.\n\n</span>",
  );
}

/// mn2e.cls:1201-1206 under `usenatbib` `\bibpunct{(}{)}{;}{a}{}{,}`, as mnras.cls:1333-1340 (mnras_cls.rs): no comma
/// between author and year, without a copy of the class beside the paper; and the class's bibliography heading
/// "REFERENCES" (mn2e.cls:1184, :1207, with natbib or without). Red (NATEXLABNUMPR): "(Han et al., 2022a, b)"; the
/// heading "References" (CLASSCITESTYLE r0). The merged year list's "2022a, b" is a known residual: pdflatex prints
/// "2022a,b" (natbib's year separator gains a space, as for every natbib class). Repro
/// index-bib/mn2e_usenatbib_citation_punctuation.
#[test]
fn mn2e_usenatbib_citation_punctuation() {
  let html = html_of(repro!("index-bib/mn2e_usenatbib_citation_punctuation.tex"));
  assert_element(
    &html,
    "p",
    &["id=\"p1.1\""],
    r##"<p class="ltx_p" id="p1.1">See <cite class="ltx_cite ltx_citemacro_citet">Han et al. (<a class="ltx_ref" href="#bib.bib1" title="">2022a</a>)</cite> and <cite class="ltx_cite ltx_citemacro_citep">(Han et al. <a class="ltx_ref" href="#bib.bib1" title="">2022a</a>, <a class="ltx_ref" href="#bib.bib2" title="">b</a>)</cite>.</p>"##,
  );
  assert_element(
    &html,
    "h2",
    &["ltx_title_bibliography"],
    r##"<h2 class="ltx_title ltx_title_bibliography">REFERENCES</h2>"##,
  );
}
