//! XML of our own making that is read again keeps what is nested deeper than 256 levels
//! (`latexml_core::common::xml::own_xml_options`): the e-book's page and properties, a section spilled to disk,
//! the math tool's formula.

use std::{io::Read, path::Path, process::Command};

/// 300 terms: a row of the sum stands in the next one.
fn deep_sum() -> String {
  (1..300).fold("a_{0}".to_string(), |sum, i| {
    format!("{sum}{}a_{{{i}}}", if i % 2 == 0 { '+' } else { '-' })
  })
}

/// The messages of a conversion of `body`.
fn convert(dir: &Path, body: &str, dest: &str, spill: bool) -> String {
  let tex = format!("\\documentclass{{article}}\n\\begin{{document}}\n{body}\n\\end{{document}}\n");
  std::fs::write(dir.join("doc.tex"), tex).unwrap();
  let mut command = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"));
  command
    .args(["doc.tex", "--dest", dest, "--log=doc.log"])
    .current_dir(dir);
  if spill {
    command
      .env("LATEXML_SPILL_AT_MIB", "1")
      .env("LATEXML_SOFT_YIELD_MIN_BOXES", "1");
  }
  let out = command.output().expect("spawn latexml_oxide");
  String::from_utf8_lossy(&out.stderr).into_owned()
}

#[track_caller]
fn assert_clean(log: &str) {
  assert!(
    log.contains("No obvious problems") && !log.contains("Error:") && !log.contains("Warning:"),
    "{log}"
  );
}

#[test]
fn a_page_of_an_epub_keeps_what_follows_a_deep_formula() {
  let dir = tempfile::tempdir().unwrap();
  let body = format!(
    "${}$\n\n\\begin{{picture}}(9,9)\\line(1,0){{9}}\\end{{picture}}\n\nLast words.",
    deep_sum()
  );
  assert_clean(&convert(dir.path(), &body, "doc.epub", false));
  let file = std::fs::File::open(dir.path().join("doc.epub")).unwrap();
  let mut epub = zip::ZipArchive::new(file).unwrap();
  let mut member = |ending: &str| {
    let name = epub
      .file_names()
      .map(|name| name.unwrap().to_string())
      .find(|name| name.ends_with(ending))
      .unwrap_or_else(|| panic!("no {ending}"));
    let mut text = String::new();
    epub
      .by_name(&name)
      .unwrap()
      .read_to_string(&mut text)
      .unwrap();
    text
  };
  let page = member("doc.xhtml");
  assert!(page.contains("Last words."), "{page}");
  // (the page's properties are read from the page: its picture stands behind the formula)
  let package = member(".opf");
  assert!(package.contains("mathml svg"), "{package}");
}

/// Two sections, the first with `n` boxes, each in the next: a deep tree until the document is finished.
fn nested_boxes(n: usize) -> String {
  format!(
    "\\section{{One}} First words.\n\n\\newcount\\n \\n=0 \\setbox1\\hbox{{}}\n\\loop\\ifnum\\n<{n} \\setbox1\\hbox{{\\ifodd\\n \\itshape\\else\\upshape\\fi\\box1 q}}\\advance\\n1 \\repeat\nBefore \\box1\\ after $a+b$ and more.\n\n\\section{{Two}} Last words."
  )
}

#[test]
fn a_section_spilled_to_disk_keeps_what_follows_a_deep_nest() {
  let whole = tempfile::tempdir().unwrap();
  let spilled = tempfile::tempdir().unwrap();
  let read = |dir: &Path| std::fs::read_to_string(dir.join("doc.xml")).unwrap();
  assert_clean(&convert(whole.path(), &nested_boxes(300), "doc.xml", false));
  assert_clean(&convert(
    spilled.path(),
    &nested_boxes(300),
    "doc.xml",
    true,
  ));
  assert!(read(whole.path()).contains("and more."));
  assert_eq!(read(spilled.path()), read(whole.path()));
  // (libxml2 2.15.2 stops at 2048 levels with `huge` too: what is lost there is an Error)
  let log = convert(spilled.path(), &nested_boxes(2500), "doc.xml", true);
  assert!(
    read(spilled.path()).contains("and more.") || log.contains("Error:libxml:staged_segment"),
    "{log}"
  );
}

#[test]
fn the_math_tool_prints_a_deep_formula_whole() {
  let out = Command::new(env!("CARGO_BIN_EXE_latexmlmath_oxide"))
    .args(["--quiet", &deep_sum()])
    .output()
    .expect("spawn latexmlmath_oxide");
  let math = String::from_utf8_lossy(&out.stdout);
  assert_eq!(math.matches("<mi>a</mi>").count(), 300, "{math}");
}
