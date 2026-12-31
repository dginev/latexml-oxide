//! OWNFILE: what a shipped file is, a copy of a bound one or its own (`latexml_core::binding::own_file`), is asked of the
//! file at hand; the rows are in `repros/loader/`.
use latexml::util::test::{convert_on_one_thread, convert_with};

use super::perfect_kernel_batch46::{error_count, warning_count};

/// Two documents on one thread, as `cortex_worker` converts them, each with a class of the same name beside it: the
/// first only loads article, the second a renamed imsart.cls (the shape of 1509.07566). A no-regression guard: a class
/// remembered from the first document would lose the second's address.
#[test]
fn each_document_reads_its_own_class_of_one_name() {
  let own = [("imsart2.cls", "\\LoadClass{article}\n")];
  let copy = [
    (
      "imsart2.cls",
      "\\LoadClass{article}\n\\RequirePackage{imsart2}\n",
    ),
    (
      "imsart2.sty",
      "\\newenvironment{frontmatter}{}{}\n\\newenvironment{aug}{}{}\n\\newcommand\\address[1]{\\par#1\\par}\n\
       \\newcommand\\fnms[1]{#1}\\newcommand\\snm[1]{#1}\n",
    ),
  ];
  let plain = "\\documentclass{imsart2}\n\\newcommand\\address[1]{at #1}\n\\begin{document}\nBody \\address{Tidal Lab}.\n\
               \\end{document}\n";
  let titled = "\\documentclass{imsart2}\n\\begin{document}\n\\begin{frontmatter}\n\\title{Tides}\n\\begin{aug}\n\
                \\author{\\fnms{Ann} \\snm{Lee}}\n\\address{Tidal Lab}\n\\end{aug}\n\\end{frontmatter}\nBody.\n\
                \\end{document}\n";
  let document = |files: &[(&str, &str)], tex: &str| {
    let dir = tempfile::tempdir().expect("a directory");
    for (name, text) in files.iter().chain(&[("paper.tex", tex)]) {
      std::fs::write(dir.path().join(name), text).expect("a source file");
    }
    dir
  };
  let dirs = [
    document(&own, plain),
    document(&copy, titled),
    document(&own, plain),
  ];
  let sources = dirs
    .iter()
    .map(|dir| dir.path().join("paper.tex").to_string_lossy().into_owned())
    .collect();
  let runs = convert_on_one_thread(sources, Some("ar5iv.sty"));
  for (log, _) in &runs {
    assert_eq!((error_count(log), warning_count(log)), (0, 0), "{log}");
  }
  let own_text = r#"<p xml:id="p1.1">Body at Tidal Lab.</p>"#;
  let contact = r#"role="address">Tidal Lab</contact>"#;
  let holds: Vec<(bool, bool)> = runs
    .iter()
    .map(|(_, xml)| (xml.contains(own_text), xml.contains(contact)))
    .collect();
  assert_eq!(
    holds,
    [(true, false), (false, true), (true, false)],
    "{runs:#?}"
  );
}

/// The log's verdict on a file that loads a base TeX Live lacks, by its text and by its declaration: the names, not the
/// load, make it a copy or not (cond-mat0605226, cond-mat0605515, 0712.0952).
#[test]
fn an_overlay_of_a_base_tex_live_lacks_is_judged_by_its_names() {
  macro_rules! overlay {
    ($name:literal) => {
      include_str!(concat!(
        "../../../tools/perfect_kernel/repros/loader/overlay_",
        $name,
        ".tex"
      ))
    };
  }
  for (tex, verdict) in [
    (
      overlay!("restating_a_class_tex_live_lacks"),
      "The paper's elsart9.cls is a copy of elsart.cls (it loads it, and 2 of its 3 names are among the binding's ",
    ),
    (
      overlay!("declaring_the_class_it_restates"),
      "The paper's elsart_TL.cls declares itself elsart5, loads it, and 2 of its 3 names are among the binding's ",
    ),
    (
      overlay!("with_a_year_in_its_name_loads_its_base_CONTROL"),
      "The paper's elsart41.cls is no copy of elsart.cls, read as itself: it loads it, and 0 of its 13 names are among \
       the binding's ",
    ),
  ] {
    let (log, _) = convert_with(tex, Some("[rawstyles,rawclasses]latexml.sty"));
    assert!(log.contains(verdict), "{verdict}\n{log}");
  }
}
