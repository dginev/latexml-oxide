//! Guards for the main-file detection of an archive input (`latexml::main_tex::main_tex_in`, which cortex_worker
//! calls too; its own guard is `archive_tests::the_worker_picks_the_main_file_by_the_shared_chooser`): the CLI converts
//! the archive end to end, so the pick is seen in the output. Unix only, as the zip writer it shares.
#![cfg(unix)]
use std::{fs, path::Path, process::Command};

use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::text,
  perfect_kernel_batchparanoidin::write_zip,
};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/main-file/",
      $name,
      ".tex"
    ))
  };
}

/// Convert the archive `files` with the CLI; its log and the text of its document.
fn convert_archive(files: &[(&str, &str)]) -> (String, String) {
  let dir = tempfile::tempdir().unwrap();
  let zip = dir.path().join("paper.zip");
  write_zip(&zip, files);
  let (dest, log) = (dir.path().join("out.xml"), dir.path().join("out.log"));
  let run = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["--nocomments", "--timeout=170"])
    .arg(format!("--dest={}", dest.display()))
    .arg(format!("--log={}", log.display()))
    .arg(&zip)
    .current_dir(dir.path())
    .output()
    .expect("spawn latexml_oxide");
  let log =
    fs::read_to_string(&log).unwrap_or_else(|_| String::from_utf8_lossy(&run.stderr).into_owned());
  (log, document_text(&dest))
}

/// The text of the `ltx:document` at `xml`, empty when none was written.
fn document_text(xml: &Path) -> String {
  let xml = fs::read_to_string(xml).unwrap_or_default();
  xml
    .find("<document")
    .map_or(String::new(), |start| text(&xml[start..]))
}

/// A `\documentclass` preamble with no `\begin{document}`, sorting first, loses to the document beside it
/// (repro main-file/preamble_with_its_own_documentclass; 1710.02427 top-apj.tex, 1907.13413 Preamble.tex): the
/// preamble was converted, Fatal `Document:Malformed` and an empty output.
#[test]
fn batchmainpick_a_preamble_with_its_own_documentclass_is_not_the_main() {
  let (log, text) = convert_archive(&[
    (
      "a-preamble.tex",
      "\\documentclass{article}\n\\usepackage{amsmath}\n",
    ),
    (
      "document.tex",
      repro!("preamble_with_its_own_documentclass"),
    ),
  ]);
  assert_eq!(text, "CHOSE-DOCUMENT", "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
}

/// flatex's `main.flt`, the archive's only LaTeX document, is its source (repro main-file/flatex_flt_is_the_source;
/// 1606.05250, ar5iv issue 537): the archive was Fatal `invalid:no_tex_source`.
#[test]
fn batchmainpick_a_flatex_flt_is_the_source() {
  let (log, text) = convert_archive(&[
    ("main.flt", repro!("flatex_flt_is_the_source")),
    ("main.bbl", ""),
    ("x.sty", "\\def\\x{}\n"),
  ]);
  assert_eq!(text, "CHOSE-FLT", "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
}
