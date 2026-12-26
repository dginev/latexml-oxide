//! Guards for LTCHECKFREE: a paper's own longtable — a file declaring itself longtable, or its own longtable.sty — is
//! read after the binding as its stand-in's copy and keeps its own `{longtable}` (`state::declare_copy_environment`,
//! `author_files::PAPER_COPIES_READ`; OXIDIZED_DESIGN_DIVERGENCES #731 rule 15): its `\longtable` stands, with its
//! column check or without it, as TeX runs it, and its `\endlongtable` too unless that `\longtable` opens the binding's
//! `\LT@array`. longtable's `\LT@err` is an Error, as longtable.sty:47 (OD #1197).

use latexml::util::test::{assert_element, convert_files_with, error_count, warning_count};

use super::perfect_kernel_batchz4::run;

macro_rules! repro {
  ($path:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/stand-in-copies/own_copy/",
      $path
    ))
  };
}

const PROVIDES: &str =
  "Warning:latex:provides You have requested package `mylt', but the package provides `longtable'";
const LT_ERROR: &str =
  "Error:latex:(longtable) Package longtable Error: longtable not in 1-column mode ";

/// Each `<p>` element's text, whole, in document order.
fn paragraphs(xml: &str) -> Vec<String> {
  xml
    .match_indices("<p ")
    .map(|(start, _)| {
      let open = start + xml[start..].find('>').expect("p open tag") + 1;
      let close = open + xml[open..].find("</p>").expect("closed p");
      xml[open..close].to_string()
    })
    .collect()
}

/// The paper's own environment's table, `\par\noindent\begin{tabular}{cc}` in the second paragraph.
const OWN_TABLE: &str = concat!(
  r#"<para class="ltx_noindent" xml:id="p2"><tabular vattach="middle" xml:id="p2.1"><tbody><tr xml:id="p2.1.1">"#,
  r#"<td align="center" xml:id="p2.1.1.1">a</td><td align="center" xml:id="p2.1.1.2">two</td>"#,
  r#"</tr></tbody></tabular></para>"#
);

