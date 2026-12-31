//! Guards for KAPPROC: the kapproc.cls binding (Kluwer's proceedings class, not in TeX Live; witnesses
//! astro-ph0209066, q-bio0310016, astro-ph0612071, cond-mat0307735, astro-ph0409327). One guard per path of the
//! binding: the title block (`\articletitle` as the document title, the class's fonts), the chapter bibliography and
//! the named `.bbl`, the table rules and notes, the lettered captions' numbering, `\sidebyside`'s panels,
//! `\chapappendix`'s lettering, the 2001 version's macros beside a document's own, a shipped copy read after the
//! binding, and the author-index commands (astro-ph0501138, astro-ph0309439, astro-ph0501572). Each converts its repro
//! (pdflatex-checked against the shipped class; `kapproc_authorindex_no_class` ships none: "oracle: not run") and
//! asserts zero Errors and Warnings and the whole element.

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
/// subtitle; each `\author` with its `\affil` and `\email` a creator (kapproc.cls :1004-1005, :840-909); the class's
/// `\font\emailfont` (2004 :2403) sets a document's own text (math0309216).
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
  assert!(
    xml.contains(
      "<p xml:id=\"S1.p1.1\">Body text, mail <text font=\"sansserif\" fontsize=\"80%\" xml:id=\"S1.p1.1.1\">ann@a.org</text>.</p>"
    ),
    "{xml}"
  );
}

