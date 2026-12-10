//! Guards for KAPPROC: the kapproc.cls binding (Kluwer's proceedings class, not in TeX Live; witnesses
//! astro-ph0209066, q-bio0310016, astro-ph0612071, cond-mat0307735, astro-ph0409327). One guard per path of the
//! binding: the title block (`\articletitle` as the document title), the chapter bibliography, the table rules and
//! notes, the lettered captions' numbering, `\sidebyside`'s panels, `\chapappendix`'s lettering, the 2001 version's
//! AASTeX symbols beside a document's own, and a shipped copy read after the binding. Each converts its repro
//! (pdflatex-checked against the shipped class) and asserts zero Errors and Warnings and the whole element.

use latexml::util::test::{convert_files_with, convert_with, error_count, warning_count};

use super::perfect_kernel_batch84b::{creators, text};

const PRELOAD: &str = "ar5iv.sty";

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/class-bindings/kapproc/",
      $path
    ))
  };
}

#[track_caller]
fn convert_clean(tex: &str) -> String {
  let (log, xml) = convert_with(tex, Some(PRELOAD));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  xml
}

/// Every `<open…>…</close>` element's text in `xml`, in order.
fn texts(xml: &str, open: &str, close: &str) -> Vec<String> {
  xml
    .match_indices(open)
    .map(|(at, _)| {
      let end = at + xml[at..].find(close).expect("closed element");
      text(&xml[at + xml[at..].find('>').expect("open tag") + 1..end])
    })
    .collect()
}

/// `\articletitle[short]{long}` is the document's title and its short form the toc title; `\articlesubtitle` the
/// subtitle; each `\author` with its `\affil` and `\email` a creator (kapproc.cls :1004-1005, :840-909).
#[test]
fn title_subtitle_and_authors() {
  let xml = convert_clean(repro!("kapproc_title_authors.tex"));
  assert!(
    xml.contains("<title>A Long Title<break/>on Two Lines</title>\n  <toctitle>Short Title</toctitle>\n  <subtitle>The Subtitle</subtitle>"),
    "{xml}"
  );
  let want: Vec<Vec<String>> = [
    ["Ann Able", "affiliation=Univ A, Town A", "email=ann@a.org"],
    ["Bob Baker", "affiliation=Univ B, Town B", "email=bob@b.org"],
  ]
  .iter()
  .map(|c| c.iter().map(|s| (*s).to_string()).collect())
  .collect();
  assert_eq!(creators(&xml), want, "{xml}");
}

/// `{chapthebibliography}{n}` under `\kluwerbib` is the article's bibliography (:1753-1786), its cites linked.
#[test]
fn chapter_bibliography_is_the_bibliography() {
  let xml = convert_clean(repro!("kapproc_chapter_bibliography.tex"));
  assert_eq!(texts(&xml, "<bibliography ", "</bibliography>"), [
    "References [1] 1 A. Able, First paper, 2001. [2] 2 B. Baker, Second paper, 2002."
  ]);
  assert_eq!(xml.matches("<bibref bibrefs=").count(), 2, "{xml}");
  assert!(
    xml.contains("<bibitem key=\"one\" xml:id=\"bib.bib1\">"),
    "{xml}"
  );
  assert!(
    xml.contains("<bibitem key=\"two\" xml:id=\"bib.bib2\">"),
    "{xml}"
  );
}

/// `\sphline` is a rule between rows (:1454) and `{tablenotes}` the table's note (:1456-1459).
#[test]
fn sphline_rules_and_tablenotes() {
  let xml = convert_clean(repro!("kapproc_table_notes.tex"));
  let borders: Vec<&str> = xml
    .match_indices("border=\"")
    .map(|(at, open)| {
      let start = at + open.len();
      &xml[start..start + xml[start..].find('"').expect("closed attribute")]
    })
    .collect();
  assert_eq!(borders, ["t", "t", "b t", "b t"], "{xml}");
  assert_eq!(texts(&xml, "<table ", "</table>"), [
    "Table 1 1 Table 1 1 Data Table 1 Data A B 1 2 Note on the data."
  ]);
}

