//! Multi-top-level submission conversion: a main paper + a Supplementary-Material
//! document (both `.bbl`-backed, arXiv's canonical shape) are converted
//! independently and joined into ONE output — the main first, the supplement as
//! an appendix titled by its own `\title`, with the supplement's id/label space
//! prefixed so it can never collide with the main's.
//!
//! Drives the real binary: multi-source handling is CLI behavior (directory
//! auto-detection via `find_top_level_texs`, and several files given
//! side-by-side), invisible to the in-process single-document `Converter`.

use std::{fs, path::Path, process::Command};

fn write(dir: &Path, name: &str, body: &str) { fs::write(dir.join(name), body).unwrap(); }

fn fixture(dir: &Path) {
  write(
    dir,
    "main.tex",
    "\\documentclass{article}\n\\title{The Main Paper}\n\\begin{document}\\maketitle\n\
     \\section{Introduction}\\label{sec:intro} Main body; see \\ref{sec:intro}.\n\\end{document}\n",
  );
  write(
    dir,
    "main.bbl",
    "\\begin{thebibliography}{1}\n\\end{thebibliography}\n",
  );
  write(
    dir,
    "supplement.tex",
    "\\documentclass{article}\n\\title{Supplementary Information for The Main Paper}\n\
     \\begin{document}\\maketitle\n\\section{Extra Derivations}\\label{sec:extra} \
     Supplement body; see \\ref{sec:extra}.\n\\end{document}\n",
  );
  write(
    dir,
    "supplement.bbl",
    "\\begin{thebibliography}{1}\n\\end{thebibliography}\n",
  );
}

fn run(args: &[&str]) -> i32 {
  Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(args)
    .output()
    .expect("spawn latexml_oxide")
    .status
    .code()
    .expect("not killed by a signal")
}

/// The joined output carries both documents, the supplement as a titled
/// appendix, with distinct (prefixed) ids and self-resolving cross-references.
fn assert_joined(html: &str) {
  // Both documents' content is present.
  assert!(html.contains("The Main Paper"), "main title missing");
  assert!(html.contains("Introduction"), "main section missing");
  assert!(
    html.contains("Supplementary Information for The Main Paper"),
    "supplement title missing"
  );
  assert!(
    html.contains("Extra Derivations"),
    "supplement section missing"
  );
  // The supplement is an appendix (its own title as the heading).
  assert!(
    html.contains("ltx_appendix"),
    "supplement not attached as an appendix"
  );
  // Id de-confliction: the main keeps `S1`, the supplement is prefixed `as1_S1`,
  // and neither id is duplicated.
  assert!(html.contains("id=\"S1\""), "main id S1 missing");
  assert!(html.contains("id=\"as1_S1\""), "supplement id not prefixed");
  assert_eq!(
    html.matches("id=\"S1\"").count(),
    1,
    "main id S1 duplicated"
  );
  assert_eq!(
    html.matches("id=\"as1_S1\"").count(),
    1,
    "supplement id duplicated"
  );
  // Cross-references resolve within each document, not across.
  assert!(
    html.contains("href=\"#S1\""),
    "main ref did not resolve to its own section"
  );
  assert!(
    html.contains("href=\"#as1_S1\""),
    "supplement ref did not resolve to its own (prefixed) section"
  );
}

#[test]
fn directory_mode_joins_detected_supplement() {
  let d = tempfile::tempdir().unwrap();
  fixture(d.path());
  let dir_arg = format!("{}/", d.path().display());
  let dest = d.path().join("out.html");
  let code = run(&[
    "--whatsin=directory",
    &dir_arg,
    "--dest",
    dest.to_str().unwrap(),
    "--nocomments",
  ]);
  assert_eq!(code, 0, "conversion exited nonzero");
  assert_joined(&fs::read_to_string(&dest).unwrap());
}

#[test]
fn cli_multiple_files_are_joined() {
  let d = tempfile::tempdir().unwrap();
  fixture(d.path());
  let dest = d.path().join("cli.html");
  let code = run(&[
    d.path().join("main.tex").to_str().unwrap(),
    d.path().join("supplement.tex").to_str().unwrap(),
    "--dest",
    dest.to_str().unwrap(),
    "--nocomments",
  ]);
  assert_eq!(code, 0, "conversion exited nonzero");
  assert_joined(&fs::read_to_string(&dest).unwrap());
}

fn titled(title: &str) -> String {
  format!(
    "\\documentclass{{article}}\n\\title{{{title}}}\n\\begin{{document}}\\maketitle\nText of {title}.\n\\end{{document}}\n"
  )
}

struct Joined {
  code:   Option<i32>,
  stderr: String,
  log:    String,
  xml:    String,
}

/// `files` of `dir` joined into `out.xml`.
fn join(dir: &Path, files: &[&str], args: &[&str]) -> Joined { join_under(dir, files, args, &[]) }

