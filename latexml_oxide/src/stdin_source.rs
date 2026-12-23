//! The source read from standard input, `latexml_oxide -` (Perl bin/latexml:173-175, bin/latexmlc:94-96).
//!
//! Perl hands the text on as `literal:…`, decoded once. A file's bytes are decoded line by line, by the encoding the
//! document declares, and every later test looks at the source's name; so the bytes go to a file of their own, which
//! stands in the working directory (`pathname::set_stdin_file`): its `\input`s and figures are looked for there.

use std::io::Read;

use latexml_core::{util::pathname, watchdog};

/// The file standing in for standard input, in a folder removed when this is dropped and on the exits that skip
/// destructors.
pub struct StdinSource {
  pub path: String,
  pub dir:  tempfile::TempDir,
  pub exit: watchdog::RemoveOnExit,
}

/// Read standard input to its end. The file has pdfTeX's `\jobname` for a job from a terminal (tex.web §537); a
/// converted core document is told by its first characters.
pub fn read() -> std::io::Result<StdinSource> {
  let mut bytes = Vec::new();
  std::io::stdin().lock().read_to_end(&mut bytes)?;
  let dir = tempfile::Builder::new()
    .prefix("latexml-stdin-")
    .tempdir()?;
  let exit = watchdog::remove_on_exit(dir.path());
  let name = if is_core_xml(&bytes) {
    "texput.xml"
  } else {
    "texput.tex"
  };
  let file = dir.path().join(name);
  std::fs::write(&file, &bytes)?;
  pathname::set_stdin_file(&file);
  Ok(StdinSource {
    path: file.to_string_lossy().into_owned(),
    dir,
    exit,
  })
}

fn is_core_xml(bytes: &[u8]) -> bool {
  let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
  let text = bytes.trim_ascii_start();
  text.starts_with(b"<?xml") || text.starts_with(b"<document") || text.starts_with(b"<ltx:document")
}
