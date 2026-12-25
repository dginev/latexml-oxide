//! A document lost in a phase after its digestion is ONE Fatal, exit code 1, with what was built kept: the phases that
//! cannot be driven from TeX fail through the test hook `LATEXML_INJECT_FAILURE`.

use std::{path::Path, process::Command};

const DOC: &str = "\\documentclass{article}\n\\begin{document}\n\\section{One} First words $a+b$.\n\n\
                   \\section{Two} Middle words.\n\n\\section{Three} Last words.\n\\end{document}\n";

struct Run {
  code:   i32,
  stderr: String,
  log:    String,
}

impl Run {
  /// One Fatal in the messages and in the log, whose last line says so, with `errors` Errors.
  #[track_caller]
  fn assert_one_fatal(&self, fatal: &str, errors: usize) {
    let count = |text: &str, start: &str| text.lines().filter(|l| l.starts_with(start)).count();
    for text in [&self.stderr, &self.log] {
      assert_eq!(count(text, "Fatal:"), 1, "{text}");
      assert_eq!(count(text, fatal), 1, "{text}");
      assert_eq!(count(text, "Error:"), errors, "{text}");
    }
    assert_eq!(self.code, 1, "{}", self.stderr);
    assert_eq!(
      self.log.trim_end().lines().last(),
      Some("Status:conversion:3")
    );
    assert!(
      self
        .stderr
        .trim_end()
        .lines()
        .last()
        .is_some_and(|verdict| verdict.starts_with("Conversion failed: ")),
      "{}",
      self.stderr
    );
  }
}

/// `tex` converted to `dest` in `dir`, failing where `inject` says.
fn convert(dir: &Path, tex: &str, dest: &str, inject: &str, args: &[&str]) -> Run {
  std::fs::write(dir.join("doc.tex"), tex).unwrap();
  let mut env = vec![("LATEXML_INJECT_FAILURE", inject)];
  if inject.starts_with("spill") {
    env.push(("LATEXML_SPILL_AT_MIB", "1"));
    env.push(("LATEXML_SOFT_YIELD_MIN_BOXES", "300"));
  }
  convert_file(dir, "doc.tex", dest, &env, args)
}

/// `source`, a file of `dir`, converted to `dest` under `env`.
fn convert_file(dir: &Path, source: &str, dest: &str, env: &[(&str, &str)], args: &[&str]) -> Run {
  let mut command = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"));
  command
    .args([source, "--dest", dest, "--log=doc.log"])
    .args(args)
    .envs(env.iter().copied())
    .current_dir(dir);
  let out = command.output().expect("spawn latexml_oxide");
  Run {
    code:   out.status.code().expect("not killed by a signal"),
    stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    log:    std::fs::read_to_string(dir.join("doc.log")).unwrap_or_default(),
  }
}