/// A lettered caption appends its letter to the number; an `a` (or the first after a plain caption) steps the counter,
/// another letter keeps it (kapproc.cls 2004 :1686-1709): 1a, 1b, 2, 3a, 4a, a short caption kept.
#[test]
fn lettered_captions_number_as_the_class() {
  let xml = convert_clean(repro!("kapproc_lettered_caption.tex"));
  assert_eq!(texts(&xml, "<tag role=\"refnum\">", "</tag>")[1..], [
    "1a", "1b", "2", "3a", "4a"
  ]);
  assert_eq!(texts(&xml, "<toccaption", "</toccaption>"), [
    "1a First panel",
    "1b Second panel",
    "2 Plain",
    "3a Third first",
    "4a Short"
  ]);
}

/// `\sidebyside{…}{…}` sets its two arguments side by side (:3287), each caption its own figure: two panels.
#[test]
fn sidebyside_makes_two_panels() {
  let xml = convert_clean(repro!("kapproc_sidebyside.tex"));
  assert!(
    xml.contains("<figure class=\"ltx_panels_gallery\" panelcols=\"2\""),
    "{xml}"
  );
  assert_eq!(texts(&xml, "<caption", "</caption>"), [
    "Figure 1 Left caption",
    "Figure 2 Right caption"
  ]);
  assert_eq!(texts(&xml, "<p align=\"center\"", "</p>"), [
    "Left art",
    "Right art"
  ]);
}

/// `\chapappendix{title}` heads "Appendix: title" and letters its equations; an empty title heads "Appendix B"
/// (:1057-1076).
#[test]
fn chapappendix_letters_its_equations() {
  let xml = convert_clean(repro!("kapproc_appendix.tex"));
  assert_eq!(texts(&xml, "<title>", "</title>"), [
    "Title",
    "1 Intro",
    "Appendix: Proofs",
    "Appendix B"
  ]);
  assert_eq!(
    texts(&xml, "<equation ", "</equation>")
      .iter()
      .map(|e| e.split_whitespace().next().unwrap_or_default().to_string())
      .collect::<Vec<_>>(),
    ["(1)", "(A.1)"]
  );
}

/// The 2001/05/23 version's `\la` (:3387) where the document defines none; the document's own `\ga` (`\newcommand`,
/// which the other versions leave free: cond-mat0504307's `\la`) is kept.
#[test]
fn aastex_symbols_yield_to_the_document() {
  let xml = convert_clean(repro!("kapproc_aastex_symbols.tex"));
  assert!(xml.contains("tex=\"M\\la 10\""), "{xml}");
  assert!(
    xml.contains(
      "<XMTok meaning=\"less-than-or-similar-to\" name=\"la\" role=\"RELOP\">\u{2272}</XMTok>"
    ),
    "{xml}"
  );
  assert!(xml.contains(">\u{3b3}</XMTok>"), "{xml}");
}

/// A paper's shipped kapproc.cls (14 census papers; hep-th0202015) is an author's file the binding stands in for
/// (`author_files::AUTHOR_FILE_STAND_INS`): the binding wins (FIDELITY_CHARTER §5), and the copy, read after it,
/// provides only what the binding lacks (OXIDIZED_DESIGN_DIVERGENCES #731). The stand-in, written from scratch, heads
/// the article "RAWCLASS" in pdflatex; its `\kapextra` stays.
#[test]
fn binding_wins_over_a_shipped_copy() {
  let (log, xml) = convert_files_with(
    repro!("shipped/kapproc_shipped_copy.tex"),
    &[("kapproc.cls", repro!("shipped/kapproc.cls"))],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(texts(&xml, "<title>", "</title>"), [
    "Shipped Title",
    "1 Intro"
  ]);
  assert_eq!(creators(&xml), [vec![
    "Ann Able".to_string(),
    "affiliation=Univ A".to_string()
  ]]);
  assert_eq!(texts(&xml, "<p xml:id=\"S1.p1.1\">", "</p>"), [
    "Text with the copy extra."
  ]);
}
