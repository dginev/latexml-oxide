//! A paper's own import.sty is told from TeX Live's wherever the conversion runs: in the paper's directory kpathsea finds
//! the paper's file first, `.` being first on its path (`own_file::tree_file`, `pathname::kpsewhich_beside_cwd`).

use std::process::Command;

#[test]
fn a_papers_own_file_is_read_in_its_own_directory() {
  if !latexml::util::test::check_requirements(&["import.sty"]) {
    return;
  }
  let dir = tempfile::tempdir().unwrap();
  std::fs::write(
    dir.path().join("import.sty"),
    "\\newcommand{\\veck}{kay}\n\\newcommand{\\vecq}{queue}\n",
  )
  .unwrap();
  std::fs::write(
    dir.path().join("doc.tex"),
    "\\documentclass{article}\n\\usepackage{import}\n\\begin{document}\n\\veck\n\\end{document}\n",
  )
  .unwrap();
  let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["doc.tex", "--dest=doc.xml"])
    .current_dir(dir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log = String::from_utf8_lossy(&out.stderr);
  let xml = std::fs::read_to_string(dir.path().join("doc.xml")).unwrap_or_default();
  assert!(
    log.contains("No obvious problems") && xml.contains(">kay</p>"),
    "{log}\n{xml}"
  );
}

/// Where no raw class or package may be read, the binding answers for the paper's own file of its name too, however the
/// class is asked for: the request ended in "File not found: llncs.cls" and an empty page (1805.03728's cecs.cls).
#[test]
fn without_raw_reads_the_binding_answers_for_an_own_file() {
  if !latexml::util::test::check_requirements(&["llncs.cls", "import.sty"]) {
    return;
  }
  let own = "\\LoadClass{article}\n\\newcommand{\\aaone}{ONE}\\newcommand{\\aatwo}{TWO}\\newcommand{\\aathree}{THREE}\n";
  for (class, file, package) in [
    ("./llncs", "llncs.cls", ""),
    ("cls/llncs", "cls/llncs.cls", ""),
    ("LLNCS", "LLNCS.cls", ""),
    ("article", "import.sty", "\\usepackage{import}\n"),
  ] {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("cls")).unwrap();
    let own = if package.is_empty() {
      own
    } else {
      &own[own.find('\n').unwrap()..]
    };
    std::fs::write(dir.path().join(file), own).unwrap();
    std::fs::write(
      dir.path().join("doc.tex"),
      format!(
        "\\documentclass{{{class}}}\n{package}\\title{{Tee}}\n\\begin{{document}}\n\\maketitle\nBody.\n\\end{{document}}\n"
      ),
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(["doc.tex", "--dest=doc.xml", "--noincludestyles"])
      .current_dir(dir.path())
      .output()
      .expect("spawn latexml_oxide");
    let log = String::from_utf8_lossy(&out.stderr);
    let xml = std::fs::read_to_string(dir.path().join("doc.xml")).unwrap_or_default();
    assert!(
      !log.contains("Error:")
        && !log.contains("Fatal:")
        && xml.contains(">Tee</title>")
        && xml.contains(">Body.</p>"),
      "{class}: {log}\n{xml}"
    );
  }
}
