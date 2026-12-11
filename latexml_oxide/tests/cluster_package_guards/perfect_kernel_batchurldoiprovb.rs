//! Guards for URLDOIPROVB: under the ar5iv preload, a url.sty command whose delimiter never comes again (OD #1287) is a
//! Warning where url.sty is loaded only because the preload supplied it (`url.sty:supplied_by_preload`, OD #588):
//! arXiv's AutoTeX tried hyperref, which loads url.sty, first and rebuilt without it on any TeX error, so the published
//! paper had no error there (DG ruling 2026-12-10). Where the paper or a package of its loads url.sty or hyperref, it
//! stays an Error, as pdflatex errs. The `.bbl` `\doi` shape of 2103.11008, 2103.08701, 2103.08769, 2103.13198 and
//! 1512.08409. Repros under `tools/perfect_kernel/repros/package-bindings/`; the preload-only case itself is
//! `perfect_kernel_batchenvtrk1::url_doi_bbl_without_a_delimiter`.
use latexml::util::test::convert_files_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/package-bindings/",
      $path
    ))
  };
}

/// The `Error:` lines of `log`, in order.
fn errors(log: &str) -> Vec<&str> { log.lines().filter(|l| l.starts_with("Error:")).collect() }

/// Every `<bibblock>…</bibblock>` of `xml`, in order.
fn bibblocks(xml: &str) -> Vec<&str> {
  xml
    .match_indices("<bibblock>")
    .map(|(i, _)| &xml[i..i + xml[i..].find("</bibblock>").expect("a closed bibblock") + 11])
    .collect()
}

const MISSING: &str =
  r"Error:expected:\expandafter File ended while scanning use of \Url: no closing '\expandafter'";

/// The two bibitems as the `\Url` branch leaves them: "DOI:" in sans serif, the DOI after it as text.
const URL_BRANCH_BLOCKS: [&str; 2] = [
  "<bibblock> A. Author, Title, <text font=\"sansserif\" fontsize=\"90%\" xml:id=\"bib.bib1.1\">DOI:</text>10.1007/s10664-018-9628-3.\n</bibblock>",
  "<bibblock> B. Author, Other, <text font=\"sansserif\" fontsize=\"90%\" xml:id=\"bib.bib2.1\">DOI:</text>10.1109/TSE.2014.2312942.\n</bibblock>",
];

/// Without a preload `\urlstyle` is undefined and the `.bbl` defines `\doi#1`, as pdflatex does: no diagnostic, the DOI
/// in sans serif. No-regression control for the preload-only Warning: the same input as its guard.
#[test]
fn url_doi_bbl_without_a_preload_takes_the_plain_branch() {
  let (log, xml) = convert_files_with(repro!("url_doi_bbl_without_a_delimiter.tex"), &[], None);
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    bibblocks(&xml),
    [
      "<bibblock> A. Author, Title, <text font=\"sansserif\" fontsize=\"90%\">DOI:10.1007/s10664-018-9628-3</text>.\n</bibblock>",
      "<bibblock> B. Author, Other, <text font=\"sansserif\" fontsize=\"90%\">DOI:10.1109/TSE.2014.2312942</text>.\n</bibblock>",
    ],
    "{xml}"
  );
}

/// The paper's own `\usepackage{url}`: the preload loads nothing, pdflatex errs, and so does each `\doi`.
/// No-regression guard (the brief's): url.sty loaded before the preload's step is never the preload's.
#[test]
fn url_doi_bbl_paper_url_errs() {
  let (log, xml) = convert_files_with(
    repro!("url_doi_bbl_paper_loads_url.tex"),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(errors(&log), [MISSING, MISSING], "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  assert_eq!(bibblocks(&xml), URL_BRANCH_BLOCKS, "{xml}");
  assert!(
    xml.contains("<p xml:id=\"p2.1\">After the bibliography.</p>"),
    "{xml}"
  );
}

/// The paper's own hyperref, which loads url.sty: the preload's step does not run at all. No-regression guard (the
/// brief's): a distinct path from the url.sty one, `\href` defined.
#[test]
fn url_doi_bbl_paper_hyperref_errs() {
  let (log, _xml) = convert_files_with(
    repro!("url_doi_bbl_paper_loads_hyperref.tex"),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(errors(&log), [MISSING, MISSING], "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
}

/// The paper's `\AtBeginDocument{\usepackage{url}}`: the paper's begin-document code runs before the bindings' (sect02.rs),
/// so url.sty is the paper's before the preload's step and stays an Error, as pdflatex errs. No-regression guard of the
/// hook order the preload's mark relies on: were the preload's step first, the paper's request would load nothing and
/// leave the mark.
#[test]
fn url_doi_bbl_url_requested_after_the_preload_errs() {
  let (log, _xml) = convert_files_with(
    repro!("url_doi_bbl_url_loaded_at_begin_document.tex"),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(errors(&log), [MISSING, MISSING], "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
}

/// The natbib-family `.bbl` `\doi` (`\begingroup\urlstyle{rm}\Url`, no `\textsf`) closes its url: under the preload
/// each DOI is a `ltx_Url` ref, `_` kept, as arXiv's hyperref build printed it (pdflatex without url errs at `_`).
/// No-regression guard (the brief's): why url.sty's names are not left to first use.
#[test]
fn url_doi_bbl_natbib_keeps_the_url() {
  let (log, xml) = convert_files_with(
    repro!("url_doi_bbl_natbib_underscore.tex"),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(
    bibblocks(&xml),
    [
      "<bibblock> A. Author, Title, doi: <ref class=\"ltx_nolink ltx_Url\" href=\"10.1000/abc_1\">10.1000/abc_1</ref>.\n</bibblock>",
      "<bibblock> B. Author, Other, doi: <ref class=\"ltx_nolink ltx_Url\" href=\"10.1000/x_y\">10.1000/x_y</ref>.\n</bibblock>",
    ],
    "{xml}"
  );
}

/// 150 `\doi` in the preload-only shape (1512.08409 has 156): 150 Warnings and no Fatal; every bibitem and the text
/// after the bibliography kept. The base stopped at 100 Errors with a Fatal and lost the rest of the document.
#[test]
fn url_doi_bbl_150_entries_no_fatal() {
  let (log, xml) = convert_files_with(
    repro!("url_doi_bbl_150_entries.tex"),
    &[],
    Some("ar5iv.sty"),
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 150, "{log}");
  let blocks = bibblocks(&xml);
  assert_eq!(blocks.len(), 150, "{xml}");
  assert_eq!(
    blocks[149],
    "<bibblock> Author 150, Title, <text font=\"sansserif\" fontsize=\"90%\" xml:id=\"bib.bib150.1\">DOI:</text>10.1000/item.150.\n</bibblock>",
    "{xml}"
  );
  assert!(
    xml.contains("<p xml:id=\"p2.1\">After the bibliography.</p>"),
    "{xml}"
  );
}