fn read(dir: &Path, name: &str) -> String {
  std::fs::read_to_string(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

#[test]
fn a_phase_that_fails_after_the_build_keeps_the_document() {
  for (phase, dest) in [
    ("rewriting", "doc.xml"),
    ("finalizing", "doc.xml"),
    ("finalizing", "doc.html"),
  ] {
    let dir = tempfile::tempdir().unwrap();
    let run = convert(dir.path(), DOC, dest, phase, &[]);
    run.assert_one_fatal("Fatal:Document:Libxml ", 0);
    let written = read(dir.path(), dest);
    for words in ["First words", "Middle words", "Last words"] {
      assert_eq!(written.matches(words).count(), 1, "{phase}: {written}");
    }
  }
}

/// The disk store of a long document cannot be made, or takes no segment: the sections read before it stay.
#[test]
fn a_spill_that_fails_keeps_what_was_built() {
  let sections: String = (0..400)
    .map(|i| format!("\\section{{S{i}}} Paragraph {i} with $a_{{{i}}}+b$ and prose.\n\n"))
    .collect();
  let tex = format!(
    "\\documentclass{{article}}\n\\begin{{document}}\nFirst words.\n\n{sections}\\end{{document}}\n"
  );
  for phase in ["spill_store", "spilling"] {
    let dir = tempfile::tempdir().unwrap();
    let run = convert(dir.path(), &tex, "doc.xml", phase, &[]);
    run.assert_one_fatal("Fatal:Document:Libxml ", 0);
    let written = read(dir.path(), "doc.xml");
    assert!(written.contains("First words."), "{phase}: {written}");
    assert!(
      written.contains("Paragraph 20 with") && written.trim_end().ends_with("</document>"),
      "{phase}: {written}"
    );
  }
}

/// The restart watermark crossed inside the build: the document is converted again under --streaming, and nothing
/// failed; a rerun refused for memory is the one Fatal.
#[test]
fn a_restart_inside_the_build_is_no_failure() {
  let dir = tempfile::tempdir().unwrap();
  let run = convert(dir.path(), DOC, "doc.xml", "watermark", &[]);
  assert_eq!(run.code, 0, "{}", run.stderr);
  assert!(run.log.contains("Status:conversion:0"), "{}", run.log);
  assert!(
    run.stderr.contains("Info:streaming:restart"),
    "{}",
    run.stderr
  );
  let written = read(dir.path(), "doc.xml");
  for words in ["First words", "Middle words", "Last words"] {
    assert_eq!(written.matches(words).count(), 1, "{written}");
  }
  for dest in ["doc.xml", "doc.html"] {
    let dir = tempfile::tempdir().unwrap();
    let run = convert(dir.path(), DOC, dest, "watermark,rerun", &[]);
    run.assert_one_fatal("Fatal:streaming:restart ", 0);
  }
}

/// A post-processing that cannot start writes no page (the core's XML was written into it, exit 0), and leaves an older
/// package as it is: without its page there is no EPUB.
#[test]
fn a_missing_stylesheet_is_a_fatal_without_a_page() {
  let dir = tempfile::tempdir().unwrap();
  let args = ["--stylesheet=missing.xsl", "--splitat=section"];
  let run = convert(dir.path(), DOC, "doc.html", "", &args);
  run.assert_one_fatal("Fatal:post:xslt ", 0);
  assert!(
    run.log.contains("No stylesheet 'missing.xsl' found!"),
    "{}",
    run.log
  );
  for page in ["doc.html", "S1.html"] {
    assert!(!dir.path().join(page).exists(), "{page}");
  }
  std::fs::write(dir.path().join("doc.epub"), "an older book").unwrap();
  let run = convert(dir.path(), DOC, "doc.epub", "", &args[..1]);
  run.assert_one_fatal("Fatal:post:xslt ", 0);
  assert_eq!(read(dir.path(), "doc.epub"), "an older book");
}

/// Several pages of a split that cannot be written are one Fatal naming each, rendered here or by workers.
#[test]
fn every_page_that_cannot_be_written_is_named() {
  let sections: String = (1..=100)
    .map(|i| format!("\\section{{S{i}}} Paragraph {i}.\n\n"))
    .collect();
  let tex =
    format!("\\documentclass{{article}}\n\\begin{{document}}\n{sections}\\end{{document}}\n");
  for jobs in ["1", "4"] {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("doc.tex"), &tex).unwrap();
    for page in ["S50.html", "S77.html"] {
      std::fs::create_dir(dir.path().join(page)).unwrap();
    }
    let env = [("LATEXML_RENDER_JOBS", jobs)];
    let run = convert_file(dir.path(), "doc.tex", "doc.html", &env, &[
      "--splitat=section",
    ]);
    run.assert_one_fatal("Fatal:post:write ", 0);
    for text in [&run.stderr, &run.log] {
      let fatal = text.lines().find(|l| l.starts_with("Fatal:")).unwrap();
      assert!(
        fatal.contains("S50.html") && fatal.contains("S77.html"),
        "{jobs}: {fatal}"
      );
    }
    for (page, words) in [
      ("S51.html", "Paragraph 51."),
      ("S100.html", "Paragraph 100."),
    ] {
      assert!(read(dir.path(), page).contains(words), "{jobs}: {page}");
    }
  }
}

/// Pages lost before the render stops are named in a Warning, beside the stop's own Fatal, which mutes Errors.
#[test]
fn pages_lost_before_a_stop_are_named() {
  let sections: String = (1..=9)
    .map(|i| format!("\\section{{S{i}}} Paragraph {i}.\n\n"))
    .collect();
  let dir = tempfile::tempdir().unwrap();
  let tex =
    format!("\\documentclass{{article}}\n\\begin{{document}}\n{sections}\\end{{document}}\n");
  std::fs::write(dir.path().join("doc.tex"), tex).unwrap();
  for page in ["S2.html", "S3.html"] {
    std::fs::create_dir(dir.path().join(page)).unwrap();
  }
  let env = [
    ("LATEXML_RENDER_JOBS", "1"),
    ("LATEXML_RENDER_TEST_SERIAL_STOP", "7"),
  ];
  let run = convert_file(dir.path(), "doc.tex", "doc.html", &env, &[
    "--splitat=section",
  ]);
  run.assert_one_fatal("Fatal:Timeout:Convert ", 0);
  for text in [&run.stderr, &run.log] {
    let lost = text.lines().find(|l| l.starts_with("Warning:post:write "));
    assert!(
      lost.is_some_and(|lost| lost.contains("S2.html") && lost.contains("S3.html")),
      "{text}"
    );
  }
}

/// A converted source that is no text is the run's Fatal, and no EPUB is written.
#[test]
fn an_unreadable_xml_source_is_a_fatal() {
  let dir = tempfile::tempdir().unwrap();
  std::fs::write(
    dir.path().join("doc.xml"),
    b"<document xmlns=\"http://dlmf.nist.gov/LaTeXML\">\xff</document>",
  )
  .unwrap();
  let run = convert_file(dir.path(), "doc.xml", "doc.epub", &[], &[]);
  run.assert_one_fatal("Fatal:I/O:unreadable ", 0);
  assert!(!dir.path().join("doc.epub").exists());
}

/// A destination that cannot be written (here a folder of the user's, which stays) is the run's Fatal, in its log too.
#[test]
fn an_unwritable_destination_is_a_fatal() {
  for (dest, taken, args, fatal) in [
    ("doc.xml", "doc.xml", &[][..], "Fatal:I/O:forbidden "),
    ("doc.html", "doc.html", &[][..], "Fatal:post:write "),
    (
      "doc.html",
      "S2.html",
      &["--splitat=section"][..],
      "Fatal:post:write ",
    ),
    ("doc.epub", "doc.epub", &[][..], "Fatal:I/O:forbidden "),
    ("doc.zip", "doc.zip", &[][..], "Fatal:I/O:forbidden "),
  ] {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join(taken)).unwrap();
    std::fs::write(dir.path().join(taken).join("own"), "mine").unwrap();
    let run = convert(dir.path(), DOC, dest, "", args);
    run.assert_one_fatal(fatal, 0);
    assert_eq!(read(&dir.path().join(taken), "own"), "mine");
    if !args.is_empty() {
      assert!(read(dir.path(), "S3.html").contains("Last words"));
    }
  }
}

