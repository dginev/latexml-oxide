//! Batch ISSUE1208 (issue #1208): a glossaries reference links to its entry in the printed list. MakeIndex registers
//! `ID:<id>` for every listed entry, as Perl's rescan does (MakeIndex.pm:65, Scan.pm:427-445), so CrossRef's
//! `generate_url` finds its page. Repro `index-bib/glossaryref_links_to_its_list_entry`.
use latexml::util::test::{assert_element, check_requirements, error_count, loads};

use crate::glossary_refs_post::convert_html_pages;

const REPRO: &str = include_str!(
  "../../../tools/perfect_kernel/repros/index-bib/glossaryref_links_to_its_list_entry.tex"
);

/// The chapter's paragraph: every reference but `phi`'s (its glossary is not printed) a link to `<page>#glo.<list>.<key>`.
fn linked_paragraph(page: &str) -> String {
  let link = |target: &str, title: &str, text: &str| {
    format!(
      r#"<a href="{page}#glo.{target}"><span href="{page}#glo.{target}" title="{title}" class="ltx_glossaryref">{text}</span></a>"#
    )
  };
  let erp = |text: &str| link("acronym.ERP", "Enterprise Resource Planning", text);
  let ledger = |text: &str| link("main.ledger", "A book of accounts", text);
  format!(
    r#"<p class="ltx_p">A {}; the {}; {}; {}; {}; {}; {}; and <span title="The golden ratio" class="ltx_glossaryref">phi</span>.</p>"#,
    erp("Enterprise Resource Planning (ERP)"),
    ledger("ledgers"),
    ledger("Ledger"),
    erp("ERP"),
    erp("Enterprise Resource Planning"),
    erp("Enterprise Resource Planning (ERP)"),
    ledger("the books"),
  )
}

/// `\gls`, `\glspl`, `\Gls`, `\acrshort`, `\acrlong`, `\acrfull` and `\glslink` each link to the list entry on the
/// same page; the base rendered each as a bare `<span class="ltx_glossaryref">`.
#[test]
fn glossary_references_link_to_their_list_entries() {
  if !check_requirements(loads::GLOSSARIES) {
    return;
  }
  let (stderr, pages) = convert_html_pages(REPRO, &[], &["t.html"]);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(stderr.matches("Warning:").count(), 0, "{stderr}");
  assert_element(&pages[0], "p", &[r#"class="ltx_p""#], &linked_paragraph(""));
}

/// Split by chapter, the lists are on another page: the references link into it (`Ch2.html#glo.…`), the entry
/// registered at the location of the page MakeIndex built it on.
#[test]
fn split_glossary_references_link_into_the_list_page() {
  if !check_requirements(loads::GLOSSARIES) {
    return;
  }
  let (stderr, pages) =
    convert_html_pages(REPRO, &["--splitat=chapter"], &["Ch1.html", "Ch2.html"]);
  assert_eq!(error_count(&stderr), 0, "{stderr}");
  assert_eq!(stderr.matches("Warning:").count(), 0, "{stderr}");
  assert_element(
    &pages[0],
    "p",
    &[r#"class="ltx_p""#],
    &linked_paragraph("Ch2.html"),
  );
  assert_element(
    &pages[1],
    "dt",
    &[r#"id="glo.acronym.ERP""#],
    r#"<dt id="glo.acronym.ERP" class="ltx_glossaryentry ltx_list_acronym">ERP</dt>"#,
  );
}
