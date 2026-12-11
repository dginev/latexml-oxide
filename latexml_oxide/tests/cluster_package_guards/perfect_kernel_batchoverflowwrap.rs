//! Red/green guards for batch OVERFLOWWRAP: lines the PDF wraps that the HTML page scrolled sideways (ar5iv issues 341,
//! 130, 277) — spverbatim's breakable obeyed spaces, a listings `breaklines` listing, acmart's `\showeprint` link.
use latexml::util::test::{assert_element, xml_elements};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// The XML of `tex` converted under ar5iv, which must give no error and no warning.
fn convert_clean(tex: &str) -> String {
  let (log, xml) = latexml::util::test::convert_with(tex, Some("ar5iv.sty"));
  assert_eq!(error_count(&log), 0, "{log}");
  assert_eq!(warning_count(&log), 0, "{log}");
  xml
}

/// The obeyed space is `\@xobeysp` (latex.ltx:15431): spverbatim's `\mbox{}\space` (spverbatim.sty:43) is a plain,
/// breakable space and marks its verbatim `ltx_verbatim_breakspaces`; an obeyed space after `\penalty\@M` stays
/// unmarked (2302.04761). Distinct: the obeyed-space binding and its breakability test. Repro
/// string-mouth/spverbatim_breakable_spaces.
#[test]
fn spverbatim_spaces_break_where_tex_breaks() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/string-mouth/spverbatim_breakable_spaces.tex"
  ));
  assert_element(
    &xml,
    "verbatim",
    &["xml:id=\"p1.1\""],
    "<verbatim class=\"ltx_verbatim_breakspaces\" font=\"typewriter\" xml:id=\"p1.1\">a<text xml:id=\"p1.1.1\"/> \
     b<text xml:id=\"p1.1.2\"/> <text xml:id=\"p1.1.3\"/> c</verbatim>",
  );
  assert_element(
    &xml,
    "verbatim",
    &["xml:id=\"p2.1\""],
    "<verbatim font=\"typewriter\" xml:id=\"p2.1\">d e</verbatim>",
  );
}

/// listings' `breaklines` (lstmisc.sty:1308-1326) marks the listing `ltx_lst_breaklines`, set through a style here;
/// a listing without it is unmarked (2203.13474). Distinct: the listing constructor's class. Repro
/// listings-algorithms/lstlisting_breaklines_class.
#[test]
fn lstlisting_breaklines_marks_the_listing() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/listings-algorithms/lstlisting_breaklines_class.tex"
  ));
  let classes: Vec<String> = xml_elements(&xml, "listing", &[])
    .iter()
    .map(|listing| {
      let start = &listing[..listing.find('>').unwrap()];
      let class = &start[start.find("class=\"").unwrap() + 7..];
      class[..class.find('"').unwrap()].to_string()
    })
    .collect();
  assert_eq!(
    classes,
    ["ltx_lstlisting ltx_lst_breaklines", "ltx_lstlisting"],
    "{xml}"
  );
}

/// acmart.cls:3595-3608 `\showeprint`: an arXiv eprint (the default archive) is linked to its abstract page, another
/// archive's is `#1:#2`; the `.bbl`'s `\providecommand` fallback is not used (2108.07258). Distinct: the acmart
/// binding. Repro class-bindings/acmart_showeprint.
#[test]
fn acmart_showeprint_links_arxiv_eprints() {
  let xml = convert_clean(include_str!(
    "../../../tools/perfect_kernel/repros/class-bindings/acmart_showeprint.tex"
  ));
  assert_eq!(
    xml_elements(&xml, "bibblock", &[]),
    [
      "<bibblock> One. arXiv:<ref class=\"ltx_href\" href=\"https://arxiv.org/abs/2107.06955\">2107.06955</ref></bibblock>",
      "<bibblock> Two. arXiv:<ref class=\"ltx_href\" href=\"https://arxiv.org/abs/https://doi.org/10.1/x\">\
       https://doi.org/10.1/x</ref></bibblock>",
      "<bibblock> Three. hal:hal-01234567</bibblock>",
    ],
    "{xml}"
  );
}