/// [`join`] under `env`.
fn join_under(dir: &Path, files: &[&str], args: &[&str], env: &[(&str, &str)]) -> Joined {
  let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(files)
    .args(["--dest=out.xml", "--log=out.log"])
    .args(args)
    .envs(env.iter().copied())
    .current_dir(dir)
    .output()
    .expect("spawn latexml_oxide");
  let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap();
  Joined {
    code:   out.status.code(),
    stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    log:    read("out.log"),
    xml:    read("out.xml"),
  }
}

impl Joined {
  /// The `level` lines of the messages, the same ones in the log.
  #[track_caller]
  fn records(&self, level: &str) -> Vec<&str> {
    let of = |text: &'_ str| {
      text
        .lines()
        .filter(|l| l.starts_with(level))
        .map(str::to_string)
        .collect::<Vec<_>>()
    };
    assert_eq!(of(&self.stderr), of(&self.log), "{}", self.stderr);
    self.log.lines().filter(|l| l.starts_with(level)).collect()
  }
  fn verdict(&self) -> &str { self.stderr.trim_end().lines().last().unwrap_or_default() }
}

/// A file that gives no document is one Error naming it, in the log too, the main one as a supplement, and the others
/// are kept; the last line counts the messages of every file.
#[test]
fn a_file_without_a_document_leaves_the_others() {
  let d = tempfile::tempdir().unwrap();
  write(
    d.path(),
    "main.tex",
    &titled("Main").replace(
      "\\begin{document}",
      "\\usepackage{nosuchpackage}\\begin{document}\\nosuchmacro",
    ),
  );
  write(d.path(), "one.tex", &titled("One"));
  write(d.path(), "void.tex", "\\endinput\n");
  write(d.path(), "two.tex", &titled("Two"));
  let run = join(
    d.path(),
    &["main.tex", "one.tex", "void.tex", "two.tex"],
    &[],
  );
  assert_eq!(run.code, Some(0), "{}", run.log);
  let errors = run.records("Error:");
  assert_eq!(errors.len(), 2, "{errors:?}");
  assert!(
    errors[0].starts_with("Error:undefined:\\nosuchmacro "),
    "{errors:?}"
  );
  assert_eq!(
    errors[1],
    "Error:multidoc:supplement 'void.tex' is left out: it gives no document"
  );
  assert_eq!(
    run.verdict(),
    "Conversion complete: 1 warning; 2 errors; 1 undefined macro[\\nosuchmacro]"
  );
  assert!(
    run.log.trim_end().ends_with("Status:conversion:2"),
    "{}",
    run.log
  );
  for text in ["Text of Main.", "Text of One.", "Text of Two."] {
    assert_eq!(run.xml.matches(text).count(), 1, "{}", run.xml);
  }
  let run = join(d.path(), &["void.tex", "one.tex"], &[]);
  assert_eq!(run.code, Some(0), "{}", run.log);
  assert_eq!(run.records("Error:"), [
    "Error:multidoc:main 'void.tex' gives no document"
  ]);
  assert_eq!(run.verdict(), "Conversion complete: 1 error");
  assert_eq!(run.xml.matches("Text of One.").count(), 1, "{}", run.xml);
}

/// A supplement that is not there has its own Error, the only one: what the join adds is an Info.
#[test]
fn a_missing_supplement_is_counted_once() {
  let d = tempfile::tempdir().unwrap();
  write(d.path(), "main.tex", &titled("Main"));
  let run = join(d.path(), &["main.tex", "nothere.tex"], &[]);
  let errors = run.records("Error:");
  assert_eq!(errors.len(), 1, "{errors:?}");
  assert!(
    errors[0].starts_with("Error:missing_file:nothere.tex "),
    "{errors:?}"
  );
  assert_eq!(
    run
      .records("Info:multidoc:supplement 'nothere.tex' is left out: ")
      .len(),
    1
  );
}

/// Supplements whose sessions cannot start, as after the deadline, are each named as left out, their Fatals in the log.
#[test]
fn a_supplement_whose_session_cannot_start_is_named() {
  let d = tempfile::tempdir().unwrap();
  let files = ["main.tex", "one.tex", "two.tex"];
  for (file, title) in files.iter().zip(["Main", "One", "Two"]) {
    write(d.path(), file, &titled(title));
  }
  let run = join_under(d.path(), &files, &[], &[(
    "LATEXML_INJECT_FAILURE",
    "session",
  )]);
  assert_eq!(run.code, Some(1), "{}", run.stderr);
  assert_eq!(run.records("Fatal:").len(), 2, "{}", run.log);
  for file in ["one.tex", "two.tex"] {
    let named = format!("Info:multidoc:supplement '{file}' is left out: ");
    assert_eq!(run.records(&named).len(), 1, "{}", run.log);
  }
  assert_eq!(run.verdict(), "Conversion failed: 2 fatal errors");
  assert_eq!(run.xml.matches("Text of Main.").count(), 1, "{}", run.xml);
}
