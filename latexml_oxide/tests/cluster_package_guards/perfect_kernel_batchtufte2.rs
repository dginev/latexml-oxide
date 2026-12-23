//! TUFTE2: a copy of tufte-common.def under another name takes the binding by its `\ProvidesFile` (2004.05631's
//! tufte-common-tai.def). The rest of the batch is in guard rows (`cross-references/tufte_*`, `captions-floats/tufte_*`).
use std::process::Command;

use latexml::util::test::{check_requirements, convert_files_with, error_count};

/// The text of the TeX tree's file `name`.
fn tree_file(name: &str) -> String {
  let found = Command::new("kpsewhich")
    .arg(name)
    .output()
    .expect("kpsewhich runs");
  let path = String::from_utf8_lossy(&found.stdout).trim().to_string();
  std::fs::read_to_string(path).expect("the file reads")
}

#[test]
fn a_renamed_copy_of_tufte_common_takes_its_binding() {
  if !check_requirements(&["tufte-common.def", "tufte-handout.cls"]) {
    return;
  }
  let class = tree_file("tufte-handout.cls").replace("tufte-common.def", "own-common.def");
  let common = tree_file("tufte-common.def");
  assert!(class.contains("own-common.def") && common.contains(r"\ProvidesFile{tufte-common.def}"));
  let (log, xml) = convert_files_with(
    r"\documentclass{own-handout}
\begin{document}
Aa\sidenote[][1cm]{One.} Bb.
\begin{marginfigure}x\caption{Mf.}\end{marginfigure}
\begin{figure}y\caption[][6pt]{Main.}\end{figure}
\end{document}",
    &[("own-handout.cls", &class), ("own-common.def", &common)],
    Some("[rawstyles,rawclasses]latexml.sty"),
  );
  assert_eq!(error_count(&log), 0, "{log}");
  assert!(
    xml.contains(r#"Aa<note mark="1" role="footnote" xml:id="footnote1">"#),
    "{xml}"
  );
  assert!(xml.contains(r#"class="ltx_marginfigure""#), "{xml}");
  assert!(
    xml.contains(r#"<caption><tag close=": ">Figure 2</tag>Main.</caption>"#),
    "{xml}"
  );
}