/// A copy declared longtable keeps its own `\longtable`: an author's `{longtable}` around a `tabular` (0 errors), a
/// copy opening `\LT@array` without (0) and with (1 error) the column check, as pdflatex. Witness astro-ph0411798.
#[test]
fn a_longtable_copy_keeps_its_own_longtable() {
  let (log, xml) = run(repro!("longtable_copy_without_the_check.tex"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 1), "{log}");
  assert!(log.contains(PROVIDES), "{log}");
  assert!(!log.contains("longtable not in 1-column mode"), "{log}");
  assert_eq!(paragraphs(&xml), ["Before: two.", "After: two."], "{xml}");
  assert_element(&xml, "para", &[r#"xml:id="p2""#], OWN_TABLE);

  let table = concat!(
    r#"<table inlist="lot" xml:id="S0.T1"><tags><tag>Table 1</tag><tag role="refnum">1</tag>"#,
    r#"<tag role="typerefnum">Table 1</tag></tags><tabular xml:id="S0.T1.1"><tr xml:id="S0.T1.1.1">"#,
    r#"<td align="center" xml:id="S0.T1.1.1.1">a</td><td align="center" xml:id="S0.T1.1.1.2">two</td>"#,
    r#"</tr></tabular></table>"#
  );
  let tex = repro!("longtable_copy_opening_lt_array.tex");
  let checked = tex.replace(
    "\\def\\longtable{\\par\n",
    "\\def\\longtable{\\par\\if@twocolumn\\LT@err{longtable not in 1-column mode}\\@ehc\\fi\n",
  );
  assert_ne!(checked, tex);
  for (name, tex, errors) in [("check-free", tex, 0), ("checked", checked.as_str(), 1)] {
    let (log, xml) = run(tex);
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (errors, 1),
      "{name}: {log}"
    );
    assert!(log.contains(PROVIDES), "{name}: {log}");
    assert_eq!(
      log.matches("longtable not in 1-column mode").count(),
      errors,
      "{name}: {log}"
    );
    assert_eq!(
      log
        .lines()
        .filter(|line| line.starts_with(LT_ERROR))
        .count(),
      errors,
      "{name}: {log}"
    );
    assert_eq!(
      paragraphs(&xml),
      ["Before: two.", "After: two."],
      "{name}: {xml}"
    );
    assert_element(&xml, "table", &[r#"xml:id="S0.T1""#], table);
  }
}

/// The same environment shipped as the paper's own longtable.sty is read after the binding as its copy; pdflatex: 0
/// errors, the paper's tabular.
#[test]
fn a_shipped_longtable_sty_keeps_its_own_longtable() {
  let (log, xml) = run(repro!("longtable_shipped_without_the_check.tex"));
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(
    log.contains(
      "Info:provide:longtable.sty The paper's longtable.sty declares itself longtable: read as the file its binding \
       stands in for"
    ),
    "{log}"
  );
  assert!(!log.contains("longtable not in 1-column mode"), "{log}");
  assert_eq!(paragraphs(&xml), ["Before: two.", "After: two."], "{xml}");
  assert_element(&xml, "para", &[r#"xml:id="p2""#], OWN_TABLE);
}

/// TeX Live's own longtable.sty shipped beside the paper (both stock shapes, after a run-in `\paragraph`) sets its
/// tables as the binding does, byte for byte, with no empty paragraph (OD #1202). A tree whose longtable.sty
/// predates the `\if@noskipsec` line (v4.17) skips visibly.
#[test]
fn a_shipped_current_longtable_sty_adds_no_paragraph() {
  let path = std::process::Command::new("kpsewhich")
    .arg("longtable.sty")
    .output()
    .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
    .unwrap_or_default();
  let copy = std::fs::read_to_string(&path).unwrap_or_default();
  if !copy.contains(r"\if@noskipsec\mbox{}\par\fi") {
    latexml::util::test::skip_this(&format!(
      "no longtable.sty with `\\if@noskipsec\\mbox{{}}\\par\\fi` on this tree ({path:?})"
    ));
    return;
  }
  // (the advisor's probe d2: a table after text, and one after a run-in `\paragraph`)
  let tex = r"\documentclass{article}
\usepackage{longtable}
\begin{document}
\section{One}
Some text.
\begin{longtable}{cc}
a & b \\
\end{longtable}
Text after.
\paragraph{Run} \begin{longtable}{cc}
c & d \\
\end{longtable}
End.
\end{document}
";
  let (_, binding_xml) = run(tex);
  // (v4.17-v4.18's `\longtable` is v4.19's without its tagging socket line)
  let untagged = copy.replace("  \\UseTaggingSocket{tbl/vmode/begin}%\n", "");
  for (name, copy) in [("current", copy.as_str()), ("untagged", untagged.as_str())] {
    let (log, xml) = convert_files_with(tex, &[("longtable.sty", copy)], Some("ar5iv.sty"));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{name}: {log}"
    );
    assert!(
      log.contains(
        "Info:provide:longtable.sty The paper's longtable.sty declares itself longtable: read as the file its \
         binding stands in for"
      ),
      "{name}: {log}"
    );
    assert!(
      log.contains(r"Info:provide:\longtable \longtable keeps LaTeXML's definition"),
      "{name}: {log}"
    );
    assert_eq!(
      paragraphs(&xml),
      ["Some text.", "Text after.", "End."],
      "{name}: {xml}"
    );
    assert_eq!(xml, binding_xml, "{name}");
  }
}

/// With no longtable copy, `\usepackage{longtable}` is the binding's load alone, so a stand-in copy read later
/// (aas_macros.sty) defines a longtable name as TeX does. pdflatex: "Text ApJ and SETLONGMARK.".
#[test]
fn a_longtable_load_without_a_copy_owns_nothing() {
  let (log, xml) = convert_files_with(
    r"\documentclass{article}
\usepackage{longtable}
\usepackage{aas_macros}
\begin{document}
Text \apj{} and \setlongtables.
\end{document}
",
    &[(
      "aas_macros.sty",
      "\\ProvidesPackage{aas_macros}\n\\def\\apj{ApJ}\n\\def\\aj{AJ}\n\\def\\setlongtables{SETLONGMARK}\n",
    )],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(
    !log.contains(r"\setlongtables keeps LaTeXML's definition"),
    "{log}"
  );
  assert_eq!(paragraphs(&xml), ["Text ApJ and SETLONGMARK."], "{xml}");
}

/// A longtable copy that only kpathsea (`TEXMFHOME` beside the paper) or `\input@path` reaches is not the paper's
/// copy: the binding sets the table and its column check errs in two columns, as pdflatex (1 error) does.
#[test]
fn a_longtable_sty_outside_the_papers_search_is_not_its_copy() {
  let tex = repro!("longtable_shipped_without_the_check.tex");
  let start = tex.find("\\documentclass").expect("documentclass");
  let (header, body) = tex.split_at(start);
  let copy = &header[header.find("\\ProvidesPackage").expect("the copy")
    ..header.find("\\end{filecontents*}").unwrap()];
  let binding_table = |xml: &str| {
    assert_element(
      xml,
      "table",
      &[r#"xml:id="S0.T1""#],
      concat!(
        r#"<table inlist="lot" xml:id="S0.T1"><tags><tag>Table 1</tag><tag role="refnum">1</tag>"#,
        r#"<tag role="typerefnum">Table 1</tag></tags><tabular xml:id="S0.T1.1"><tr xml:id="S0.T1.1.1">"#,
        r#"<td align="center" xml:id="S0.T1.1.1.1">a</td><td align="center" xml:id="S0.T1.1.1.2">two</td>"#,
        r#"</tr></tabular></table>"#
      ),
    )
  };

  let input_path = body.replace(
    "\\usepackage{longtable}",
    "\\makeatletter\\def\\input@path{{sty/}}\\makeatother\n\\usepackage{longtable}",
  );
  assert_ne!(input_path, body);
  let (log, xml) = convert_files_with(
    &input_path,
    &[("sty/longtable.sty", copy)],
    Some("ar5iv.sty"),
  );
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert_eq!(
    log
      .lines()
      .filter(|line| line.starts_with(LT_ERROR))
      .count(),
    1,
    "{log}"
  );
  assert!(!log.contains("Info:provide:longtable.sty"), "{log}");
  assert_eq!(paragraphs(&xml), ["Before: two.", "After: two."], "{xml}");
  binding_table(&xml);

  let workdir = tempfile::tempdir().expect("create tempdir");
  let texmf = workdir.path().join("texmf");
  let tools = texmf.join("tex/latex/tools");
  std::fs::create_dir_all(&tools).expect("create the texmf tree");
  std::fs::write(tools.join("longtable.sty"), copy).expect("write longtable.sty");
  std::fs::write(workdir.path().join("t.tex"), body).expect("write t.tex");
  let found = std::process::Command::new("kpsewhich")
    .arg("longtable.sty")
    .env("TEXMFHOME", &texmf)
    .output()
    .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
    .unwrap_or_default();
  if !std::path::Path::new(&found).starts_with(&texmf) {
    latexml::util::test::skip_this(&format!(
      "kpathsea does not search TEXMFHOME first on this tree ({found:?})"
    ));
    return;
  }
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "t.tex",
      "--dest",
      "t.xml",
      "--nocomments",
      "--timeout=110",
      "--preload=ar5iv.sty",
    ])
    .env("TEXMFHOME", &texmf)
    .current_dir(workdir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&output.stderr).replace('\u{1b}', "");
  assert_eq!((error_count(&log), warning_count(&log)), (1, 0), "{log}");
  assert!(!log.contains("Info:provide:longtable.sty"), "{log}");
  let xml = std::fs::read_to_string(workdir.path().join("t.xml")).expect("t.xml");
  assert_eq!(paragraphs(&xml), ["Before: two.", "After: two."], "{xml}");
  binding_table(&xml);
}