/// The walk that builds the document takes a stack segment when its own runs out (witness 1401.7561): boxes nested
/// 5,000 deep, built on a stack that holds a fraction of them.
#[test]
fn a_deep_nest_of_boxes_is_built_on_a_small_stack() {
  let tex = "\\documentclass{article}\n\\begin{document}\nFirst words.\n\n\\newcount\\n \\n=0 \
             \\setbox1\\hbox{}\n\\loop\\ifnum\\n<5000 \\setbox1\\hbox{\\box1 x}\\advance\\n1 \
             \\repeat\n\\box1\n\nLast words.\n\\end{document}\n";
  let dir = tempfile::tempdir().unwrap();
  let source = dir.path().join("doc.tex");
  std::fs::write(&source, tex).unwrap();
  let source = source.to_string_lossy().into_owned();
  let (log, xml) = std::thread::Builder::new()
    .stack_size(4 * 1024 * 1024)
    .spawn(move || {
      let _ = latexml_core::util::logger::init(log::LevelFilter::Info);
      let opts = latexml_core::common::Config {
        bindings_dispatch: Some(std::rc::Rc::new(latexml_package::dispatch)),
        ..latexml_core::common::Config::default()
      };
      let mut converter = latexml::converter::Converter::from_config(opts.clone());
      converter.prepare_session(&opts).expect("a session");
      let response = converter.convert(source);
      (response.log, response.result.unwrap_or_default())
    })
    .unwrap()
    .join()
    .unwrap();
  assert!(!log.contains("Error:") && !log.contains("Fatal:"), "{log}");
  assert!(
    xml.contains("First words.") && xml.contains("Last words."),
    "{xml}"
  );
}