/// `\chapbblname{name}` names the `.bbl` that `\chapbibliography` reads (:1974-1993): none before it is named, and a
/// named file that does not exist is skipped as `\@input` skips it ("No file …", no Error); the existing one is the
/// bibliography.
#[test]
fn chapbibliography_reads_the_named_bbl() {
  let (log, xml) = convert_files_with(
    repro!("bbl/kapproc_chapbibliography.tex"),
    &[("kapproc_refs.bbl", repro!("bbl/kapproc_refs.bbl"))],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(texts(&xml, "<bibliography ", "</bibliography>"), [
    "References [1] 1 A. Able, First paper, 2001."
  ]);
  assert!(
    xml.contains("<bibitem key=\"one\" xml:id=\"bib.bib1\">"),
    "{xml}"
  );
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

/// A lettered caption appends its letter to the number (kapproc.cls 2004 :1686-1709). One flag across figures and
/// tables: a plain caption of either kind, an `a` or an `A` starts a series, whose first caption steps its counter and
/// the rest keep theirs; an appendix's reset of the counters is no plain caption (pdflatex: Figure 5b after Table 1,
/// Table 1b, Figure A.0b). A short caption is kept.
#[test]
fn lettered_captions_number_as_the_class() {
  let xml = convert_clean(repro!("kapproc_lettered_caption.tex"));
  assert_eq!(texts(&xml, "<tag>", "</tag>")[1..], [
    "Figure 1a",
    "Figure 1b",
    "Figure 2",
    "Figure 3a",
    "Figure 4a",
    "Table 1",
    "Figure 5b",
    "Table 1b",
    "Figure 6A",
    "Figure A.0b"
  ]);
  assert_eq!(texts(&xml, "<toccaption", "</toccaption>"), [
    "1a First panel",
    "1b Second panel",
    "2 Plain",
    "3a Third first",
    "4a Short",
    "1 Plain table",
    "5b After a table",
    "1b Table in the series",
    "6A Capital",
    "A.0b Appendix b"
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

/// `\chapappendix{title}` heads "Appendix: title" and letters its equations, figures and tables (the class's one
/// `\ifappendon`, :1029-1076, :1345-1373); an empty title heads "Appendix B". pdflatex: "See Figures 1 and A.1, Table
/// A.1" (math0309216's appendix figures).
#[test]
fn chapappendix_letters_its_equations() {
  let xml = convert_clean(repro!("kapproc_appendix.tex"));
  let floats: Vec<(String, String)> = xml
    .match_indices(" labels=\"LABEL:")
    .map(|(at, open)| {
      let label = &xml[at + open.len()..];
      const REFNUM: &str = "<tag role=\"refnum\">";
      let refnum = &label[label.find(REFNUM).expect("refnum") + REFNUM.len()..];
      (
        label[..label.find('"').expect("closed label")].to_string(),
        refnum[..refnum.find('<').expect("closed refnum")].to_string(),
      )
    })
    .collect();
  assert_eq!(
    floats,
    [("f1", "1"), ("t1", "1"), ("f2", "A.1"), ("t2", "A.1")]
      .map(|(l, r)| (l.to_string(), r.to_string()))
  );
  assert_eq!(texts(&xml, "<tag>", "</tag>")[1..], [
    "(1)",
    "Figure 1",
    "Table 1",
    "(A.1)",
    "Figure A.1",
    "Table A.1"
  ]);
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

/// The 2001/05/23 version's `\la` (:3387) where the document defines none; the document's own `\ga` and `\plotone`
/// (`\newcommand` in the preamble, which the other versions leave free: cond-mat0504307's `\la`) and `\plottwo`
/// (in the text) are kept, as pdflatex with the 2000 and 2004 versions: "MYPLOT x.eps BODYPLOT y.eps z.eps".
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
  assert!(
    xml.contains("<XMTok font=\"italic\" name=\"gamma\" role=\"UNKNOWN\">\u{3b3}</XMTok>"),
    "{xml}"
  );
  assert_eq!(texts(&xml, "<p xml:id=\"S1.F1.1\">", "</p>"), [
    "MYPLOT x.eps BODYPLOT y.eps z.eps"
  ]);
  assert!(!xml.contains("<graphics"), "{xml}");
}

/// A paper's shipped kapproc.cls (14 census papers; hep-th0202015) is an author's file the binding stands in for
/// (`author_files::AUTHOR_FILE_STAND_INS`): the binding wins (FIDELITY_CHARTER §5), and the copy, read after it,
/// provides only what the binding lacks (OXIDIZED_DESIGN_DIVERGENCES #731). The stand-in, written from scratch, heads
/// the article "RAWCLASS" in pdflatex; its `\kapextra` stays. Like the class, it names the figure "Fig." while its
/// `\fnum@figure` prints "Figure" (2000 :299/:1585, 2004 :302/:1713): the tag says "Figure 1", a document's
/// `\figurename` "Fig." (pdflatex: "Figure 1: A figure", "see Fig. 1").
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
  assert!(
    xml.contains(
      "<p xml:id=\"S1.p1.1\">Text with the copy extra; see Fig.\u{a0}<ref labelref=\"LABEL:f1\"/>.</p>"
    ),
    "{xml}"
  );
  assert_eq!(texts(&xml, "<caption", "</caption>"), ["Figure 1 A figure"]);
}

/// `\acknowledgments` heads "Acknowledgments" and `\acknowledgment` (and `{acknowledgment}`) "Acknowledgment", as every
/// version prints them (2000 :1996-2000, 2004 :2241-2249; astro-ph0209256), not OmniBus's "Acknowledgements".
#[test]
fn acknowledgment_headings_are_the_class() {
  let xml = convert_clean(repro!("kapproc_acknowledgments.tex"));
  let opens: Vec<&str> = xml
    .match_indices("<acknowledgements ")
    .map(|(at, _)| &xml[at..=at + xml[at..].find('>').expect("open tag")])
    .collect();
  assert_eq!(opens, [
    r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements1">"#,
    r#"<acknowledgements inlist="toc" name="Acknowledgments" xml:id="S1.acknowledgements2">"#,
    r#"<acknowledgements inlist="toc" name="Acknowledgment" xml:id="S1.acknowledgements3">"#
  ]);
  assert_eq!(texts(&xml, "<acknowledgements ", "</acknowledgements>"), [
    "Thanks to all.",
    "Thanks again.",
    "One thanks."
  ]);
}

/// The class's text where OmniBus or the kernel print otherwise: the 2001 version's `\ion{H}{1}` "H I" in small roman
/// numerals (:3401; astro-ph0212395's copy), not OmniBus's "H \textsc{1}"; every version's enumerate labels without a
/// period (2000 :521-524, 2004 :526-529).
#[test]
fn ion_and_enumerate_labels_are_the_class() {
  let xml = convert_clean(repro!("kapproc_ion_enumerate.tex"));
  assert!(
    xml.contains(
      "<p xml:id=\"S1.p1.1\">Lines of H\u{a0}<text fontsize=\"90%\" xml:id=\"S1.p1.1.1\">I</text> and O\u{a0}<text fontsize=\"90%\" xml:id=\"S1.p1.1.2\">VI</text>.</p>"
    ),
    "{xml}"
  );
  assert_eq!(texts(&xml, "<tags>", "</tags>")[1..], [
    "1 1 item 1",
    "2 2 item 2"
  ]);
}

/// The first `<p …>…</p>` of `xml`, its formulas reduced to their `tex=`.
fn first_paragraph(xml: &str) -> String {
  let at = xml.find("<p ").expect("a paragraph");
  let p = &xml[at..at + xml[at..].find("</p>").expect("closed paragraph")];
  let mut out = String::new();
  let mut rest = &p[p.find('>').expect("open tag") + 1..];
  while let Some(math) = rest.find("<Math ") {
    out.push_str(&rest[..math]);
    let tex = math + rest[math..].find("tex=\"").expect("tex") + 5;
    let end = tex + rest[tex..].find('"').expect("closed tex");
    out.push_str(&format!("${}$", &rest[tex..end]));
    rest = &rest[end + rest[end..].find("</Math>").expect("closed formula") + 7..];
  }
  out.push_str(rest);
  out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The author index is the binding's (2004 :2729-2779): a shipped copy's `\startauthorindex`, run twice, makes `\,` call
/// itself in math (astro-ph0501138: Fatal PushbackLimit); ours never arms it. `\anx{Name*}` prints the name up to its
/// first `*`, `\anxx` nothing, the copy's own `\copyonly` stays; with one `\anx` (the control) the text is pdflatex's.
#[test]
fn author_index_commands_are_the_bindings() {
  for (tex, want) in [
    (
      repro!("authorindex/kapproc_authorindex_shipped_loop.tex"),
      r"Silent. Shown Jane Roe here. COPYONLY. Math $\sim 2.5\,{L}_{\odot}$ end.",
    ),
    (
      repro!("authorindex/kapproc_authorindex_shipped_single.tex"),
      r"Shown Jane Roe here and $a\,b$.",
    ),
  ] {
    let (log, xml) = convert_files_with(
      tex,
      &[("kapproc.cls", repro!("authorindex/kapproc.cls"))],
      Some(PRELOAD),
    );
    assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
    assert_eq!(log.matches("Fatal:").count(), 0, "{log}");
    assert_eq!(texts(&xml, "<title>", "</title>"), ["Title"]);
    assert_eq!(first_paragraph(&xml), want, "{xml}");
  }
}

/// With no shipped class the three commands are defined (astro-ph0309439, astro-ph0501572: `\anxx` undefined, its
/// index name left in the text): the silent ones print nothing, `\,` in an index name included.
#[test]
fn author_index_without_a_shipped_class() {
  let xml = convert_clean(repro!("kapproc_authorindex_no_class.tex"));
  assert_eq!(
    first_paragraph(&xml),
    r"Silent. Shown Jane Roe here. Math $a\,b$ end.",
    "{xml}"
  );
}

/// The class sets an index name in a group (2004 :2733-2742 `\authorastsplit`): a declaration in it ends with the
/// name, with a shipped copy beside the document and with none.
#[test]
fn author_index_name_is_set_in_a_group() {
  let tex = repro!("authorindex/kapproc_authorindex_declaration_in_the_name.tex");
  let want = r#"<p xml:id="p1.1">A <text font="italic" xml:id="p1.1.1">Jane Roe</text> upright. B Ann Lee.</p>"#;
  let (log, shipped) = convert_files_with(
    tex,
    &[("kapproc.cls", repro!("authorindex/kapproc.cls"))],
    Some(PRELOAD),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  for xml in [shipped, convert_clean(tex)] {
    let at = xml.find("<p ").expect("a paragraph");
    assert_eq!(
      &xml[at..at + xml[at..].find("</p>").expect("closed paragraph") + 4],
      want
    );
  }
}
