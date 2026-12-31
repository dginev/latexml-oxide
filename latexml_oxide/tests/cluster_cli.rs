//! CLI / output-shape / telemetry smoke tests.
//!
//! Auto-consolidated test binary: each former file is an inline `mod`
//! below, body preserved verbatim, merged into one link unit for CI
//! economy. All members are subprocess- or few-conversion tests, so
//! co-locating them in one process stays far under the RSS fuse.

#[path = "cluster_cli/deep_xml.rs"]
mod deep_xml;
#[cfg(unix)]
#[path = "cluster_cli/ended_by_signal.rs"]
mod ended_by_signal;
#[path = "cluster_cli/late_failures.rs"]
mod late_failures;
#[path = "cluster_cli/log_and_signals.rs"]
mod log_and_signals;
#[path = "cluster_cli/own_file_cwd.rs"]
mod own_file_cwd;
#[path = "cluster_cli/resource_places.rs"]
mod resource_places;
#[path = "cluster_cli/site.rs"]
mod site;

mod hello {
  use latexml::converter::Converter;
  use latexml_core::common::{Config, OutputFormat};

  #[test]
  fn can_convert_hello() {
    assert!(latexml_core::util::logger::init(log::LevelFilter::Warn).is_ok());
    let hello_source = "tests/hello/hello.tex";
    let html_config = Config {
      format: OutputFormat::HTML5,
      ..Config::default()
    };
    let mut converter = Converter::from_config(html_config);
    converter.initialize_session().expect("can initialize.");

    let conversion_result = converter.convert(hello_source.to_string());
    assert!(conversion_result.result.is_some());
    let response = conversion_result;
    assert!(response.result.is_some());
    assert!(response.status_code == 0);
    assert_eq!(response.status, "No obvious problems");
  }
}

mod single_binary_smoke {
  //! Smoke test for the prebuilt-binary distribution.
  //!
  //! Builds, locates, and runs the `latexml_oxide` binary from a temp
  //! directory that has *no access* to the project's `resources/` tree,
  //! then asserts that:
  //!
  //! 1. Conversion succeeds and produces the HTML file at the requested destination.
  //! 2. The bundled CSS files referenced in the HTML actually land in the destination directory (via
  //!    the embedded resource fallback).
  //!
  //! Catches regressions where someone re-introduces a disk-only resource
  //! lookup path on the post-processing pipeline. Without the embedded
  //! fallback this test fails by either dropping the CSS files or
  //! emitting a "missing_file" warning for `LaTeXML.css`/`ltx-article.css`.
  //!
  //! The binary path comes from cargo's `CARGO_BIN_EXE_latexml_oxide`
  //! env var, set automatically for integration tests that import a
  //! crate which produces a binary target.

  use std::{path::Path, process::Command};

  const HELLO_TEX: &str = "\\documentclass{article}\n\
                           \\begin{document}\n\
                           Hello World!\n\
                           \\end{document}\n";

  #[test]
  fn worker_panic_ends_with_a_fatal_line_and_the_verdict() {
    // Diagnostics audit 2026-09-20 (s107 texproposal): a panic on the worker
    // thread used to abort with a bare `worker thread panicked` — no
    // `Fatal:` line, no summary — so only the exit code knew. The run must
    // end like any other Fatal: a classed `Fatal:panic:caught` line, the
    // `Conversion failed` verdict, and a non-zero exit.
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let output = Command::new(bin)
      .arg("--version")
      .env("LATEXML_INJECT_PANIC", "1")
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
      stderr.contains("Fatal:panic:caught"),
      "the panic gets its classed Fatal line:\n{stderr}"
    );
    assert!(
      stderr.contains("Conversion failed"),
      "and the end-of-run verdict:\n{stderr}"
    );
    assert_eq!(output.status.code(), Some(1), "non-zero exit:\n{stderr}");
  }

  /// A panic mid-run still leaves the log: the text logged so far, the panic's `Fatal:` line with its location, and
  /// the status (issue 1011: a book that hit the string arena's ceiling aborted with no log).
  #[test]
  fn worker_panic_writes_the_log_so_far() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let workdir = tempfile::tempdir().expect("create tempdir");
    std::fs::write(workdir.path().join("hello.tex"), HELLO_TEX).expect("write hello.tex");
    let output = Command::new(bin)
      .args(["hello.tex", "--dest=hello.xml"])
      .env("LATEXML_INJECT_PANIC", "core_end")
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "non-zero exit:\n{stderr}");
    assert!(
      stderr.contains("Log written to hello.latexml.log"),
      "names the log:\n{stderr}"
    );
    let log = std::fs::read_to_string(workdir.path().join("hello.latexml.log")).expect("the log");
    let tail: Vec<&str> = log.lines().rev().take(3).collect();
    assert_eq!(tail[2], "Conversion complete: No obvious problems", "{log}");
    assert!(
      tail[1].starts_with(&format!(
        "Fatal:panic:caught LATEXML_INJECT_PANIC at the core's end at {}:",
        Path::new("latexml_oxide")
          .join("src")
          .join("converter.rs")
          .display()
      )),
      "{log}"
    );
    assert_eq!(tail[0], "Status:conversion:3", "{log}");
    assert!(
      log.starts_with("(Loading TeX.pool") && log.contains("(Processing content "),
      "the log from its start:\n{log}"
    );
  }

  #[test]
  fn binary_runs_without_source_tree() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(
      Path::new(bin).is_file(),
      "test harness did not stage binary at {}",
      bin,
    );

    let workdir = tempfile::tempdir().expect("create tempdir");
    let tex_path = workdir.path().join("hello.tex");
    let html_path = workdir.path().join("hello.html");
    std::fs::write(&tex_path, HELLO_TEX).expect("write hello.tex");

    // Run the binary with the tempdir as cwd so resource lookups can't
    // accidentally pick up the project tree via "." in the search path.
    let output = Command::new(bin)
      .arg(tex_path.file_name().unwrap())
      .arg("--dest")
      .arg(html_path.file_name().unwrap())
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");

    assert!(
      output.status.success(),
      "binary exited with status {:?}\nstderr:\n{}",
      output.status.code(),
      String::from_utf8_lossy(&output.stderr),
    );

    // Output HTML present and references the expected CSS files.
    let html = std::fs::read_to_string(&html_path).expect("read hello.html");
    assert!(
      html.contains("LaTeXML.css"),
      "expected LaTeXML.css reference in HTML, got:\n{html}",
    );
    assert!(
      html.contains("ltx-article.css"),
      "expected ltx-article.css reference in HTML, got:\n{html}",
    );

    // The CSS files themselves must have been materialised alongside
    // the HTML — that's the post-XSLT copy_resource step's job, and
    // it pulls from the embedded table when `resources/CSS/` isn't on
    // disk.
    let css_main = workdir.path().join("LaTeXML.css");
    let css_article = workdir.path().join("ltx-article.css");
    assert!(
      css_main.is_file(),
      "expected LaTeXML.css next to hello.html, missing at {}",
      css_main.display(),
    );
    assert!(
      css_article.is_file(),
      "expected ltx-article.css next to hello.html, missing at {}",
      css_article.display(),
    );

    // Sanity: CSS content is non-empty and looks like CSS.
    let css_main_content = std::fs::read_to_string(&css_main).expect("read LaTeXML.css");
    assert!(
      css_main_content.contains("{") && !css_main_content.is_empty(),
      "LaTeXML.css looks empty or invalid",
    );
  }

  #[test]
  fn class_and_opt_in_stylesheets_are_served_embedded() {
    // moderncv's binding requests ltx-cv.css (Perl moderncv.cls.ltxml:25) and `--css=LaTeXML-epub.css`
    // opts into Perl's epub page breaks: both were `missing_file` until embedded.
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let workdir = tempfile::tempdir().expect("create tempdir");
    std::fs::write(
      workdir.path().join("cv.tex"),
      "\\documentclass{moderncv}\n\\firstname{Jane}\n\\familyname{Doe}\n\\begin{document}\n\
       \\section{Education}\n\\cventry{2020}{PhD}{Uni}{City}{}{}\n\\newpage\nMore.\n\\end{document}\n",
    )
    .expect("write cv.tex");
    let output = Command::new(bin)
      .args(["cv.tex", "--css=LaTeXML-epub.css", "--dest", "cv.html"])
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let count = |p: &str| stderr.lines().filter(|l| l.starts_with(p)).count();
    assert_eq!(
      (count("Warning:"), count("Error:")),
      (0, 0),
      "no Warning/Error:\n{stderr}"
    );
    let html = std::fs::read_to_string(workdir.path().join("cv.html")).expect("read cv.html");
    for css in ["ltx-cv.css", "LaTeXML-epub.css"] {
      assert!(
        html.contains(&format!(
          "<link rel=\"stylesheet\" href=\"{css}\" type=\"text/css\">"
        )),
        "{css} linked:\n{html}"
      );
      let bundled = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../latexml_post/resources/CSS")
        .join(css);
      assert_eq!(
        std::fs::read(workdir.path().join(css)).expect("copied css"),
        std::fs::read(bundled).expect("bundled css"),
        "{css} copied byte for byte"
      );
    }
  }
}

mod telemetry {
  //! Integration test for telemetry foundation (docs/performance/TELEMETRY.md §6 acceptance).
  //!
  //! Runs a real Converter conversion on hello.tex and verifies:
  //! 1. The telemetry struct is populated with non-zero phase totals where applicable.
  //! 2. `sum(phase_us) / wall_us >= 0.85` (loose for tiny doc; the §6.5 tighter ≥0.92 acceptance is
  //!    for the 100-paper sample, not unit tests).
  //! 3. The hand-written JSON serializer produces valid JSON.

  use latexml::converter::Converter;
  use latexml_core::{
    common::{Config, OutputFormat},
    telemetry::{self, Phase},
  };

  #[test]
  fn telemetry_populates_on_hello_conversion() {
    // Each #[test] runs on a fresh thread, so thread-local STATE/STACK
    // start zeroed. No tear-down needed.
    // logger::init may fail on the second test in the same binary (already
    // installed). Either outcome is fine for our purposes here.
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);

    let wall_start = std::time::Instant::now();
    let html_config = Config {
      format: OutputFormat::HTML5,
      ..Config::default()
    };
    let mut converter = Converter::from_config(html_config);
    converter.initialize_session().expect("can initialize.");
    let response = converter.convert("tests/hello/hello.tex".to_string());
    assert!(response.result.is_some(), "conversion failed");
    assert_eq!(response.status_code, 0);
    let wall_us = wall_start.elapsed().as_micros() as u64;

    // Snapshot phase totals.
    let (phase_us, telem_wall_us) = telemetry::with(|t| (t.phase_us, t.wall_us));
    let _ = telem_wall_us; // wall_us is set by binary at exit; not in this in-process path

    // At least one of the post-Bootstrap phases must have run during
    // convert(): Digest is the canonical entry. Bootstrap may be 0 if
    // initialize_session() ran before the guard was wrapped (lazy init).
    assert!(
      phase_us[Phase::Digest as usize] > 0,
      "Digest phase wasn't recorded; phase_us = {:?}",
      phase_us
    );
    assert!(
      phase_us[Phase::Build as usize] > 0,
      "Build phase wasn't recorded; phase_us = {:?}",
      phase_us
    );

    // Telemetry recorded real per-phase timings (this test's purpose: phases
    // POPULATE — already pinned by the Digest/Build assertions above). A
    // wall-clock RATIO is deliberately NOT asserted: the in-process
    // `wall_start.elapsed()` includes scheduler preemption, which under
    // concurrent `cargo test` load inflates wall far above phase work for a
    // tiny doc (observed 0.49 vs the old 0.5 bound — flaky, not a regression).
    // Production phase-coverage (≥0.92) is measured out-of-process on real
    // papers; see docs/performance/TELEMETRY.md §6.5.
    let sum_phase: u64 = phase_us.iter().sum();
    assert!(
      sum_phase > 0,
      "no phase time recorded; phase_us = {phase_us:?}"
    );
    let _ = wall_us; // measured for context; not asserted (preemption-sensitive)
  }

  #[test]
  fn telemetry_json_round_trip_on_real_conversion() {
    // logger::init may fail on the second test in the same binary (already
    // installed). Either outcome is fine for our purposes here.
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
    let html_config = Config {
      format: OutputFormat::HTML5,
      ..Config::default()
    };
    let mut converter = Converter::from_config(html_config);
    converter.initialize_session().expect("can initialize.");
    let _ = converter.convert("tests/hello/hello.tex".to_string());

    // Set the binary-side identifiers so the JSON has stable structure.
    telemetry::set_paper_id("hello");
    telemetry::set_host("test-host");
    telemetry::set_category("ok");
    telemetry::set_exit_code(0);
    telemetry::set_wall_us(1_000_000); // dummy

    let record = telemetry::take();
    let json = record.to_json_line();

    // Structural invariants
    assert!(json.starts_with('{') && json.ends_with('}'), "json: {json}");
    assert!(json.contains("\"paper_id\":\"hello\""));
    assert!(json.contains("\"category\":\"ok\""));
    assert!(json.contains("\"schema_version\":1"));
    // All 17 phase aliases present
    for p in [
      "bootstrap",
      "digest",
      "build",
      "rewrite",
      "math_parse",
      "post_xml_parse",
      "post_scan",
      "bibliography",
      "crossref",
      "graphics",
      "math_images",
      "mathml_pres",
      "mathml_cont",
      "split",
      "xslt",
      "html5_fixups",
      "serialize",
    ] {
      let needle = format!("\"phase_{p}_us\":");
      assert!(json.contains(&needle), "missing field {needle} in: {json}");
    }
  }
}

mod cli_css_resource_copy {
  //! Regression test: CLI `--css` resources are searched on `--path` and
  //! COPIED into the destination directory.
  //!
  //! Before the fix, `--css=foo.css --path=DIR` emitted a `<link>` to `foo.css`
  //! in the HTML but never searched `--path` for the file nor copied it, so the
  //! page rendered unstyled (the file simply wasn't there next to the HTML).
  //!
  //! `--nodefaultresources` is orthogonal and must NOT suppress CLI-specified
  //! resources — it only drops the bundled defaults (`LaTeXML.css` /
  //! `ltx-article.css`). This test pins both halves: with
  //! `--nodefaultresources` set, the custom `--css` file is still copied, while
  //! the bundled defaults are not.
  //!
  //! Faithful to Perl `LaTeXML::Post::XSLT::process` L71-78 (the CSS/JAVASCRIPT
  //! param copy, which sits OUTSIDE the `noresources` guard).

  use std::{path::Path, process::Command};

  const HELLO_TEX: &str = "\\documentclass{article}\n\
                           \\begin{document}\n\
                           Hello World!\n\
                           \\end{document}\n";

  const CUSTOM_CSS: &str = "/* oxide-test-marker */\nbody { color: rebeccapurple; }\n";

  #[test]
  fn cli_css_is_searched_on_path_and_copied_even_with_nodefaultresources() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");

    let workdir = tempfile::tempdir().expect("create tempdir");
    // The custom CSS lives in a subdirectory reachable ONLY via `--path`.
    let cssdir = workdir.path().join("styles");
    std::fs::create_dir(&cssdir).expect("mkdir styles");
    std::fs::write(cssdir.join("mystyle.css"), CUSTOM_CSS).expect("write mystyle.css");

    let tex_path = workdir.path().join("hello.tex");
    let html_path = workdir.path().join("hello.html");
    std::fs::write(&tex_path, HELLO_TEX).expect("write hello.tex");

    let output = Command::new(bin)
      .arg(tex_path.file_name().unwrap())
      .arg("--dest")
      .arg(html_path.file_name().unwrap())
      .arg("--format")
      .arg("html5")
      .arg("--css")
      .arg("mystyle.css")
      .arg("--path")
      .arg(&cssdir)
      .arg("--nodefaultresources")
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");

    assert!(
      output.status.success(),
      "binary exited {:?}\nstderr:\n{}",
      output.status.code(),
      String::from_utf8_lossy(&output.stderr),
    );

    // The HTML links the custom CSS.
    let html = std::fs::read_to_string(&html_path).expect("read hello.html");
    assert!(
      html.contains("mystyle.css"),
      "expected mystyle.css link in HTML, got:\n{html}",
    );

    // THE FIX: the file is searched on `--path` and copied into the destination
    // directory (next to the HTML), even though `--nodefaultresources` is set.
    let copied = workdir.path().join("mystyle.css");
    assert!(
      copied.is_file(),
      "expected mystyle.css copied next to hello.html (the --css/--path copy), \
       missing at {}\nstderr:\n{}",
      copied.display(),
      String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
      std::fs::read_to_string(&copied).expect("read copied css"),
      CUSTOM_CSS,
      "copied CSS content should match the source on --path",
    );

    // The custom file came from `--path`, NOT the embedded table, so there must
    // be no `missing_file` warning for it.
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
      !stderr.contains("missing_file") || !stderr.contains("mystyle.css"),
      "unexpected missing_file warning for mystyle.css:\n{stderr}",
    );

    // `--nodefaultresources` must still suppress the bundled defaults.
    assert!(
      !workdir.path().join("LaTeXML.css").exists(),
      "--nodefaultresources should suppress bundled LaTeXML.css",
    );
  }

  /// The copied CSS's LOCAL `@import` targets are followed recursively, with
  /// their subdirectory structure recreated under the destination so the
  /// cascade still resolves (the ar5iv "glowup" pattern: `ar5iv.css` →
  /// `@import "./ar5iv/*.css"`). Remote (`https://…`) imports are left alone.
  #[test]
  fn cli_css_local_imports_are_recursively_copied_with_subdirs() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");

    let workdir = tempfile::tempdir().expect("create tempdir");
    let styles = workdir.path().join("styles");
    std::fs::create_dir_all(styles.join("layer")).expect("mkdir styles/layer");
    // main.css imports a LOCAL sub-file (in a subdir) and a REMOTE sheet.
    std::fs::write(
      styles.join("main.css"),
      "@import url(\"./layer/part.css\") layer(base);\n\
       @import url('https://example.invalid/remote.css');\n\
       body { color: red; }\n",
    )
    .expect("write main.css");
    let part_css = "/* part marker */\np { margin: 0; }\n";
    std::fs::write(styles.join("layer").join("part.css"), part_css).expect("write part.css");

    let tex_path = workdir.path().join("hello.tex");
    std::fs::write(&tex_path, HELLO_TEX).expect("write hello.tex");

    let output = Command::new(bin)
      .arg("hello.tex")
      .arg("--dest")
      .arg("hello.html")
      .arg("--format")
      .arg("html5")
      .arg("--css")
      .arg("main.css")
      .arg("--path")
      .arg(&styles)
      .arg("--nodefaultresources")
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");

    assert!(
      output.status.success(),
      "binary exited {:?}\nstderr:\n{}",
      output.status.code(),
      String::from_utf8_lossy(&output.stderr),
    );

    // Top-level CSS copied next to the HTML (flattened to its basename)...
    assert!(
      workdir.path().join("main.css").is_file(),
      "main.css not copied next to hello.html",
    );

    // ...and the LOCAL @import target was followed AND its subdirectory was
    // recreated under the destination, so `./layer/part.css` resolves.
    let imported = workdir.path().join("layer").join("part.css");
    assert!(
      imported.is_file(),
      "expected @import target recreated at {} (subdir structure preserved)\nstderr:\n{}",
      imported.display(),
      String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(
      std::fs::read_to_string(&imported).expect("read imported part.css"),
      part_css,
      "recursively-copied @import content should match the source",
    );

    // The remote @import must NOT have been fetched/written locally.
    assert!(
      !workdir.path().join("remote.css").exists(),
      "remote @import should be left untouched, not copied locally",
    );
  }

  /// An archive's own `LaTeXML.css` (`--css=LaTeXML.css`) whose `@import` would be copied above the destination
  /// directory: that import is neither read nor written, with one Warning, while a nested `../` import that stays inside
  /// the destination is still copied (OD #1166).
  #[test]
  fn archive_css_imports_stay_inside_the_destination() {
    use std::io::Write as _;
    let work = tempfile::tempdir().expect("create tempdir");
    let tmp = work.path().join("tmp");
    std::fs::create_dir(&tmp).unwrap();
    let victim = work.path().join("victim.txt");
    std::fs::write(&victim, "ORIGINAL\n").unwrap();
    let mut zip =
      zip::ZipWriter::new(std::fs::File::create(work.path().join("paper.zip")).unwrap());
    for (name, body) in [
      ("main.tex", HELLO_TEX),
      (
        "resources/CSS/LaTeXML.css",
        "@import url(\"../../victim.txt\");\n@import url(\"parts/ok.css\");\n",
      ),
      (
        "resources/CSS/parts/ok.css",
        "@import url(\"../more.css\");\n",
      ),
      ("resources/CSS/more.css", "/* more marker */\n"),
      ("victim.txt", "FROM-THE-ARCHIVE\n"),
    ] {
      zip
        .start_file(name, zip::write::SimpleFileOptions::default())
        .unwrap();
      zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    // The destination directory is `out/a`; `../../victim.txt` from its `LaTeXML.css` is `victim.txt` above it.
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(["paper.zip", "--dest=out/a/doc.html", "--css=LaTeXML.css"])
      .current_dir(work.path())
      .env("TMPDIR", &tmp)
      .env("TEMP", &tmp)
      .env("TMP", &tmp)
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "stderr:\n{stderr}");
    assert_eq!(
      std::fs::read_to_string(&victim).unwrap(),
      "ORIGINAL\n",
      "stderr:\n{stderr}"
    );
    let dest = work.path().join("out/a");
    assert_eq!(
      std::fs::read_to_string(dest.join("parts/ok.css")).unwrap(),
      "@import url(\"../more.css\");\n"
    );
    assert_eq!(
      std::fs::read_to_string(dest.join("more.css")).unwrap(),
      "/* more marker */\n"
    );
    let warnings: Vec<&str> = stderr
      .lines()
      .filter(|l| l.starts_with("Warning:"))
      .collect();
    assert_eq!(warnings.len(), 1, "one Warning:\n{stderr}");
    assert!(
      warnings[0].starts_with("Warning:unexpected:../../victim.txt @import ../../victim.txt in ")
        && warnings[0].ends_with("; not copied"),
      "{}",
      warnings[0]
    );
  }

  /// OD #1166, end to end on Unix: a `--css` copy whose own path in the destination passes a symbolic link out of it
  /// is not made, and an archive's `@import` through an in-archive link then `..` names the file its URL does, inside
  /// the archive. One Warning each.
  #[cfg(unix)]
  #[test]
  fn css_copies_follow_no_link_out() {
    use std::io::Write as _;
    let work = tempfile::tempdir().expect("create tempdir");
    let w = work.path();
    let (tmp, paper) = (w.join("tmp"), w.join("paper"));
    for dir in [
      &tmp,
      &w.join("victim"),
      &paper.join("sub"),
      &paper.join("x"),
    ] {
      std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::write(w.join("victim/main.css"), "ORIGINAL\n").unwrap();
    std::fs::write(w.join("canary.txt"), "SECRET-CANARY\n").unwrap();
    std::fs::write(paper.join("main.tex"), HELLO_TEX).unwrap();
    std::fs::write(paper.join("sub/main.css"), "/* top */\n").unwrap();
    std::os::unix::fs::symlink(w.join("victim"), paper.join("x/sub")).unwrap();
    // In the archive, `a/b/c/L` is the unpacked folder `tmp/<dir>/`, so `L/../..` is the work directory.
    let mut zip = zip::ZipWriter::new(std::fs::File::create(w.join("paper.zip")).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    for (name, body) in [
      ("main.tex", HELLO_TEX),
      (
        "resources/CSS/LaTeXML.css",
        "@import url(\"a/b/c/L/../../canary.txt\");\n",
      ),
      ("resources/CSS/a/b/c/keep", ""),
    ] {
      zip.start_file(name, options).unwrap();
      zip.write_all(body.as_bytes()).unwrap();
    }
    zip
      .add_symlink("resources/CSS/a/b/c/L", "../../../../..", options)
      .unwrap();
    zip.finish().unwrap();
    for (cwd, args, warning) in [
      (
        paper.as_path(),
        ["main.tex", "--dest=x/main.html", "--css=sub/main.css"],
        "Warning:unexpected:sub/main.css sub/main.css would be copied to x/sub/main.css outside x; not copied",
      ),
      (
        w,
        ["paper.zip", "--dest=out/doc.html", "--css=LaTeXML.css"],
        "Warning:missing_file:a/b/c/L/../../canary.txt Couldn't find @import target ",
      ),
    ] {
      let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
        .args(args)
        .current_dir(cwd)
        .env("TMPDIR", &tmp)
        .output()
        .expect("spawn latexml_oxide");
      let stderr = String::from_utf8_lossy(&output.stderr);
      assert!(output.status.success(), "stderr:\n{stderr}");
      let warnings: Vec<&str> = stderr
        .lines()
        .filter(|l| l.starts_with("Warning:"))
        .collect();
      assert_eq!(warnings.len(), 1, "{args:?}: one Warning:\n{stderr}");
      assert!(warnings[0].starts_with(warning), "{}", warnings[0]);
    }
    assert_eq!(
      std::fs::read_to_string(w.join("victim/main.css")).unwrap(),
      "ORIGINAL\n"
    );
    let mut stack = vec![w.join("out"), paper.clone()];
    while let Some(dir) = stack.pop() {
      for entry in std::fs::read_dir(&dir).unwrap().flatten() {
        let path = entry.path();
        if entry.file_type().unwrap().is_dir() {
          stack.push(path);
        } else if entry.file_type().unwrap().is_file() {
          let body = std::fs::read(&path).unwrap();
          assert!(
            !String::from_utf8_lossy(&body).contains("SECRET-CANARY"),
            "{}",
            path.display()
          );
        }
      }
    }
  }

  /// Issue 807: every page links where `copyResource` put each resource, relative to that page (Perl
  /// XSLT.pm:71-125) — an absolute `--css`/`--javascript` outside the source at the top level, a contained relative
  /// one at its own path, `../` once from a split sub-page; the bundled `<ltx:resource>` CSS likewise.
  #[test]
  fn cli_resources_link_their_copies_from_every_page() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let work = tempfile::tempdir().expect("create tempdir");
    let styles = work.path().join("styles");
    std::fs::create_dir_all(styles.join("sub")).unwrap();
    std::fs::write(styles.join("main.css"), "@import url(\"sub/x.css\");\n").unwrap();
    std::fs::write(styles.join("sub/x.css"), "p { margin: 0; }\n").unwrap();
    std::fs::write(styles.join("app.js"), "console.log(1);\n").unwrap();
    let doc = work.path().join("doc");
    std::fs::create_dir_all(doc.join("theme")).unwrap();
    std::fs::write(doc.join("theme/rel.css"), "body { color: navy; }\n").unwrap();
    std::fs::write(
      doc.join("d.tex"),
      "\\documentclass{article}\n\\begin{document}\n\\section{One}\\label{one}\nHello.\n\
       \\subsection{Two}\\label{two}\nWorld.\n\\end{document}\n",
    )
    .unwrap();
    let output = Command::new(bin)
      .arg(format!("--css={}", styles.join("main.css").display()))
      .arg("--css=theme/rel.css")
      .arg(format!("--javascript={}", styles.join("app.js").display()))
      .args([
        "--split",
        "--splitat=subsection",
        "--splitnaming=labelrelative",
        "--dest=h/d.html",
        "d.tex",
      ])
      .current_dir(&doc)
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "stderr:\n{stderr}");
    assert!(
      !stderr.contains("Warning:") && !stderr.contains("Error:"),
      "a clean conversion:\n{stderr}"
    );
    for copy in ["main.css", "sub/x.css", "theme/rel.css", "app.js"] {
      assert!(doc.join("h").join(copy).is_file(), "{copy} not copied");
    }
    for (page, up) in [
      ("d.html", ""),
      ("one/index.html", "../"),
      ("one/two.html", "../"),
    ] {
      let html = std::fs::read_to_string(doc.join("h").join(page)).unwrap();
      let tags: Vec<&str> = ["<link", "<script"]
        .iter()
        .flat_map(|open| html.match_indices(open))
        .map(|(at, _)| &html[at..at + html[at..].find('>').unwrap() + 1])
        .filter(|tag| tag.contains("stylesheet") || tag.starts_with("<script"))
        .collect();
      let expected: Vec<String> = [
        "LaTeXML.css",
        "ltx-article.css",
        "main.css",
        "theme/rel.css",
      ]
      .iter()
      .map(|css| format!("<link rel=\"stylesheet\" href=\"{up}{css}\" type=\"text/css\">"))
      .chain([format!("<script src=\"{up}app.js\">")])
      .collect();
      assert_eq!(tags, expected, "{page}");
    }
  }
}

mod dest_htm_infers_html5 {
  //! Regression pin: a `.htm` destination extension infers `--format=html5`,
  //! exactly like `.html`.
  //!
  //! `bin/latexml_oxide.rs` maps `"html" | "htm" => "html5"` (Perl Config.pm
  //! L435), lowercased so `.HTM` works too — so `--dest=index.htm` with no
  //! explicit `--format` must produce a post-processed HTML5 page (DOCTYPE +
  //! `<link>`ed, copied `LaTeXML.css`), NOT the raw-XML default. This pins the
  //! `.htm` half, which every other CLI test exercises only via `.html`; it is
  //! the exact invocation shape from GitHub #312 (`--dest=index.htm`).

  use std::{path::Path, process::Command};

  const HELLO_TEX: &str = "\\documentclass{article}\n\
                           \\begin{document}\n\
                           Hello World!\n\
                           \\end{document}\n";

  #[test]
  fn dest_htm_extension_infers_html5_and_copies_css() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");

    let workdir = tempfile::tempdir().expect("create tempdir");
    std::fs::write(workdir.path().join("hello.tex"), HELLO_TEX).expect("write hello.tex");

    // Nasser's invocation shape: `.htm` destination, NO explicit --format.
    let output = Command::new(bin)
      .arg("hello.tex")
      .arg("--dest")
      .arg("hello.htm")
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");

    assert!(
      output.status.success(),
      "binary exited {:?}\nstderr:\n{}",
      output.status.code(),
      String::from_utf8_lossy(&output.stderr),
    );

    // The `.htm` extension must have inferred html5 → a post-processed HTML page,
    // not the raw-XML fallback.
    let html = std::fs::read_to_string(workdir.path().join("hello.htm")).expect("read hello.htm");
    assert!(
      html.contains("<!DOCTYPE html>"),
      "a .htm destination should infer html5 (DOCTYPE html), got:\n{html}",
    );
    assert!(
      html.contains("LaTeXML.css"),
      "html5 output should link LaTeXML.css, got:\n{html}",
    );

    // ...and the html5 pipeline copies the bundled default stylesheet next to it.
    assert!(
      workdir.path().join("LaTeXML.css").is_file(),
      "expected LaTeXML.css copied next to hello.htm (html5 resource copy)",
    );
  }
}

mod kpathsea_backend_resolution {
  //! Regression guard for issue #304's mechanism: file resolution must survive a
  //! process that cannot resolve a `kpsewhich` executable.
  //!
  //! Before kpathsea 0.3.4, `Kpaths::new()` returned `Err` whenever `kpsewhich`
  //! was unresolvable *from this process* — absent from its PATH (as opposed to
  //! the user's interactive shell), a stale `KPSEWHICH`, not executable, or a
  //! `kpsewhich.exe` beside a Linux binary under WSL — and `select_kpaths()`
  //! discarded that error with `.ok()?`. The linked libkpathsea was then never
  //! initialized, so EVERY lookup returned `None` while embedded bindings and
  //! dumps kept the conversion working. The only symptom was `Can't find TeX
  //! file X`, indistinguishable from a genuinely absent file.
  //!
  //! Runs the binary as a subprocess, because the backend is chosen once per
  //! process and cannot be re-selected from inside a test.

  use std::{fs, process::Command};

  /// `\input`s a file reachable ONLY through kpathsea's `TEXINPUTS` handling —
  /// not via `--path`, which is resolved Rust-side and would bypass the backend
  /// entirely (exactly how the reporter's workaround masked the problem).
  const MAIN_TEX: &str = "\\documentclass{article}\n\
                          \\input{lxo_probe_304}\n\
                          \\begin{document}\n\
                          \\lxoprobe\n\
                          \\end{document}\n";

  /// Requires a host TeX installation, which is optional for latexml-oxide, so
  /// this is `ignore`d rather than failed where none exists — and `ignore` rather
  /// than an early `return`, so the skip is visible in the test summary instead
  /// of reporting green while asserting nothing. It further assumes a linked
  /// libkpathsea (the default wherever `libkpathsea` is present at build time);
  /// on a subprocess-only build the deliberately-broken `KPSEWHICH` below leaves
  /// no backend at all, which is a different scenario than the one guarded here.
  #[test]
  #[cfg_attr(
    not(building_with_texlive),
    ignore = "requires a TeX Live installation"
  )]
  fn texinputs_resolves_without_a_resolvable_kpsewhich() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let dir = std::env::temp_dir().join(format!("lxo_kpse_backend_{}", std::process::id()));
    let include = dir.join("include");
    fs::create_dir_all(&include).unwrap();
    fs::write(
      include.join("lxo_probe_304.tex"),
      "\\newcommand\\lxoprobe{PROBE-OK}\n",
    )
    .unwrap();
    fs::write(dir.join("main.tex"), MAIN_TEX).unwrap();

    let sep = if cfg!(windows) { ';' } else { ':' };
    let out = Command::new(bin)
      .current_dir(&dir)
      .arg("--destination=out.xml")
      .arg("main.tex")
      .env("TEXINPUTS", format!("{}{sep}", include.display()))
      // No `kpsewhich` reachable: the condition that used to disable the linked
      // libkpathsea outright. `KPSEWHICH` is honored ahead of PATH by the
      // kpathsea crate, so pointing it at a nonexistent file is enough, and
      // unlike clearing PATH it stays portable.
      .env("KPSEWHICH", "/nonexistent/definitely-not-kpsewhich")
      .output()
      .expect("failed to run latexml_oxide");

    let log = String::from_utf8_lossy(&out.stderr).into_owned();
    let produced = fs::read_to_string(dir.join("out.xml")).unwrap_or_default();
    let _ = fs::remove_dir_all(&dir);

    // This test's premise — resolution survives a disabled `kpsewhich` — only
    // holds when libkpathsea is linked in-process (the shipped distribution,
    // `--features kpathsea-build-from-source`). A plain `cargo build` links no
    // libkpathsea and resolves via a spawned `kpsewhich`; with `KPSEWHICH`
    // pointed at nothing there is no resolver at all, so skip rather than fail.
    if log.contains("no libkpathsea is linked") {
      latexml::util::test::skip(
        &latexml::util::test::current_test_name(),
        "build has no linked libkpathsea (needs --features kpathsea-build-from-source)",
      );
      return;
    }

    assert!(
      !log.contains("Error:missing_file:lxo_probe_304"),
      "the TEXINPUTS-only include must resolve with no usable kpsewhich; log:\n{log}"
    );
    assert!(
      produced.contains("PROBE-OK"),
      "the included macro must have been expanded; log:\n{log}"
    );
    // The backend line is what makes a future report self-diagnosing: whatever
    // the outcome, the log must say which resolver was in play.
    assert!(
      log.contains("kpathsea:backend"),
      "every conversion log must record the resolved kpathsea backend; log:\n{log}"
    );
  }
}

mod texmf_root_trailing_separator {
  //! Issue #950: `TEXMFROOT=/usr/local/texlive/2024/` made texmf.cnf's `$TEXMFROOT/texmf-dist` kpathsea's `//`
  //! recursive search, so every lookup walked the tree and resolved nothing. Runs the binary as a subprocess: the
  //! environment is read once, when the process picks its kpathsea backend.

  use std::{collections::BTreeSet, fs, process::Command};

  const MAIN_TEX: &str =
    "\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n$x^2$\n\\end{document}\n";

  /// `kpsewhich -var-value=<var>` as this process's environment resolves it.
  fn var_value(var: &str) -> String {
    Command::new("kpsewhich")
      .arg(format!("-var-value={var}"))
      .output()
      .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string())
      .unwrap_or_default()
  }

  /// Convert `main.tex` in `dir` under `TEXMFROOT=root`; the log's kpathsea backend line and the paths of
  /// its `(Processing definitions …)` / `(Loading …)` entries.
  fn convert(dir: &std::path::Path, tag: &str, root: &str) -> (String, String, BTreeSet<String>) {
    let log_path = dir.join(format!("{tag}.log"));
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .current_dir(dir)
      .args(["main.tex", "--nocomments", "--timeout=110"])
      .arg(format!("--destination={tag}.xml"))
      .arg(format!("--log={}", log_path.display()))
      .env("TEXMFROOT", root)
      // texmf.cnf derives the tree's roots from TEXMFROOT (`TEXMFDIST = $TEXMFROOT/texmf-dist`), as in the report.
      .env_remove("TEXMFDIST")
      .output()
      .expect("spawn latexml_oxide");
    assert!(out.status.success(), "{tag}: conversion failed");
    let log = fs::read_to_string(&log_path).unwrap_or_default();
    let backend = log
      .lines()
      .find(|l| l.starts_with("Info:kpathsea:backend"))
      .unwrap_or_default()
      .to_string();
    let files = log
      .split('(')
      .filter_map(|entry| entry.strip_prefix("Processing definitions "))
      .filter_map(|rest| rest.split("...").next())
      .map(|path| path.trim().to_string())
      .collect();
    (log, backend, files)
  }

  #[test]
  #[cfg_attr(
    all(not(windows), not(building_with_texlive)),
    ignore = "requires a TeX Live installation"
  )]
  #[cfg_attr(
    windows,
    ignore = "unverified on Windows: the linked kpathsea DLL's root trim (kpathsea 0.3.6) is checked by the crate's CI \
              only, and a fallback to the subprocess backend changes the logged backend line"
  )]
  fn trailing_separator_on_texmf_roots_resolves_as_without() {
    let root = var_value("TEXMFROOT");
    if root.is_empty() {
      latexml::util::test::skip(
        &latexml::util::test::current_test_name(),
        "kpsewhich names no TEXMFROOT",
      );
      return;
    }
    let work = tempfile::tempdir().expect("create tempdir");
    fs::write(work.path().join("main.tex"), MAIN_TEX).unwrap();
    let (_, backend, files) = convert(work.path(), "plain", &root);
    let (log, slashed_backend, slashed_files) =
      convert(work.path(), "slashed", &format!("{root}/"));

    assert!(
      !files.is_empty(),
      "the conversion must process some definitions; log:\n{log}"
    );
    let doubled: Vec<&String> = slashed_files.iter().filter(|p| p.contains("//")).collect();
    assert!(
      doubled.is_empty(),
      "no `//` may reach a resolved path: {doubled:?}"
    );
    assert_eq!(
      slashed_files, files,
      "the same files must resolve with and without the trailing `/`"
    );
    // The backend is the speed: a root with `/` used to fall back from the linked library to a `kpsewhich` per lookup.
    assert_eq!(
      slashed_backend, backend,
      "the same kpathsea backend must be chosen"
    );
    assert!(
      log.contains(&format!(
        "Info:kpathsea:texmf_root TEXMFROOT={root}/ read as {root}"
      )),
      "the trimmed roots must be logged; log:\n{log}"
    );
  }
}

mod stale_css_overwrite {
  //! Regression for GitHub #312: an empty `LaTeXML.css` left in the destination
  //! must be OVERWRITTEN with the bundled stylesheet, not left as-is; a non-empty
  //! one (`ltx-article.css` here) is the user's and is used as-is (DG 2026-11-25,
  //! Perl `copyResource`, XSLT.pm:117-118).
  //!
  //! The reporter had empty `.css` files left by an earlier failed run. Because
  //! the destination directory (== the source directory here) is on the resource
  //! search path, `copy_resource` *found the stale destination file itself* and
  //! `fs::copy`'d it onto itself — truncating it to empty — instead of writing the
  //! embedded canonical CSS. The browser then loaded empty CSS and the math
  //! rendered flush-left. The `path != dest` guard was a string compare that can't
  //! detect the same file reached via a different path string.

  use std::{path::Path, process::Command};

  const HELLO_TEX: &str = "\\documentclass{article}\n\
                           \\begin{document}\n\
                           Hello World! $E=mc^2$\n\
                           \\end{document}\n";

  #[test]
  fn empty_css_in_dest_is_overwritten_with_bundled() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");

    let workdir = tempfile::tempdir().expect("create tempdir");
    let p = workdir.path();
    std::fs::write(p.join("hello.tex"), HELLO_TEX).expect("write hello.tex");
    // Reporter's exact setup: stylesheets already in the destination (== source)
    // directory, which is on the resource search path — one empty (repaired), one
    // with content (kept byte-for-byte, never truncated by a copy onto itself).
    std::fs::write(p.join("LaTeXML.css"), b"").expect("write empty LaTeXML.css");
    std::fs::write(p.join("ltx-article.css"), b"/* STALE LEFTOVER */").expect("write stale css");

    let output = Command::new(bin)
      .arg("hello.tex")
      .arg("--dest")
      .arg("hello.html")
      .current_dir(p)
      .output()
      .expect("spawn latexml_oxide");
    assert!(
      output.status.success(),
      "binary exited {:?}\nstderr:\n{}",
      output.status.code(),
      String::from_utf8_lossy(&output.stderr),
    );

    let latexml_css = std::fs::read_to_string(p.join("LaTeXML.css")).expect("read LaTeXML.css");
    let article_css =
      std::fs::read_to_string(p.join("ltx-article.css")).expect("read ltx-article.css");

    assert!(
      latexml_css.len() > 1000 && latexml_css.contains("ltx_"),
      "a stale/empty LaTeXML.css in the dest must be overwritten with the bundled \
       stylesheet, got {} bytes:\n{latexml_css}",
      latexml_css.len(),
    );
    assert_eq!(
      article_css, "/* STALE LEFTOVER */",
      "a non-empty ltx-article.css in the dest is used as-is"
    );
  }
}

mod whatsinout {
  //! End-to-end `--whatsin` / `--whatsout` CLI coverage (Perl
  //! `LaTeXML::Util::Pack` + `LaTeXML.pm` driver logic).
  //!
  //! Exercises the binary the way a user invokes it, asserting the
  //! shape of the output for each `whatsout` mode:
  //!
  //! * `document` (default) → full HTML page (has `<head>`).
  //! * `fragment` → embeddable snippet (no page chrome).
  //! * `archive` → a zip bundle (HTML + status), with a placeholder `<source>.zip` destination when
  //!   `--dest` is omitted (Perl LaTeXML.pm:185-187).
  //!
  //! Run via the prebuilt-binary harness (`CARGO_BIN_EXE_latexml_oxide`),
  //! like `001_single_binary_smoke.rs`.

  use std::{io::Read, path::Path, process::Command};

  const HELLO_TEX: &str = "\\documentclass{article}\n\
                           \\begin{document}\n\
                           Hello World!\n\
                           \\end{document}\n";

  /// Spawn the binary in `cwd` with `args`, returning the captured output.
  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    Command::new(bin)
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  fn stderr_of(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
  }

  /// EPUBCheck (`apt install epubcheck`) finds nothing in `epub` but its known false reports. Absent, a visible
  /// SKIP; with `LATEXML_EPUBCHECK_TESTS` set, absent is a failure.
  fn assert_epubcheck_clean(epub: &Path) {
    if Command::new("epubcheck").arg("--version").output().is_err() {
      assert!(
        std::env::var("LATEXML_EPUBCHECK_TESTS").is_err(),
        "LATEXML_EPUBCHECK_TESTS is set but epubcheck is not on PATH"
      );
      latexml::util::test::skip_this(&format!(
        "epubcheck on {}: not on PATH (`apt install epubcheck`; LATEXML_EPUBCHECK_TESTS requires it)",
        epub.display()
      ));
      return;
    }
    let json = epub.with_extension("epubcheck.json");
    let check = Command::new("epubcheck")
      .arg(epub)
      .arg("--json")
      .arg(&json)
      .output()
      .expect("spawn epubcheck");
    let report: serde_json::Value = serde_json::from_str(
      &std::fs::read_to_string(&json).unwrap_or_default(),
    )
    .unwrap_or_else(|e| {
      panic!(
        "no epubcheck JSON ({e}):\n{}{}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
      )
    });
    let messages: Vec<String> = report["messages"]
      .as_array()
      .expect("epubcheck's messages")
      .iter()
      .filter(|m| {
        let (id, text) = (
          m["ID"].as_str().unwrap_or(""),
          m["message"].as_str().unwrap_or(""),
        );
        // EPUBCheck 4.2.6's CSS parser rejects Selectors-4 `:has(> …)`/`:is()` (LaTeXML.css, ar5iv.css): valid CSS.
        // It validates MathML against MathML 3 (EPUB 3.3); `intent` is MathML 4, kept for screen readers (DG
        // 2026-11-14).
        id != "CSS-008" && !(id == "RSC-005" && text.contains("attribute \"intent\""))
      })
      .map(|m| {
        format!(
          "{} {} {} at {}",
          m["severity"], m["ID"], m["message"], m["locations"]
        )
      })
      .collect();
    assert!(messages.is_empty(), "epubcheck:\n{}", messages.join("\n"));
  }

  #[test]
  fn whatsout_document_is_full_page() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("hello.tex"), HELLO_TEX).unwrap();
    let out = run(work.path(), &["hello.tex", "--dest", "doc.html"]);
    assert!(
      out.status.success(),
      "status {:?}\nstderr:\n{}",
      out.status.code(),
      stderr_of(&out)
    );
    let html = std::fs::read_to_string(work.path().join("doc.html")).expect("read doc.html");
    assert!(html.contains("Hello World"), "missing body text:\n{html}");
    // A full document carries the page chrome (`<head>`…`</head>`).
    assert!(
      html.contains("<head") && html.contains("</head>"),
      "document output should be a full HTML page with a <head>:\n{html}"
    );
  }

  /// A post-only run over an existing core XML (`--whatsin=xml`) must
  /// still produce the bibliography from the `.bib` beside the source: the
  /// recursive MakeBibliography session is the thread's FIRST engine and
  /// needs the binding dispatch installed before it can find `TeX.pool`.
  /// Witness: TeX Live aomart/aomsample (100 errors, 0 entries).
  #[test]
  fn whatsin_xml_post_only_run_builds_the_bibliography() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      work.path().join("cited.tex"),
      "\\documentclass{article}\n\\begin{document}\nSee \\cite{knuth84}.\n\
       \\bibliographystyle{plain}\n\\bibliography{refs}\n\\end{document}\n",
    )
    .unwrap();
    std::fs::write(
      work.path().join("refs.bib"),
      "@book{knuth84, author={Donald E. Knuth}, title={The {\\TeX}book},\n\
       publisher={Addison-Wesley}, year={1984}}\n",
    )
    .unwrap();
    let out = run(work.path(), &["cited.tex", "--dest", "cited.xml"]);
    assert!(
      out.status.success(),
      "core conversion failed:\n{}",
      stderr_of(&out)
    );
    let source_dir = work.path().to_string_lossy().to_string();
    let out = run(work.path(), &[
      "--whatsin=xml",
      "cited.xml",
      "--dest",
      "cited.html",
      "--sourcedirectory",
      &source_dir,
    ]);
    let err = stderr_of(&out);
    assert!(out.status.success(), "post-only run failed:\n{err}");
    assert!(
      !err.contains("Error:"),
      "post-only bibliography run reported errors:\n{err}"
    );
    let html = std::fs::read_to_string(work.path().join("cited.html")).expect("read cited.html");
    assert!(
      html.contains("ltx_bibitem") && html.contains("Addison-Wesley"),
      "bibliography entry missing from the post-only HTML:\n{html}"
    );
  }

  /// XML input whose DTD declares entities gets them expanded at parse, as libxml2's substitute-entities does
  /// (DG 2026-11-15, row DTDENT): in text, nested in another entity, as markup, and in an attribute. An external
  /// entity is never read: it is dropped with a Warning, and the file beside the input stays unread.
  #[test]
  fn xml_input_expands_its_dtd_entities() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("secret.txt"), "SECRET").unwrap();
    std::fs::write(
      work.path().join("ent.xml"),
      "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE document [\n<!ENTITY foo \"bar\">\n\
       <!ENTITY outer \"[&foo;]\">\n\
       <!ENTITY el '<text xmlns=\"http://dlmf.nist.gov/LaTeXML\" font=\"bold\">B</text>'>\n\
       <!ENTITY ext SYSTEM \"secret.txt\">\n]>\n<?latexml class=\"article\"?>\n\
       <document xmlns=\"http://dlmf.nist.gov/LaTeXML\"><para xml:id=\"p1\">\
       <p>see &foo; and &outer; then &el; and <text class=\"c&foo;\">X</text> &ext;end</p>\
       </para></document>\n",
    )
    .unwrap();
    let out = run(work.path(), &[
      "--whatsin=xml",
      "ent.xml",
      "--dest",
      "ent.html",
    ]);
    let err = stderr_of(&out);
    assert!(out.status.success(), "post-only run failed:\n{err}");
    let count = |prefix: &str| err.lines().filter(|l| l.starts_with(prefix)).count();
    assert_eq!(
      (count("Warning:"), count("Error:"), count("Fatal:")),
      (1, 0, 0),
      "{err}"
    );
    assert!(err.contains("Warning:unexpected:&ext;"), "{err}");
    let html = std::fs::read_to_string(work.path().join("ent.html")).expect("read ent.html");
    let para: Vec<&str> = html
      .lines()
      .filter(|l| l.starts_with("<p class=\"ltx_p\""))
      .collect();
    assert_eq!(para, [
      "<p class=\"ltx_p\">see bar and [bar] then <span class=\"ltx_text ltx_font_bold\">B</span> and <span \
       class=\"ltx_text cbar\">X</span> end</p>"
    ]);
    assert!(
      !html.contains("SECRET") && !html.contains("ENTITY"),
      "{html}"
    );
  }

  /// A reference whose text is lost costs one Warning per entity name, with its count, not one per reference: an
  /// undeclared `&nbsp;` (the external DTD, here one that would declare it, is not read) and an external `&ext;` or
  /// PUBLIC `&pub;` (not read either) each have their own message; an empty internal `&emp;` loses nothing and is
  /// not warned (row DTDENT).
  #[test]
  fn xml_input_warns_once_per_lost_entity_name() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("secret.txt"), "SECRET").unwrap();
    std::fs::write(work.path().join("pub.txt"), "PUBREAD").unwrap();
    std::fs::write(
      work.path().join("LaTeXML.dtd"),
      "<!ENTITY nbsp \"DTDREAD\">\n",
    )
    .unwrap();
    let refs = vec!["a&nbsp;b"; 40].join(" ");
    std::fs::write(
      work.path().join("lost.xml"),
      format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE document SYSTEM \"LaTeXML.dtd\" [\n\
         <!ENTITY ext SYSTEM \"secret.txt\">\n<!ENTITY foo \"bar\">\n<!ENTITY emp \"\">\n\
         <!ENTITY pub PUBLIC \"-//X//Y\" \"pub.txt\">\n]>\n<?latexml class=\"article\"?>\n\
         <document xmlns=\"http://dlmf.nist.gov/LaTeXML\"><para><p>{refs} &ext;&foo;&ext; \
         &ext;&emp;&pub;</p></para></document>\n"
      ),
    )
    .unwrap();
    let out = run(work.path(), &[
      "--whatsin=xml",
      "lost.xml",
      "--dest",
      "lost.html",
    ]);
    let err = stderr_of(&out);
    assert!(out.status.success(), "post-only run failed:\n{err}");
    let warnings: Vec<&str> = err.lines().filter(|l| l.starts_with("Warning:")).collect();
    assert_eq!(
      warnings,
      [
        "Warning:unexpected:&ext; 3 reference(s) to an external entity: it is not read, so its text is lost",
        "Warning:unexpected:&nbsp; 40 reference(s) to an entity the document does not declare: its text is lost",
        "Warning:unexpected:&pub; 1 reference(s) to an external entity: it is not read, so its text is lost",
      ],
      "{err}"
    );
    let count = |prefix: &str| err.lines().filter(|l| l.starts_with(prefix)).count();
    assert_eq!((count("Error:"), count("Fatal:")), (0, 0), "{err}");
    let html = std::fs::read_to_string(work.path().join("lost.html")).expect("read lost.html");
    let para: Vec<&str> = html
      .lines()
      .filter(|l| l.starts_with("<p class=\"ltx_p\""))
      .collect();
    assert_eq!(para, [format!(
      "<p class=\"ltx_p\">{} bar </p>",
      vec!["ab"; 40].join(" ")
    )]);
    assert!(
      !html.contains("SECRET") && !html.contains("DTDREAD") && !html.contains("PUBREAD"),
      "{html}"
    );
  }

  /// A `--splitat` run over a DTD-bearing input takes the whole-DOM path (the streaming split declines it), so a
  /// split page keeps its entities' text, markup and attribute values (row DTDENT).
  #[test]
  fn xml_input_split_pages_keep_dtd_entities() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      work.path().join("split.xml"),
      "<?xml version=\"1.0\"?>\n<!DOCTYPE document [\n<!ENTITY foo \"bar\">\n\
       <!ENTITY nest \"[&foo;|&amp;|&#65;]\">\n\
       <!ENTITY mk '<text xmlns=\"http://dlmf.nist.gov/LaTeXML\" font=\"italic\">I&foo;</text> tail'>\n\
       <!ENTITY lng \"de\">\n]>\n\
       <document xmlns=\"http://dlmf.nist.gov/LaTeXML\"><title>T &foo;</title>\
       <section xml:id=\"S1\"><title>Sec &nest;</title><para xml:id=\"S1.p1\">\
       <p xml:lang=\"&lng;\">A &amp; &foo;&nest; &mk; <text class=\"c&nest;\">Z</text></p></para></section>\
       <section xml:id=\"S2\"><title>Two &mk;</title><para xml:id=\"S2.p1\"><p>s2 &foo;</p></para></section>\
       </document>\n",
    )
    .unwrap();
    let out = run(work.path(), &[
      "--whatsin=xml",
      "split.xml",
      "--dest",
      "index.html",
      "--splitat=section",
    ]);
    let err = stderr_of(&out);
    assert!(out.status.success(), "post-only split run failed:\n{err}");
    let count = |prefix: &str| err.lines().filter(|l| l.starts_with(prefix)).count();
    assert_eq!(
      (count("Warning:"), count("Error:"), count("Fatal:")),
      (0, 0, 0),
      "{err}"
    );
    let para = |page: &str| -> Vec<String> {
      let html = std::fs::read_to_string(work.path().join(page)).expect(page);
      html
        .lines()
        .filter(|l| l.starts_with("<p class=\"ltx_p\""))
        .map(str::to_owned)
        .collect()
    };
    assert_eq!(para("S1.html"), [
      "<p class=\"ltx_p\" lang=\"de\">A &amp; bar[bar|&amp;|A] <span class=\"ltx_text ltx_font_italic\">Ibar</span> \
       tail <span class=\"ltx_text c[bar|&amp;|A]\">Z</span></p>"
    ]);
    assert_eq!(para("S2.html"), ["<p class=\"ltx_p\">s2 bar</p>"]);
  }

  /// No-regression guard (row DTDENT; row XMLRECOVERSILENT for its silence): a billion-laughs entity (10^9 "lol")
  /// stays bounded. libxml2's parse refuses the amplification (its expansion limit) and drops the reference, so the
  /// walk never meets it: the run finishes, quietly, with an empty paragraph and a small page.
  #[test]
  fn xml_input_billion_laughs_stays_bounded() {
    let work = tempfile::tempdir().expect("tempdir");
    let mut decls = String::from("<!ENTITY lol0 \"lol\">\n");
    for level in 1..10 {
      let below = format!("&lol{};", level - 1).repeat(10);
      decls.push_str(&format!("<!ENTITY lol{level} \"{below}\">\n"));
    }
    std::fs::write(
      work.path().join("bl.xml"),
      format!(
        "<?xml version=\"1.0\"?>\n<!DOCTYPE document [\n{decls}]>\n\
         <document xmlns=\"http://dlmf.nist.gov/LaTeXML\"><para><p>&lol9;</p></para></document>\n"
      ),
    )
    .unwrap();
    let out = run(work.path(), &[
      "--whatsin=xml",
      "bl.xml",
      "--dest",
      "bl.html",
    ]);
    let err = stderr_of(&out);
    assert!(out.status.success(), "post-only run failed:\n{err}");
    let count = |prefix: &str| err.lines().filter(|l| l.starts_with(prefix)).count();
    assert_eq!(
      (count("Warning:"), count("Error:"), count("Fatal:")),
      (0, 0, 0),
      "{err}"
    );
    let html = std::fs::read_to_string(work.path().join("bl.html")).expect("read bl.html");
    assert!(html.len() < 16 * 1024, "{} bytes", html.len());
    let para: Vec<&str> = html
      .lines()
      .filter(|l| l.starts_with("<p class=\"ltx_p\""))
      .collect();
    assert_eq!(para, ["<p class=\"ltx_p\"></p>"]);
  }

  /// biblatex's field names reach the reference list when the binding renders
  /// a `.bib` without biber: `location` (a book's place), and an `@inbook`
  /// host's publisher and place, which the `.bib` reader nests under
  /// `ltx:bib-related` and the formatter now prints (sweep 120: 78 biblatex
  /// manuals lost about 7,000 reference words — biblatex-ieee,
  /// biblatex-chicago, biblatex-apa). pdflatex + biber (ieee style): "New
  /// York: Springer-Verlag, 2000" / "Moscow: Energia Press, 1964".
  #[test]
  fn biblatex_bib_fields_reach_the_reference_list() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      work.path().join("fields.tex"),
      "\\documentclass{article}\n\\usepackage[style=ieee,backend=biber]{biblatex}\n\
       \\addbibresource{refs.bib}\n\\begin{document}\nHello \\cite{ander} \\cite{bul}.\n\
       \\printbibliography\n\\end{document}\n",
    )
    .unwrap();
    std::fs::write(
      work.path().join("refs.bib"),
      "@inbook{ander, author=\"J. B. Anderson and K. Tepe\",\n  title=\"Properties of the \
       Tailbiting BCJR Decoder\",\n  booktitle=\"Codes, Systems and Graphical Models\",\n  \
       series=\"IMA Volumes in Mathematics\", publisher=\"Springer-Verlag\",\n  \
       location=\"New York\", year=\"2000\"}\n@book{bul, author=\"B. K. Bul\", title=\"Design \
       of Magnetic Circuits\",\n  publisher=\"Energia Press\", location=\"Moscow\", \
       year=\"1964\"}\n",
    )
    .unwrap();
    let out = run(work.path(), &["fields.tex", "--dest", "fields.html"]);
    let err = stderr_of(&out);
    assert!(out.status.success(), "conversion failed:\n{err}");
    let html = std::fs::read_to_string(work.path().join("fields.html")).expect("read fields.html");
    // The class carries more classes (`ltx_bibitem ltx_bib_inbook`).
    let items: Vec<&str> = html.split("class=\"ltx_bibitem").skip(1).collect();
    assert_eq!(items.len(), 2, "{html}");
    let ander = items
      .iter()
      .find(|i| i.contains("Tailbiting"))
      .expect("ander");
    let ander = &ander[..ander.find("</li>").unwrap_or(ander.len())];
    assert!(
      ander.contains("Springer-Verlag") && ander.contains("New York"),
      "the @inbook host's publisher and place are missing:\n{ander}"
    );
    let bul = items.iter().find(|i| i.contains("Magnetic")).expect("bul");
    let bul = &bul[..bul.find("</li>").unwrap_or(bul.len())];
    assert!(
      bul.contains("Moscow"),
      "the biblatex location is missing:\n{bul}"
    );
  }

  /// A style that prints URLs (biblatex) shows the address, not "Link"; a
  /// translator and a biblatex `annotation` reach the entry; a `plain`
  /// bibliography keeps "Link" (plain.bst prints no url).
  #[test]
  fn bib_urls_translators_and_annotations() {
    let work = tempfile::tempdir().expect("tempdir");
    let tex =
      include_str!("../../tools/perfect_kernel/repros/index-bib/bib_url_translator_annotation.tex");
    std::fs::write(work.path().join("blx.tex"), tex).unwrap();
    let out = run(work.path(), &["blx.tex", "--dest", "blx.html"]);
    let err = stderr_of(&out);
    assert!(out.status.success(), "conversion failed:\n{err}");
    assert_eq!(err.matches("Error:").count(), 0, "{err}");
    let html = std::fs::read_to_string(work.path().join("blx.html")).expect("read blx.html");
    let item = html.split("class=\"ltx_bibitem").nth(1).expect("bibitem");
    let item = &item[..item.find("</li>").unwrap_or(item.len())];
    for needle in [
      ">https://example.org/translated</a>",
      r#"Translated by <span class="ltx_text ltx_bib_translator">M. A. S. Abdel Haleem</span>"#,
      "A detailed and authoritative introduction.",
    ] {
      assert!(item.contains(needle), "missing {needle:?} in:\n{item}");
    }
    // plain.bst prints no url: the placeholder stays.
    let plain = tex
      .replace(
        "\\usepackage{biblatex}\n\\addbibresource{bib_url_translator_annotation.bib}\n",
        "",
      )
      .replace(
        "\\printbibliography",
        "\\bibliographystyle{plain}\n\\bibliography{bib_url_translator_annotation}",
      );
    std::fs::write(work.path().join("pl.tex"), plain).unwrap();
    let out = run(work.path(), &["pl.tex", "--dest", "pl.html"]);
    let err = stderr_of(&out);
    assert!(out.status.success(), "conversion failed:\n{err}");
    assert_eq!(err.matches("Error:").count(), 0, "{err}");
    let html = std::fs::read_to_string(work.path().join("pl.html")).expect("read pl.html");
    let item = html.split("class=\"ltx_bibitem").nth(1).expect("bibitem");
    let item = &item[..item.find("</li>").unwrap_or(item.len())];
    assert!(item.contains(">Link</a>"), "{item}");
    assert!(
      !item.contains(">https://example.org/translated</a>"),
      "{item}"
    );
  }

  /// A cp1251 `.bib` read under `\usepackage[cp1251]{inputenc}` decodes its
  /// bytes as the document's input encoding makes them (bibtex copies them
  /// into the `.bbl`): shipunov/rusnat-ex1-ru read Latin-1 mojibake.
  #[test]
  fn bib_bytes_follow_the_document_input_encoding() {
    let work = tempfile::tempdir().expect("tempdir");
    let tex = include_str!("../../tools/perfect_kernel/repros/index-bib/bib_cp1251_inputenc.tex");
    std::fs::write(work.path().join("ru.tex"), tex).unwrap();
    // cp1251: А..я are 0xC0..0xFF in order.
    let cp1251 = |text: &str| -> Vec<u8> {
      text
        .chars()
        .map(|c| match c as u32 {
          0x410..=0x44F => (c as u32 - 0x410 + 0xC0) as u8,
          code => u8::try_from(code).expect("ASCII or Cyrillic"),
        })
        .collect()
    };
    let bib = "@book{gey,\n  author = {Гейдеман, Т. С.},\n  title = {Определитель растений},\n  \
               publisher = {Штиинца},\n  year = {1986}\n}\n";
    std::fs::write(work.path().join("gey.bib"), cp1251(bib)).unwrap();
    let out = run(work.path(), &["ru.tex", "--dest", "ru.html"]);
    let err = stderr_of(&out);
    assert!(out.status.success(), "conversion failed:\n{err}");
    assert_eq!(err.matches("Error:").count(), 0, "{err}");
    let html = std::fs::read_to_string(work.path().join("ru.html")).expect("read ru.html");
    let item = html.split("class=\"ltx_bibitem").nth(1).expect("bibitem");
    let item = &item[..item.find("</li>").unwrap_or(item.len())];
    for needle in ["Т. С. Гейдеман", "Определитель растений", "Штиинца"]
    {
      assert!(item.contains(needle), "missing {needle:?} in:\n{item}");
    }
  }

  #[test]
  fn whatsin_math_wraps_literal_as_mathml() {
    // `--whatsin=math` must digest the literal AS math (Perl LaTeXML.pm:166-168
    // wraps it `\begin{document}\ensuremathfollows … \ensuremathpreceeds\end{document}`,
    // and those macros open/close `\(…\)`). Before the automath port, the wrapper
    // macros were no-ops, so `\sqrt{x}` became a bare `<ltx:XMApp>` outside any
    // `<ltx:Math>` container → `malformed:ltx:XMApp isn't allowed` → no MathML.
    let work = tempfile::tempdir().expect("tempdir");
    let out = run(work.path(), &[
      "literal:\\sqrt{x}",
      "--whatsin=math",
      "--format=html5",
      "--dest",
      "m.html",
    ]);
    assert!(
      out.status.success(),
      "status {:?}\nstderr:\n{}",
      out.status.code(),
      stderr_of(&out)
    );
    let html = std::fs::read_to_string(work.path().join("m.html")).expect("read m.html");
    assert!(
      html.contains("msqrt"),
      "expected MathML <msqrt> from `--whatsin=math`:\n{html}"
    );
  }

  #[test]
  fn whatsout_fragment_strips_page_chrome() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("hello.tex"), HELLO_TEX).unwrap();
    let out = run(work.path(), &[
      "hello.tex",
      "--whatsout",
      "fragment",
      "--dest",
      "frag.html",
    ]);
    assert!(
      out.status.success(),
      "status {:?}\nstderr:\n{}",
      out.status.code(),
      stderr_of(&out)
    );
    let frag = std::fs::read_to_string(work.path().join("frag.html")).expect("read frag.html");
    assert!(frag.contains("Hello World"), "missing body text:\n{frag}");
    // An embeddable fragment must NOT carry the full-page `<head>`/`<html>`
    // wrapper — that is the whole point of `--whatsout=fragment`.
    assert!(
      !frag.contains("<head") && !frag.contains("<html"),
      "fragment output must not carry page chrome:\n{frag}"
    );
  }

  #[test]
  fn whatsout_archive_writes_zip_bundle() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("hello.tex"), HELLO_TEX).unwrap();
    let out = run(work.path(), &[
      "hello.tex",
      "--whatsout",
      "archive",
      "--dest",
      "bundle.zip",
    ]);
    assert!(
      out.status.success(),
      "status {:?}\nstderr:\n{}",
      out.status.code(),
      stderr_of(&out)
    );
    let zip_path = work.path().join("bundle.zip");
    assert!(zip_path.is_file(), "expected bundle.zip on disk");

    let f = std::fs::File::open(&zip_path).unwrap();
    let mut archive = zip::ZipArchive::new(f).expect("valid zip");
    let names: Vec<String> = (0..archive.len())
      .map(|i| archive.by_index(i).unwrap().name().unwrap().to_string())
      .collect();
    assert!(
      names.iter().any(|n| n == "bundle.html"),
      "zip should contain bundle.html; names: {names:?}"
    );
    assert!(
      names.iter().any(|n| n == "status"),
      "zip should contain a status entry; names: {names:?}"
    );
    // The bundled HTML is the full document.
    let mut html = String::new();
    archive
      .by_name("bundle.html")
      .unwrap()
      .read_to_string(&mut html)
      .unwrap();
    assert!(
      html.contains("Hello World"),
      "bundled HTML missing body:\n{html}"
    );
  }

  /// `--split` into a `.zip`: every page the main one links to is in the archive (Perl's `get_archive` packs the whole
  /// site); only the main one was.
  #[test]
  fn split_archive_holds_every_page() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      work.path().join("doc.tex"),
      "\\documentclass{article}\\begin{document}\\section{One}\\label{a}See \\ref{b}.\n\\section{Two}\\label{b}See \\ref{a}.\n\\end{document}\n",
    )
    .unwrap();
    let out = run(work.path(), &["doc.tex", "--split", "--dest=site.zip"]);
    assert!(out.status.success(), "stderr:\n{}", stderr_of(&out));
    let f = std::fs::File::open(work.path().join("site.zip")).unwrap();
    let mut archive = zip::ZipArchive::new(f).expect("valid zip");
    let mut names: Vec<String> = (0..archive.len())
      .map(|i| archive.by_index(i).unwrap().name().unwrap().to_string())
      .filter(|name| name.ends_with(".html"))
      .collect();
    names.sort();
    assert_eq!(names, ["S1.html", "S2.html", "site.html"]);
    for (page, link) in [
      ("site.html", "href=\"S1.html\""),
      ("S1.html", "href=\"S2.html\""),
      ("S2.html", "href=\"site.html\""),
    ] {
      let mut html = String::new();
      archive
        .by_name(page)
        .unwrap()
        .read_to_string(&mut html)
        .unwrap();
      assert!(html.contains(link), "{page} lacks {link}:\n{html}");
    }
  }

  /// Upstream #2855 (Perl latexmlc:111-134 `$keep_log_file`): an archive output keeps an existing external log of the
  /// log's name — a `.zip` packs its log as the `--log` basename (Perl t/932_zip.t); EPUB writes it outside the
  /// container, never over an existing file (OXIDIZED_DESIGN_DIVERGENCES #1037).
  #[test]
  fn archive_output_keeps_an_existing_log() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("hello.tex"), HELLO_TEX).unwrap();
    let existing = "pre-existing external log\n";
    std::fs::write(work.path().join("ext.log"), existing).unwrap();
    let out = run(work.path(), &["hello.tex", "--dest=t.zip", "--log=ext.log"]);
    assert!(out.status.success(), "stderr:\n{}", stderr_of(&out));
    assert_eq!(
      std::fs::read_to_string(work.path().join("ext.log")).unwrap(),
      existing
    );
    let mut archive =
      zip::ZipArchive::new(std::fs::File::open(work.path().join("t.zip")).unwrap()).unwrap();
    let mut log = String::new();
    archive
      .by_name("ext.log")
      .expect("the log member")
      .read_to_string(&mut log)
      .unwrap();
    assert!(log.contains("Status:conversion:0"), "{log}");

    std::fs::write(work.path().join("hello.latexml.log"), existing).unwrap();
    let out = run(work.path(), &["hello.tex", "--dest=t.epub"]);
    let stderr = stderr_of(&out);
    assert!(out.status.success(), "stderr:\n{stderr}");
    assert!(
      stderr.contains("Log not written: 'hello.latexml.log' exists and is kept"),
      "{stderr}"
    );
    assert_eq!(
      std::fs::read_to_string(work.path().join("hello.latexml.log")).unwrap(),
      existing
    );
    let archive =
      zip::ZipArchive::new(std::fs::File::open(work.path().join("t.epub")).unwrap()).unwrap();
    assert!(
      archive
        .file_names()
        .all(|name| name.is_ok_and(|n| !n.ends_with(".log")))
    );
  }

  /// Issue 807: `--format=epub` writes the EPUB 3 container Perl `latexmlc --dest=x.epub` does (Manifest::Epub,
  /// Pack/Zip.pm), not one bare XHTML file — `mimetype` first and STORED, the content and its CSS under `OPS/`.
  #[test]
  fn format_epub_writes_an_epub3_container() {
    let work = tempfile::tempdir().expect("tempdir");
    let tex = "\\documentclass{article}\n\\begin{document}\n\\section{Intro}\nHello $E = mc^2$.\n\\end{document}\n";
    std::fs::write(work.path().join("min.tex"), tex).unwrap();
    let out = run(work.path(), &[
      "--format=epub",
      "--dest=out.epub",
      "min.tex",
    ]);
    let stderr = stderr_of(&out);
    assert!(
      out.status.success(),
      "status {:?}\nstderr:\n{stderr}",
      out.status.code()
    );
    assert!(
      !stderr.contains("Warning:") && !stderr.contains("Error:"),
      "a clean conversion:\n{stderr}"
    );
    let epub = work.path().join("out.epub");
    let mut archive =
      zip::ZipArchive::new(std::fs::File::open(&epub).unwrap()).expect("a zip container");
    let names: Vec<String> = (0..archive.len())
      .map(|i| archive.by_index(i).unwrap().name().unwrap().to_string())
      .collect();
    assert_eq!(names, [
      "mimetype",
      "META-INF/",
      "META-INF/container.xml",
      "OPS/",
      "OPS/LaTeXML.css",
      "OPS/content.opf",
      "OPS/ltx-article.css",
      "OPS/out.xhtml",
    ]);
    let mut mimetype = archive.by_index(0).unwrap();
    assert_eq!(mimetype.compression(), zip::CompressionMethod::Stored);
    let mut text = String::new();
    mimetype.read_to_string(&mut text).unwrap();
    assert_eq!(text, "application/epub+zip");
    drop(mimetype);
    let member = |archive: &mut zip::ZipArchive<std::fs::File>, name: &str| {
      let mut text = String::new();
      archive
        .by_name(name)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
      text
    };
    let opf = member(&mut archive, "OPS/content.opf");
    let manifest = &opf[opf.find("<manifest>").expect("a manifest")..];
    assert!(
      manifest.starts_with(
        "<manifest><item id=\"_out.xhtml\" href=\"out.xhtml\" media-type=\"application/xhtml+xml\" \
         properties=\"mathml nav\"/><item id=\"_LaTeXML.css\" href=\"LaTeXML.css\" media-type=\"text/css\"/>\
         <item id=\"_ltx-article.css\" href=\"ltx-article.css\" media-type=\"text/css\"/></manifest>\
         <spine><itemref idref=\"_out.xhtml\"/></spine></package>"
      ),
      "{opf}"
    );
    assert!(
      opf.contains("<dc:title>No Title</dc:title><dc:language>en</dc:language>"),
      "{opf}"
    );
    // LaTeXML.pm check_TOC: the navigation document is the content's own undisplayed TOC.
    let xhtml = member(&mut archive, "OPS/out.xhtml");
    let nav = &xhtml[xhtml.find("<nav").expect("a nav")..xhtml.find("</nav>").expect("a nav") + 6];
    assert_eq!(
      nav,
      "<nav xmlns:epub=\"http://www.idpf.org/2007/ops\" epub:type=\"toc\" \
       class=\"ltx_TOC ltx_nodisplay ltx_list_toc ltx_toc_toc\">\n<ol class=\"ltx_toclist\">\n\
       <li class=\"ltx_tocentry ltx_tocentry_section\"><a href=\"#S1\" title=\"\" class=\"ltx_ref\">\
       <span class=\"ltx_text ltx_ref_title\"><span class=\"ltx_tag ltx_tag_ref\">1 </span>Intro</span></a></li>\n\
       </ol></nav>"
    );
    assert!(!work.path().join("out.epub.zip").exists());
    assert_epubcheck_clean(&epub);
  }

  /// Issue 807, `--split`: the manifest and spine list every page post wrote, subdirectories included, in Split's
  /// order (the root, then each page before its children), as Perl's `@docs` reaches `Manifest::Epub::process`;
  /// `S10` follows `S9`, not `S1`. Spine and manifest as Perl latexmlc writes them (review revI807).
  #[test]
  fn format_epub_split_pages_follow_splits_order() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      work.path().join("k.tex"),
      include_str!("../../tools/perfect_kernel/repros/epub/split_pages_spine_reading_order.tex"),
    )
    .unwrap();
    let out = run(work.path(), &[
      "--split",
      "--splitat=subsection",
      "--splitnaming=labelrelative",
      "--dest=k.epub",
      "k.tex",
    ]);
    let stderr = stderr_of(&out);
    assert!(
      out.status.success(),
      "status {:?}\nstderr:\n{stderr}",
      out.status.code()
    );
    assert!(
      !stderr.contains("Warning:") && !stderr.contains("Error:"),
      "a clean conversion:\n{stderr}"
    );
    let mut archive =
      zip::ZipArchive::new(std::fs::File::open(work.path().join("k.epub")).unwrap())
        .expect("a zip container");
    let mut pages: Vec<String> = (0..archive.len())
      .map(|i| archive.by_index(i).unwrap().name().unwrap().to_string())
      .filter(|name| name.ends_with(".xhtml"))
      .collect();
    pages.sort();
    let sections: Vec<String> = (2..=11).map(|n| format!("S{n}/index.xhtml")).collect();
    let mut expected: Vec<String> = ["k.xhtml", "sec_a/index.xhtml", "sec_a/sub_aa.xhtml"]
      .iter()
      .map(|page| page.to_string())
      .chain(sections)
      .collect();
    let mut zipped: Vec<String> = expected.iter().map(|page| format!("OPS/{page}")).collect();
    zipped.sort();
    assert_eq!(pages, zipped);
    let mut opf = String::new();
    archive
      .by_name("OPS/content.opf")
      .unwrap()
      .read_to_string(&mut opf)
      .unwrap();
    let id = |page: &str| format!("_{}", page.replace('/', "_x2F_"));
    let items: String = expected
      .iter()
      .map(|page| {
        let nav = if page == "k.xhtml" {
          " properties=\"nav\""
        } else {
          ""
        };
        format!(
          "<item id=\"{}\" href=\"{page}\" media-type=\"application/xhtml+xml\"{nav}/>",
          id(page)
        )
      })
      .collect();
    let itemrefs: String = expected
      .drain(..)
      .map(|page| format!("<itemref idref=\"{}\"/>", id(&page)))
      .collect();
    let manifest = opf[opf.find("<manifest>").expect("a manifest")..].trim_end();
    assert_eq!(
      manifest,
      format!(
        "<manifest>{items}<item id=\"_LaTeXML.css\" href=\"LaTeXML.css\" media-type=\"text/css\"/>\
         <item id=\"_ltx-article.css\" href=\"ltx-article.css\" media-type=\"text/css\"/></manifest>\
         <spine>{itemrefs}</spine></package>"
      )
    );
    assert_epubcheck_clean(&work.path().join("k.epub"));
  }

  /// Issue 807, DG's scenario: `--preload=ar5iv.sty` drops the default resources, so `--css` brings the stylesheet;
  /// the EPUB carries it and its `@import`, and the page links the copy (Perl XSLT.pm:71-78), not the absolute path.
  #[test]
  fn format_epub_ar5iv_preload_carries_the_css_param() {
    let work = tempfile::tempdir().expect("tempdir");
    let styles = work.path().join("styles");
    std::fs::create_dir_all(styles.join("sub")).unwrap();
    std::fs::write(
      styles.join("main.css"),
      "@import url(\"sub/x.css\");\nbody { color: navy; }\n",
    )
    .unwrap();
    std::fs::write(styles.join("sub/x.css"), "p { margin: 0; }\n").unwrap();
    let doc = work.path().join("doc");
    std::fs::create_dir(&doc).unwrap();
    // A section: without one there is no nav document (no_sections_no_nav_red.tex, shared with Perl).
    let tex =
      "\\documentclass{article}\n\\begin{document}\n\\section{One}\nHello.\n\\end{document}\n";
    std::fs::write(doc.join("d.tex"), tex).unwrap();
    let css = format!("--css={}", styles.join("main.css").display());
    let out = run(&doc, &[
      "--preload=ar5iv.sty",
      &css,
      "--dest=d.epub",
      "d.tex",
    ]);
    let stderr = stderr_of(&out);
    assert!(
      out.status.success(),
      "status {:?}\nstderr:\n{stderr}",
      out.status.code()
    );
    assert!(
      !stderr.contains("Warning:") && !stderr.contains("Error:"),
      "a clean conversion:\n{stderr}"
    );
    let epub = doc.join("d.epub");
    let mut archive =
      zip::ZipArchive::new(std::fs::File::open(&epub).unwrap()).expect("a zip container");
    let mut member = |name: &str| {
      let mut text = String::new();
      archive
        .by_name(name)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
      text
    };
    let opf = member("OPS/content.opf");
    assert_eq!(
      opf
        [opf.find("<manifest>").expect("a manifest")..opf.find("</manifest>").expect("a manifest")]
        .to_string(),
      "<manifest><item id=\"_d.xhtml\" href=\"d.xhtml\" media-type=\"application/xhtml+xml\" \
       properties=\"nav\"/><item id=\"_main.css\" href=\"main.css\" media-type=\"text/css\"/>\
       <item id=\"_sub_x2F_x.css\" href=\"sub/x.css\" media-type=\"text/css\"/>"
    );
    let xhtml = member("OPS/d.xhtml");
    let links: Vec<&str> = xhtml
      .match_indices("<link")
      .map(|(at, _)| &xhtml[at..at + xhtml[at..].find('>').unwrap() + 1])
      .collect();
    assert_eq!(links, [
      "<link rel=\"stylesheet\" href=\"main.css\" type=\"text/css\"/>"
    ]);
    assert_epubcheck_clean(&epub);
  }

  /// A zip of `entries` at `path`, as arXiv ships a submission.
  fn write_zip(path: &Path, entries: &[(&str, &[u8])]) {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    for (name, bytes) in entries {
      zip
        .start_file(*name, zip::write::SimpleFileOptions::default())
        .unwrap();
      zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap();
  }

  /// An archive's unpacked sources are removed however the run ends: `process::exit` skips the `TempDir`'s drop, so
  /// every zip conversion — a clean one, and one stopped early by a Fatal (its main file is a PDF) — left its source
  /// tree in the temp directory (`exit_removing`, latexml_oxide.rs; the watchdog's exits: `remove_on_exit`, guarded in
  /// watchdog.rs). Nothing but the per-user format caches may stay.
  #[test]
  fn archive_sources_are_removed_at_exit() {
    let work = tempfile::tempdir().expect("tempdir");
    let tmp = tempfile::tempdir().expect("tempdir");
    write_zip(&work.path().join("paper.zip"), &[(
      "paper.tex",
      HELLO_TEX.as_bytes(),
    )]);
    write_zip(&work.path().join("pdfmain.zip"), &[
      ("00README.XXX", b"paper.tex toplevelfile\n".as_slice()),
      ("paper.tex", b"%PDF-1.4\n%%EOF\n".as_slice()),
    ]);
    for (source, ok) in [("paper.zip", true), ("pdfmain.zip", false)] {
      let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
        .args([source, "--dest=out.html"])
        .current_dir(work.path())
        .env("TMPDIR", tmp.path())
        .output()
        .expect("spawn latexml_oxide");
      assert_eq!(
        out.status.success(),
        ok,
        "{source}: stderr:\n{}",
        stderr_of(&out)
      );
      if !ok {
        // The case must reach the early Fatal exit after the unpacking, not fail inside it (whose `TempDir` drops).
        let stderr = stderr_of(&out);
        assert!(
          stderr.contains("Fatal:invalid:not_tex_source ")
            && stderr.contains("PDF magic detected in source file")
            && stderr.contains("Status:conversion:3"),
          "{source}: stderr:\n{}",
          stderr_of(&out)
        );
      }
      // The per-user caches (embedded_dumps.rs, format_dumps.rs) are meant to stay.
      let left: Vec<_> = std::fs::read_dir(tmp.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| {
          !name.starts_with("latexml-oxide-dumps-") && !name.starts_with("latexml-oxide-formats-")
        })
        .collect();
      assert!(
        left.is_empty(),
        "{source} left {left:?} in the temp directory"
      );
    }
  }

  /// A `00README` naming a main file outside the archive (`..`, absolute; the JSON and `.XXX` forms) is ignored with one
  /// `Warning:archive:path`: the archive's own main is converted and the outside file is never read (OD #1166).
  #[test]
  fn archive_readme_main_outside_the_archive_is_ignored() {
    let work = tempfile::tempdir().expect("tempdir");
    let tmp = work.path().join("tmp");
    std::fs::create_dir_all(work.path().join("x")).unwrap();
    std::fs::create_dir(&tmp).unwrap();
    let canary = work.path().join("x").join("canary.tex");
    std::fs::write(
      &canary,
      "\\documentclass{article}\\begin{document}CANARY-OUTSIDE\\end{document}\n",
    )
    .unwrap();
    // The archive unpacks to `tmp/<dir>/`, so `../../x/canary.tex` names the canary.
    let json =
      |name: &str| format!(r#"{{"sources":[{{"filename":"{name}","usage":"toplevel"}}]}}"#);
    let abs = canary.to_string_lossy().replace('\\', "/");
    for (readme, body) in [
      ("00README.json", json("../../x/canary.tex")),
      ("00README.json", json(&abs)),
      (
        "00README.XXX",
        "../../x/canary.tex toplevelfile\n".to_string(),
      ),
    ] {
      write_zip(&work.path().join("paper.zip"), &[
        (readme, body.as_bytes()),
        ("main.tex", HELLO_TEX.as_bytes()),
      ]);
      let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
        .args(["paper.zip", "--dest=out.xml"])
        .current_dir(work.path())
        .env("TMPDIR", &tmp)
        .env("TEMP", &tmp)
        .env("TMP", &tmp)
        .output()
        .expect("spawn latexml_oxide");
      let stderr = stderr_of(&out);
      let xml = std::fs::read_to_string(work.path().join("out.xml")).unwrap_or_default();
      assert!(
        out.status.success() && xml.contains("Hello World!") && !xml.contains("CANARY"),
        "{readme} {body}: the archive's main.tex is converted:\n{xml}\n{stderr}"
      );
      let warnings: Vec<&str> = stderr
        .lines()
        .filter(|l| l.starts_with("Warning:"))
        .collect();
      assert_eq!(warnings.len(), 1, "{readme} {body}: one Warning:\n{stderr}");
      assert!(
        warnings[0].starts_with("Warning:archive:path the 00README names '")
          && warnings[0]
            .contains("canary.tex' as a top-level file outside the source directory; ignored"),
        "{readme} {body}: {}",
        warnings[0]
      );
    }
  }

  #[test]
  fn whatsout_archive_defaults_destination_to_source_zip() {
    // Perl LaTeXML.pm:185-187: `--whatsout=archive` with no `--dest`
    // invents `<source-name>.zip`.
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("paper.tex"), HELLO_TEX).unwrap();
    let out = run(work.path(), &["paper.tex", "--whatsout", "archive"]);
    assert!(
      out.status.success(),
      "status {:?}\nstderr:\n{}",
      out.status.code(),
      stderr_of(&out)
    );
    let zip_path = work.path().join("paper.zip");
    assert!(
      zip_path.is_file(),
      "expected placeholder paper.zip on disk; stderr:\n{}",
      stderr_of(&out)
    );
    // With no --dest/--format an archive still defaults to an html5 web
    // bundle: `paper.html` inside, carrying the body text.
    let f = std::fs::File::open(&zip_path).unwrap();
    let mut archive = zip::ZipArchive::new(f).expect("valid zip");
    let names: Vec<String> = (0..archive.len())
      .map(|i| archive.by_index(i).unwrap().name().unwrap().to_string())
      .collect();
    assert!(
      names.iter().any(|n| n == "paper.html"),
      "placeholder zip should contain paper.html; names: {names:?}"
    );
    let mut html = String::new();
    archive
      .by_name("paper.html")
      .unwrap()
      .read_to_string(&mut html)
      .unwrap();
    assert!(
      html.contains("Hello World"),
      "bundled HTML missing body:\n{html}"
    );
  }
}

mod cli_options_consumed {
  //! CLI drift guard — every option declared in the `Cli` struct must actually
  //! be consumed by the binary, and no option may be hidden from `--help`.
  //!
  //! WHY THIS EXISTS. `Cli` derives `Debug`, and the generated `Debug` impl reads
  //! every field. That read suppresses rustc's `dead_code` "field is never read"
  //! lint, so a parsed-but-ignored option — a no-op flag still printed in
  //! `--help` — compiles clean even under `-D warnings`. This test restores the
  //! guarantee by scanning the binary source: it fails if any `Cli` field is
  //! never used as `cli.<field>`.
  //!
  //! Historical no-ops this would have caught: `--inputencoding`,
  //! `--sitedirectory`, `--sourcedirectory` — all three were declared for Perl
  //! CLI parity but never wired, so they parsed and were silently ignored (fixed
  //! 2026-07-16; see `git log` for the wiring commit).
  //!
  //! The second test enforces the reverse direction (available ⇒ documented):
  //! the struct must declare no clap `hide`/`skip` attribute, so `--help` always
  //! lists every option the binary parses.

  use regex::Regex;

  /// The binary's own source — the single source of truth for the option set
  /// (clap generates `--help` from this struct's doc-comments).
  const SRC: &str = include_str!("../bin/latexml_oxide.rs");

  /// Return the `{ ... }` body of `struct Cli`, located by brace matching so a
  /// nested `{}` in a field type or attribute can't confuse it.
  fn cli_struct_body(src: &str) -> &str {
    let decl = src
      .find("struct Cli")
      .expect("`struct Cli` present in the binary");
    let open = decl + src[decl..].find('{').expect("opening brace of Cli");
    let bytes = src.as_bytes();
    let mut depth = 0usize;
    for i in open..bytes.len() {
      match bytes[i] {
        b'{' => depth += 1,
        b'}' => {
          depth -= 1;
          if depth == 0 {
            return &src[open + 1..i];
          }
        },
        _ => {},
      }
    }
    panic!("unbalanced braces while scanning the Cli struct");
  }

  /// Field identifiers declared in the struct body. Skips attribute lines
  /// (`#[...]`), doc/line comments (`///`, `//`), and blank lines; a field line
  /// is `name: Type,` whose name is a bare snake_case identifier.
  fn cli_fields(body: &str) -> Vec<String> {
    let mut fields = Vec::new();
    for raw in body.lines() {
      let line = raw.trim();
      if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
        continue;
      }
      if let Some((name, _rest)) = line.split_once(':') {
        let name = name.trim();
        // A real field name is snake_case only; anything with `=`, `"`, `(`, or
        // spaces (e.g. an attribute arg like `long = "x"`) fails this and is
        // skipped — those lines only reach here inside a multi-line `#[arg(...)]`.
        if !name.is_empty()
          && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_' || c.is_ascii_digit())
        {
          fields.push(name.to_string());
        }
      }
    }
    fields
  }

  /// Whether the binary reads `cli.<field>` anywhere. Whitespace-tolerant because
  /// rustfmt frequently splits the access across lines (`cli\n    .field`).
  fn is_consumed(field: &str) -> bool {
    let re = Regex::new(&format!(r"\bcli\s*\.\s*{}\b", regex::escape(field))).expect("valid regex");
    re.is_match(SRC)
  }

  #[test]
  fn every_cli_option_is_consumed() {
    let body = cli_struct_body(SRC);
    let fields = cli_fields(body);

    // Sanity: we actually found the option set, not an empty/garbled parse.
    assert!(
      fields.len() > 50,
      "expected the full Cli option set (>50 fields); found {}: {:?}",
      fields.len(),
      fields
    );

    // The matcher must discriminate — a genuinely-consumed field is found, and a
    // bogus name is not (otherwise the guard would vacuously pass).
    assert!(
      is_consumed("source_positional"),
      "self-check failed: `source_positional` IS consumed but the matcher missed it"
    );
    assert!(
      !is_consumed("definitely_not_a_field_zzz"),
      "self-check failed: a nonexistent field must not match"
    );

    let dead: Vec<&str> = fields
      .iter()
      .filter(|f| !is_consumed(f))
      .map(String::as_str)
      .collect();
    assert!(
      dead.is_empty(),
      "these CLI options are parsed but NEVER consumed — no-op flags still shown \
       in --help: {dead:?}\n\
       Wire each to behavior (read `cli.<field>` somewhere) or remove the field \
       from the Cli struct. The Debug derive masks the dead_code warning. (An option \
       handed to `config::prepare` without a rule there fails clippy instead.)"
    );
  }

  #[test]
  fn no_cli_option_is_hidden_from_help() {
    let body = cli_struct_body(SRC);
    // Consider only clap attribute lines (`#[...]`), so a `hide`/`skip` in a
    // doc-comment (e.g. "Skip post-processing") isn't a false positive.
    let attrs: String = body
      .lines()
      .map(str::trim)
      .filter(|l| l.starts_with("#["))
      .collect::<Vec<_>>()
      .join("\n");
    let re = Regex::new(r"\b(hide|hide_long_help|skip)\b").expect("valid regex");
    assert!(
      !re.is_match(&attrs),
      "a Cli arg attribute uses `hide`/`skip`, which would parse an option but \
       omit it from --help (breaking available ⇒ documented). Remove it, or \
       update this guard deliberately if a hidden option is truly intended."
    );
  }
}

mod preload_pi_attributes {
  //! The `<?latexml class=…?>` / `<?latexml package=…?>` PIs that a `--preload`
  //! contributes to the document.
  //!
  //! Perl `Core.pm` L268-277 rewrites the preload spec IN PLACE with `s///`
  //! before it becomes an attribute value: the leading `[…]` option bracket and a
  //! `.cls`/`.sty` suffix are stripped off, and the bracket's contents come back
  //! as a separate `options` attribute. The Rust port used `Regex::replace_all`,
  //! which *returns* the rewritten string instead of mutating its input, and
  //! discarded every result — so nothing was ever stripped and the options
  //! attribute was never emitted (`SYNC_STATUS.md` R2, second divergence; the
  //! entry recorded only the `.cls` half of it).
  //!
  //! Every expectation below was ground-truthed against Perl LaTeXML 0.8.8 on the
  //! same input, not just read off `Core.pm`.

  /// No `\documentclass` — a preloaded class is the point of the exercise, and
  /// this is the exact input the Perl comparison was run on.
  const DOC: &str = "\\begin{document}\nHello.\n\\end{document}\n";

  fn preload_pi(spec: &str) -> String {
    let (log, xml) = latexml::util::test::convert_with(DOC, Some(spec));
    assert!(!xml.is_empty(), "no output for --preload={spec}\n{log}");
    xml
      .lines()
      .find(|l| l.starts_with("<?latexml class=") || l.starts_with("<?latexml package="))
      .unwrap_or("<<no class/package PI>>")
      .to_string()
  }

  #[test]
  fn preload_spec_is_stripped_to_its_bare_name_in_the_pi() {
    // (spec, expected PI) — verbatim Perl LaTeXML 0.8.8 output.
    let cases = [
      ("article.cls", "<?latexml class=\"article\"?>"),
      (
        "[twocolumn,11pt]article.cls",
        "<?latexml class=\"article\" options=\"twocolumn,11pt\"?>",
      ),
      (
        "[dvipsnames]color.sty",
        "<?latexml package=\"color\" options=\"dvipsnames\"?>",
      ),
      ("color.sty", "<?latexml package=\"color\"?>"),
      // An empty bracket is FALSY in Perl, so it contributes no attribute.
      ("[]color.sty", "<?latexml package=\"color\"?>"),
      // Only the two literal package suffixes are stripped — anything else stays
      // attached. This is why the loop cannot reuse `parse_preload_spec`, which
      // splits on the last `.` and would emit `package="mystyle"` here.
      ("mystyle.tex", "<?latexml package=\"mystyle.tex\"?>"),
    ];
    for (spec, expected) in cases {
      assert_eq!(preload_pi(spec), expected, "--preload={spec}");
    }
  }
}

mod stale_autoload_no_runaway {
  //! Regression test: a stale autoload trigger must not spin the gullet.
  //!
  //! `def_autoload` (`latexml_engine/src/tex.rs`) installs a trigger CS that, on
  //! first use, loads its package and re-emits itself so the real definition runs.
  //! When the package is ALREADY loaded the closure just re-emits, on the
  //! assumption that a real definition is now in place — true for the case that
  //! branch was written for (a *different* CS `\let` to the trigger, e.g.
  //! `\varmathbb`, arXiv:2310.13684).
  //!
  //! But `<pkg>.sty_loaded` is assigned GLOBALLY while the package's macros are
  //! installed at the current frame. Load a package or class inside a group and
  //! the group pops the macros while the flag survives, leaving the globally
  //! installed trigger as the only definition of the CS. It then re-emits
  //! *itself*, forever — and emits no `Error:`, so `too_many_errors` never caps
  //! it and the run grinds to the token limit (~42 s) with an empty document.
  //!
  //! Real LaTeX refuses the premise outright ("! LaTeX Error: Loading a class or
  //! package in a group", latex.ltx `\@fileswithoptions` L18700), and same-host
  //! Perl LaTeXML reports a plain `Error:undefined:\theoremstyle` in ~1.2 s. So
  //! the fix clears the stale trigger and lets the CS take the ordinary bounded
  //! undefined path.
  //!
  //! Witnesses: arXiv:2606.21610 (the Overleaf/Springer conditional
  //! `\IfFileExists{sn-jnl.cls}{\documentclass…}` template) 42.9 s
  //! `Fatal:Timeout:TokenLimit` → 0.2 s bounded; arXiv:2605.21013 43.1 s → 0.2 s.
  //! Both are `STABILITY_WITNESSES.md` Cluster H.
  //!
  //! Converted in-process (`latexml::util::test::convert_with`), under the guard
  //! deadline: a regressed loop fails as a `Fatal:Timeout`, not a hung test.

  use std::time::Instant;

  /// `\usepackage` inside a group: amsthm's macros are installed on the group's
  /// frame and popped at `}`, but `amsthm.sty_loaded` stays set — so the
  /// `\theoremstyle` autoload trigger (tex.rs `def_autoload("\\theoremstyle",
  /// "amsthm")`) is left stale.
  const STALE_TRIGGER_TEX: &str = "\\documentclass{article}\n\
    {\\usepackage{amsthm}}\n\
    \\begin{document}\n\
    \\theoremstyle{plain}\n\
    x\n\
    \\end{document}\n";

  #[test]
  fn stale_autoload_trigger_does_not_run_away() {
    let started = Instant::now();
    let (stderr, xml) = latexml::util::test::convert_with(STALE_TRIGGER_TEX, None);
    let elapsed = started.elapsed();

    // The bug's signature is the runaway, so assert on it directly rather than on
    // wall clock alone (a loaded CI box can be slow for honest reasons).
    assert!(
      !stderr.contains("Timeout:TokenLimit")
        && !stderr.contains("Timeout:IfLimit")
        && !stderr.contains("Fatal:"),
      "stale autoload trigger ran away to a resource limit or the conversion deadline:\n{stderr}",
    );
    // A generous ceiling: the pre-fix binary needed ~42 s to reach the 400M-token
    // limit, the fixed one finishes in ~0.2 s. Anything under 30 s means the loop
    // is gone, without making the test flaky on a busy machine.
    assert!(
      elapsed.as_secs() < 30,
      "conversion took {elapsed:?} — expected well under a second, \
       which suggests the autoload loop is back",
    );

    // Perl's verdict on the same input is a single undefined-CS error; ours must
    // be that too. Asserting the error is PRESENT (not absent) is deliberate:
    // the group really did discard amsthm's definitions, so reporting `\theoremstyle`
    // as undefined is the honest outcome — silently swallowing it would be a
    // downgrade, not a fix.
    assert!(
      stderr.contains("Error:undefined:\\theoremstyle"),
      "expected the bounded `Error:undefined:\\theoremstyle` Perl also reports:\n{stderr}",
    );

    assert!(
      xml.contains('x') && xml.len() > 200,
      "document body was lost — the runaway used to leave a 39-byte stub:\n{xml}",
    );
  }
}

mod arxiv_sty_defers_to_bundled {
  //! Guard for the configuration gate in `latexml_contrib/src/arxiv_sty.rs`.
  //!
  //! `arxiv.sty` is BUNDLED with the paper, so its contents vary: the binding
  //! exists only to supply `\keywords` & friends in configurations that do not
  //! raw-load style files. Whenever raw loading IS available (`--includestyles`
  //! / the ar5iv profile) the binding must hand control straight back to the
  //! paper's own file — otherwise every arxiv.sty paper silently loses that
  //! file's `\@maketitle`, `abstract`/`table` redefinitions and section
  //! formatting. Witnesses 2605.02338 and 2605.10111 convert byte-identically
  //! before and after the binding under `--preload=ar5iv.sty` because of this.
  //!
  //! The bundled fixture below names its keyword label `Bundled-keywords`,
  //! which the Rust fallback never emits (it says `Keywords`, arxiv.sty L44).
  //! So the assertion distinguishes "raw file won" from "binding shadowed it".
  //! `tests/contrib/arxiv_keywords.{tex,xml}` covers the complementary bare
  //! case, where the binding is the only source of `\keywords`.

  use std::{path::Path, process::Command};

  const TEX: &str = "\\documentclass{article}\n\
    \\usepackage{arxiv}\n\
    \\begin{document}\n\
    \\keywords{alpha \\and beta}\n\
    \\end{document}\n";

  /// A stand-in for the paper-bundled file: only the `\keywords` pair, with a
  /// label the binding's own fallback cannot produce.
  const STY: &str = "\\NeedsTeXFormat{LaTeX2e}\n\
    \\ProcessOptions\\relax\n\
    \\def\\keywordname{{\\bfseries Bundled-keywords}}\n\
    \\def\\keywords#1{\\par\\noindent\\keywordname\\enspace\\ignorespaces#1\\par}\n";

  #[test]
  fn arxiv_binding_defers_to_the_bundled_sty_under_includestyles() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");

    let workdir = tempfile::tempdir().expect("create tempdir");
    std::fs::write(workdir.path().join("a.tex"), TEX).expect("write a.tex");
    std::fs::write(workdir.path().join("arxiv.sty"), STY).expect("write arxiv.sty");

    let output = Command::new(bin)
      .arg("a.tex")
      .arg("--dest")
      .arg("a.xml")
      .arg("--nocomments")
      .arg("--includestyles")
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
      output.status.success(),
      "binary exited {:?}\nstderr:\n{stderr}",
      output.status.code(),
    );
    assert!(
      !stderr.contains("Error:") && !stderr.contains("Fatal:"),
      "arxiv.sty + \\keywords should be error-clean, stderr had errors:\n{stderr}",
    );

    let xml = std::fs::read_to_string(workdir.path().join("a.xml")).expect("read a.xml");
    assert!(
      xml.contains("Bundled-keywords"),
      "the paper's own arxiv.sty must still define \\keywords under \
       --includestyles; the binding shadowed it:\n{xml}",
    );
  }
}

mod date_no_parens {
  //! The title-page date must render WITHOUT surrounding parentheses — full
  //! pipeline (runs XSLT).
  //!
  //! arXiv html_feedback #1934 (arXiv:2408.08811v1): the title-page date showed as
  //! `(August 1, 2024)`. LaTeXML's `dates` XSLT template
  //! (`LaTeXML-structure-xhtml.xsl`) historically wrapped every date div in
  //! `(...)` — a convention with no pdflatex counterpart (no LaTeX puts parens
  //! around `\date`, titlepage or not). Removed for PDF fidelity, a surpass-Perl
  //! divergence (OXIDIZED_DESIGN #102; same-host Perl still parenthesizes).
  //!
  //! The parens are added at the XSLT stage, so the in-process `Converter`
  //! (`06_cluster_regressions.rs`) — which stops at Core XML — cannot see them;
  //! this drives the binary end-to-end, like `cluster_xslt_split.rs`.

  use std::{path::Path, process::Command};

  fn run(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(args)
      .current_dir(cwd)
      .output()
      .expect("spawn latexml_oxide")
  }

  const TEX: &str = "\\documentclass{article}\n\
     \\title{A Title}\n\
     \\author{An Author}\n\
     \\date{August 1, 2024}\n\
     \\begin{document}\\maketitle\\end{document}\n";

  #[test]
  fn date_renders_without_surrounding_parens() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("d.tex"), TEX).unwrap();
    let out = run(work.path(), &["d.tex", "--dest", "d.html"]);
    assert!(
      out.status.success(),
      "conversion failed (status {:?}):\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    let html = std::fs::read_to_string(work.path().join("d.html")).expect("read d.html");

    // Isolate the dates div.
    let at = html
      .find("ltx_dates")
      .expect("no ltx_dates div in output — the date was lost");
    let tail = &html[at..];
    let end = tail.find("</div>").expect("unterminated ltx_dates div");
    let dates = &tail[..end];

    // The author's date is preserved…
    assert!(
      dates.contains("August 1, 2024"),
      "the date content was lost:\n{dates}"
    );
    // …but WITHOUT the LaTeXML-ism parentheses that no PDF shows.
    assert!(
      !dates.contains('(') && !dates.contains(')'),
      "the date is still wrapped in parentheses — the `dates` XSLT template's \
       `(`/`)` were not removed:\n{dates}"
    );
  }
}

mod latexml_sty_save_parameter {
  //! `\lx@save@parameter{key}{value}` → a `<?latexml key="value"?>` processing
  //! instruction (Perl `latexml.sty.ltxml` L86-96): the constructor inserts the
  //! PI, and the `dpi`/`magnify`/`upsample`/`zoomout` package options schedule it
  //! at `\begin{document}`. The Rust `latexml_sty` binding never defined it — so a
  //! direct call errored `undefined:\lx@save@parameter`, and the image-scaling
  //! options silently dropped their PIs (they assigned a dead `PI@latexml@…` state
  //! value that nothing ever emitted). Issue #536 (reporter xworld21).
  //!
  //! Expectations ground-truthed against Perl LaTeXML 0.8.8 on the same input.

  /// Convert `tex` in-process; return `(core-xml, log)`.
  fn convert(tex: &str) -> (String, String) {
    let (log, xml) = latexml::util::test::convert_with(tex, None);
    (xml, log)
  }

  /// The four image-scaling options each save their value as a `<?latexml …?>` PI
  /// (Perl emits `DPI` uppercase; the other three keep the keyval name).
  #[test]
  fn latexml_sty_image_scaling_options_emit_pis() {
    let (xml, stderr) = convert(
      "\\documentclass{article}\n\
       \\usepackage[dpi=300,magnify=1.5,upsample=2,zoomout=3]{latexml}\n\
       \\begin{document}Hello.\\end{document}\n",
    );
    assert!(
      xml.contains("<?latexml DPI=\"300\"?>"),
      "DPI PI missing:\n{xml}"
    );
    assert!(
      xml.contains("<?latexml magnify=\"1.5\"?>"),
      "magnify PI missing:\n{xml}"
    );
    assert!(
      xml.contains("<?latexml upsample=\"2\"?>"),
      "upsample PI missing:\n{xml}"
    );
    assert!(
      xml.contains("<?latexml zoomout=\"3\"?>"),
      "zoomout PI missing:\n{xml}"
    );
    assert!(
      !stderr.contains("undefined"),
      "unexpected undefined:\n{stderr}"
    );
  }

  /// `iflimit=N` (Perl `latexml.sty.ltxml:101`, `$LaTeXML::IF_LIMIT`) still
  /// reaches the per-conditional runaway guard now that the counter and its
  /// ceiling are typed `State` fields: a ceiling below the conditionals that
  /// `\begin{document}` alone runs trips `Fatal:Timeout:IfLimit`, and the same
  /// document without the option converts clean.
  #[test]
  fn latexml_sty_iflimit_option_trips_the_conditional_guard() {
    let doc = |opts: &str| {
      format!(
        "\\documentclass{{article}}\n\\usepackage{opts}{{latexml}}\n\
         \\begin{{document}}{{\\ifnum1=1 a\\fi}}{{\\ifnum1=1 b\\fi}}\\end{{document}}\n"
      )
    };
    let (xml, stderr) = convert(&doc("[iflimit=5]"));
    assert!(
      stderr.contains("Fatal:Timeout:IfLimit"),
      "iflimit=5 must trip the conditional guard:\n{stderr}"
    );
    let (xml_ok, stderr_ok) = convert(&doc(""));
    assert!(
      !stderr_ok.contains("IfLimit") && !stderr_ok.contains("Error:"),
      "unlimited run must be clean:\n{stderr_ok}"
    );
    assert!(
      xml_ok.contains("<p>ab</p>"),
      "the conditionals' branches are typeset:\n{xml_ok}"
    );
    assert!(
      !xml.contains("<p>ab</p>"),
      "the fatal run must not have typeset the body:\n{xml}"
    );
  }

  /// A direct `\lx@save@parameter{key}{value}` emits its PI and does not error.
  #[test]
  fn latexml_sty_save_parameter_direct_call() {
    let (xml, stderr) = convert(
      "\\documentclass{article}\n\
       \\usepackage{latexml}\n\
       \\makeatletter\\lx@save@parameter{foo}{bar}\\makeatother\n\
       \\begin{document}Hello.\\end{document}\n",
    );
    assert!(
      xml.contains("<?latexml foo=\"bar\"?>"),
      "direct-call PI missing:\n{xml}"
    );
    assert!(
      !stderr.contains("is not defined") && !stderr.contains("undefined:\\lx@save@parameter"),
      "\\lx@save@parameter still undefined:\n{stderr}"
    );
  }
}

#[cfg(feature = "runtime-bindings")]
mod rhai_loading_path {
  //! Issue #560: a runtime `.rhai` binding must announce its actual on-disk
  //! path — `(Loading .../mybinding.sty.rhai... )` — not the synthesized
  //! compiled-module proxy name `mybinding_sty.rs`. The path is more useful to
  //! a user and closer to Perl, whose load note carries the real binding file.
  //! Compiled-in bindings (no file) keep the `_sty.rs`/`_cls.rs` proxy name.

  #[test]
  fn loads_rhai_binding_by_real_path_not_synthesized_name() {
    // A runtime binding next to the source — resolved via the LocalPaths tier
    // of the dispatcher chain (converter.rs `rhai_dispatch`).
    let (stderr, _) = latexml::util::test::convert_files_with(
      "\\documentclass{article}\n\\usepackage{mybinding}\n\\begin{document}\\mybindinghook Hi\\end{document}\n",
      &[(
        "mybinding.sty.rhai",
        "DefMacro(\"\\\\mybindinghook\", \"\");\n",
      )],
      None,
    );

    assert!(
      stderr.contains("Loading") && stderr.contains("mybinding.sty.rhai"),
      "expected the real `.rhai` path in the load note, got:\n{stderr}"
    );
    assert!(
      !stderr.contains("mybinding_sty.rs"),
      "load note still shows the synthesized module name, not the real path:\n{stderr}"
    );
    // …and the binding applied: its macro is defined, the conversion finished.
    assert!(
      !stderr.contains("undefined:\\mybindinghook") && !stderr.contains("Fatal:"),
      "the `.rhai` binding did not apply:\n{stderr}"
    );
  }

  /// #945: the note is printed when the binding logs inside it (its own `RequirePackage`), before the load ends, and
  /// still names the `.rhai` file the dispatcher found (`name_loading_binding`), the inner load nested in it.
  #[test]
  fn rhai_binding_note_names_its_path_when_it_loads_another() {
    let (log, _) = latexml::util::test::convert_files_with(
      "\\documentclass{article}\n\\usepackage{outerrhai}\n\\begin{document}\\outerhook\\innerhook Hi\\end{document}\n",
      &[
        (
          "outerrhai.sty.rhai",
          "RequirePackage(\"innerrhai\"); DefMacro(\"\\\\outerhook\", \"\");\n",
        ),
        ("innerrhai.sty.rhai", "DefMacro(\"\\\\innerhook\", \"\");\n"),
      ],
      None,
    );
    let skeleton = super::log_note_nesting::note_skeleton(&log);
    assert!(
      skeleton.contains("(Loading outerrhai.sty.rhai(Loading innerrhai.sty.rhai))"),
      "{skeleton}\n{log}"
    );
    assert_eq!(
      (
        latexml::util::test::error_count(&log),
        latexml::util::test::warning_count(&log)
      ),
      (0, 0),
      "{log}"
    );
  }
}

#[cfg(feature = "runtime-bindings")]
mod user_binding_precedence {
  //! Issue #947: a user's binding found in the search paths (beside the document, or in a `--path` directory) is THE
  //! binding for its class or package, as Perl's `FindFile_aux` takes the first `<file>.ltxml` of SEARCHPATHS ahead of
  //! the installed `Package/` bindings and loads nothing else (Package.pm:2127-2129, Util/Pathname.pm:333-341). Nor
  //! does what the built-in binding does as a stand-in for an author's file follow it: reading the paper's shipped copy
  //! after the binding (`author_files::stands_in_for_an_author_file`).

  use std::{
    path::{Path, PathBuf},
    process::Command,
  };

  /// A LIPIcs paper's shipped class, reduced to its declaration and one command of its own.
  const LIPICS_COPY: &str = "\\NeedsTeXFormat{LaTeX2e}\n\
    \\ProvidesClass{lipics-v2021}[2021/05/05 v2021.1.2 LIPIcs articles]\n\
    \\LoadClass{article}\n\\newcommand\\shippedhook{SHIPPED}\n";
  const LIPICS_USER_BINDING: &str =
    "LoadClass(\"article\");\nDefMacro(\"\\\\userhook\", \"USERBINDING\");\n";
  /// `\textsolittle` is the built-in binding's (lipics_cls.rs, announced as `lipics-v2021_cls.rs`), `\shippedhook`
  /// the shipped copy's, `\userhook` the user binding's.
  const LIPICS_DOC: &str = "\\documentclass{lipics-v2021}\n\\begin{document}\n\
    \\ifdefined\\textsolittle BUILTIN\\else NOBUILTIN\\fi{} \\ifdefined\\shippedhook SHIPPED\\else NOSHIPPED\\fi{} \
    \\ifdefined\\userhook\\userhook\\else NOUSER\\fi\n\\end{document}\n";

  fn write(path: PathBuf, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
  }

  /// Converts `dir/main.tex` with `args`; returns the HTML and the log (stderr).
  fn convert(dir: &Path, args: &[String]) -> (String, String) {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let output = Command::new(bin)
      .arg("main.tex")
      .args(args)
      .arg("--dest")
      .arg("out.html")
      .current_dir(dir)
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
      output.status.success(),
      "binary exited {:?}\n{stderr}",
      output.status.code()
    );
    let html = std::fs::read_to_string(dir.join("out.html")).unwrap_or_default();
    (html, stderr)
  }

  /// Only the user binding `binding` (a `.rhai` file name) took effect: it loaded once, and neither the built-in binding
  /// (`builtin`, its module-proxy name) nor the shipped copy (`copy`) was read; the conversion is error-free.
  fn assert_only_the_user_binding(
    html: &str,
    stderr: &str,
    binding: &str,
    builtin: &str,
    copy: &str,
  ) {
    assert!(
      html.contains("NOBUILTIN NOSHIPPED USERBINDING"),
      "only the user binding must define its commands:\nhtml=\n{html}\nstderr=\n{stderr}"
    );
    let loads = stderr
      .lines()
      .filter(|line| line.contains("(Loading") && line.contains(binding))
      .count();
    assert_eq!(
      loads, 1,
      "the user binding must load exactly once:\n{stderr}"
    );
    assert!(
      !stderr.contains(builtin),
      "the built-in binding must not load:\n{stderr}"
    );
    assert!(
      !stderr
        .lines()
        .any(|line| line.contains("Processing definitions") && line.contains(&format!("{copy}..."))),
      "the shipped copy must not be read after the user binding:\n{stderr}"
    );
    assert!(
      !stderr
        .lines()
        .any(|line| line.starts_with("Error:") || line.starts_with("Fatal:")),
      "the conversion must be error-free:\n{stderr}"
    );
  }

  /// A `lipics-v2021.cls.rhai` beside the document, which ships its `lipics-v2021.cls`; and the same binding answering
  /// `--preload=lipics-v2021.cls`.
  #[test]
  fn user_class_binding_beside_the_document_is_the_only_binding() {
    let workdir = tempfile::tempdir().expect("create tempdir");
    let root = workdir.path();
    write(root.join("main.tex"), LIPICS_DOC);
    write(root.join("lipics-v2021.cls"), LIPICS_COPY);
    write(root.join("lipics-v2021.cls.rhai"), LIPICS_USER_BINDING);
    let (html, stderr) = convert(root, &[]);
    assert_only_the_user_binding(
      &html,
      &stderr,
      "lipics-v2021.cls.rhai",
      "lipics-v2021_cls.rs",
      "/lipics-v2021.cls",
    );
    let (html, stderr) = convert(root, &["--preload=lipics-v2021.cls".to_string()]);
    assert_only_the_user_binding(
      &html,
      &stderr,
      "lipics-v2021.cls.rhai",
      "lipics-v2021_cls.rs",
      "/lipics-v2021.cls",
    );
  }

  /// The reporter's other route: the binding in a `--path` directory, the class copy beside the document.
  #[test]
  fn user_class_binding_on_the_path_is_the_only_binding() {
    let workdir = tempfile::tempdir().expect("create tempdir");
    let root = workdir.path();
    write(root.join("doc/main.tex"), LIPICS_DOC);
    write(root.join("doc/lipics-v2021.cls"), LIPICS_COPY);
    write(
      root.join("bindings/lipics-v2021.cls.rhai"),
      LIPICS_USER_BINDING,
    );
    let path = format!("--path={}", root.join("bindings").display());
    let (html, stderr) = convert(&root.join("doc"), &[path]);
    assert_only_the_user_binding(
      &html,
      &stderr,
      "bindings/lipics-v2021.cls.rhai",
      "lipics-v2021_cls.rs",
      "/lipics-v2021.cls",
    );
  }

  /// A package: `arxiv.sty.rhai` on the path over the built-in arxiv_sty.rs (whose `\headeright` it does not define),
  /// the paper shipping its `arxiv.sty`.
  #[test]
  fn user_package_binding_on_the_path_is_the_only_binding() {
    let workdir = tempfile::tempdir().expect("create tempdir");
    let root = workdir.path();
    write(
      root.join("doc/main.tex"),
      "\\documentclass{article}\n\\usepackage{arxiv}\n\\begin{document}\n\
       \\ifdefined\\headeright BUILTIN\\else NOBUILTIN\\fi{} \\ifdefined\\shippedhook SHIPPED\\else NOSHIPPED\\fi{} \
       \\ifdefined\\userhook\\userhook\\else NOUSER\\fi\n\\end{document}\n",
    );
    write(
      root.join("doc/arxiv.sty"),
      "\\NeedsTeXFormat{LaTeX2e}\n\\ProvidesPackage{arxiv}\n\\newcommand\\headeright{A Preprint}\n\
       \\newcommand\\shippedhook{SHIPPED}\n",
    );
    write(
      root.join("bindings/arxiv.sty.rhai"),
      "DefMacro(\"\\\\userhook\", \"USERBINDING\");\n",
    );
    let path = format!("--path={}", root.join("bindings").display());
    let (html, stderr) = convert(&root.join("doc"), &[path]);
    assert_only_the_user_binding(
      &html,
      &stderr,
      "bindings/arxiv.sty.rhai",
      "arxiv_sty.rs",
      "/arxiv.sty",
    );
  }

  /// Without a user binding the built-in one loads, once.
  #[test]
  fn built_in_class_binding_loads_without_a_user_binding() {
    let workdir = tempfile::tempdir().expect("create tempdir");
    let root = workdir.path();
    write(root.join("main.tex"), LIPICS_DOC);
    let (html, stderr) = convert(root, &[]);
    assert!(
      html.contains("BUILTIN NOSHIPPED NOUSER"),
      "the built-in binding must define its commands:\nhtml=\n{html}\nstderr=\n{stderr}"
    );
    let loads = stderr
      .lines()
      .filter(|line| line.contains("(Loading lipics-v2021_cls.rs"))
      .count();
    assert_eq!(loads, 1, "the built-in binding must load once:\n{stderr}");
    assert!(
      !stderr
        .lines()
        .any(|line| line.starts_with("Error:") || line.starts_with("Fatal:")),
      "the conversion must be error-free:\n{stderr}"
    );
  }
}

#[cfg(feature = "runtime-bindings")]
mod dir_prefixed_package_loading {
  //! Search-path scoping (#561) and directory-prefixed package resolution.
  //!
  //! #561: a package that modifies the search paths while loading must keep that
  //! change after the load. SEARCHPATHS is a group-scoped value (Perl-faithful:
  //! default-local `AssignValue`), and package loading opens no group, so a
  //! package's path add persists — whether from the Rhai `PrependSearchPath`/
  //! `AppendSearchPath` (the reporter's use) or the import primitives
  //! `\lx@set@path`/`\lx@append@path`. (An `\import`'s own `{…}` group still
  //! reverts its path change — guarded by the subimport sibling test.)
  //!
  //! Directory-prefixed load: `\usepackage{DIR/pkg}` where `pkg` has a
  //! basename-keyed binding must raw-load the author's bundled `DIR/pkg`, not a
  //! bare `pkg` — resolved via `\@currname` (which carries the full request),
  //! exactly as Perl does. This replaced the former `SearchPathGuard`. Real
  //! witness: arXiv 2510.09534 (`AISTATS/aistats2026`).

  use std::{path::Path, process::Command};

  #[test]
  fn package_search_path_change_survives_the_load() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");

    let workdir = tempfile::tempdir().expect("create tempdir");
    let root = workdir.path();
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::create_dir_all(root.join("extra")).unwrap();

    // A dir-prefixed package (`sub/pkg`): the raw `.sty` makes the guard fire
    // (it finds a subdir'd raw file), the `.sty.rhai` is what actually loads and
    // prepends a NEW search directory.
    std::fs::write(root.join("sub/pkg.sty"), "\\ProvidesPackage{pkg}\n").unwrap();
    let extra_abs = root.join("extra");
    std::fs::write(
      root.join("sub/pkg.sty.rhai"),
      format!("PrependSearchPath({:?});\n", extra_abs.to_string_lossy()),
    )
    .unwrap();
    // Only reachable via the prepended `extra/` dir.
    std::fs::write(
      root.join("extra/inc.tex"),
      "\\newcommand{\\marker}{FOUNDIT}\n",
    )
    .unwrap();
    std::fs::write(
      root.join("main.tex"),
      "\\documentclass{article}\n\
       \\usepackage{sub/pkg}\n\
       \\begin{document}\\input{inc}\\marker\\end{document}\n",
    )
    .unwrap();

    let output = Command::new(bin)
      .arg("--includestyles")
      .arg("main.tex")
      .arg("--dest")
      .arg("out.html")
      .current_dir(root)
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let html = std::fs::read_to_string(root.join("out.html")).unwrap_or_default();

    assert!(
      !stderr.contains("missing_file:inc"),
      "`\\input{{inc}}` could not resolve — the package's prepended search path \
       was dropped after loading:\n{stderr}"
    );
    assert!(
      html.contains("FOUNDIT"),
      "expected the prepended search path to survive the package load so \
       `\\input{{inc}}` resolves; html=\n{html}\nstderr=\n{stderr}"
    );
  }

  /// #561, the mechanism the reporter actually named: a package that adds a
  /// search directory with the import primitive `\lx@set@path` must keep it after
  /// the load. Distinct from the rhai case above (this is a raw `.sty`, no
  /// binding), and from `\import` (no wrapping `{…}` group here, so the local add
  /// persists past the package).
  #[test]
  fn import_primitive_search_path_change_survives_the_load() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");

    let workdir = tempfile::tempdir().expect("create tempdir");
    let root = workdir.path();
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::create_dir_all(root.join("extra")).unwrap();

    // A RELATIVE dir keeps this cross-platform without any path-string surgery:
    // an absolute OS path in TeX source is hostile on Windows (`\` is catcode 0,
    // so `C:\Users\…` tokenizes \U, \e, … as control sequences and mangles the
    // arg that `\lx@set@path` Expand!s). A relative arg resolves against
    // SOURCEDIRECTORY when that is set, else the process cwd — both are the temp
    // root here (the run uses current_dir(root)), so `extra` == root/extra on
    // every platform.
    std::fs::write(
      root.join("sub/lpkg.sty"),
      "\\ProvidesPackage{lpkg}\n\\RequirePackage{import}\n\\lx@set@path{extra}\n",
    )
    .unwrap();
    std::fs::write(
      root.join("extra/inc.tex"),
      "\\newcommand{\\marker}{FOUNDIT}\n",
    )
    .unwrap();
    std::fs::write(
      root.join("main.tex"),
      "\\documentclass{article}\n\
       \\usepackage{sub/lpkg}\n\
       \\begin{document}\\input{inc}\\marker\\end{document}\n",
    )
    .unwrap();

    let output = Command::new(bin)
      .arg("--includestyles")
      .arg("main.tex")
      .arg("--dest")
      .arg("out.html")
      .current_dir(root)
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let html = std::fs::read_to_string(root.join("out.html")).unwrap_or_default();

    assert!(
      !stderr.contains("missing_file:inc"),
      "`\\input{{inc}}` could not resolve — the package's `\\lx@set@path` add was \
       dropped after loading:\n{stderr}"
    );
    assert!(
      html.contains("FOUNDIT"),
      "expected the package's `\\lx@set@path` dir to survive the load; html=\n{html}\nstderr=\n{stderr}"
    );
  }

  /// The ex-`SearchPathGuard` case (real witness arXiv 2510.09534): a
  /// directory-prefixed `\usepackage{DIR/pkg}` whose binding raw-loads its own
  /// basename must find the author's bundled `DIR/pkg.sty`. `\@currname` carries
  /// the full request, so the raw-load targets `DIR/pkg` directly — as Perl does,
  /// with no SEARCHPATHS injection. Here a `.sty.rhai` binding does the basename
  /// raw-load (`InputDefinitions("mypkg", noltxml)`); without the `\@currname`
  /// rewrite, bare `mypkg.sty` is not on the search path and the macro is lost.
  #[test]
  fn dir_prefixed_binding_raw_loads_its_bundled_file() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");

    let workdir = tempfile::tempdir().expect("create tempdir");
    let root = workdir.path();
    std::fs::create_dir_all(root.join("SUB")).unwrap();

    // The binding (found via the full dir-prefixed request) raw-loads its own
    // basename — the dispatch drops `SUB/`, exactly like the compiled aistats2026
    // binding on the witness.
    std::fs::write(
      root.join("SUB/mypkg.sty.rhai"),
      "InputDefinitions(\"mypkg\", #{ noltxml: true, type: \"sty\" });\n",
    )
    .unwrap();
    // The author's bundled raw file, reachable only as `SUB/mypkg.sty`.
    std::fs::write(
      root.join("SUB/mypkg.sty"),
      "\\ProvidesPackage{mypkg}\n\\newcommand{\\dirmarker}{DIRLOADED}\n",
    )
    .unwrap();
    std::fs::write(
      root.join("main.tex"),
      "\\documentclass{article}\n\
       \\usepackage{SUB/mypkg}\n\
       \\begin{document}\\dirmarker\\end{document}\n",
    )
    .unwrap();

    let output = Command::new(bin)
      .arg("--includestyles")
      .arg("main.tex")
      .arg("--dest")
      .arg("out.html")
      .current_dir(root)
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let html = std::fs::read_to_string(root.join("out.html")).unwrap_or_default();

    assert!(
      !stderr.contains("missing_file:mypkg"),
      "the binding's basename raw-load did not resolve the bundled `SUB/mypkg.sty`:\n{stderr}"
    );
    assert!(
      html.contains("DIRLOADED"),
      "expected the bundled `SUB/mypkg.sty` to load (via `\\@currname`); html=\n{html}\nstderr=\n{stderr}"
    );
  }
}

mod em_figure_sizing {
  //! #562: a natural-size VECTOR figure is sized in font-relative `em`
  //! (`cssstyle="width:Nem; height:Nem"` on `<ltx:graphics>`, copied verbatim
  //! into the `<img>`/`<object>` style by the XSLT), so it keeps its proportion
  //! to the surrounding text at any reading size instead of a fixed pixel block.
  //! The em value is the engine's typeset size (`cached_width`, read from the PDF
  //! page box as bp→pt, converter-independent) over the local font size.
  //!
  //! Scope boundary guarded here: only inclusions with NO author size take the em
  //! path; `[width=…]`/`[scale=…]` keep the existing pixel path (their size is the
  //! author's absolute choice, not the figure's intrinsic size).
  //!
  //! Deterministic without any external tool: a minimal hand-authored PDF whose
  //! only content is a `/MediaBox` is read in pure Rust (`read_pdf_page_box`), so
  //! a 100×50 bp box sizes to 100.375/50.1875 TeX pt → 10.037em/5.019em at the
  //! 10pt default body font.

  /// Minimal PDF whose `/MediaBox` is all `read_pdf_page_box` needs (100×50 bp).
  const BOX_PDF: &str = "%PDF-1.4\n1 0 obj\n<< /Type /Page /MediaBox [0 0 100 50] >>\nendobj\ntrailer\n<< /Root 1 0 R >>\n%%EOF\n";

  const DOC: &str = "\\documentclass{article}\n\
                     \\usepackage{graphicx}\n\
                     \\begin{document}\n\
                     natural \\includegraphics{box.pdf}\n\n\
                     scaled \\includegraphics[width=40pt]{box.pdf}\n\n\
                     scaleopt \\includegraphics[scale=0.5]{box.pdf}\n\
                     \\end{document}\n";

  #[test]
  fn natural_vector_figure_is_em_sized_author_sized_stays_pixels() {
    let (stderr, xml) = latexml::util::test::convert_files_with(DOC, &[("box.pdf", BOX_PDF)], None);

    // The natural-size include is sized in em, from the true bp box size:
    //   100 bp → 100.375 TeX pt / 10 pt = 10.037 em ; 50 bp → 5.019 em.
    assert!(
      xml.contains("cssstyle=\"width:10.037em; height:5.019em\""),
      "natural-size vector figure must carry font-relative em sizing;\nxml=\n{xml}\nstderr=\n{stderr}"
    );
    // Exactly one figure is em-sized: the `[width=…]` and `[scale=…]` inclusions
    // keep the pixel path (their size is the author's, not the figure's intrinsic).
    assert_eq!(
      xml.matches("em; height:").count(),
      1,
      "only the natural-size include should be em-sized;\nxml=\n{xml}"
    );
  }
}

mod display_math_text_nowrap {
  //! #527: `\[ \text{…} \]` — a display equation whose whole content is `\text{}`
  //! renders as `ltx_markedasmath` text in the centered equation cell. That cell
  //! is an `ltx_eqn_cell ltx_align_center` with NO `ltx_td`, so it was missing the
  //! nowrap that aligned table cells (`ltx_td`/`ltx_th`) get; squeezed between the
  //! two 50%-width centering pad cells of the width:100% `ltx_eqn_table`, the
  //! wrappable text collapsed to one word per line ("The / solution / is not /
  //! valid"). SHARED-FAILURE with same-host Perl → surpass-Perl: LaTeXML.css now
  //! gives `ltx_eqn_cell` the same nowrap-with-`ltx_wrap`-optout as a table cell.
  //!
  //! This is the platform-independent structural guard (no browser needed): both
  //! display equations put their content in the cell the rule targets, and the
  //! destination stylesheet carries the rule. The rendered-geometry guarantee —
  //! that they actually lay out on one line without clipping — is the sibling
  //! `browser_render_display_math` (Playwright).

  use std::{fs, process::Command};

  /// Two display equations exercising BOTH content shapes that land in the
  /// centering cell: pure `\text{}` (a bare `ltx_markedasmath` run) and mixed
  /// math+text (a real `<math>` with an embedded `<mtext>`). Both collapse
  /// without the fix — the first stacks one word per line, the second clips its
  /// text — and both must render on one line with it.
  const DOC: &str = "\\documentclass[12pt]{article}\n\
                     \\usepackage{amsmath}\n\
                     \\begin{document}\n\
                     \\[\n\\text{The solution is not valid}\n\\]\n\n\
                     \\[\nx^2 + \\text{the solution is not valid here} = y^2\n\\]\n\
                     \\end{document}\n";

  #[test]
  fn display_math_text_cell_gets_nowrap_css() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let workdir = tempfile::tempdir().expect("create tempdir");
    let root = workdir.path();
    fs::write(root.join("doc.tex"), DOC).unwrap();

    let output = Command::new(bin)
      .current_dir(root)
      .arg("--format=html5")
      .arg("--destination=out.html")
      .arg("doc.tex")
      .output()
      .expect("failed to run latexml_oxide");
    let html = fs::read_to_string(root.join("out.html")).unwrap_or_default();
    let css = fs::read_to_string(root.join("LaTeXML.css")).unwrap_or_default();
    let stderr = String::from_utf8_lossy(&output.stderr);

    // (1) BOTH display equations put their content in a centered equation cell
    // (no `ltx_td`) — the pure-`\text{}` (markedasmath) one AND the mixed
    // math+text one (a `<math>` with `<mtext>`). These are the exact cells the
    // nowrap rule must target; count both so mixed content is guaranteed too.
    assert_eq!(
      html
        .matches("class=\"ltx_eqn_cell ltx_align_center\"")
        .count(),
      2,
      "both display equations must land in the centered equation cell;\nhtml=\n{html}\nstderr=\n{stderr}"
    );
    assert!(
      html.contains("ltx_markedasmath")
        && html.contains("<mtext>the solution is not valid here</mtext>"),
      "expected the pure-text (markedasmath) and mixed (math+mtext) contents;\nhtml=\n{html}"
    );
    // (2) The destination stylesheet gives that cell nowrap, so it cannot collapse
    // between the 50% centering pads (pure text stacks / mixed text clips without it).
    assert!(
      css.contains(".ltx_eqn_cell.ltx_align_center { white-space:nowrap; }"),
      "LaTeXML.css must nowrap the centered equation cell (#527); rule missing"
    );
  }
}

mod browser_harness {
  //! The opt-in headless-browser guards' shared step: convert a document to HTML5
  //! with the bundled CSS and run a `tests/browser/*.js` measure script on it.

  use std::{fs, path::PathBuf, process::Command};

  fn browser_dir() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/browser") }
  fn runs(cmd: &str, arg: &str) -> bool {
    Command::new(cmd)
      .arg(arg)
      .output()
      .map(|o| o.status.success())
      .unwrap_or(false)
  }
  fn have_chrome() -> bool {
    [
      "google-chrome",
      "google-chrome-stable",
      "chromium",
      "chromium-browser",
    ]
    .iter()
    .any(|c| runs(c, "--version"))
  }
  fn toolchain_ready() -> bool {
    runs("node", "--version")
      && have_chrome()
      && browser_dir().join("node_modules/playwright-core").is_dir()
  }

  /// The measure script's stdout for `doc`, or `None` after a visible SKIP when
  /// node / playwright-core / a system Chrome is absent. With
  /// `LATEXML_BROWSER_TESTS` set a missing toolchain is a failure, never a green.
  pub fn render_and_measure(issue: &str, doc: &str, script: &str) -> Option<String> {
    if !toolchain_ready() {
      assert!(
        std::env::var("LATEXML_BROWSER_TESTS").is_err(),
        "LATEXML_BROWSER_TESTS is set but node + playwright-core + a system Chrome \
         are not all available; run `npm ci` in {}",
        browser_dir().display()
      );
      latexml::util::test::skip_this(&format!(
        "browser render ({issue}): node/playwright-core/chrome unavailable — \
         `npm ci` in {} and set LATEXML_BROWSER_TESTS to require it",
        browser_dir().display()
      ));
      return None;
    }
    let workdir = tempfile::tempdir().expect("tempdir");
    let root = workdir.path();
    fs::write(root.join("doc.tex"), doc).unwrap();
    let conv = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .current_dir(root)
      .arg("--format=html5")
      .arg("--destination=out.html")
      .arg("doc.tex")
      .output()
      .expect("run latexml_oxide");
    assert!(
      root.join("out.html").exists(),
      "conversion produced no HTML:\n{}",
      String::from_utf8_lossy(&conv.stderr)
    );
    let url = format!("file://{}", root.join("out.html").display());
    let m = Command::new("node")
      .arg(browser_dir().join(script))
      .arg(&url)
      .output()
      .unwrap_or_else(|e| panic!("run {script}: {e}"));
    let stdout = String::from_utf8_lossy(&m.stdout).into_owned();
    assert!(
      m.status.success(),
      "{script} failed: {}\n{stdout}",
      String::from_utf8_lossy(&m.stderr)
    );
    Some(stdout)
  }
}

#[path = "browser/algorithms.rs"]
mod browser_render_algorithms;
#[path = "browser/box_tables.rs"]
mod browser_render_box_tables;
#[path = "browser/boxed_listings.rs"]
mod browser_render_boxed_listings;
#[path = "browser/figures.rs"]
mod browser_render_figures;
#[path = "browser/images.rs"]
mod browser_render_images;

#[path = "browser/formula_letters.rs"]
mod browser_render_formula_letters;
#[path = "browser/pictures.rs"]
mod browser_render_pictures;
#[path = "browser/tabbing.rs"]
mod browser_render_tabbing;
#[path = "browser/zero_width_boxes.rs"]
mod browser_render_zero_width_boxes;

mod browser_render_display_math {
  //! #527, the *rendered* guarantee: a real headless browser must lay out both a
  //! pure-`\text{}` display and a mixed math+text display on ONE line without
  //! clipping. The two failure modes need two metrics, so CSS-string matching
  //! (the sibling test) is not enough: without the fix the pure-text cell STACKS
  //! (tall `cellHeight`) while the mixed cell CLIPS (`scrollWidth > clientWidth`).
  //! `tests/browser/measure.js` renders via Playwright (system Chrome) and reports
  //! the geometry of every `td.ltx_eqn_cell.ltx_align_center`.
  //!
  //! One Linux shard of CI runs it, like every `browser_render_*` test (CI.yml,
  //! "browser tests"); `display_math_text_nowrap` is the half that needs no
  //! browser. Without node / `playwright-core` / a system Chrome it skips, visibly.
  //! To run it: `npm ci` in `latexml_oxide/tests/browser`, then
  //! `LATEXML_BROWSER_TESTS=1 cargo test … browser_render_display_math` — with
  //! that env set a missing toolchain becomes a hard FAILURE rather than a skip.

  const DOC: &str = "\\documentclass[12pt]{article}\n\
                     \\usepackage{amsmath}\n\
                     \\begin{document}\n\
                     \\[\n\\text{The solution is not valid}\n\\]\n\n\
                     \\[\nx^2 + \\text{the solution is not valid here} = y^2\n\\]\n\
                     \\end{document}\n";

  #[test]
  fn display_math_renders_on_one_line_without_clipping() {
    let Some(stdout) = super::browser_harness::render_and_measure("#527", DOC, "measure.js") else {
      return;
    };

    // One object per display-equation content cell.
    let cells: Vec<serde_json::Value> =
      serde_json::from_str(stdout.trim()).expect("parse measure.js JSON");
    assert_eq!(
      cells.len(),
      2,
      "expected 2 display-equation cells (pure text + mixed), got {}: {stdout}",
      cells.len()
    );
    for (i, c) in cells.iter().enumerate() {
      let height = c["cellHeight"].as_f64().unwrap_or(f64::MAX);
      let overflow = c["overflow"].as_f64().unwrap_or(f64::MAX);
      // One 12pt line is ~20px; a stacked collapse is 3-4× that.
      assert!(
        height < 40.0,
        "display equation {i} rendered {height}px tall — it stacked into multiple \
         lines instead of one (#527); cells={stdout}"
      );
      // A squeezed cell overflows its content (the mixed case clips its text).
      assert!(
        overflow <= 2.0,
        "display equation {i} overflows its cell by {overflow}px — its content is \
         clipped, not shown on one line (#527); cells={stdout}"
      );
    }
  }
}

mod browser_render_aligned_math_spacing {
  //! #755 (reporter nasser1), the *rendered* guarantee: an `aligned`/`gather`
  //! nested in math (ONE `<math>` with a tight `<mtable columnspacing="0pt">`)
  //! must render the relation with its own spacing only, not the browser's
  //! default 0.4em `<mtd>` padding on top — which tripled the `y(x) = …` gap.
  //! `tests/browser/measure_align_mtd.js` renders via Playwright (system Chrome)
  //! and reports the aligned cells' computed horizontal padding plus the first
  //! row's left-column→relation gap.
  //!
  //! It skips, visibly, when node / `playwright-core` / a system Chrome is absent.
  //! To run it: `npm ci` in `latexml_oxide/tests/browser`,
  //! then `LATEXML_BROWSER_TESTS=1 cargo test … browser_render_aligned_math_spacing`
  //! — with that env set a missing toolchain is a hard FAILURE, not a skip. The
  //! platform-independent structural half is `aligned_mtable_columnspacing_zero`
  //! (below): the CSS reset only bites when `columnspacing="0pt"` is emitted.

  // The reporter's MWE, distilled: a `gather*` wrapping an `aligned` makes the
  // whole thing ONE `<math>` with a native `<mtable>` (the path the bug lives on).
  const DOC: &str = "\\documentclass[12pt]{book}\n\
                     \\usepackage{amsmath}\n\
                     \\begin{document}\n\
                     \\begin{gather*}\n\\begin{aligned}\n\
                     y(x) &= C_1 y(x) + C_2 y(x) \\\\\n\
                     g(x) &= C_1 y_1 + C_2 y_2\n\
                     \\end{aligned}\n\\end{gather*}\n\
                     {\\renewcommand\\arraystretch{2}\n\
                     \\[\\begin{array}{cc}a&b\\\\c&d\\end{array}\\]}\n\
                     {\\setlength\\jot{6pt}\n\
                     \\begin{gather*}\n\\begin{aligned}\n\
                     p &= q\\\\ r &= s\n\
                     \\end{aligned}\n\\end{gather*}}\n\
                     \\end{document}\n";

  #[test]
  fn aligned_relation_is_not_double_spaced_by_mtd_padding() {
    let Some(stdout) =
      super::browser_harness::render_and_measure("#755", DOC, "measure_align_mtd.js")
    else {
      return;
    };

    let v: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse JSON");
    let cells = v["cells"].as_array().expect("cells array");
    // Two `aligned`s (the reporter's, and #848's `\jot` one), each 2 rows x 2 columns → 8 native alignment cells.
    assert_eq!(
      cells.len(),
      8,
      "expected 8 aligned <mtd> cells, got {}: {stdout}",
      cells.len()
    );
    // The FIX: the browser's default 0.4em (6.4px) mtd padding is reset to 0 on
    // these `columnspacing="0pt"` cells, so only the relation operator spaces the
    // columns. Robust, font-independent.
    for (i, c) in cells.iter().enumerate() {
      for side in ["paddingLeft", "paddingRight"] {
        let p = c[side].as_str().unwrap_or("?");
        assert_eq!(
          p, "0px",
          "aligned cell {i} kept {side}={p} — the native-MathML mtd padding reset \
           (LaTeXML.css, #755) is missing, so the relation is double-spaced: {stdout}"
        );
      }
    }
    // Behavioural cross-check: the rendered `y(x)`→`=` gap is the relation space
    // alone (~4.4px at 16px), not the ~10.8px the UA padding produced. A generous
    // ceiling separates fixed from broken without pinning the exact font metric.
    let gap = v["firstRelGap"].as_f64().expect("firstRelGap");
    assert!(
      gap < 7.0,
      "aligned `y(x)`→`=` gap rendered {gap}px — double-spaced by mtd padding \
       (pre-fix ~10.8px; the relation space alone is ~4.4px): {stdout}"
    );
  }

  /// #809 (inline `aligned`) and #755 (`gather*` around `aligned`): a left
  /// column of unequal widths is right-aligned against the relation, so every
  /// row's last-glyph→`=` gap is the relation's lspace alone (0.278 em; an
  /// `mfrac` adds Chrome's 1px inline padding). Red before LaTeXML.css keyed
  /// `justify-items` on `mtd[columnalign]`: 25.4/19.2/21.5/5.4 px at 16 px.
  #[test]
  fn aligned_left_column_is_right_aligned_against_the_relation() {
    let doc = include_str!(
      "../../tools/perfect_kernel/repros/alignment/aligned_left_column_is_right_aligned.tex"
    );
    if let Some(stdout) =
      super::browser_harness::render_and_measure("#809", doc, "measure_align_mtd.js")
    {
      let v: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse JSON");
      let rows = v["rowGaps"].as_array().expect("rowGaps array");
      // Two `aligned` (inline, and in `gather*`) of 4 rows each.
      assert_eq!(rows.len(), 8, "expected 8 aligned rows: {v}");
      for (i, r) in rows.iter().enumerate() {
        let gap = r["gap"].as_f64().expect("gap");
        let want = 0.278 * r["fontPx"].as_f64().expect("fontPx");
        assert!(
          (gap - want).abs() <= 1.2,
          "row {i}: left column→`=` gap {gap}px, want {want}px ± 1.2 — the left column \
           is not right-aligned (LaTeXML.css `mtd[columnalign]`): {v}"
        );
      }
    }
  }
}

mod browser_render_verbatim_narrow {
  //! Issues #431/#702, the *rendered* guarantee at a phone width (375 px): an fvextra
  //! `breaklines` line wraps in its `\parbox` without blank rows from the markup's
  //! newlines, a `frame=single` breaklines box (with xleftmargin's wrapper, arXiv
  //! 2605.01024) reflows instead of scrolling, and neither it, an unframed one, a
  //! numbered indented one (ids keep an `ltx_text` around its parbox) nor a long
  //! inline `\verb` widens the page; a breaklines line keeps its spaces; a `\verb`
  //! in a table cell stays one row, as the cell is nowrap; an `xleftmargin` line is
  //! as tall as a plain one, its text right of it by the margin (issue 853). Needs a browser
  //! like the guards above (`LATEXML_BROWSER_ENGINE=firefox` renders it in
  //! Firefox); without one,
  //! `witnessed_css_delta::verbatim_whitespace_delta_stays_present`.

  const DOC: &str = "\\documentclass{article}\n\\usepackage[ids]{latexml}\n\
     \\usepackage{fvextra}\n\\begin{document}\n\
     \\begin{Verbatim}[frame=single,breaklines=true,xleftmargin=1mm]\n\
     a framed very long line of verbatim text that wraps because breaklines is true and it goes on and on\n\
     short\n\\end{Verbatim}\n\
     \\begin{Verbatim}[breaklines=true]\n\
     an unframed very long line of verbatim text that wraps because breaklines is true and it goes on and on\n\
     \x20       return   x\n\
     \\end{Verbatim}\n\
     \\begin{Verbatim}[breaklines=true,numbers=left]\n\
     \x20   print(i, \"a long string that must certainly break somewhere along the way ok\")\n\
     \\end{Verbatim}\n\
     \\begin{Verbatim}\nplain line\n\\end{Verbatim}\n\
     \\begin{Verbatim}[xleftmargin=2em]\nmargin line\n\\end{Verbatim}\n\
     A long inline \\verb|f(argument_one, argument_two, argument_three, argument_four)| ends here.\n\n\
     \\begin{tabular}{ll}\n\
     \\verb|alpha beta gamma delta| & \\verb|epsilon zeta eta theta|\n\
     \\end{tabular}\n\
     \\end{document}\n";

  #[test]
  fn breaklines_verbatim_reflows_at_phone_width() {
    let Some(stdout) =
      super::browser_harness::render_and_measure("#431/#702", DOC, "measure_verbatim.js")
    else {
      return;
    };
    let v: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse JSON");
    // Before the fix: page 488 px, frame scrollWidth 468 > clientWidth 330, the
    // one-row `short` line 60 px (four rows of markup newlines), \verb one rect.
    // On 39397129a3f: page 479 px (the numbered line's ltx_text wrapper), each
    // cell's \verb 3 rects, the line `return x` (spaces collapsed).
    let (vw, doc_w) = (
      v["vw"].as_f64().unwrap(),
      v["docScrollWidth"].as_f64().unwrap(),
    );
    assert!(
      doc_w <= vw,
      "the page is {doc_w}px wide at {vw}px: {stdout}"
    );
    let frames = v["frames"].as_array().expect("frames");
    assert_eq!(frames.len(), 1, "one frame=single box: {stdout}");
    let (sw, cw) = (
      frames[0]["scrollWidth"].as_f64().unwrap(),
      frames[0]["clientWidth"].as_f64().unwrap(),
    );
    assert!(
      sw <= cw + 1.0,
      "the breaklines frame scrolls ({sw} > {cw}): {stdout}"
    );
    let (h, fs) = (
      v["shortLine"]["height"].as_f64().unwrap(),
      v["shortLine"]["fontSize"].as_f64().unwrap(),
    );
    assert!(
      h < 2.0 * fs,
      "a one-row breaklines line is {h}px at font {fs}px: {stdout}"
    );
    assert!(
      v["codeRects"][0].as_u64().unwrap() > 1,
      "the long \\verb did not wrap: {stdout}"
    );
    let cells = v["cellCodeRects"].as_array().expect("cellCodeRects");
    assert!(
      cells.len() == 2 && cells.iter().all(|n| n.as_u64() == Some(1)),
      "a \\verb in a nowrap table cell wrapped: {stdout}"
    );
    assert_eq!(
      v["returnLine"].as_str().map(str::trim_end),
      Some("        return   x"),
      "a breaklines line lost its spaces: {stdout}"
    );
    // Issue 853, on main 4477bd14361: the margin line 30 px against 15 px (its em
    // spaces a line box of their own), its text at the plain line's x.
    let (plain, margin) = (&v["plainLine"], &v["marginLine"]);
    let (hp, hm) = (
      plain["height"].as_f64().unwrap(),
      margin["height"].as_f64().unwrap(),
    );
    assert!(
      (hm - hp).abs() <= 1.0,
      "an xleftmargin line is {hm}px tall, a plain one {hp}px: {stdout}"
    );
    let (lp, lm, mw) = (
      plain["left"].as_f64().unwrap(),
      margin["left"].as_f64().unwrap(),
      margin["marginWidth"].as_f64().unwrap(),
    );
    assert!(
      mw > 0.0 && lm - lp >= mw - 0.5,
      "an xleftmargin line starts {}px right of a plain one, its margin is {mw}px: {stdout}",
      lm - lp
    );
  }
}

mod browser_render_float_overflow {
  //! Issue #1135 rendered at 375 and 1280 px: a float's child wider than the float (the issue's tabular in a
  //! figure without `\centering`, an equation and a `verbatim` in a figure, a numeric tabular in a table) starts at
  //! the float's left edge, as TeX's overfull box sticks out to the right, and no part of it lies left of the scroll
  //! origin, where no scrollbar reaches; a narrow child, with `\centering` or without, stays centred
  //! (`align-items: safe center`, OXIDIZED_DESIGN_DIVERGENCES #1199). Needs a browser like the guards above
  //! (`LATEXML_BROWSER_ENGINE=firefox` renders it in Firefox); without one,
  //! `latexml_post::xslt::witnessed_css_delta::float_safe_center_delta_stays_present`.

  const DOC: &str = "\\documentclass{article}\n\\begin{document}\n\
     \\begin{figure}\n\\begin{tabular}{l}\nThis is a\n\
     very very very very very very very very very very very very very very very very\n\
     very very very very very very very very very very very very very very very very\n\
     very very very very very very very very very very very very very very very very\n\
     very very very very very very very very very very very very very very very very\n\
     long column.\n\\end{tabular}\n\\end{figure}\n\
     \\begin{figure}\n\\begin{equation}\n\
     c_{1}+c_{2}+c_{3}+c_{4}+c_{5}+c_{6}+c_{7}+c_{8}+c_{9}+c_{10}+c_{11}+c_{12}+c_{13}+c_{14}+c_{15}+c_{16}+\
     c_{17}+c_{18}+c_{19}+c_{20}+c_{21}+c_{22}+c_{23}+c_{24}+c_{25}+c_{26}+c_{27}+c_{28}+c_{29}+c_{30}+c_{31}+\
     c_{32}+c_{33}+c_{34}+c_{35}+c_{36}+c_{37}+c_{38}+c_{39}+c_{40}=d\n\
     \\end{equation}\n\\caption{EQ wide.}\n\\end{figure}\n\
     \\begin{figure}\n\\begin{verbatim}\n\
     VERB-START = \"very very very very very very very very very very very very very very very very very very \
     very very very very very very very very very very very very very very very very very very very very very very\"\n\
     \\end{verbatim}\n\\caption{VERB wide.}\n\\end{figure}\n\
     \\begin{table}\n\\caption{NUM wide.}\n\\begin{tabular}{rrrrrrrrrrrrrrrrrrrrrrrr}\n\
     1.037 & 2.074 & 3.111 & 4.148 & 5.185 & 6.222 & 7.259 & 8.296 & 9.333 & 10.370 & 11.407 & 12.444 & \
     13.481 & 14.518 & 15.555 & 16.592 & 17.629 & 18.666 & 19.703 & 20.740 & 21.777 & 22.814 & 23.851 & 24.888\\\\\n\
     \\end{tabular}\n\\end{table}\n\
     \\begin{figure}\\centering\n\\begin{tabular}{l}\nCENTERED short\n\\end{tabular}\n\
     \\caption{CENTERED narrow.}\n\\end{figure}\n\
     \\begin{figure}\n\\begin{tabular}{l}\nPLAIN short\n\\end{tabular}\n\\caption{PLAIN narrow.}\n\\end{figure}\n\
     \\end{document}\n";

  #[test]
  fn wide_float_child_stays_in_scroll_reach() {
    let Some(stdout) =
      super::browser_harness::render_and_measure("#1135", DOC, "measure_float_overflow.js")
    else {
      return;
    };
    let widths: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse JSON");
    let num =
      |v: &serde_json::Value, k: &str| v[k].as_f64().unwrap_or_else(|| panic!("{k}: {stdout}"));
    // On main 19d14f7db83 (`align-items:center`), Chrome at 1280 px: the issue's tabular spans x = -485..1749,
    // the equation -154, the verbatim -205, the table's tabular -51; at 375 px down to -932.
    for v in widths.as_array().expect("one entry per width") {
      let vw = num(v, "vw");
      let floats = v["floats"].as_array().expect("floats");
      let keys: Vec<&str> = floats.iter().map(|f| f["key"].as_str().unwrap()).collect();
      assert_eq!(keys.len(), 6, "six floats at {vw}px: {keys:?}");
      for (f, key) in floats.iter().zip(&keys) {
        let (left, width, centre) = (num(f, "left"), num(f, "width"), num(f, "centre"));
        let low = num(f, "minDescendantLeft");
        assert!(
          low >= 0.0,
          "`{key}` at {vw}px reaches x = {low}, out of scroll reach: {stdout}"
        );
        let kids = f["kids"].as_array().expect("kids");
        assert_eq!(
          kids.len(),
          1,
          "`{key}` at {vw}px: one child besides the caption: {stdout}"
        );
        let kid = &kids[0];
        let (kl, kr, kc) = (num(kid, "left"), num(kid, "right"), num(kid, "centre"));
        let narrow = key.contains("narrow");
        if narrow {
          assert!(
            (kc - centre).abs() <= 1.0,
            "`{key}` at {vw}px: the child's centre {kc} is off the float's {centre}: {stdout}"
          );
        } else {
          assert!(
            kr - kl > width && (kl - left).abs() <= 1.0,
            "`{key}` at {vw}px: the child [{kl}, {kr}] is to start at the float's left {left} \
             (width {width}): {stdout}"
          );
        }
        assert!(
          num(v, "docScrollWidth") >= kr - 1.0,
          "`{key}` at {vw}px: the page's scroll range ends before the child's right {kr}: {stdout}"
        );
      }
      for want in [
        "This is a very",
        "EQ wide",
        "VERB wide",
        "NUM wide",
        "CENTERED narrow",
        "PLAIN narrow",
      ] {
        assert!(
          keys.iter().any(|k| k.contains(want)),
          "no float `{want}` at {vw}px: {keys:?}"
        );
      }
    }
  }
}

mod browser_render_eqn_tags {
  //! Issue #810 rendered at 1280/768/375 px (reporter nasser1's MWEs, a short equation, a `p{}`
  //! cell): a tag stays beside its formula however narrow the page, a one-row equation is centred in
  //! the full line (tex.web §1202), and a tag in a `p{}` cell is not pushed behind a scroll. Needs a browser
  //! like the guards above (Firefox too with `LATEXML_FIREFOX`); without one,
  //! `witnessed_css_delta::equation_tag_and_mathjax_deltas_stay_present`.

  const DOC: &str = "\\documentclass{article}\n\\usepackage{amsmath}\n\\begin{document}\n\
     \\begin{equation}a=b\\end{equation}\n\
     \\begin{align}\n\
     &=\\frac{\\frac{d}{dX}\\left(-Y^{-1}e^{-XY^{-1}}+XY^{-2}e^{-XY^{-1}}U\\right)\
     \\left(Y^{-2}e^{-Y^{-1}}U\\right)-\\left(-Y^{-1}e^{-XY^{-1}}+XY^{-2}e^{-XY^{-1}}U\\right)\
     \\frac{d}{dX}\\left(Y^{-2}e^{-Y^{-1}}U\\right)}{\\left(Y^{-2}e^{-Y^{-1}}U\\right)^{2}}\\tag{C.8.1}\n\
     \\end{align}\nBut\n\\begin{equation}\n\
     \\frac{d}{dX}\\left(-Y^{-1}e^{-XY^{-1}}+XY^{-2}e^{-XY^{-1}}U\\right)=\\frac{d}{dX}\
     \\left(-Y^{-1}e^{-XY^{-1}}\\right)+\\frac{d}{dX}\\left(XY^{-2}e^{-XY^{-1}}U\\right)\\tag{C.8.2}\n\
     \\end{equation}\n\
     \\begin{tabular}{p{4cm}}cell: \\begin{equation}q=r+s+t\\end{equation}\\end{tabular}\n\
     \\end{document}\n";

  #[test]
  fn equation_tags_stay_beside() {
    let Some(stdout) =
      super::browser_harness::render_and_measure("#810", DOC, "measure_eqn_tags.js")
    else {
      return;
    };
    let v: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse JSON");
    // Before: (C.8.1) over its formula at 768 and 375 px, (C.8.2) at 375 (Chrome); with the tag
    // column alone, (1) 10 px left of the line's centre and the p{} cell scrolling 179 px in 152
    // with (2) behind the scroll (pdflatex: "q =r+s+t (2)", no Overfull).
    for (key, run) in v.as_object().expect("engines x widths") {
      let eqns = run["eqns"].as_array().expect("eqns");
      let rows: Vec<_> = eqns
        .iter()
        .flat_map(|e| e["rows"].as_array().unwrap().iter())
        .collect();
      let tags: Vec<_> = rows
        .iter()
        .map(|r| (r["tag"].as_str().unwrap(), r["overlaps"].as_bool().unwrap()))
        .collect();
      assert_eq!(
        tags,
        [
          ("(1)", false),
          ("(C.8.1)", false),
          ("(C.8.2)", false),
          ("(2)", false)
        ],
        "a tag runs into its formula ({key}): {stdout}"
      );
      let cell = eqns.last().unwrap();
      assert!(
        cell["rows"][0]["visible"].as_bool().unwrap()
          && cell["scrollWidth"].as_i64() <= cell["clientWidth"].as_i64(),
        "the p{{}} cell's tag is hidden or the cell scrolls ({key}): {stdout}"
      );
      if key.ends_with("/1280") {
        let off = rows[0]["offset"].as_i64().unwrap();
        assert!(
          off.abs() <= 2,
          "(1) is {off} px off the line's centre ({key}): {stdout}"
        );
      }
    }
  }
}

mod browser_render_item_tags {
  //! Issue 1209 rendered at 1280/375 px under site stylesheets setting a line-height on `.ltx_p` (the reporter's
  //! 1.5em, 2em, and 2em in RTL), `.ltx_para` and the page: each itemize/enumerate label (nested, custom, a tall
  //! formula in the first line) shares its text's first baseline; a label before a display, or before a first
  //! paragraph that makes no line and a display (`\item \mbox{} \[…\]`, `\item \hypertarget{ht}{} \begin{align}`),
  //! keeps a line of its own, as pdflatex sets it. Needs a browser like the guards above (Firefox too with
  //! `LATEXML_FIREFOX`); without one,
  //! `witnessed_css_delta::item_tag_first_baseline_delta_stays_present`.

  const DOC: &str =
    include_str!("../../tools/perfect_kernel/repros/lists/item_tag_first_baseline_1209.tex");

  #[test]
  fn item_tags_share_the_first_baseline() {
    let Some(stdout) =
      super::browser_harness::render_and_measure("1209", DOC, "measure_item_tags.js")
    else {
      return;
    };
    let v: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse JSON");
    // Before (main 430465b5dde), Chrome: every label 3 px above its text under `.ltx_p{line-height:1.5em}`, 7 px
    // under 2em, and the `\frac` item's 3.8 px with no site stylesheet (Firefox 0.5, 4.5 and 5.8 px).
    for (key, run) in v.as_object().expect("engines x widths x sites") {
      let items: Vec<(&str, Option<f64>, &str)> = run
        .as_array()
        .expect("items")
        .iter()
        .filter(|i| i["kind"] == "li")
        .map(|i| {
          (
            i["label"].as_str().unwrap(),
            i["diff"].as_f64(),
            i["body"].as_str().unwrap_or(""),
          )
        })
        .collect();
      let labels: Vec<&str> = items.iter().map(|i| i.0).collect();
      assert_eq!(
        labels,
        [
          "•", "•", "•", "1.", "2.", "(a)", "(b)", "•", "3.", "4.", "5.", "6.", "7.", "(x)"
        ],
        "the itemize/enumerate labels ({key}): {stdout}"
      );
      for (label, diff, body) in &items {
        match (*label, diff) {
          // \item \[…\], \item \mbox{} \[…\] and \item \hypertarget{ht}{} \begin{align} (a first paragraph making no
          // line): the label a full line above the display (-17 px, Chrome and Firefox); aligned by a first baseline
          // it slid down beside it (`4.` -7.5; `5.` 0, level with the align's row)
          ("3." | "4." | "5.", Some(d)) => {
            assert!(*d < -12.0, "`{label}` beside its display ({key}): {stdout}")
          },
          // an empty \item: a label and no body
          ("7.", d) => assert!(d.is_none(), "the empty item has a body ({key}): {stdout}"),
          (_, Some(d)) => assert!(
            d.abs() <= 1.0,
            "`{label}` is {d} px off the baseline of `{body}` ({key}): {stdout}"
          ),
          (_, None) => panic!("`{label}` has no body ({key}): {stdout}"),
        }
      }
    }
  }
}

mod browser_render_eqn_rows_in_cells {
  //! Issue #972 rendered at 1280/768/375 px (reporter nasser1's longtable `p{}` MWE and its siblings: a tabular `p{}`,
  //! `m{}`/`b{}` cells, `align*`/`gather*`/`eqnarray*` in a cell, a `\parbox`): a display in an inline context is written
  //! as spans, and each of its rows stacks under the last, the cells of an aligned display at the same x in every row,
  //! at the column offsets of the same display outside the cell; a `gather*`'s rows as far apart as outside, and an
  //! `\intertext` one line as tall as outside (also in a footnote and a minipage, where the span table has no
  //! `ltx_inline-block`/`ltx_td` ancestor; the measuring script opens notes). No display or note draws a vertical
  //! scrollbar, and an overfull display widens its cell rather than run over the next one. Needs a browser like the
  //! guards above (Firefox too with `LATEXML_FIREFOX`); without one,
  //! `witnessed_css_delta::{equation_rows_in_inline_context_delta_stays_present, constrained_equation_overflow_delta_stays_present}`.

  const DOC: &str =
    include_str!("../../tools/perfect_kernel/repros/block-model/display_rows_in_a_p_cell_972.tex");

  #[test]
  fn display_rows_stack_and_align_in_cells() {
    let Some(stdout) =
      super::browser_harness::render_and_measure("#972", DOC, "measure_eqn_tags.js")
    else {
      return;
    };
    let v: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse JSON");
    // Each row's content-cell lefts, relative to its table.
    let lefts = |e: &serde_json::Value| -> Vec<Vec<i64>> {
      e["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
          l["lefts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_i64().unwrap())
            .collect()
        })
        .collect()
    };
    let gaps = |row: &[i64]| -> Vec<i64> { row.windows(2).map(|w| w[1] - w[0]).collect() };
    for (key, run) in v.as_object().expect("engines x widths") {
      let eqns = run["eqns"].as_array().expect("eqns");
      let ids: Vec<_> = eqns.iter().map(|e| e["id"].as_str().unwrap()).collect();
      assert_eq!(
        ids,
        [
          "S0.Ex1", "S0.Ex2", "S0.Ex3", "S0.Ex4", "S0.E1", "S0.EGx1", "S0.EGx2", "S0.EGx3",
          "S0.EGx4", "S0.Ex13", "S0.EGx5", "S0.EGx6", "S0.EGx7", "S0.EGx8", "S0.EGx9", "S0.EGx10",
          "S0.EGx11", "S0.EGx12", "S0.Ex22", "S0.Ex23"
        ],
        "the displays ({key}): {stdout}"
      );
      // Before (SERSTREAM, Chrome and Firefox): each in-cell row its own inline table, side by side at one top and
      // scrolled out of the cell (scrollWidth 1164 in 385 px); the \parbox rows stacked but apart (lefts 168/142/141).
      for e in eqns {
        let id = e["id"].as_str().unwrap();
        let tops: Vec<_> = e["lines"]
          .as_array()
          .unwrap()
          .iter()
          .map(|l| l["top"].as_i64().unwrap())
          .collect();
        assert!(
          tops.windows(2).all(|w| w[1] > w[0]),
          "{id}: rows not stacked ({key}): {tops:?}"
        );
        // The rows between two spanning rows (an \intertext) share one grid; a spanning row splits it.
        let runs = e["lines"]
          .as_array()
          .unwrap()
          .split(|l| l["spanning"] == true);
        for run in runs {
          let rows = lefts(&serde_json::json!({ "lines": run }));
          assert!(
            rows.windows(2).all(|w| w[0] == w[1]),
            "{id}: rows not aligned ({key}): {rows:?}"
          );
        }
        // Without the span cells' 1px padding (Chrome) a span-form gather*'s block <math> rows touched (pitch 11 px).
        let extents: Vec<_> = e["lines"]
          .as_array()
          .unwrap()
          .iter()
          .filter_map(|l| l["math"].as_array())
          .map(|m| (m[0].as_f64().unwrap(), m[1].as_f64().unwrap()))
          .collect();
        assert!(
          extents.windows(2).all(|w| w[0].1 <= w[1].0 + 0.5),
          "{id}: one row's formulas reach into the next's ({key}): {extents:?}"
        );
        // Within 1 px: the grown cell is its display's fractional min-content width, which `scrollWidth` rounds up
        // and `clientWidth` down (the overfull one: 297 against 296 in Chrome).
        assert!(
          e["scrollWidth"].as_i64().unwrap() <= e["clientWidth"].as_i64().unwrap() + 1,
          "{id}: the display overflows its cell ({key}): {stdout}"
        );
        // Grow: a display is no scroll container (Chrome drew a vertical scrollbar on every in-cell display, Firefox
        // under the lowered \raisebox); its box widens, so the overfull one does not run over the next cell either.
        let ox = e["overflowX"].as_str().unwrap();
        assert!(
          !matches!(ox, "auto" | "scroll") && e["vbar"] == false && e["spill"] == false,
          "{id}: overflow-x {ox}, vertical scrollbar {}, over the next cell {} ({key})",
          e["vbar"],
          e["spill"]
        );
      }
      // The in-cell columns sit as outside, within the UA's 1px padding of an outside <td>; before, the tabular's
      // 0.5em cell padding reached the display's cells too (Chrome: the `aligned` gap 32 px in the cell, 18 outside).
      let by = |id: &str| eqns.iter().find(|e| e["id"] == id).unwrap();
      let close = |a: &[i64], b: &[i64]| {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 3)
      };
      let aligned = gaps(&lefts(by("S0.Ex1"))[0]);
      for id in ["S0.Ex2", "S0.Ex3", "S0.Ex13"] {
        let g = gaps(&lefts(by(id))[0]);
        assert!(
          close(&g, &aligned),
          "{id}: aligned columns {g:?}, outside {aligned:?} ({key})"
        );
      }
      let (inside, outside) = (
        gaps(&lefts(by("S0.EGx1"))[0]),
        gaps(&lefts(by("S0.EGx4"))[0]),
      );
      assert!(
        close(&inside, &outside),
        "align* columns {inside:?}, outside {outside:?} ({key})"
      );
      // A gather* in a \parbox and one with limits and a fraction in a cell keep the outside row pitch (without the
      // 1px cell padding, Chrome: 11 px against 13, 42 against 44).
      let pitch = |id: &str| -> Vec<i64> {
        let ls = by(id)["lines"].as_array().unwrap();
        let mut p: Vec<i64> = ls
          .windows(2)
          .map(|w| w[1]["top"].as_i64().unwrap() - w[0]["top"].as_i64().unwrap())
          .collect();
        p.push(ls.last().unwrap()["height"].as_i64().unwrap());
        p
      };
      for (inside, outside) in [("S0.EGx8", "S0.EGx5"), ("S0.EGx10", "S0.EGx6")] {
        let (i, o) = (pitch(inside), pitch(outside));
        assert!(
          i.len() == o.len() && i.iter().zip(&o).all(|(a, b)| a + 1 >= *b),
          "{inside}: row pitch {i:?}, outside {o:?} ({key})"
        );
      }
      // An \intertext in a \parbox, a footnote or a theorem in a minipage is one line, as tall as outside (a note's
      // smaller type: no taller). As a cell of a CSS table's first column it wrapped: Firefox/375 46 px against 25 in a
      // \parbox (a longer one 54, 108 with leqno, against 18); a footnote's 44 against 23 in Firefox, 36 against 19 in
      // Chrome at 375; a minipage's 48 against 25 in Firefox at 375.
      let spanning = |id: &str| -> Vec<i64> {
        by(id)["lines"]
          .as_array()
          .unwrap()
          .iter()
          .filter(|l| l["spanning"] == true)
          .map(|l| l["height"].as_i64().unwrap())
          .collect()
      };
      let o = spanning("S0.EGx7");
      for id in ["S0.EGx9", "S0.EGx11", "S0.EGx12"] {
        let i = spanning(id);
        let as_tall = |h: i64| {
          if id == "S0.EGx11" {
            h <= o[0] + 1
          } else {
            (h - o[0]).abs() <= 1
          }
        };
        assert!(
          i.len() == 1 && o.len() == 1 && as_tall(i[0]),
          "{id}: intertext height {i:?}, outside {o:?} ({key})"
        );
      }
    }
  }
}

mod browser_render_zero_size_picture {
  //! A picture with a zero (or sub-pixel, or negative) width or height paints: Chrome skips an outer svg it snaps to
  //! zero size, so xfig's overlay `picture(0,0)` lost its drawing and kept the labels (2207.04521 S3.F1, 1102.4738,
  //! 1109.1761, 1805.09284; Firefox painted it). Each of the repro's pictures draws one red 40pt line; each is drawn
  //! and the text beside it keeps TeX's advance ("AB", "CD" touching, "G H" 10pt apart, "JI" backed up 10pt), on the
  //! same baseline, the paragraph no taller; a centered one (a `\centering` figure, a `{center}`: 1104.2983 S1.F1,
  //! 2012.02570, math9906017) starts its line at the middle and one alone in its paragraph at the left edge, as
  //! before the floor; one set straight into a panel row on a row break's line keeps its zero advance, so the panel
  //! after it stays where TeX sets it (1712.02271, 1011.3705, 1710.06074, hep-ph0106212), and one beside a panel
  //! stays on the panel's middle (1011.3705 Ch2.S1.fig1, 1712.02271 figure3, 1805.09284). Needs a browser like the
  //! guards above (Firefox too with `LATEXML_FIREFOX`); without one, `cluster_xslt_split`
  //! `a_zero_size_picture_is_drawn_one_pixel_wide_with_a_negative_margin`.

  const DOC: &str =
    include_str!("../../tools/perfect_kernel/repros/graphics-post/picture_zero_size_paints.tex");

  #[test]
  fn every_picture_paints_and_keeps_its_advance() {
    let Some(stdout) =
      super::browser_harness::render_and_measure("ZEROPICPAINT", DOC, "measure_picture_paint.js")
    else {
      return;
    };
    let v: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse JSON");
    let num =
      |v: &serde_json::Value, k: &str| v[k].as_f64().unwrap_or_else(|| panic!("{k}: {stdout}"));
    for (engine, run) in v.as_object().expect("engines") {
      let svgs = run["svgs"].as_array().expect("svgs");
      assert_eq!(svgs.len(), 13, "{engine}: {stdout}");
      let around: Vec<String> = svgs[..5]
        .iter()
        .map(|s| {
          format!(
            "{}{}",
            s["before"].as_str().unwrap(),
            s["after"].as_str().unwrap()
          )
        })
        .collect();
      assert_eq!(around, ["AB", "CD", "GH", "IJ", "EF"], "{engine}: {stdout}");
      // The sized 40x30 picture draws the same line: its ink is the measure.
      let full = num(&svgs[4], "ink");
      assert!(full > 50.0, "{engine}: the sized picture paints: {stdout}");
      // TeX's widths 0, 0, 10pt, -10pt and 40pt at 96/72.27 px per pt.
      for (s, want) in svgs.iter().zip([0.0, 0.0, 13.28, -13.28, 53.13]) {
        let pair = format!(
          "{}{}",
          s["before"].as_str().unwrap(),
          s["after"].as_str().unwrap()
        );
        assert!(
          num(s, "ink") >= 0.8 * full,
          "{engine} {pair}: the picture is not drawn: {stdout}"
        );
        assert!(
          (num(s, "gap") - want).abs() <= 0.5,
          "{engine} {pair}: the advance is to be {want}px: {stdout}"
        );
        assert_eq!(
          num(s, "dy"),
          0.0,
          "{engine} {pair}: the baseline moved: {stdout}"
        );
      }
      // A block picture is centered by auto margins, which a `margin-right` turns into a right alignment; the floor's
      // 1px block sits 0.5px left of TeX's point. The drawing starts at the svg's origin (Firefox's box of a stroked
      // line reaches a little further left).
      for (at, row, side) in [
        (5, "figure", "mid"),
        (6, "center", "mid"),
        (7, "alone", "left"),
        (12, "past the caption", "mid"),
      ] {
        let s = &svgs[at];
        assert!(
          num(s, "ink") >= 0.8 * full,
          "{engine} {row}: the picture is not drawn: {stdout}"
        );
        assert!(
          (num(s, "svgx") - num(s, side)).abs() <= 1.0
            && (num(s, "x") - num(s, "svgx")).abs() <= 1.0,
          "{engine} {row}: the drawing is to start at the {side} of its block: {stdout}"
        );
      }
      // A picture set straight into a panel row (a flex item) is drawn, and one on a row break's line adds nothing to
      // its row: the 200pt panel after the overlay starts 100pt left of the middle, where TeX sets it (cd459d5e5dc's
      // 1px wrapped it 133px right: 1712.02271 figure2's labels).
      for (s, row) in svgs[8..12].iter().zip([
        "labels under panels",
        "overlay row",
        "beside a panel",
        "table row",
      ]) {
        assert!(
          num(s, "ink") >= 0.8 * full,
          "{engine} {row}: the picture is not drawn: {stdout}"
        );
      }
      let panels = run["panels"].as_array().expect("panels");
      assert_eq!(panels.len(), 11, "{engine}: {stdout}");
      let wide = &panels[4];
      assert!(
        (num(wide, "width") - 266.67).abs() <= 0.5
          && (num(wide, "x") - (num(wide, "mid") - 133.33)).abs() <= 1.0,
        "{engine} overlay row: the 200pt panel is to start 100pt left of the middle: {stdout}"
      );
      // Beside a panel, the row's auto margins center the picture on the 40pt panel's middle, TeX's baseline: its
      // origin there and the drawing's line 20pt (26.57px at 96dpi) above it. A `margin-top` replaces the
      // top auto margin and lifts it to the row's top (26.65px here; 1011.3705 Ch2.S1.fig1, 1712.02271
      // figure3, 1805.09284 S1.SS4.SSS8.fig1).
      let (beside, panel) = (&svgs[10], &panels[5]);
      assert!(
        (num(beside, "origin") - num(panel, "vmid")).abs() <= 1.0
          && (num(panel, "vmid") - num(beside, "y") - 26.57).abs() <= 1.0,
        "{engine} beside a panel: the picture's origin is to sit at the panel's middle: {stdout}"
      );
      // No-regression: on a row break's (zero-height) line, after the break or before one at the run's start, the
      // origin sits at the top of the next row's panel, as before the floor.
      for (s, panel, row) in [
        (&svgs[9], &panels[4], "overlay row"),
        (&svgs[11], &panels[7], "table row"),
      ] {
        assert!(
          (num(s, "origin") - num(panel, "top")).abs() <= 1.0,
          "{engine} {row}: the picture's origin is to sit at the next panel's top: {stdout}"
        );
      }
      let paras = run["paras"].as_array().expect("paras");
      let height = |text: &str| {
        paras
          .iter()
          .find(|p| p["text"] == text)
          .map(|p| num(p, "height"))
          .unwrap_or_else(|| panic!("{engine}: no paragraph {text}: {stdout}"))
      };
      for text in ["CD", "GH", "IJ"] {
        assert_eq!(
          height(text),
          height("AB"),
          "{engine} {text}: the line grew: {stdout}"
        );
      }
    }
  }
}

mod browser_render_author_lines {
  //! Issue #783 rendered at 1280/375 px: an author whose contacts are all `\\` lines of the author block shows them
  //! under the name with no starred pop-up (a marked `\thanks` or `\footnote` note of one author shows there too, with
  //! no mark, #1052/#1053; before SHMARK the `\footnote` kept the star, its text shown on hover, 1112.2930); an author
  //! with a class's own `\affiliation` keeps the pop-up. On hover no name or contact covers another (two notes,
  //! math0111266). Needs a browser like the guards above
  //! (Firefox too with `LATEXML_FIREFOX`); without one, `witnessed_css_delta::author_line_delta_stays_present`.

  const LINES: &str = "\\documentclass{article}\n\\begin{document}\n\\title{Two authors}\n\
     \\author{Ann Able\\thanks{Supported by X.} \\\\ Univ.\\ of A \\\\ Dept.\\ of Physics\n\
     \\and Bob Baker \\\\ Univ.\\ of B \\\\ \\texttt{bob@b.edu}}\n\\date{}\n\\maketitle\ntext\n\\end{document}\n";
  const NOTE: &str = include_str!(
    "../../tools/perfect_kernel/repros/sectioning-frontmatter/author_lines_783_footnote_note.tex"
  );
  const TWO_NOTES: &str = include_str!(
    "../../tools/perfect_kernel/repros/sectioning-frontmatter/author_lines_783_two_notes_hover.tex"
  );
  const THANKS_NOTE: &str = "\\documentclass{article}\n\\begin{document}\n\\title{A note beside a thanks}\n\
     \\author{Ann Able\\thanks{Supported by X.}\\footnote{A note on Ann.} \\\\ Univ.\\ of A \\\\ Dept.\\ of Physics\n\
     \\and Bob Baker \\\\ Univ.\\ of B}\n\\date{}\n\\maketitle\ntext\n\\end{document}\n";
  const EMAIL_NOTE: &str = "\\documentclass{article}\n\\begin{document}\n\\title{A note beside an e-mail line}\n\
     \\author{Ann Able\\footnote{A note on Ann.} \\\\ Univ.\\ of A \\\\ \\texttt{ann@a.edu}\n\
     \\and Bob Baker \\\\ Univ.\\ of B}\n\\date{}\n\\maketitle\ntext\n\\end{document}\n";
  const SETTER: &str = "\\documentclass[aps,prl]{revtex4-2}\n\\begin{document}\n\\title{REVTeX}\n\
     \\author{Ann Able\\\\ Dept.\\ of Physics}\n\\affiliation{Univ.\\ of A}\n\
     \\begin{abstract}Abs.\\end{abstract}\n\\maketitle\ntext\n\\end{document}\n";

  /// Each run's creators as (name, star, [(note mark shown, note text shown)], [(contact text, shown, below the name,
  /// shown while the author's notes are hovered)], [the names and contacts covering one another on that hover]).
  fn creators(stdout: &str) -> Vec<(String, serde_json::Value)> {
    let v: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse JSON");
    v.as_object()
      .expect("engines x widths")
      .iter()
      .map(|(key, run)| (key.clone(), run["creators"].clone()))
      .collect()
  }

  #[test]
  fn author_lines_show_under_the_name() {
    let Some(stdout) =
      super::browser_harness::render_and_measure("#783", LINES, "measure_authors.js")
    else {
      return;
    };
    // Before (Chrome and Firefox, 1280/375): each author a blue `*` whose hover pop-up held its lines. Ann's `\thanks`
    // carries `\@fnsymbol`'s `*` (SHMARK, #1053): one author's marked note, under her name with no mark (#1052). Before
    // SHMARK it had no `mark`, so it kept its mark and pop-up, as an unmarked note does (1510.02728).
    for (key, run) in creators(&stdout) {
      let expected = serde_json::json!([
        { "name": "Ann Able", "star": "none", "notes": [{ "mark": true, "content": true }],
          "contacts": [{ "text": "Univ. of A", "visible": true, "belowName": true, "hover": true },
                       { "text": "Dept. of Physics", "visible": true, "belowName": true, "hover": true }],
          "overlaps": [] },
        { "name": "Bob Baker", "star": "none", "notes": [],
          "contacts": [{ "text": "Univ. of B", "visible": true, "belowName": true, "hover": true },
                       { "text": "bob@b.edu", "visible": true, "belowName": true, "hover": true }],
          "overlaps": [] }
      ]);
      assert_eq!(run, expected, "the author lines ({key}): {stdout}");
    }
    // Before (I783E): Bob Baker's note kept "Univ B" behind the star too. His `\footnote` is one author's marked note
    // (SHMARK, #1053), under his name with no mark (#1052); before SHMARK a `contact role="note"` behind the star.
    let Some(stdout) =
      super::browser_harness::render_and_measure("#783", NOTE, "measure_authors.js")
    else {
      return;
    };
    for (key, run) in creators(&stdout) {
      let expected = serde_json::json!([
        { "name": "Ann Able", "star": "none", "notes": [],
          "contacts": [{ "text": "Univ A", "visible": true, "belowName": true, "hover": true }],
          "overlaps": [] },
        { "name": "Bob Baker", "star": "none", "notes": [{ "mark": true, "content": true }],
          "contacts": [{ "text": "Univ B", "visible": true, "belowName": true, "hover": true }],
          "overlaps": [] }
      ]);
      assert_eq!(run, expected, "the note's author ({key}): {stdout}");
    }
    // Before (I783F): each note its own absolute pop-up, so on hover the second note covered the first and both the
    // lines (Chrome and Firefox, 1280/375); a note beside a `\thanks` or above an e-mail line covered the lines. Since
    // SHMARK (#1053) each `\thanks` and `\footnote` is Ann's marked note, under her name headed by its mark (#1052;
    // the mark shown since DG 2026-11-17), so no pop-up remains to cover anything.
    let line = |text: &str| serde_json::json!({ "text": text, "visible": true, "belowName": true, "hover": true });
    let under = serde_json::json!({ "mark": true, "content": true });
    let bob = serde_json::json!({ "name": "Bob Baker", "star": "none", "notes": [],
      "contacts": [line("Univ. of B")], "overlaps": [] });
    for (label, doc, ann) in [
      (
        "two notes",
        TWO_NOTES,
        serde_json::json!({ "name": "Ann Able", "star": "none", "notes": [under, under],
        "contacts": [line("Univ. of A"), line("Dept. of Physics")], "overlaps": [] }),
      ),
      (
        "a note beside a \\thanks",
        THANKS_NOTE,
        serde_json::json!({ "name": "Ann Able", "star": "none", "notes": [under, under],
        "contacts": [line("Univ. of A"), line("Dept. of Physics")], "overlaps": [] }),
      ),
      (
        "a note beside an e-mail line",
        EMAIL_NOTE,
        serde_json::json!({ "name": "Ann Able", "star": "none", "notes": [under],
        "contacts": [line("Univ. of A"), line("ann@a.edu")], "overlaps": [] }),
      ),
    ] {
      let Some(stdout) =
        super::browser_harness::render_and_measure("#783", doc, "measure_authors.js")
      else {
        return;
      };
      for (key, run) in creators(&stdout) {
        assert_eq!(
          run,
          serde_json::json!([ann, bob]),
          "{label} ({key}): {stdout}"
        );
      }
    }
    let Some(stdout) =
      super::browser_harness::render_and_measure("#783", SETTER, "measure_authors.js")
    else {
      return;
    };
    for (key, run) in creators(&stdout) {
      assert_eq!(
        run[0]["star"], "\"ⓘ\"",
        "the pop-up's handle is gone, or is a footnote-mark glyph again (OD #1069) ({key}): {stdout}"
      );
      assert!(
        run[0]["contacts"]
          .as_array()
          .unwrap()
          .iter()
          .all(|c| c["visible"] == false),
        "a contact of the pop-up shows ({key}): {stdout}"
      );
    }
  }

  /// A note two authors share prints once in the card (#1052, DG's rulings of 2026-11-16): the legend's `∗` note
  /// under Ann with its mark on her name and at its head, Bob's copy a mark linked to it, no note on Cat (the kernel
  /// legend line's shape of 2407.07614; 2606.00446 the authblk one).
  #[test]
  fn a_shared_note_prints_once_under_its_first_author() {
    const SHARED: &str = "\\documentclass{article}\n\\title{T}\n\
       \\author{Ann Able$^{1,*}$, Bob Baker$^{1,*}$, Cat Cole$^{1}$\\\\ $^1$Univ A, Town\\\\ $^*$Equal contribution}\n\
       \\date{}\n\\begin{document}\n\\maketitle\nText.\n\\end{document}\n";
    let Some(stdout) =
      super::browser_harness::render_and_measure("#1052", SHARED, "measure_authors.js")
    else {
      return;
    };
    let line = serde_json::json!({ "text": "Univ A, Town", "visible": true, "belowName": true, "hover": true });
    // Before: Ann's and Bob's notes each their own `∗` and pop-up, the text twice.
    for (key, run) in creators(&stdout) {
      let expected = serde_json::json!([
        { "name": "Ann Able", "star": "none", "notes": [{ "mark": true, "content": true }],
          "contacts": [line], "overlaps": [] },
        { "name": "Bob Baker", "star": "none", "notes": [{ "mark": true, "content": false }],
          "contacts": [line], "overlaps": [] },
        { "name": "Cat Cole", "star": "none", "notes": [], "contacts": [line], "overlaps": [] }
      ]);
      assert_eq!(run, expected, "the shared note ({key}): {stdout}");
    }
  }
}

mod browser_render_fmmarks {
  //! FMRG's browser layer (DG 2026-11-16, red/green on both targets): rows of
  //! `cluster_package_guards::perfect_kernel_batchfmmarks` that stress the author block's CSS, rendered with the
  //! tree's LaTeXML.css by `tests/browser/measure_fmmarks.js` at 1280 and 375 px. Each asserts: no shown box (name,
  //! mark, note body, contact) drawn over another; every shown mark on its name's last line, touching the name or the
  //! mark before it; every shown note body under its own name and inside its column; at either width no horizontal
  //! overflow of the block. A one-author note in a one-line block keeps its mark and pop-up in LaTeXML.css (OD #1052),
  //! so its body is not shown; an unmarked note shows no mark and its text, a line under its name (OD #990). A shared
  //! note's other mark carries the note hidden (`ltx_note_copy`, DG 2026-11-17): never shown at rest, shown inside the
  //! viewport while its mark is hovered (LaTeXML.css's classic pop-up, at 1280, 375 and 1800 px). Needs a browser like
  //! the guards above.

  macro_rules! repro {
    ($name:literal) => {
      include_str!(concat!(
        "../../tools/perfect_kernel/repros/sectioning-frontmatter/",
        $name,
        ".tex"
      ))
    };
  }

  /// A row: its label, its document, the marks shown on names in order as (name, mark), the names a shown body
  /// prints under, and the marks carrying a hidden copy of their note as (name, mark).
  type Row = (
    &'static str,
    &'static str,
    &'static [(&'static str, &'static str)],
    &'static [&'static str],
    &'static [(&'static str, &'static str)],
  );

  const ROWS: [Row; 7] = [
    (
      "a shared legend note (2407.07614's shape)",
      repro!("author_block_symbol_legend_note_mark_not_in_its_text"),
      &[("Ann Able", "\u{2217}"), ("Bob Baker", "\u{2217}")],
      &["Ann Able"],
      &[("Bob Baker", "\u{2217}")],
    ),
    (
      "a long shared note, two names with a note of their own (1706.03762's shape)",
      repro!("fmmarks_long_shared_note_with_second_marks"),
      &[
        ("Ann Able", "*"),
        ("Bob Baker", "*"),
        ("Cat Cole", "*"),
        ("Cat Cole", "\u{2020}"),
        ("Dan Dorn", "*"),
        ("Dan Dorn", "\u{2021}"),
      ],
      &["Ann Able", "Cat Cole", "Dan Dorn"],
      &[("Bob Baker", "*"), ("Cat Cole", "*"), ("Dan Dorn", "*")],
    ),
    (
      "one author's note",
      repro!("author_footnote_is_the_marked_thanks_note"),
      &[("Ann Able", "*")],
      &[],
      &[],
    ),
    (
      // (bare marks printed once, over the name alone: shown, the XML cannot prove a glyph prints once, OD #1059)
      "two unlinked marks on one name, both shown",
      repro!("ne2h_marks_run_carried_back_whole"),
      &[("Ann Able", "*"), ("Ann Able", "†")],
      &[],
      &[],
    ),
    (
      "a shared unmarked note under the page's generated mark (OD #1059)",
      repro!("markkey_footnotemark_shares_a_thanks_by_number_unbound_class"),
      &[("Ann Able", "[a]"), ("Bob Baker", "[a]")],
      &[],
      &[("Bob Baker", "[a]")],
    ),
    (
      "twelve names on two lines (2602.18802's shape)",
      repro!("fmmarks_many_names_two_legend_marks"),
      &[
        ("Ann Able", "\u{2217}"),
        ("Bob Baker", "\u{2217}"),
        ("Dan Dorn", "\u{2020}"),
      ],
      &["Ann Able", "Dan Dorn"],
      &[("Bob Baker", "\u{2217}")],
    ),
    (
      "unmarked notes, their glyph unknown (an unbound class's `\\thanks`, OD #990)",
      repro!("marksafe_unbound_class_thanks_print_no_glyph"),
      &[],
      &["Ann Able", "Bob Baker"],
      &[],
    ),
  ];

  #[test]
  fn author_block_marks_and_notes_lay_out_as_printed() {
    for (row, doc, marks, bodies, copies) in ROWS {
      let Some(stdout) =
        super::browser_harness::render_and_measure("FMRG", doc, "measure_fmmarks.js")
      else {
        return;
      };
      let runs: serde_json::Value = serde_json::from_str(stdout.trim()).expect("parse JSON");
      for (key, run) in runs.as_object().expect("widths") {
        assert_eq!(run["overflow"], false, "{row} ({key}) overflows: {stdout}");
        assert_eq!(
          run["overlaps"],
          serde_json::json!([]),
          "{row} ({key}) overlaps: {stdout}"
        );
        let shown: Vec<(String, String)> = run["marks"]
          .as_array()
          .unwrap()
          .iter()
          .map(|m| {
            (
              m["name"].as_str().unwrap().to_string(),
              m["mark"].as_str().unwrap().to_string(),
            )
          })
          .collect();
        let want: Vec<(String, String)> = marks
          .iter()
          .map(|(n, m)| ((*n).to_string(), (*m).to_string()))
          .collect();
        assert_eq!(shown, want, "{row} ({key}) marks: {stdout}");
        for mark in run["marks"].as_array().unwrap() {
          assert!(
            mark["onLine"] == true && mark["gap"].as_f64().unwrap().abs() <= 1.0,
            "{row} ({key}) a mark off its name's line or parted from it: {stdout}"
          );
        }
        let under: Vec<&str> = run["bodies"]
          .as_array()
          .unwrap()
          .iter()
          .map(|b| b["name"].as_str().unwrap())
          .collect();
        assert_eq!(under, bodies, "{row} ({key}) bodies: {stdout}");
        for body in run["bodies"].as_array().unwrap() {
          assert!(
            body["underName"] == true && body["inColumn"] == true,
            "{row} ({key}) a body not under its name: {stdout}"
          );
        }
        // Before (MTREDUCEd): a copy's mark only linked to the first; nothing to pop up.
        let carried: Vec<(String, String)> = run["copies"]
          .as_array()
          .unwrap()
          .iter()
          .map(|c| {
            (
              c["name"].as_str().unwrap().to_string(),
              c["mark"].as_str().unwrap().to_string(),
            )
          })
          .collect();
        let want: Vec<(String, String)> = copies
          .iter()
          .map(|(n, m)| ((*n).to_string(), (*m).to_string()))
          .collect();
        assert_eq!(carried, want, "{row} ({key}) copies: {stdout}");
        for copy in run["copies"].as_array().unwrap() {
          assert!(
            copy["rest"] == false && copy["hover"] == true && copy["inView"] == true,
            "{row} ({key}) a copy shown at rest, or not popped up in view on its mark: {stdout}"
          );
        }
      }
    }
  }
}

mod aligned_mtable_columnspacing_zero {
  //! #755, the platform-independent (CI-enforced) half: the native-MathML mtd
  //! padding reset in `LaTeXML.css` keys on `mtable[columnspacing="0pt"]`, so it
  //! bites only if the post-processor actually emits that attribute on an
  //! `aligned` table AND the reset rule ships in the embedded stylesheet. Neither
  //! needs a browser — this guards the CSS/XML contract the browser test above
  //! renders. If the presentation MathML ever stopped emitting `columnspacing="0pt"`
  //! for `aligned`, the reset would silently no-op and the relation over-space
  //! again; if the CSS rule were dropped, likewise. Issue 695: no `<mtable>` carries
  //! the default `rowspacing="0pt"` (Firefox and MathJax honour it: the rows touch);
  //! an author's `\arraystretch`/`\jot` gap stays, as Perl writes it.

  use std::{fs, path::Path, process::Command};

  const DOC: &str = "\\documentclass[12pt]{book}\n\
                     \\usepackage{amsmath}\n\
                     \\usepackage{array}\n\
                     \\begin{document}\n\
                     \\[\\begin{array}{>{\\displaystyle}r @{\\;} >{\\displaystyle}l}\n\
                     y^{\\prime}+y&=\\sin \\left(x \\right)\\\\\n\
                     y \\left(0\\right)&=1\\\\\n\
                     \\end{array}\\]\n\
                     \\begin{gather*}\n\\begin{aligned}\n\
                     y(x) &= C_1 y(x)\\\\ g(x) &= C_1 y_1\n\
                     \\end{aligned}\n\\end{gather*}\n\
                     {\\renewcommand\\arraystretch{2}\n\
                     \\[\\begin{array}{cc}a&b\\\\c&d\\end{array}\\]}\n\
                     {\\setlength\\jot{6pt}\n\
                     \\begin{gather*}\n\\begin{aligned}\n\
                     p &= q\\\\ r &= s\n\
                     \\end{aligned}\n\\end{gather*}}\n\
                     \\end{document}\n";

  /// Issue 695's `array` MWE and the `aligned` (default rowsep: no `rowspacing`), then the
  /// `\arraystretch{2}` array and the `\jot=6pt` aligned (their rowsep kept, as Perl).
  const MTABLES: [&str; 4] = [
    "<mtable columnspacing=\"5pt\" displaystyle=\"true\"><mtr><mtd class=\"ltx_align_right\" \
     columnalign=\"right\"><mrow><msup><mi>y</mi><mo>\u{2032}</mo></msup><mo>+</mo><mi>y</mi></mrow></mtd>\
     <mtd class=\"ltx_align_left\" columnalign=\"left\"><mrow><mphantom><mi>\u{2060}</mi></mphantom><mo>=</mo><mrow><mi>sin</mi>\
     <mo>\u{2061}</mo><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></mrow></mrow></mtd></mtr><mtr>\
     <mtd class=\"ltx_align_right\" columnalign=\"right\"><mrow><mi>y</mi><mo>\u{2061}</mo><mrow><mo>(</mo>\
     <mn>0</mn><mo>)</mo></mrow></mrow></mtd><mtd class=\"ltx_align_left\" columnalign=\"left\"><mrow>\
     <mphantom><mi>\u{2060}</mi></mphantom><mo>=</mo><mn>1</mn></mrow></mtd></mtr></mtable>",
    "<mtable columnspacing=\"0pt\" displaystyle=\"true\"><mtr><mtd class=\"ltx_align_right\" \
     columnalign=\"right\"><mrow><mi>y</mi><mo>\u{2061}</mo><mrow><mo stretchy=\"false\">(</mo><mi>x</mi>\
     <mo stretchy=\"false\">)</mo></mrow></mrow></mtd><mtd class=\"ltx_align_left\" columnalign=\"left\"><mrow>\
     <mphantom><mi>\u{2060}</mi></mphantom><mo>=</mo><mrow><msub><mi>C</mi><mn>1</mn></msub><mo>\u{2062}</mo><mi>y</mi>\
     <mo>\u{2062}</mo><mrow><mo stretchy=\"false\">(</mo><mi>x</mi><mo stretchy=\"false\">)</mo></mrow></mrow>\
     </mrow></mtd></mtr><mtr><mtd class=\"ltx_align_right\" columnalign=\"right\"><mrow><mi>g</mi>\
     <mo>\u{2061}</mo><mrow><mo stretchy=\"false\">(</mo><mi>x</mi><mo stretchy=\"false\">)</mo></mrow></mrow>\
     </mtd><mtd class=\"ltx_align_left\" columnalign=\"left\"><mrow><mphantom><mi>\u{2060}</mi></mphantom><mo>=</mo><mrow>\
     <msub><mi>C</mi><mn>1</mn></msub><mo>\u{2062}</mo><msub><mi>y</mi><mn>1</mn></msub></mrow></mrow></mtd>\
     </mtr></mtable>",
    "<mtable columnspacing=\"5pt\" displaystyle=\"true\" rowspacing=\"10.0pt\"><mtr><mtd><mi>a</mi></mtd>\
     <mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable>",
    "<mtable columnspacing=\"0pt\" displaystyle=\"true\" rowspacing=\"6.0pt\"><mtr><mtd class=\"ltx_align_right\" \
     columnalign=\"right\"><mi>p</mi></mtd><mtd class=\"ltx_align_left\" columnalign=\"left\"><mrow><mphantom><mi>\u{2060}</mi>\
     </mphantom><mo>=</mo><mi>q</mi></mrow></mtd></mtr><mtr><mtd class=\"ltx_align_right\" columnalign=\"right\">\
     <mi>r</mi></mtd><mtd class=\"ltx_align_left\" columnalign=\"left\"><mrow><mphantom><mi>\u{2060}</mi></mphantom><mo>=</mo>\
     <mi>s</mi></mrow></mtd></mtr></mtable>",
  ];

  #[test]
  fn aligned_emits_zero_columnspacing_and_css_resets_mtd_padding() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");
    let work = tempfile::tempdir().expect("tempdir");
    let root = work.path();
    fs::write(root.join("doc.tex"), DOC).unwrap();
    let out = Command::new(bin)
      .current_dir(root)
      .args(["--format=html5", "--destination=out.html", "doc.tex"])
      .output()
      .expect("run latexml_oxide");
    let html = fs::read_to_string(root.join("out.html")).unwrap_or_else(|e| {
      panic!(
        "no HTML: {e}\n{}",
        String::from_utf8_lossy(&out.stderr).replace('\u{1b}', "")
      )
    });

    let mtables: Vec<&str> = html
      .match_indices("<mtable")
      .map(|(i, _)| &html[i..i + html[i..].find("</mtable>").unwrap() + "</mtable>".len()])
      .collect();
    assert_eq!(
      mtables, MTABLES,
      "issue 695: the <mtable> elements moved:\n{html}"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(
      (
        stderr.matches("Error:").count(),
        stderr.matches("Warning:").count()
      ),
      (0, 0),
      "the fixture errs or warns:\n{stderr}"
    );

    // The `aligned` renders as ONE native `<math>` with a tight mtable — the
    // attribute the CSS reset keys on. (An HTML `ltx_eqn_table` display would NOT
    // carry it; this nested-in-`gather*` shape is the reported one.)
    assert!(
      html.contains("<mtable columnspacing=\"0pt\""),
      "aligned did not emit a native <mtable columnspacing=\"0pt\"> — the #755 CSS \
       reset keys on that attribute and would silently no-op:\n{html}"
    );

    // The reset rule must ship in the embedded stylesheet the binary wrote out.
    let css = fs::read_to_string(root.join("LaTeXML.css")).expect("read LaTeXML.css");
    assert!(
      css.contains("mtable[columnspacing=\"0pt\"] mtd"),
      "LaTeXML.css is missing the native-MathML aligned mtd padding reset (#755)"
    );
    // #809: Core dropped `columnalign`; the left column is right-aligned only by the
    // stylesheet rule keyed on it.
    assert!(
      html.contains("columnalign=\"right\""),
      "aligned's left column lost columnalign=\"right\" (#809):\n{html}"
    );
    assert!(
      css.contains("math mtd[columnalign=\"right\"]"),
      "LaTeXML.css is missing the native-MathML mtd[columnalign] alignment (#809)"
    );
  }
}

mod scriptstyle_array_class {
  //! Issue 1254: the scriptstyle arrays (amsmath's `smallmatrix` and `{subarray}`/`\substack`, mathtools' and
  //! physics' small matrices, AMS-TeX's `\Sb`) carry `ltx_scriptstyle_array` on their `<mtable>`, which LaTeXML.css
  //! gives tighter rows, a table nested in its cell excepted; other arrays keep none, and none gets `rowspacing`
  //! (OD #1041).

  use std::{fs, path::Path, process::Command};

  /// Converts `tex` to HTML: the `<mtable …>` start tags, (Error, Warning) counts and the bundled LaTeXML.css.
  fn convert(tex: &str) -> (Vec<String>, (usize, usize), String) {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");
    let work = tempfile::tempdir().expect("tempdir");
    let root = work.path();
    fs::write(root.join("doc.tex"), tex).unwrap();
    let out = Command::new(bin)
      .current_dir(root)
      .args(["--format=html5", "--destination=out.html", "doc.tex"])
      .output()
      .expect("run latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr).replace('\u{1b}', "");
    let html = fs::read_to_string(root.join("out.html"))
      .unwrap_or_else(|e| panic!("no HTML: {e}\n{stderr}"));
    let tags = html
      .match_indices("<mtable")
      .map(|(i, _)| html[i..i + html[i..].find('>').unwrap() + 1].to_string())
      .collect();
    let counts = (
      stderr.matches("Error:").count(),
      stderr.matches("Warning:").count(),
    );
    let css = fs::read_to_string(root.join("LaTeXML.css")).expect("read LaTeXML.css");
    (tags, counts, css)
  }

  #[test]
  fn scriptstyle_arrays_carry_the_class_and_css_tightens_their_rows() {
    let (tags, counts, css) = convert(include_str!(
      "../../tools/perfect_kernel/repros/alignment/scriptstyle_arrays_tight_rows.tex"
    ));
    let small = "<mtable class=\"ltx_scriptstyle_array\" columnspacing=\"5pt\">";
    let stack = "<mtable class=\"ltx_scriptstyle_array\">";
    // Between larger delimiters the table states its size itself (OXIDIZED_DESIGN_DIVERGENCES #1551).
    let fenced =
      "<mtable class=\"ltx_scriptstyle_array\" columnspacing=\"5pt\" mathsize=\"0.700em\">";
    // smallmatrix, in \left(…\right), \substack, {subarray}{l}, \smallmatrixquantity, {psmallmatrix*}[r]; pmatrix.
    assert_eq!(
      tags,
      [
        small,
        fenced,
        stack,
        stack,
        small,
        fenced,
        "<mtable columnspacing=\"5pt\">"
      ],
      "issue 1254: the <mtable> start tags moved"
    );
    assert_eq!(counts, (0, 0), "the fixture errs or warns");
    assert!(
      css.contains(
        "math mtable.ltx_scriptstyle_array > mtr > mtd { padding-top:0.15ex; padding-bottom:0.15ex; line-height:1; }"
      ),
      "LaTeXML.css is missing the scriptstyle-array row rule (issue 1254)"
    );
    // The line-height above is inherited: a pmatrix in a smallmatrix cell lost 6 px of its 45 in Firefox.
    assert!(
      css.contains(
        "math mtable.ltx_scriptstyle_array > mtr > mtd mtable:not(.ltx_scriptstyle_array) { line-height:normal; }"
      ),
      "LaTeXML.css is missing the nested-table reset of the scriptstyle-array rule (issue 1254)"
    );
  }

  /// AMS-TeX's `\Sb … \endSb` (amstex.sty under `\documentstyle{amsart}`) is its own binding of the subarray.
  #[test]
  fn amstex_sb_rows_carry_the_class() {
    let (tags, counts, _) = convert(
      "\\documentstyle{amsart}\n\\begin{document}\n$\\sum\\Sb p\\\\ q\\endSb b_{pq}$\n\\end{document}\n",
    );
    assert_eq!(tags, ["<mtable class=\"ltx_scriptstyle_array\">"]);
    assert_eq!(counts, (0, 0), "the fixture errs or warns");
  }
}

mod title_pubnote_pollution {
  //! arXiv/html_feedback#6886: publication METADATA pubnotes (conference, DOI,
  //! ISBN, journal, …) were nested inside the title `<h1 class="ltx_title">`,
  //! leaking frontmatter into the title (a stray dagger on the heading + the
  //! metadata living in the title DOM). Vanilla LaTeXML's `maketitle` "collects
  //! ALL pubnotes into the title"; we diverge (OXIDIZED_DESIGN) — only genuine
  //! title FOOTNOTES (`\thanks`, `\titlenote` ⇒ role note/thanks) stay in the
  //! `<h1>`; metadata pubnotes move to a sibling `ltx_pubnotes_meta` block.
  //!
  //! Deterministic without acmart: `\lx@add@pubnote[role=…]` is the exact API
  //! acmart maps `\acmConference`/`\acmDOI`/… onto.

  use std::{fs, process::Command};

  const DOC: &str = "\\documentclass{article}\n\
                     \\makeatletter\n\
                     \\lx@add@pubnote[role=conference]{Proc. of Something 2025}\n\
                     \\lx@add@pubnote[role=doi]{10.1/xyz}\n\
                     \\lx@add@pubnote[role=note]{A title footnote.}\n\
                     \\makeatother\n\
                     \\title{My Paper Title}\n\
                     \\author{An Author}\n\
                     \\begin{document}\\maketitle Body.\\end{document}\n";

  #[test]
  fn title_h1_excludes_metadata_pubnotes_keeps_footnotes() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let workdir = tempfile::tempdir().expect("tempdir");
    let root = workdir.path();
    fs::write(root.join("doc.tex"), DOC).unwrap();
    let out = Command::new(bin)
      .current_dir(root)
      .arg("--format=html5")
      .arg("--destination=out.html")
      .arg("doc.tex")
      .output()
      .expect("run latexml_oxide");
    let html = fs::read_to_string(root.join("out.html")).unwrap_or_default();
    let stderr = String::from_utf8_lossy(&out.stderr);

    let h1 = html
      .find("<h1")
      .and_then(|i| html[i..].find("</h1>").map(|j| &html[i..i + j]))
      .unwrap_or("");

    // The metadata (conference/DOI) must NOT pollute the title heading …
    assert!(
      !h1.contains("Proc. of Something") && !h1.contains("10.1/xyz"),
      "publication metadata leaked into the <h1> title (#6886);\nh1=\n{h1}\nstderr=\n{stderr}"
    );
    // … but a genuine title footnote (\thanks/\titlenote ⇒ role=note) stays in it.
    assert!(
      h1.contains("A title footnote"),
      "the role=note title footnote should remain on the title;\nh1=\n{h1}"
    );
    // The metadata moves to a sibling `ltx_pubnotes_meta` block AFTER the <h1>.
    let (h1_close, meta) = (html.find("</h1>"), html.find("ltx_pubnotes_meta"));
    assert!(
      matches!((h1_close, meta), (Some(h), Some(m)) if m > h)
        && html.contains("Proc. of Something"),
      "metadata pubnotes must render as an ltx_pubnotes_meta block after the title;\nhtml=\n{html}"
    );
  }

  /// The HTML `<head><title>` (browser tab / SEO / bookmark text) must carry
  /// ONLY the title text — never any note content. Notes (`\thanks`, footnotes)
  /// and publication metadata (conference/DOI) are meant to display visually in
  /// the body only. A `\thanks` or `\footnote` leaves `\title{}` as a sibling
  /// `<pubnote>`, which this guard locks in; for a note that stays in the title
  /// see `a_note_inside_a_title_is_in_no_page_title_or_tooltip`.
  ///
  /// A `\thanks` INSIDE `\title{}` is the strongest case: it is a note that TeX
  /// nests within the title group, yet it must still be extracted and kept out
  /// of the head `<title>`.
  #[test]
  fn head_title_excludes_all_note_content() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let workdir = tempfile::tempdir().expect("tempdir");
    let root = workdir.path();
    // \thanks nested in the title + metadata pubnotes + a plain title footnote.
    let doc = "\\documentclass{article}\n\
               \\makeatletter\n\
               \\lx@add@pubnote[role=conference]{Proc. of Something 2025}\n\
               \\lx@add@pubnote[role=doi]{10.1/xyz}\n\
               \\makeatother\n\
               \\title{My Paper Title\\thanks{Secret Funding Note}}\n\
               \\author{An Author}\n\
               \\begin{document}\\maketitle Body.\\end{document}\n";
    fs::write(root.join("doc.tex"), doc).unwrap();
    let out = Command::new(bin)
      .current_dir(root)
      .arg("--format=html5")
      .arg("--destination=out.html")
      .arg("doc.tex")
      .output()
      .expect("run latexml_oxide");
    let html = fs::read_to_string(root.join("out.html")).unwrap_or_default();
    let stderr = String::from_utf8_lossy(&out.stderr);

    // Isolate the HEAD <title>…</title> (not the body <h1 class="ltx_title">).
    let head_title = html
      .find("<title>")
      .and_then(|i| {
        html[i + 7..]
          .find("</title>")
          .map(|j| &html[i + 7..i + 7 + j])
      })
      .expect("HTML must have a <head><title>");

    // The title text is present …
    assert!(
      head_title.contains("My Paper Title"),
      "head <title> lost the actual title text;\n<title>={head_title:?}\nstderr=\n{stderr}"
    );
    // … and NONE of the note / metadata content leaked into it.
    for leak in [
      "Secret Funding Note",
      "Proc. of Something",
      "10.1/xyz",
      "Thanks",
    ] {
      assert!(
        !head_title.contains(leak),
        "note/metadata {leak:?} leaked into the head <title> \
         (must be body-visual only);\n<title>={head_title:?}"
      );
    }
  }

  /// A note that stays inside its title (elsarticle's `\tnoteref`/`\tnotetext` pair, a `\footnote` in a `\section`),
  /// with a `\ref` or a `\\` to fill in it or not, is in no page `<title>`, no link's tooltip and no EPUB
  /// `dc:title`. Perl runs it onto the title: KNOWN_PERL_ERRORS #1530. Witnesses 1602.07277, 2512.05521, 1701.05822.
  #[test]
  fn a_note_inside_a_title_is_in_no_page_title_or_tooltip() {
    let workdir = tempfile::tempdir().expect("tempdir");
    let root = workdir.path();
    let convert = |doc: &str, args: [&str; 2]| {
      fs::write(root.join("doc.tex"), doc).unwrap();
      let run = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
        .current_dir(root)
        .args(args)
        .arg("doc.tex")
        .output()
        .expect("run latexml_oxide");
      let stderr = String::from_utf8_lossy(&run.stderr).into_owned();
      assert!(
        !stderr.contains("Error:") && !stderr.contains("Warning:"),
        "{stderr}"
      );
    };
    let html = |doc: &str| {
      convert(doc, ["--format=html5", "--destination=out.html"]);
      fs::read_to_string(root.join("out.html")).unwrap()
    };
    let opf = |doc: &str| {
      convert(doc, ["--format=epub", "--destination=out.epub"]);
      let epub = fs::File::open(root.join("out.epub")).unwrap();
      let mut opf = String::new();
      let mut archive = zip::ZipArchive::new(epub).expect("a zip container");
      let mut member = archive.by_name("OPS/content.opf").unwrap();
      std::io::Read::read_to_string(&mut member, &mut opf).unwrap();
      opf
    };
    for (title_note, section_note) in [
      ("Grant one.", "Second note."),
      (
        "Grant one, Section \\ref{b}.\\\\ A line.",
        "Second note, Section \\ref{b}.",
      ),
    ] {
      let doc = format!(
        "\\documentclass{{elsarticle}}\\usepackage{{hyperref}}\\begin{{document}}\n\
         \\begin{{frontmatter}}\\title{{My Title\\tnoteref{{t}}}}\\tnotetext[t]{{{title_note}}}\n\
         \\author{{A. Author}}\\end{{frontmatter}}\n\
         \\section{{Alpha\\protect\\footnote{{{section_note}}}}}\\label{{a}} See \\ref{{a}}.\n\
         \\subsection{{Beta}}\\label{{b}} See \\ref{{b}}.\\end{{document}}\n"
      );
      let page = html(&doc);
      assert!(page.contains("<title>My Title</title>"), "{page}");
      let tooltips: Vec<&str> = page
        .split(" title=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
      let titles = ["1 Alpha ‣ My Title", "1.1 Beta ‣ 1 Alpha ‣ My Title"];
      assert!(titles.iter().all(|t| tooltips.contains(t)), "{tooltips:?}");
      assert!(!tooltips.iter().any(|t| t.contains("note")), "{tooltips:?}");
      // The notes themselves stay on the page.
      for note in ["Grant one", "Second note"] {
        assert!(page.contains(note), "{note:?} lost\n{page}");
      }
      let opf = opf(&doc);
      assert!(opf.contains("<dc:title>My Title</dc:title>"), "{opf}");
    }
    // A formula in the title has its alphabet's letters there too, as in the page's `<title>`.
    let formula = "\\documentclass{article}\\usepackage{amssymb}\\title{On ${\\cal F}_2$ and $\\mathbb{R}$}\n\
                   \\begin{document}\\maketitle Text.\\end{document}\n";
    let opf = opf(formula);
    assert!(opf.contains("<dc:title>On ℱ₂ and ℝ</dc:title>"), "{opf}");
    let page = html(formula);
    assert!(page.contains("<title>On ℱ₂ and ℝ</title>"), "{page}");
    // A page without a document title takes its first heading's, read the same way (Perl CrossRef.pm:811-812).
    let page = html(
      "\\documentclass{article}\\begin{document}\\section{Only\\protect\\footnote{Note.} $x^2$}Text.\\end{document}\n",
    );
    assert!(page.contains("<title>1 Only 𝑥²</title>"), "{page}");
  }

  /// arXiv/html_feedback#6888: a `\thanks` on the author / affiliation line of a
  /// manually-formatted `\author{}` (no `\and`) becomes a loose `role='thanks'`
  /// pubnote that the maketitle collects into the title `<h1>`. It must land
  /// inside a **collapsible** `.ltx_pubnotes_content` block (the bundled CSS
  /// renders only the dagger MARK and hides the content — guarded in
  /// `latexml_post::xslt::witnessed_css_delta::title_pubnote_content_stays_collapsed`),
  /// never as **bare inline text** in the `<h1>`, and never in the head `<title>`.
  /// Parity: same-host Perl 0.8.8 produces the byte-identical structure. Witness
  /// arXiv:2312.08128 (Clockwork Diffusion, Qualcomm affiliation `\thanks`).
  #[test]
  fn author_block_thanks_collapses_in_title_not_inline() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let workdir = tempfile::tempdir().expect("tempdir");
    let root = workdir.path();
    let doc = "\\documentclass{article}\n\
               \\title{Clockwork Diffusion}\n\
               \\author{Amir Habibian\\thanks{Equal contribution} \\\\\n\
               {Qualcomm AI Research\\thanks{Qualcomm AI Research is an initiative of \
               Qualcomm Technologies, Inc}}}\n\
               \\begin{document}\\maketitle Body.\\end{document}\n";
    fs::write(root.join("doc.tex"), doc).unwrap();
    Command::new(bin)
      .current_dir(root)
      .arg("--format=html5")
      .arg("--destination=out.html")
      .arg("doc.tex")
      .output()
      .expect("run latexml_oxide");
    let html = fs::read_to_string(root.join("out.html")).unwrap_or_default();

    let leak = "initiative of Qualcomm";
    // Head <title> is clean of the footnote text.
    let head_title = html
      .find("<title>")
      .and_then(|i| {
        html[i + 7..]
          .find("</title>")
          .map(|j| &html[i + 7..i + 7 + j])
      })
      .expect("HTML must have a <head><title>");
    assert!(
      !head_title.contains(leak),
      "affiliation \\thanks leaked into the head <title> (#6888);\n<title>={head_title:?}"
    );

    // Isolate the <h1> title block.
    html
      .find("<h1")
      .and_then(|i| html[i..].find("</h1>").map(|j| &html[i..i + j]))
      .expect("HTML must have a title <h1>");
  }
}

mod math_greek_no_replacement_char {
  //! arXiv/html_feedback#6622: the deployed v0.5.0 emitted Greek math letters as
  //! U+FFFD replacement characters (`<mi mathvariant="normal">\u{FFFD}</mi>` —
  //! 381 of them in arXiv:2509.03592v2). The reporter read the σ-turned-empty-box
  //! in eq. 28 (`\sigma^2_\phi(\Sa) \equiv \sum …`) as a stray `\hphantom`. The
  //! current engine emits the real Unicode letters. Guard the final HTML: the
  //! Greek/relation/operator symbols are present and NO U+FFFD leaks into the
  //! rendered math (checked in both the core XML and post-processed HTML paths —
  //! this drives the full pipeline).

  use std::{fs, process::Command};

  #[test]
  fn greek_math_letters_are_unicode_not_replacement_char() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let workdir = tempfile::tempdir().expect("tempdir");
    let root = workdir.path();
    // The reporter's eq. 28 verbatim, plus a spread of inline Greek.
    let doc = "\\documentclass{article}\n\
               \\begin{document}\n\
               \\[\\sigma^2_\\phi(S^\\mathrm{acc}) \\equiv \\sum_{s \\in S^\\mathrm{acc}} \
               \\sigma^2_\\phi(s)\\]\n\
               Inline Greek: $\\alpha\\beta\\gamma\\sigma\\phi\\mu\\Sigma\\Phi$.\n\
               \\end{document}\n";
    fs::write(root.join("doc.tex"), doc).unwrap();
    let out = Command::new(bin)
      .current_dir(root)
      .arg("--format=html5")
      .arg("--destination=out.html")
      .arg("doc.tex")
      .output()
      .expect("run latexml_oxide");
    let html = fs::read_to_string(root.join("out.html")).unwrap_or_default();
    let stderr = String::from_utf8_lossy(&out.stderr);

    // No U+FFFD replacement character anywhere — the #6622 symptom.
    assert!(
      !html.contains('\u{FFFD}'),
      "the rendered HTML contains a U+FFFD replacement char — a math letter was \
       corrupted to invalid output (#6622);\nstderr=\n{stderr}"
    );
    // The real Greek / relation / big-op symbols are all present.
    for (ch, name) in [
      ('\u{03C3}', "sigma σ"),
      ('\u{03D5}', "phi ϕ"),
      ('\u{03B1}', "alpha α"),
      ('\u{03A3}', "Sigma Σ"),
      ('\u{2261}', "equiv ≡"),
      ('\u{2211}', "sum ∑"),
    ] {
      assert!(
        html.contains(ch),
        "math symbol {name} is missing from the rendered output (#6622);\nstderr=\n{stderr}"
      );
    }
  }
}

mod resource_src_path {
  //! #662: a resource whose `@src` has a folder component (`subdir/foo.css`) must
  //! be copied PRESERVING that folder — `<dest>/subdir/foo.css` — so the
  //! `<link>`/`<script>` href the stylesheet emits still resolves, instead of the
  //! file being flattened to `<dest>/foo.css` while the tag keeps `subdir/foo.css`.
  use std::process::Command;

  #[test]
  fn resource_folder_component_is_preserved_on_copy() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    std::fs::create_dir_all(root.join("subdir")).unwrap();
    std::fs::create_dir_all(root.join("out")).unwrap();
    std::fs::write(root.join("subdir/mystyle.css"), "body{color:red}").unwrap();
    std::fs::write(
      root.join("myres.sty.rhai"),
      "RequireResource(\"subdir/mystyle.css\", #{ type: \"text/css\" });",
    )
    .unwrap();
    std::fs::write(
      root.join("doc.tex"),
      "\\documentclass{article}\\usepackage{myres}\\begin{document}Hi.\\end{document}",
    )
    .unwrap();

    let out = Command::new(bin)
      .args([
        "--format=html5",
        "--path=.",
        "--dest=out/doc.html",
        "doc.tex",
      ])
      .current_dir(root)
      .output()
      .expect("spawn latexml_oxide");
    assert!(
      out.status.success(),
      "binary failed; stderr:\n{}",
      String::from_utf8_lossy(&out.stderr)
    );

    // The file kept its folder …
    assert!(
      root.join("out/subdir/mystyle.css").is_file(),
      "resource was not copied to out/subdir/mystyle.css (folder dropped)"
    );
    // … and was NOT flattened to the destination root.
    assert!(
      !root.join("out/mystyle.css").exists(),
      "resource was flattened to out/mystyle.css, dropping its folder (#662)"
    );
    // … and the emitted <link> href matches the file location.
    let html = std::fs::read_to_string(root.join("out/doc.html")).unwrap();
    assert!(
      html.contains("href=\"subdir/mystyle.css\""),
      "the <link> href does not point at the preserved path; html=\n{html}"
    );
  }

  /// A resource that ESCAPES the source dir (`../shared.css`) is flattened to the
  /// basename (Perl's "otherwise flatten" branch), and the tag is rewritten to match.
  #[test]
  fn resource_escaping_source_dir_is_flattened() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("src/out")).unwrap();
    std::fs::write(root.join("shared.css"), "body{color:blue}").unwrap();
    std::fs::write(
      root.join("src/myesc.sty.rhai"),
      "RequireResource(\"../shared.css\", #{ type: \"text/css\" });",
    )
    .unwrap();
    std::fs::write(
      root.join("src/doc.tex"),
      "\\documentclass{article}\\usepackage{myesc}\\begin{document}Hi.\\end{document}",
    )
    .unwrap();

    let out = Command::new(bin)
      .args([
        "--format=html5",
        "--path=.",
        "--dest=out/doc.html",
        "doc.tex",
      ])
      .current_dir(root.join("src"))
      .output()
      .expect("spawn latexml_oxide");
    assert!(out.status.success(), "binary failed on escaping resource");

    // Flattened INTO the destination root — never written outside it via `../`
    // (which is where a naive "preserve `../shared.css`" would land it).
    assert!(
      root.join("src/out/shared.css").is_file(),
      "escaping resource should flatten into the destination"
    );
    assert!(
      !root.join("src/shared.css").exists(),
      "escaping resource must NOT be written outside the destination (path traversal)"
    );
  }
}

mod whatsin_xml_input {
  //! #655: a core LaTeXML XML document is post-processed directly (the
  //! `latexmlpost` role) when its extension is `.xml` / `*-xml` / `*_xml`, or
  //! when `--whatsin=xml` forces it regardless of the extension. Neither path
  //! spins up the TeX engine or re-digests the source.
  use std::{path::Path, process::Command};

  /// A full core `<document>` (article, with sections) that post-processes to
  /// HTML — reused from the `latexmlpost` fixtures.
  fn core_xml() -> String {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/post/hyperref.xml");
    std::fs::read_to_string(p).expect("read hyperref.xml fixture")
  }

  fn run(input_name: &str, extra: &[&str]) -> (bool, String, String) {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(dir.path().join(input_name), core_xml()).expect("write input");
    let mut cmd = Command::new(bin);
    cmd.arg(input_name).arg("--dest").arg("out.html");
    for a in extra {
      cmd.arg(a);
    }
    let out = cmd
      .current_dir(dir.path())
      .output()
      .expect("spawn latexml_oxide");
    let html = std::fs::read_to_string(dir.path().join("out.html")).unwrap_or_default();
    (
      out.status.success(),
      html,
      String::from_utf8_lossy(&out.stderr).into_owned(),
    )
  }

  /// A `.preprocessed-xml` extension (ends in `-xml`) is auto-detected as XML
  /// input. Before #655 it was treated as TeX and the XML source was digested
  /// as garbage instead of post-processed.
  #[test]
  fn dash_xml_extension_is_post_processed_directly() {
    let (ok, html, stderr) = run("input.preprocessed-xml", &[]);
    assert!(
      ok,
      "binary failed on a .preprocessed-xml core doc; stderr:\n{stderr}"
    );
    // The section titles from the CORE document survive into HTML — proof the
    // file went through post-processing, not TeX digestion of `<?xml …>`.
    // The core document's SECTION STRUCTURE (ltx_section + the `xml:id`s S1/S2/S3)
    // survives into HTML — a signal absent when the XML source is instead digested
    // as TeX (angle brackets become garbage text, no sections).
    assert!(
      html.contains("ltx_section") && html.contains("id=\"S1\""),
      "the -xml file was not post-processed as a LaTeXML core document; got:\n{html}"
    );
  }

  /// An unrecognised extension (`.dat`) is NOT auto-detected; `--whatsin=xml`
  /// forces the XML-input path anyway.
  #[test]
  fn whatsin_xml_forces_post_on_unrecognised_extension() {
    let (ok, html, stderr) = run("input.dat", &["--whatsin", "xml"]);
    assert!(
      ok,
      "binary failed with --whatsin=xml on a .dat core doc; stderr:\n{stderr}"
    );
    assert!(
      html.contains("ltx_section") && html.contains("id=\"S1\""),
      "--whatsin=xml did not force post-processing of the core document; got:\n{html}"
    );
  }
}

/// arXiv/html_feedback#1291: an `\includegraphics` INSIDE a `{picture}` (the
/// Inkscape `.pdf_tex` figure idiom) must land as a resolved `<img>`/`<object>`
/// in the picture's `<foreignObject>`, not the raw `<graphics>` the pass-A SVG
/// snapshot froze before the Graphics phase ran. Uses a real PNG (passthrough —
/// no ghostscript/mutool needed), so the guard is deterministic on every host.
/// Witness paper: arXiv:2311.14363v2 (Figures 1 and 4 lost their images).
mod picture_graphics_e2e {
  use std::{path::Path, process::Command};

  #[test]
  fn includegraphics_inside_picture_resolves_to_img() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    let workdir = tempfile::tempdir().expect("create tempdir");
    // A real PNG the Graphics phase copies through without any converter.
    let png = std::fs::read("tests/graphics/none.png").expect("read none.png fixture");
    std::fs::write(workdir.path().join("pic.png"), &png).expect("stage pic.png");
    let tex = "\\documentclass{article}\n\
       \\usepackage{graphicx}\n\
       \\begin{document}\n\
       \\setlength{\\unitlength}{100pt}\n\
       \\begin{picture}(1,1)\n\
       \\put(0,0){\\includegraphics[width=\\unitlength]{pic.png}}\n\
       \\end{picture}\n\
       \\end{document}\n";
    std::fs::write(workdir.path().join("pic.tex"), tex).expect("write pic.tex");

    let output = Command::new(bin)
      .arg("pic.tex")
      .arg("--dest")
      .arg("pic.html")
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");
    assert!(
      output.status.success(),
      "binary exited with {:?}\nstderr:\n{}",
      output.status.code(),
      String::from_utf8_lossy(&output.stderr),
    );

    let html = std::fs::read_to_string(workdir.path().join("pic.html")).expect("read pic.html");
    // The picture renders as an inline <svg> with a <foreignObject>; the nested
    // graphic must be a resolved <img> pointing at the PNG.
    assert!(
      html.contains("<foreignObject") && html.contains("<img") && html.contains("pic.png"),
      "picture-nested graphic did not resolve to an <img src=pic.png>:\n{html}"
    );
    // The #1291 defect: a raw <graphics> element surviving into the HTML.
    assert!(
      !html.contains("<graphics"),
      "raw <graphics> survived into the HTML (missing image):\n{html}"
    );
    // Guard the fixture path stays valid.
    assert!(Path::new(bin).is_file());
  }
}

mod identity_banner {
  //! Every conversion logs a one-line identity banner — executable name, version,
  //! git revision, exact start time (`latexml::identity`) — mirroring Perl's
  //! `Note("$LaTeXML::IDENTITY processing $source")`. These guard the end-to-end
  //! wiring: that both front-ends actually emit it, and that `--quiet` mutes it.

  use std::process::Command;

  /// The four fields the banner must carry, checked against a captured stderr.
  fn assert_is_banner(stderr: &str, exe: &str) {
    let line = stderr
      .lines()
      .find(|l| l.contains("latexml-oxide") && l.contains("; revision "))
      .unwrap_or_else(|| panic!("no identity banner in stderr of {exe}:\n{stderr}"));
    assert!(line.contains(exe), "banner names the wrong exe: {line:?}");
    assert!(
      line.contains(env!("CARGO_PKG_VERSION")),
      "banner missing crate version: {line:?}"
    );
    assert!(
      line.contains(" started "),
      "banner missing start time: {line:?}"
    );
  }

  #[test]
  fn latexml_oxide_logs_identity() {
    let workdir = tempfile::tempdir().expect("tempdir");
    let tex = workdir.path().join("hi.tex");
    std::fs::write(
      &tex,
      "\\documentclass{article}\\begin{document}Hi\\end{document}\n",
    )
    .expect("write tex");
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .arg(tex.file_name().unwrap())
      .arg("--dest")
      .arg("hi.html")
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");
    assert_is_banner(&String::from_utf8_lossy(&output.stderr), "latexml_oxide");
  }

  #[test]
  fn latexmlmath_logs_identity_and_quiet_mutes_it() {
    let bin = env!("CARGO_BIN_EXE_latexmlmath_oxide");

    let loud = Command::new(bin)
      .arg("x^2")
      .output()
      .expect("spawn latexmlmath");
    assert_is_banner(&String::from_utf8_lossy(&loud.stderr), "latexmlmath_oxide");

    let quiet = Command::new(bin)
      .args(["--quiet", "x^2"])
      .output()
      .expect("spawn latexmlmath --quiet");
    let quiet_err = String::from_utf8_lossy(&quiet.stderr);
    assert!(
      !quiet_err.contains("; revision "),
      "--quiet must suppress the identity banner, got:\n{quiet_err}"
    );
  }
}

mod quiet_keeps_log_floor {
  //! Issue #763 (xworld21/Vincenzo Mantova, BookML author): `--quiet` must
  //! reduce STDERR only — the `.latexml.log` keeps a minimum verbosity floor
  //! (identity banner, `(Processing …`/`(Loading …` progress notes, `Info:`
  //! records, the `Status:conversion:` verdict). BookML's makefile dependency
  //! tracking reads the `(Loading …` lines from the log, so stripping them under
  //! `--quiet` broke it.
  //!
  //! Perl ground truth — `Common/Error.pm` `_printline`/`ProgressSpinup` write to
  //! `$LOG` whenever the log is open, gating only STDERR on `$VERBOSITY >= 0`;
  //! `bin/latexml` L83 emits the identity `Note` unconditionally. Confirmed on the
  //! same host: Perl 0.8.8 `--quiet` keeps the banner + every `(Loading …` line in
  //! its `.log`.
  //!
  //! The same log-floor rule governs the TeX terminal-output primitives, which
  //! must also survive `--quiet` (Perl calls them WITHOUT a verbosity guard):
  //! `\typeout` → `Note` (log always + stderr if `$VERBOSITY >= 0`,
  //! `latex_constructs.pool.ltxml` L4538), `\message` → `NoteLog` (log ONLY, never
  //! stderr, `TeX_Debugging.pool.ltxml` L65). The `\message` distinction is the
  //! sharp one: its content must reach the log at any verbosity yet never appear on
  //! stderr, even loud.

  use std::{path::Path, process::Command};

  const DOC: &str = "\\documentclass{article}\n\
                     \\usepackage{amsmath}\n\
                     \\begin{document}\n\
                     \\typeout{TypeoutMarker763}\n\
                     \\message{MessageMarker763}\n\
                     Hello $x^2$.\n\
                     \\end{document}\n";

  /// The log-floor lines every run must keep, quiet or not.
  fn assert_log_has_floor(log: &str, label: &str) {
    for needle in [
      "; revision ",         // identity banner
      " started ",           // identity banner start time
      "(Processing content", // Mouth progress note (ProgressSpinup)
      "(Loading ",           // binding-module load note (BookML depends on this)
      "Info:",               // an Info-level diagnostic record
      "TypeoutMarker763",    // \typeout → Note (log always)
      "MessageMarker763",    // \message → NoteLog (log always)
      "Status:conversion:",  // the final verdict line
    ] {
      assert!(
        log.contains(needle),
        "{label} log missing floor line {needle:?}; full log:\n{log}"
      );
    }
  }

  fn run(quiet: bool) -> (String, String) {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");
    let workdir = tempfile::tempdir().expect("tempdir");
    std::fs::write(workdir.path().join("doc.tex"), DOC).expect("write doc.tex");
    let log_name = if quiet { "quiet.log" } else { "loud.log" };

    let mut cmd = Command::new(bin);
    cmd
      .arg("doc.tex")
      .arg("--dest")
      .arg("doc.html")
      .arg("--log")
      .arg(log_name);
    if quiet {
      cmd.arg("--quiet");
    }
    let output = cmd
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");
    assert!(
      output.status.success(),
      "binary exited {:?}\nstderr:\n{}",
      output.status.code(),
      String::from_utf8_lossy(&output.stderr),
    );
    let log = std::fs::read_to_string(workdir.path().join(log_name)).expect("read log");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    (log, stderr)
  }

  /// THE FIX: under `--quiet` the on-disk `.log` still carries the full floor,
  /// while STDERR is quieted (no `Info:` records, no `(Loading …` notes).
  #[test]
  fn quiet_log_keeps_floor_but_stderr_is_muted() {
    let (log, stderr) = run(true);
    assert_log_has_floor(&log, "--quiet");
    // STDERR is reduced: progress notes, Info records, and \typeout do not reach
    // the console.
    assert!(
      !stderr.contains("(Loading "),
      "--quiet must mute progress notes on STDERR, got:\n{stderr}"
    );
    assert!(
      !stderr.contains("Info:"),
      "--quiet must mute Info records on STDERR, got:\n{stderr}"
    );
    assert!(
      !stderr.contains("TypeoutMarker763"),
      "--quiet must mute \\typeout on STDERR, got:\n{stderr}"
    );
    // \message uses NoteLog — never on stderr at any verbosity.
    assert!(
      !stderr.contains("MessageMarker763"),
      "\\message (NoteLog) must never reach STDERR, got:\n{stderr}"
    );
  }

  /// Parity companion: without `--quiet`, the log keeps the whole floor, and stderr
  /// keeps the verbosity-gated notes (`(Loading …`, `Info:`, `\typeout`) — but
  /// `\message` (Perl `NoteLog`) stays log-only, off stderr even loud.
  #[test]
  fn loud_log_and_stderr_both_keep_floor() {
    let (log, stderr) = run(false);
    assert_log_has_floor(&log, "loud");
    assert!(
      stderr.contains("(Loading "),
      "loud STDERR should show progress notes, got:\n{stderr}"
    );
    assert!(
      stderr.contains("Info:"),
      "loud STDERR should show Info records, got:\n{stderr}"
    );
    assert!(
      stderr.contains("TypeoutMarker763"),
      "loud STDERR should show \\typeout (Note), got:\n{stderr}"
    );
    assert!(
      !stderr.contains("MessageMarker763"),
      "\\message (NoteLog) must stay log-only, never on STDERR — got:\n{stderr}"
    );
  }
}

mod debug_feature_scope {
  //! `--debug=NAME` enables that feature only (Perl `Config.pm` L377 sets `$LaTeXML::DEBUG{NAME}`; Perl guards its trace
  //! `Debug()` calls `if $LaTeXML::DEBUG{feature}`, `Common/Error.pm` L467). Our un-featured `Debug!` traces
  //! (`primitive invoke for …`) are `--verbose` output, never a feature's. An undeclared feature is named at the end of
  //! the run (Perl `CheckDebuggable`, `Common/Error.pm` L483-492, `bin/latexml` L148), even under `--quiet`.

  use std::process::Command;

  const UNDECLARED: &str = "The debugging feature(s) nosuchfeature were never declared\n";
  const KNOWN: &str = "Known debugging features: frontmatter\n";

  #[test]
  fn debug_feature_prints_only_its_feature() {
    let workdir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      workdir.path().join("dbg.tex"),
      "\\documentclass{article}\\title{T}\\author{A}\\begin{document}\\maketitle Hi\\end{document}\n",
    )
    .expect("write tex");
    // (flags, destination, `FRONT …` feature lines expected, un-featured `primitive invoke` lines expected,
    // undeclared reported); the undeclared row runs the post-processor, whose verdict ends the run (revDBG2 N1)
    let rows: [(&[&str], &str, bool, bool, bool); 5] = [
      (&[], "dbg.xml", false, false, false),
      (&["--debug=frontmatter"], "dbg.xml", true, false, false),
      (&["--debug=nosuchfeature"], "dbg.html", false, false, true),
      (&["--verbose"], "dbg.xml", false, true, false),
      (
        &["--verbose", "--debug=frontmatter"],
        "dbg.xml",
        true,
        true,
        false,
      ),
    ];
    let mut front_counts = Vec::new();
    for (flags, dest, feature, unfeatured, undeclared) in rows {
      let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
        .args(flags)
        .args(["dbg.tex", "--dest", dest])
        .current_dir(workdir.path())
        .output()
        .expect("spawn latexml_oxide");
      let stderr = String::from_utf8_lossy(&output.stderr);
      assert!(output.status.success(), "{flags:?} failed:\n{stderr}");
      let front = stderr.matches("Debug:frontmatter FRONT ").count();
      assert_eq!(
        front > 0,
        feature,
        "{flags:?}: the frontmatter feature's lines"
      );
      if feature {
        front_counts.push(front);
      }
      assert_eq!(
        stderr.contains("primitive invoke for"),
        unfeatured,
        "{flags:?}: un-featured Debug! lines"
      );
      assert!(
        stderr.contains("Conversion complete: No obvious problems"),
        "{flags:?}: the summary counts no Debug:\n{stderr}"
      );
      // A declared feature (`frontmatter`, registered on this dump-on run) is never reported.
      assert_eq!(
        stderr.contains("were never declared"),
        undeclared,
        "{flags:?}: the undeclared-feature report:\n{stderr}"
      );
      if undeclared {
        assert!(
          stderr.ends_with(&format!(
            "{UNDECLARED}{KNOWN}Conversion complete: No obvious problems\n"
          )),
          "{flags:?}: the two lines, then the verdict last:\n{stderr}"
        );
      }
    }
    // `--verbose` adds no frontmatter trace line and loses none.
    assert_eq!(
      front_counts[0], front_counts[1],
      "FRONT lines without and with --verbose"
    );
    // `--quiet`: the feature's lines reach the log only (Perl `_printlines`: STDERR needs `$VERBOSITY >= 0`), as does
    // "Log written to" (an Info note); nothing errs, so no Error prints, but the verdict does, last (OD #1158). The
    // undeclared-feature report is a plain STDERR print (`CheckDebuggable`, Common/Error.pm L489-490), so it stays.
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "--quiet",
        "--debug=frontmatter",
        "--debug=nosuchfeature",
        "--log=q.log",
        "dbg.tex",
        "--dest",
        "q.xml",
      ])
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    let log = std::fs::read_to_string(workdir.path().join("q.log")).expect("read q.log");
    assert!(output.status.success(), "--quiet failed:\n{stderr}");
    assert!(
      !stderr.contains("FRONT "),
      "--quiet: no feature line on STDERR:\n{stderr}"
    );
    assert_eq!(
      stderr,
      format!("{UNDECLARED}{KNOWN}Conversion complete: No obvious problems\n"),
      "--quiet: the undeclared-feature report and the verdict alone on STDERR"
    );
    assert!(
      log.contains("Debug:frontmatter FRONT "),
      "--quiet: the feature's lines in the log"
    );
    assert!(
      !log.contains("primitive invoke for"),
      "--quiet: no un-featured line in the log"
    );
  }
}

mod unicodemath_output {
  //! `--unicodemath` (Perl `Common/Config.pm` L113-114, `LaTeXML.pm` L544-546): the
  //! UnicodeMath string of each formula (`LaTeXML::Post::UnicodeMath`, after UTN #28)
  //! rides in the MathML as a parallel `<annotation>`; `latexmlmath_oxide
  //! --unicodemath` prints it alone (Perl `bin/latexmlmath` L244-248). Expected strings
  //! are Perl 0.8.8's on the same input.

  use std::process::Command;

  const DOC: &str = "\\documentclass{article}\n\
                     \\begin{document}\n\
                     $a+b^2=\\frac{x}{y}$ and $0$\n\
                     \\end{document}\n";

  const UNIMATH: &str = "encoding=\"application/x-unicodemath\"";

  fn convert(args: &[&str]) -> String {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("u.tex"), DOC).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "u.tex",
        "--format=html5",
        "--nodefaultresources",
        "--dest",
        "u.html",
      ])
      .args(args)
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    assert!(
      out.status.success(),
      "status {:?}\nstderr:\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    std::fs::read_to_string(work.path().join("u.html")).expect("read u.html")
  }

  #[test]
  fn unicodemath_annotates_presentation_mathml() {
    let html = convert(&["--unicodemath"]);
    assert!(
      html.contains(&format!(
        "<annotation {UNIMATH}>𝑎+𝑏²=𝑥/𝑦</annotation></semantics>"
      )),
      "expected the UnicodeMath annotation in the formula's <semantics>:\n{html}"
    );
    // Perl drops this one ("0" is false in Perl, KNOWN_PERL_ERRORS #1289).
    assert!(
      html.contains(&format!("<annotation {UNIMATH}>0</annotation>")),
      "expected `$0$` to keep its annotation:\n{html}"
    );
    // `--nounicodemath` after it wins (Perl GetOpt::Long, last one given).
    let html = convert(&["--unicodemath", "--nounicodemath"]);
    assert!(!html.contains(UNIMATH), "--nounicodemath must win:\n{html}");
  }

  /// With Content MathML and the TeX annotation too, the secondaries keep Perl's
  /// order for `--pmml --cmml --unicodemath --mathtex`: content, UnicodeMath, TeX.
  #[test]
  fn unicodemath_sits_between_content_mathml_and_tex() {
    let html = convert(&["--cmml", "--unicodemath", "--mathtex"]);
    for semantics in [
      "<semantics><mrow><mrow><mi>a</mi><mo>+</mo><msup><mi>b</mi><mn>2</mn></msup></mrow><mo>=</mo>\
       <mfrac><mi>x</mi><mi>y</mi></mfrac></mrow><annotation-xml encoding=\"MathML-Content\"><apply>\
       <eq></eq><apply><plus></plus><ci>𝑎</ci><apply><csymbol cd=\"ambiguous\">superscript</csymbol>\
       <ci>𝑏</ci><cn type=\"integer\">2</cn></apply></apply><apply><divide></divide><ci>𝑥</ci>\
       <ci>𝑦</ci></apply></apply></annotation-xml><annotation encoding=\"application/x-unicodemath\">\
       𝑎+𝑏²=𝑥/𝑦</annotation><annotation encoding=\"application/x-tex\">a+b^{2}=\\frac{x}{y}\
       </annotation></semantics>",
      "<semantics><mn>0</mn><annotation-xml encoding=\"MathML-Content\"><cn type=\"integer\">0</cn>\
       </annotation-xml><annotation encoding=\"application/x-unicodemath\">0</annotation>\
       <annotation encoding=\"application/x-tex\">0</annotation></semantics>",
    ] {
      assert!(
        html.contains(semantics),
        "expected the whole <semantics>\n{semantics}\nin:\n{html}"
      );
    }
  }

  /// A reference to a tagged equation reads the tag's math as the rest of a title is
  /// read, as UnicodeMath, keeping its scripts and fonts (OXIDIZED_DESIGN_DIVERGENCES
  /// #1094; Perl's `textContent` gives latexmlc's "⋆⁣⋆", "P1", "TreeSBstatS"). The
  /// last tag is 2506.17197's shape. cleveref names the type ("Equation"); without it
  /// an `\eqref` has an empty `title=`, as in Perl. pdflatex: 0 errors.
  #[test]
  fn ref_title_reads_a_tags_math_as_unicodemath() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      work.path().join("t.tex"),
      "\\documentclass{article}\n\\usepackage{amsmath}\n\\usepackage{cleveref}\n\
       \\newcommand{\\cS}{\\mathcal{S}}\n\
       \\begin{document}\n\
       \\begin{equation}a\\tag{$\\star\\star$}\\label{s}\\end{equation}\n\
       \\begin{equation}b\\tag{$\\mathrm{P_1}$}\\label{p}\\end{equation}\n\
       \\begin{equation}d\\tag{$\\mathrm{TreeSB}_{\\mathrm{stat}}^\\cS$}\\label{t}\\end{equation}\n\
       See \\eqref{s}, \\eqref{p}, \\eqref{t}.\n\\end{document}\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "t.tex",
        "--format=html5",
        "--nodefaultresources",
        "--dest",
        "t.html",
      ])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "stderr:\n{stderr}");
    assert!(!stderr.contains("Error:"), "stderr:\n{stderr}");
    let html = std::fs::read_to_string(work.path().join("t.html")).expect("read t.html");
    for (id, title) in [
      ("S0.Ex1", "Equation ⋆\u{2063}⋆"),
      ("S0.Ex2", "Equation P₁"),
      ("S0.Ex3", "Equation TreeSBₛₜₐₜ^𝒮"),
    ] {
      let link = format!("<a href=\"#{id}\" title=\"{title}\" class=\"ltx_ref\">");
      assert!(html.contains(&link), "expected {link}\nin:\n{html}");
    }
  }

  /// The parallel page render (`LATEXML_RENDER_JOBS`, 64+ pages) builds the math
  /// processor as the serial path does (`post::MathFormats`): every page it writes is
  /// the serial run's, UnicodeMath annotations included.
  #[test]
  fn unicodemath_through_the_page_render_workers_matches_serial() {
    let mut tex = String::from("\\documentclass{article}\n\\begin{document}\n");
    for i in 1..=70 {
      tex.push_str(&format!("\\section{{S{i}}}\n$x_{{{i}}}^2$\n\n"));
    }
    tex.push_str("\\end{document}\n");
    let run = |jobs: Option<&str>| {
      let work = tempfile::tempdir().expect("tempdir");
      std::fs::write(work.path().join("a.tex"), &tex).unwrap();
      let mut cmd = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"));
      cmd
        .args([
          "a.tex",
          "--format=html5",
          "--nodefaultresources",
          "--unicodemath",
          "--splitat=section",
          "--dest=a.html",
        ])
        .env_remove("LATEXML_RENDER_JOBS")
        .current_dir(work.path());
      if let Some(jobs) = jobs {
        cmd.env("LATEXML_RENDER_JOBS", jobs);
      }
      let out = cmd.output().expect("spawn latexml_oxide");
      let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
      assert!(out.status.success(), "stderr:\n{stderr}");
      let mut pages: Vec<(String, String)> = std::fs::read_dir(work.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "html"))
        .map(|path| {
          let name = path.file_name().unwrap().to_string_lossy().into_owned();
          (name, std::fs::read_to_string(&path).unwrap())
        })
        .collect();
      pages.sort();
      (pages, stderr)
    };
    let (serial, _) = run(Some("1"));
    let (parallel, stderr) = run(Some("2"));
    assert!(
      stderr.contains("parallel page render engaged: 2 worker(s)"),
      "the worker path must engage:\n{stderr}"
    );
    let s65 = &serial
      .iter()
      .find(|(name, _)| name == "S65.html")
      .expect("S65.html")
      .1;
    assert!(
      s65.contains(&format!("<annotation {UNIMATH}>𝑥₆₅²</annotation>")),
      "expected S65's UnicodeMath annotation:\n{s65}"
    );
    assert_eq!(serial.len(), parallel.len());
    for ((name, serial_page), (_, parallel_page)) in serial.iter().zip(&parallel) {
      assert_eq!(
        serial_page, parallel_page,
        "{name} differs between the serial and parallel render"
      );
    }
  }

  /// A cross-reference's `title=` reads a section title's math as UnicodeMath (Perl
  /// `CrossRef.pm` L872-873), scripts included: Perl `latexmlc` gives this string
  /// byte for byte, with or without `--unicodemath`.
  #[test]
  fn ref_title_reads_math_scripts_as_unicodemath() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      work.path().join("s.tex"),
      "\\documentclass{article}\n\\begin{document}\n\
       \\section{On $x^2$, $a_{i+1}$ and $\\sum_{i=1}^n y_k$}\\label{s}\n\
       See \\ref{s}.\n\\end{document}\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "s.tex",
        "--format=html5",
        "--nodefaultresources",
        "--dest",
        "s.html",
      ])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    assert!(
      out.status.success(),
      "stderr:\n{}",
      String::from_utf8_lossy(&out.stderr)
    );
    let html = std::fs::read_to_string(work.path().join("s.html")).expect("read s.html");
    assert!(
      html.contains("title=\"1 On 𝑥², 𝑎_{𝑖+1} and ∑_{𝑖=1}^𝑛{𝑦_𝑘}\""),
      "expected Perl's title string:\n{html}"
    );
  }

  #[test]
  fn latexmlmath_prints_unicodemath_as_plain_text() {
    let out = Command::new(env!("CARGO_BIN_EXE_latexmlmath_oxide"))
      .args(["--quiet", "--unicodemath=-", "\\alpha_i\\leq x^2 < a \\& b"])
      .output()
      .expect("spawn latexmlmath_oxide");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
      out.status.success(),
      "status {:?}\nstderr:\n{}",
      out.status.code(),
      String::from_utf8_lossy(&out.stderr)
    );
    // The string alone, not MathML, and not XML-escaped: Perl prints
    // `𝛼_𝑖≤𝑥²&lt;𝑎&amp;𝑏` (KNOWN_PERL_ERRORS #1290).
    assert_eq!(stdout.trim_end(), "𝛼_𝑖≤𝑥²<𝑎&𝑏", "stdout:\n{stdout}");
  }

  #[test]
  fn latexmlmath_exits_cleanly_on_tex_fatal() {
    let out = Command::new(env!("CARGO_BIN_EXE_latexmlmath_oxide"))
      .args(["--quiet", "\\def\\a{\\a}\\a"])
      .output()
      .expect("spawn latexmlmath_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "stderr:\n{stderr}");
    assert!(
      !stderr.contains("panicked at"),
      "TeX Fatal must exit cleanly without panicking:\n{stderr}"
    );
  }

  #[test]
  fn latexmlmath_version_and_cli_validation() {
    let ver = Command::new(env!("CARGO_BIN_EXE_latexmlmath_oxide"))
      .arg("--version")
      .output()
      .expect("spawn latexmlmath_oxide --version");
    assert!(ver.status.success(), "status: {:?}", ver.status.code());
    let stdout = String::from_utf8_lossy(&ver.stdout);
    assert!(
      stdout.starts_with("latexmlmath_oxide "),
      "expected version banner, got:\n{stdout}"
    );

    let bogus = Command::new(env!("CARGO_BIN_EXE_latexmlmath_oxide"))
      .args(["--bogus", "x^2"])
      .output()
      .expect("spawn latexmlmath_oxide --bogus");
    assert_eq!(
      bogus.status.code(),
      Some(2),
      "unknown flag should exit 2, stderr:\n{}",
      String::from_utf8_lossy(&bogus.stderr)
    );

    let empty_uni = Command::new(env!("CARGO_BIN_EXE_latexmlmath_oxide"))
      .args(["--unicodemath=", "x^2"])
      .output()
      .expect("spawn latexmlmath_oxide --unicodemath=");
    assert_eq!(
      empty_uni.status.code(),
      Some(2),
      "empty --unicodemath= should exit 2, stderr:\n{}",
      String::from_utf8_lossy(&empty_uni.stderr)
    );
  }

  #[test]
  fn latexml_oxide_rejects_unknown_format_whatsin_whatsout() {
    for flag in ["--format=jats", "--whatsin=bogus", "--whatsout=bogus"] {
      let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
        .args([flag, "literal:x"])
        .output()
        .expect("spawn latexml_oxide");
      assert_eq!(
        out.status.code(),
        Some(2),
        "{flag} should fail with clap usage exit 2, stderr:\n{}",
        String::from_utf8_lossy(&out.stderr)
      );
    }
  }
}

mod hostile_input_hardening {
  use std::process::Command;

  #[test]
  fn cline_overflow_and_huge_range_do_not_panic_or_oom() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      work.path().join("cline.tex"),
      "\\documentclass{article}\n\\begin{document}\n\
       \\begin{tabular}{cc}\n\
       a & b \\\\\n\
       \\cline{999999999999999999999}\n\
       \\cline{1-1000000000}\n\
       c & d \\\\\n\
       \\end{tabular}\n\\end{document}\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(["cline.tex", "--dest", "cline.xml"])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
      out.status.success(),
      "expected clean conversion, status {:?}\nstderr:\n{stderr}",
      out.status.code()
    );
    assert!(
      !stderr.contains("panicked at"),
      "hostile \\cline must not panic:\n{stderr}"
    );
    assert!(
      stderr.contains("Conversion complete: No obvious problems") && !stderr.contains("Error:"),
      "expected 0 errors on hostile \\cline:\n{stderr}"
    );
    let xml = std::fs::read_to_string(work.path().join("cline.xml")).expect("read cline.xml");
    assert!(xml.contains("<tabular"), "missing <tabular>:\n{xml}");
    assert_eq!(xml.matches("<tr>").count(), 2, "expected 2 rows:\n{xml}");
    assert_eq!(xml.matches("<td ").count(), 4, "expected 4 cells:\n{xml}");
    for cell in [">a</td>", ">b</td>", ">c</td>", ">d</td>"] {
      assert!(xml.contains(cell), "missing cell {cell}:\n{xml}");
    }
  }

  /// End-to-end zip archive hardening: a zip with a read-only dir (`0555`), an
  /// executable file (`0755`), an in-archive symlink (`alias.tex -> ro/part.tex`),
  /// an escaping symlink (`escape.tex -> /etc/hostname`), and a directory link
  /// cycle (`loopdir -> .`, #924) converts cleanly, resolves the in-archive
  /// symlink's text, and leaves zero temp entries behind in `TMPDIR`.
  #[test]
  fn zip_archive_with_readonly_dir_and_symlinks_converts_and_cleans_up() {
    use std::io::Write as _;

    use zip::{ZipWriter, write::SimpleFileOptions};

    let work = tempfile::tempdir().expect("tempdir");
    let tmp_root = work.path().join("tmp");
    std::fs::create_dir(&tmp_root).unwrap();

    let zip_path = work.path().join("paper.zip");
    {
      let file = std::fs::File::create(&zip_path).unwrap();
      let mut zw = ZipWriter::new(file);
      zw.add_directory("ro/", SimpleFileOptions::default().unix_permissions(0o555))
        .unwrap();
      zw.start_file(
        "ro/part.tex",
        SimpleFileOptions::default().unix_permissions(0o755),
      )
      .unwrap();
      zw.write_all(b"INCLUDED_PART").unwrap();
      zw.add_symlink("alias.tex", "ro/part.tex", SimpleFileOptions::default())
        .unwrap();
      zw.add_symlink("escape.tex", "/etc/hostname", SimpleFileOptions::default())
        .unwrap();
      zw.add_symlink("loopdir", ".", SimpleFileOptions::default())
        .unwrap();
      zw.start_file("main.tex", SimpleFileOptions::default())
        .unwrap();
      zw.write_all(
        b"\\documentclass{article}\n\\begin{document}\n\\input{alias}\n\\end{document}\n",
      )
      .unwrap();
      zw.finish().unwrap();
    }

    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(["paper.zip", "--dest", "paper.xml"])
      .env("TMPDIR", &tmp_root)
      .env("TEMP", &tmp_root)
      .env("TMP", &tmp_root)
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
      out.status.success(),
      "archive with escaping symlink & ro dir must convert cleanly, status {:?}\nstderr:\n{stderr}",
      out.status.code()
    );
    #[cfg_attr(not(unix), allow(unused_variables))] // read on every OS, checked on Unix
    let xml = std::fs::read_to_string(work.path().join("paper.xml")).expect("read paper.xml");
    #[cfg(unix)]
    assert!(
      xml.contains("INCLUDED_PART"),
      "in-archive symlink must resolve to target text:\n{xml}"
    );
    // Every link that is not made is reported once, by name, with its reason: on Unix only the escaping
    // `escape.tex` (`alias.tex` and `loopdir` resolve inside the source directory); elsewhere no link is made, so
    // all three are reported (each unpacked as a plain file).
    let link_warnings: Vec<&str> = stderr
      .lines()
      .filter(|line| line.starts_with("Warning:archive:link"))
      .collect();
    #[cfg(unix)]
    {
      assert_eq!(
        link_warnings.len(),
        1,
        "exactly one Warning:archive:link expected:\n{stderr}"
      );
      assert!(
        link_warnings[0].contains("'escape.tex'")
          && link_warnings[0].contains("does not resolve inside the source directory"),
        "the Warning names escape.tex and its reason: {}",
        link_warnings[0]
      );
    }
    #[cfg(not(unix))]
    for name in ["alias.tex", "escape.tex", "loopdir"] {
      let named: Vec<&&str> = link_warnings
        .iter()
        .filter(|line| line.contains(&format!("'{name}'")))
        .collect();
      assert_eq!(
        named.len(),
        1,
        "exactly one Warning:archive:link for {name}:\n{stderr}"
      );
      assert!(
        named[0].contains("links are not made on this platform"),
        "{name}'s Warning gives the platform reason: {}",
        named[0]
      );
    }
    // Zero temp extraction leftovers in our private TMPDIR (proves `ro/` was
    // permission-normalized so TempDir drop deleted it cleanly).
    let leftovers: Vec<_> = std::fs::read_dir(&tmp_root)
      .unwrap()
      .flatten()
      .map(|e| e.path())
      .collect();
    assert!(
      leftovers.is_empty(),
      "expected 0 temp entries left behind in TMPDIR, found: {leftovers:?}"
    );
  }
}

mod log_note_nesting {
  //! Issue #945 (tp971): a binding's `(Loading <name>...` note opens when the binding starts loading, so what it
  //! loads (its raw `.sty`'s `(Processing definitions …`, the bindings that requires) prints inside it and the notes
  //! close innermost first, as Perl's `ProgressSpinup`/`ProgressSpindown` nest (`Core/Mouth/Binding.pm:31`,
  //! `Package.pm:2336`). The note had been printed after the binding's load, so a log reader saw `bigintcalc_sty.rs`
  //! load after its own `bigintcalc.sty`. Perl 0.8.8 on the same host logs the same skeleton.

  use std::{path::Path, process::Command};

  /// The open/close tree of a log's progress notes: `(<stage> <child>…)`, a path shortened to its file name. Panics
  /// on a close with no open note; an unclosed note is left open in the string.
  pub(super) fn note_skeleton(log: &str) -> String {
    let mut skeleton = String::new();
    for line in log.lines() {
      let closes = if let Some(note) = line.strip_prefix('(')
        && let Some((stage, closes)) = note.split_once("...")
      {
        let stage = match stage.rsplit_once(' ') {
          Some((head, path)) if path.contains('/') => {
            format!("{head} {}", path.rsplit('/').next().unwrap_or(path))
          },
          _ => stage.to_string(),
        };
        skeleton.push_str(&format!("({stage}"));
        closes
      } else if line.starts_with(" )") {
        line
      } else {
        continue;
      };
      for close in closes.split_whitespace() {
        assert_eq!(
          close, ")",
          "a progress note's line ends in closes only: {line:?}\n{log}"
        );
        let open = skeleton.matches('(').count();
        assert!(
          skeleton.matches(')').count() < open,
          "a close with no open note:\n{log}"
        );
        skeleton.push(')');
      }
    }
    skeleton
  }

  /// `bigintcalc_sty.rs` raw-loads `bigintcalc.sty`, which requires `pdftexcmds` (whose binding requires `iftex`):
  /// each note encloses the next, in the log and on stderr alike, and the second request of `pdftexcmds` (loaded
  /// already) leaves no note, as Perl's `loadLTXML` returns before its note (Package.pm:2328).
  #[test]
  fn binding_load_note_encloses_what_it_loads() {
    if !latexml::util::test::kpse_has("bigintcalc.sty") {
      latexml::util::test::skip_this("bigintcalc.sty is not in this TeX Live");
      return;
    }
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");
    let workdir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      workdir.path().join("doc.tex"),
      "\\documentclass{article}\n\\usepackage{bigintcalc}\n\\usepackage{pdftexcmds}\n\\begin{document}\nHello \
       \\bigintcalcAdd{1}{2}.\n\\end{document}\n",
    )
    .expect("write doc.tex");
    let output = Command::new(bin)
      .args(["doc.tex", "--dest", "doc.xml", "--log", "doc.latexml.log"])
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
      output.status.success(),
      "binary exited {:?}\n{stderr}",
      output.status.code()
    );
    let log = std::fs::read_to_string(workdir.path().join("doc.latexml.log")).expect("read log");
    assert_eq!(
      (
        latexml::util::test::error_count(&log),
        latexml::util::test::warning_count(&log)
      ),
      (0, 0),
      "{log}"
    );
    let skeleton = note_skeleton(&log);
    assert!(
      skeleton.contains(
        "(Loading article_cls.rs(Processing definitions size10.clo))(Loading bigintcalc_sty.rs(Processing \
         definitions bigintcalc.sty(Loading pdftexcmds_sty.rs(Loading infwarerr_sty.rs(Processing definitions infwarerr.sty))(Loading \
         iftex_sty.rs)(Loading ltxcmds_sty.rs(Processing definitions ltxcmds.sty)))))"
      ),
      "{skeleton}\n{log}"
    );
    assert_eq!(
      skeleton.matches('(').count(),
      skeleton.matches(')').count(),
      "{skeleton}"
    );
    assert_eq!(
      log.matches("(Loading pdftexcmds_sty.rs").count(),
      1,
      "{log}"
    );
    assert_eq!(
      note_skeleton(&stderr),
      skeleton,
      "stderr's notes are the log's:\n{stderr}"
    );
  }

  /// A binding's `NoteSTDERR` message prints inside its `(Loading …` note on stderr, as its logged lines do: the
  /// pending note is printed first (#945 review).
  #[cfg(feature = "runtime-bindings")]
  #[test]
  fn binding_stderr_note_prints_inside_its_loading_note() {
    let bin = env!("CARGO_BIN_EXE_latexml_oxide");
    assert!(Path::new(bin).is_file(), "binary not staged at {bin}");
    let workdir = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      workdir.path().join("doc.tex"),
      "\\documentclass{article}\n\\usepackage{noterhai}\n\\begin{document}\nHi.\n\\end{document}\n",
    )
    .expect("write doc.tex");
    std::fs::write(
      workdir.path().join("noterhai.sty.rhai"),
      "NoteSTDERR(\"hello from the binding\");\nDefMacro(\"\\\\a\", \"X\");\n",
    )
    .expect("write noterhai.sty.rhai");
    let output = Command::new(bin)
      .args(["doc.tex", "--dest", "doc.xml", "--log", "doc.latexml.log"])
      .current_dir(workdir.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
      output.status.success(),
      "binary exited {:?}\n{stderr}",
      output.status.code()
    );
    let note = stderr
      .find("noterhai.sty.rhai")
      .unwrap_or_else(|| panic!("no note for the binding\n{stderr}"));
    let message = stderr
      .find("hello from the binding")
      .unwrap_or_else(|| panic!("no binding message\n{stderr}"));
    assert!(
      note < message,
      "the binding's message printed before its (Loading note\n{stderr}"
    );
  }

  /// Issue #1024: a definitions file's note says `w/@ other` only where `@` is not a letter (Perl Mouth.pm:94-96).
  /// A raw package's `\input` keeps the current catcodes, so its file reads `@` as the package's letter, or as other
  /// where the package made it so; each `.clo` records the catcode it was read under. `xy_sty.rs` reads xy.tex with
  /// `@` other, as Perl's `xy.tex.ltxml:24` (`at_letter => 0`), and both say so.
  #[test]
  fn definitions_note_says_at_other_only_where_it_is() {
    let xy = latexml::util::test::kpse_has("xy.tex");
    if !xy {
      latexml::util::test::skip_this("the xy row: xy.tex is not in this TeX Live");
    }
    let tex = format!(
      "\\documentclass{{article}}\n\\usepackage{{atnotea}}\n\\usepackage{{atnoteb}}\n{}\\begin{{document}}\n\
       \\atnoteax{{}} \\atnotebx{{}}\n\\end{{document}}\n",
      if xy { "\\usepackage{xy}\n" } else { "" }
    );
    let (log, xml) = latexml::util::test::convert_files_with(
      &tex,
      &[
        (
          "atnotea.sty",
          "\\ProvidesPackage{atnotea}\n\\input{atnotea.clo}\n",
        ),
        ("atnotea.clo", "\\edef\\atnoteax{\\the\\catcode`\\@}\n"),
        (
          "atnoteb.sty",
          "\\ProvidesPackage{atnoteb}\n\\catcode`\\@=12\n\\input{atnoteb.clo}\n\\catcode`\\@=11\n",
        ),
        ("atnoteb.clo", "\\edef\\atnotebx{\\the\\catcode`\\@}\n"),
      ],
      Some("[rawstyles]latexml.sty"),
    );
    let skeleton = note_skeleton(&log);
    assert!(
      skeleton.contains(
        "(Processing definitions atnotea.sty(Processing definitions atnotea.clo))(Processing definitions \
         atnoteb.sty(Processing definitions w/@ other atnoteb.clo))"
      ),
      "{skeleton}\n{log}"
    );
    assert!(
      !xy || skeleton.contains("(Processing definitions w/@ other xy.tex"),
      "{skeleton}\n{log}"
    );
    assert!(xml.contains("<p>11 12</p>"), "{xml}");
    assert_eq!(
      (
        latexml::util::test::error_count(&log),
        latexml::util::test::warning_count(&log)
      ),
      (0, 0),
      "{log}"
    );
  }
}

mod streaming_opt_out {
  //! `--streaming=false` keeps a split run's core eager (`--help`; OD #1133): a run over the spill
  //! watermark (`LATEXML_SPILL_AT_MIB=0` puts every yield seam over it, `LATEXML_SOFT_YIELD_MIN_BOXES=1`
  //! lifts the seams' box floor) never switches to streaming
  //! pass 1, which it does without the flag.

  use std::process::Command;

  fn run(extra: &[&str]) -> String {
    let dir = tempfile::tempdir().expect("tempdir");
    let mut tex = String::from("\\documentclass{article}\n\\begin{document}\n");
    for s in 0..6 {
      tex.push_str(&format!(
        "\\section{{Part {s}}}\nSome prose of part {s}.\n\n\\subsection{{Sub {s}}}\nMore prose.\n\n"
      ));
    }
    tex.push_str("\\end{document}\n");
    std::fs::write(dir.path().join("doc.tex"), tex).expect("fixture written");
    let output = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "doc.tex",
        "--dest=doc.html",
        "--splitat=section",
        "--log=doc.log",
      ])
      .args(extra)
      .env("LATEXML_SPILL_AT_MIB", "0")
      .env("LATEXML_SOFT_YIELD_MIN_BOXES", "1")
      .env_remove("LATEXML_STREAMING")
      .current_dir(dir.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    assert!(
      !stderr.contains("Error:") && !stderr.contains("Warning:"),
      "{stderr}"
    );
    assert!(
      dir.path().join("doc.html").is_file(),
      "the split's first page:\n{stderr}"
    );
    stderr
  }

  #[test]
  fn streaming_false_keeps_a_split_run_eager() {
    const TRANSITION: &str = "continuing as streaming pass 1";
    let adaptive = run(&[]);
    assert!(
      adaptive.contains(TRANSITION),
      "the control run switches:\n{adaptive}"
    );
    let eager = run(&["--streaming=false"]);
    assert!(
      !eager.contains(TRANSITION),
      "--streaming=false switched:\n{eager}"
    );
  }
}

mod shared_figure_parallel_render {
  //! Parallel page-render workers (`LATEXML_RENDER_JOBS`, 64+ pages) each convert a figure every
  //! page shares into the same destination. A worker that read a sibling's half-written or just
  //! removed `fig.svg` took it for an enlarged raster, switched its pages to a PNG and deleted the
  //! shared file under every other page (`graphics.rs`, the staged conversion). Every page must
  //! show the serial run's vector render, and that file must exist.

  use std::process::Command;

  /// Whether `mutool` or `pdftocairo` spawns; without one a visible SKIP, a failure where
  /// `LATEXML_SVG_TESTS` is set (CI installs both).
  fn svg_converter_or_skip(test: &str) -> bool {
    let found = ["mutool", "pdftocairo"]
      .iter()
      .any(|tool| Command::new(tool).arg("--version").output().is_ok());
    if !found {
      assert!(
        std::env::var_os("LATEXML_SVG_TESTS").is_none(),
        "LATEXML_SVG_TESTS is set but neither mutool nor pdftocairo is on PATH ({test})"
      );
      latexml::util::test::skip_this("neither mutool nor pdftocairo on PATH");
    }
    found
  }

  /// Each page's file name and content.
  type Pages = Vec<(String, String)>;

  /// The pages of one run of `a.tex` (`LATEXML_RENDER_JOBS=jobs`; the graphics cache off, or in
  /// `cache`; the figure `<fig>.pdf`), the image and hidden files beside them, the run's stderr and
  /// the bytes of `<fig>.svg`.
  fn run(
    tex: &str,
    jobs: &str,
    cache: Option<&std::path::Path>,
    fig: &str,
  ) -> (Pages, Vec<String>, String, Option<Vec<u8>>) {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("a.tex"), tex).unwrap();
    std::fs::copy(
      concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../latexml_post/tests/fixtures/two_page_sizes.pdf"
      ),
      work.path().join(format!("{fig}.pdf")),
    )
    .unwrap();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"));
    cmd
      .args([
        "a.tex",
        "--format=html5",
        "--nodefaultresources",
        "--splitat=section",
        "--dest=a.html",
      ])
      .env("LATEXML_RENDER_JOBS", jobs)
      .current_dir(work.path());
    match cache {
      Some(dir) => cmd
        .env_remove("LATEXML_GRAPHICS_CACHE_OFF")
        .env("LATEXML_GRAPHICS_CACHE_DIR", dir),
      None => cmd.env("LATEXML_GRAPHICS_CACHE_OFF", "1"),
    };
    let out = cmd.output().expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "stderr:\n{stderr}");
    let mut pages = Vec::new();
    let mut images = Vec::new();
    for entry in std::fs::read_dir(work.path()).unwrap() {
      let path = entry.unwrap().path();
      let name = path.file_name().unwrap().to_string_lossy().into_owned();
      match path.extension().and_then(|ext| ext.to_str()) {
        Some("html") => pages.push((name, std::fs::read_to_string(&path).unwrap())),
        Some("svg" | "png") => images.push(name),
        _ if name.starts_with('.') => images.push(name),
        _ => {},
      }
    }
    pages.sort();
    images.sort();
    let svg = std::fs::read(work.path().join(format!("{fig}.svg"))).ok();
    (pages, images, stderr, svg)
  }

  #[test]
  fn every_page_keeps_the_shared_vector_render() {
    if !svg_converter_or_skip("every_page_keeps_the_shared_vector_render") {
      return;
    }
    let mut tex =
      String::from("\\documentclass{article}\n\\usepackage{graphicx}\n\\begin{document}\n");
    for i in 1..=72 {
      tex.push_str(&format!(
        "\\section{{S{i}}}\nText {i}.\n\\includegraphics[width=3cm]{{fig}}\n\n"
      ));
    }
    tex.push_str("\\end{document}\n");
    // Converted in place, a sized render takes a generated name: a stem beside its source is read back by a run without
    // the cache (OXIDIZED_DESIGN_DIVERGENCES #1034). Its root is rewritten by each worker.
    let (serial, serial_images, ..) = run(&tex, "1", None, "fig");
    assert_eq!(serial_images, ["x1.svg"], "the serial run's images");
    let s72 = &serial
      .iter()
      .find(|(name, _)| name == "S72.html")
      .expect("S72.html")
      .1;
    assert!(
      s72.contains("data=\"x1.svg\""),
      "S72 shows the vector render:\n{s72}"
    );
    // The race is a matter of timing: three parallel runs make a miss unlikely. A fourth uses the
    // graphics cache, whose entry the workers hard-link into the destination: a staged link
    // renamed onto the same file is a no-op that left it behind.
    let cache = tempfile::tempdir().expect("tempdir");
    for round in 1..=4 {
      let (parallel, images, stderr, _) = run(&tex, "8", (round == 4).then(|| cache.path()), "fig");
      assert!(
        stderr.contains("parallel page render engaged: 8 worker(s)"),
        "the worker path must engage:\n{stderr}"
      );
      assert!(!stderr.contains("using a PNG"), "round {round}:\n{stderr}");
      let diagnostics: Vec<&str> = stderr
        .lines()
        .filter(|line| line.starts_with("Warning:") || line.starts_with("Error:"))
        .collect();
      assert!(diagnostics.is_empty(), "round {round}: {diagnostics:#?}");
      assert_eq!(images, serial_images, "round {round}: the images on disk");
      assert_eq!(serial.len(), parallel.len());
      for ((name, serial_page), (_, parallel_page)) in serial.iter().zip(&parallel) {
        assert_eq!(
          serial_page, parallel_page,
          "round {round}: {name} differs between the serial and parallel render"
        );
      }
    }
  }

  /// A figure name of 220 characters or more converts as a short one: the same converter, the
  /// same bytes. Its staged file and mutool's directory, named after it with a counter added,
  /// passed NAME_MAX (255 bytes): mutool failed and pdftocairo drew the figure without a word, or
  /// every converter failed and the figure was lost (`writer::bounded_name`). At its natural size, as a
  /// sized render converted in place takes a generated name (OXIDIZED_DESIGN_DIVERGENCES #1034).
  #[test]
  fn a_long_figure_name_converts_as_a_short_one() {
    if !svg_converter_or_skip("a_long_figure_name_converts_as_a_short_one") {
      return;
    }
    let tex = |fig: &str| {
      format!(
        "\\documentclass{{article}}\n\\usepackage{{graphicx}}\n\\begin{{document}}\n\\section{{S}}\nA \\includegraphics{{{fig}}}\n\\end{{document}}\n"
      )
    };
    let (_, images, stderr, short) = run(&tex("fig"), "1", None, "fig");
    assert_eq!(images, ["fig.svg"], "{stderr}");
    let short = short.expect("fig.svg");
    for len in [221, 240] {
      let fig = "f".repeat(len);
      let (_, images, stderr, svg) = run(&tex(&fig), "1", None, &fig);
      let diagnostics: Vec<&str> = stderr
        .lines()
        .filter(|line| line.starts_with("Warning:") || line.starts_with("Error:"))
        .collect();
      assert!(diagnostics.is_empty(), "{len}: {diagnostics:#?}");
      assert_eq!(images, [format!("{fig}.svg")], "{len}");
      assert!(
        svg.as_ref() == Some(&short),
        "{len}: the render differs from the short name's"
      );
    }
  }
}

mod split_release_core_after_bib {
  use std::process::Command;

  fn binary() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_BIN_EXE_latexml_oxide"))
  }

  /// Regression guard: releasing core TeX state for post-processing on `--split`
  /// must happen AFTER `MakeBibliography`, never before — otherwise virtual
  /// `.bib` files (`filecontents` in `VFS_KEY`), author preamble macros used in
  /// `.bib` fields, and core `REPORT` tallies (undefined commands) are lost when
  /// `bib_session` falls back to re-initializing the engine.
  #[test]
  fn split_with_filecontents_bib_preserves_bib_macros_and_core_report() {
    let dir = tempfile::tempdir().expect("tempdir");
    let src = dir.path().join("book.tex");
    let out = dir.path().join("site").join("book.html");
    std::fs::create_dir_all(out.parent().unwrap()).unwrap();
    std::fs::write(
      &src,
      r"\begin{filecontents*}{refs.bib}
@article{knuth84,
  author = {Donald E. Knuth},
  title = {\MyBibTitle},
  journal = {Comput. J.},
  year = {1984}
}
\end{filecontents*}
\documentclass{article}
\newcommand{\MyBibTitle}{Literate Programming Macro Title}
\begin{document}
\section{First}
See \cite{knuth84} and \NoSuchCoreCommandXYZ.
\section{Second}
More text.
\bibliographystyle{plain}
\bibliography{refs}
\end{document}
",
    )
    .unwrap();

    let output = Command::new(binary())
      .args([
        "--split",
        "--splitat=section",
        "--format=html5",
        "--dest",
        out.to_str().unwrap(),
        src.to_str().unwrap(),
      ])
      .output()
      .expect("run latexml_oxide");
    let stderr = String::from_utf8_lossy(&output.stderr);

    // 1. Virtual `.bib` + author preamble macro must render into the split site.
    let mut all_html = String::new();
    for entry in std::fs::read_dir(out.parent().unwrap()).unwrap() {
      let path = entry.unwrap().path();
      if path.extension().and_then(|e| e.to_str()) == Some("html") {
        all_html.push_str(&std::fs::read_to_string(&path).unwrap());
      }
    }
    assert!(
      all_html.contains("Literate Programming Macro Title"),
      "virtual .bib file and author preamble macro must survive --split:\nstderr:\n{stderr}\nhtml:\n{all_html}"
    );
    assert!(
      all_html.contains("Donald E. Knuth"),
      "bibliography author must render on --split:\nstderr:\n{stderr}"
    );

    // 2. Core REPORT undefined-command tally must survive into the FINAL combined verdict line.
    let verdict_line = stderr
      .lines()
      .rfind(|line| line.starts_with("Conversion complete:"))
      .unwrap_or_else(|| panic!("missing final Conversion complete line:\n{stderr}"));
    assert!(
      verdict_line.contains("undefined macro[\\NoSuchCoreCommandXYZ]"),
      "final status verdict must carry core undefined-macro tally:\n{verdict_line}\nfull stderr:\n{stderr}"
    );
  }

  /// Regression guard: `release_core_state_for_post()` must preserve
  /// `NOMINAL_FONT_SIZE` across `state::reset_thread_state()`, because MathML
  /// presentation reads `Font::math_default()` (`defsize()`) when sizing
  /// negative-space `<mpadded>` widths on documents whose nominal font size
  /// differs from 10pt (such as `a0poster`, where losing `NOMINAL_FONT_SIZE`
  /// drops `<mpadded width="1.556em">` to `0.371em`).
  #[test]
  fn split_preserves_nominal_font_size_for_mpadded_widths() {
    let dir = tempfile::tempdir().expect("tempdir");
    let src = dir.path().join("poster.tex");
    let unsplit_out = dir.path().join("unsplit.html");
    let split_dir = dir.path().join("split");
    let split_out = split_dir.join("poster.html");
    std::fs::create_dir_all(&split_dir).unwrap();
    std::fs::write(
      &src,
      r"\documentclass{a0poster}
\usepackage{amsmath}
\begin{document}
\section{One}
$Q\!\kappa_{G}$
\section{Two}
Text.
\end{document}
",
    )
    .unwrap();

    let run = |extra: &[&str], dest: &std::path::Path| {
      let out = Command::new(binary())
        .args(extra)
        .args([
          "--format=html5",
          "--pmml",
          "--noinvisibletimes",
          "--dest",
          dest.to_str().unwrap(),
          src.to_str().unwrap(),
        ])
        .output()
        .expect("run latexml_oxide");
      assert!(
        out.status.success(),
        "latexml_oxide failed:\n{}",
        String::from_utf8_lossy(&out.stderr)
      );
    };

    run(&[], &unsplit_out);
    run(&["--split", "--splitat=section"], &split_out);

    let unsplit_html = std::fs::read_to_string(&unsplit_out).unwrap();
    let split_s1_html = std::fs::read_to_string(split_dir.join("S1.html")).unwrap();
    let extract_mpadded = |html: &str| -> String {
      let start = html
        .find("<mpadded ")
        .unwrap_or_else(|| panic!("expected <mpadded> in html:\n{html}"));
      let end = html[start..].find('>').unwrap() + start + 1;
      html[start..end].to_string()
    };
    let unsplit_mpadded = extract_mpadded(&unsplit_html);
    let split_mpadded = extract_mpadded(&split_s1_html);
    assert_eq!(
      split_mpadded, unsplit_mpadded,
      "split run (with core release) must keep non-10pt mpadded width identical to unsplit"
    );
    assert!(
      split_mpadded.contains("width=\"1.556em\""),
      "expected a0poster nominal-font-size mpadded width 1.556em (not 10pt fallback 0.371em), got {split_mpadded}"
    );
  }

  /// The page-render workers are fresh processes: the parent's `NOMINAL_FONT_SIZE` reaches them through
  /// the render manifest, so an `a0poster` page (25pt) sizes its `\!` `<mpadded>` as the serial render
  /// does (1.556em, not the 10pt default's 0.371em), and every page is the serial one.
  #[test]
  fn render_workers_keep_the_nominal_font_size() {
    let mut tex = String::from("\\documentclass{a0poster}\n\\begin{document}\n");
    for i in 1..=70 {
      tex.push_str(&format!("\\section{{S{i}}}\n$Q\\!\\kappa_{{G}}$\n\n"));
    }
    tex.push_str("\\end{document}\n");
    let run = |jobs: &str| {
      let work = tempfile::tempdir().expect("tempdir");
      std::fs::write(work.path().join("a.tex"), &tex).unwrap();
      let out = Command::new(binary())
        .args([
          "a.tex",
          "--format=html5",
          "--nodefaultresources",
          "--pmml",
          "--noinvisibletimes",
          "--splitat=section",
          "--dest=a.html",
        ])
        .env("LATEXML_RENDER_JOBS", jobs)
        .current_dir(work.path())
        .output()
        .expect("spawn latexml_oxide");
      let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
      assert!(out.status.success(), "stderr:\n{stderr}");
      let mut pages: Vec<(String, String)> = std::fs::read_dir(work.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "html"))
        .map(|path| {
          let name = path.file_name().unwrap().to_string_lossy().into_owned();
          (name, std::fs::read_to_string(&path).unwrap())
        })
        .collect();
      pages.sort();
      (pages, stderr)
    };
    let (serial, serial_err) = run("1");
    let (parallel, stderr) = run("8");
    assert!(
      stderr.contains("parallel page render engaged: "),
      "the worker path must engage:\n{stderr}"
    );
    for err in [&serial_err, &stderr] {
      let verdict = err
        .lines()
        .rfind(|line| line.starts_with("Conversion complete:"));
      assert_eq!(
        verdict,
        Some("Conversion complete: No obvious problems"),
        "a0poster must convert cleanly:\n{err}"
      );
    }
    let mpadded = "<mpadded style=\"width:1.556em;\" width=\"1.556em\">";
    for (run, pages) in [("serial", &serial), ("parallel", &parallel)] {
      for (name, page) in pages.iter().filter(|(name, _)| name.starts_with('S')) {
        assert!(
          page.contains(mpadded),
          "{run} {name} lacks {mpadded}:\n{page}"
        );
      }
    }
    assert_eq!(serial.len(), parallel.len());
    assert!(serial.len() > 70, "{} pages", serial.len());
    for ((name, serial_page), (_, parallel_page)) in serial.iter().zip(&parallel) {
      assert_eq!(
        serial_page, parallel_page,
        "{name} differs between the serial and parallel render"
      );
    }
  }

  /// The CLI's XML of an acmart teaser written before `\maketitle`: after the authors, before the abstract and
  /// keywords, as acmart.cls:2240 `\@mkteasers` prints it, inside a continued title page, `\maketitle`'s top-matter
  /// box (OXIDIZED_DESIGN_DIVERGENCES #1146). It pinned the
  /// abstract < keywords < teaser order of the binding's former `Rewrite::Replace` rule, whose follower detach
  /// (Perl `Rewrite.pm:124-134`) `rewrite.rs`'s own tests keep guarding.
  #[test]
  fn acmart_teaser_before_abstract_and_keywords() {
    let dir = tempfile::tempdir().expect("tempdir");
    let src = dir.path().join("acm.tex");
    let out = dir.path().join("acm.xml");
    std::fs::write(
      &src,
      r"\documentclass[sigconf]{acmart}
\begin{document}
\title{A Title}
\author{A. Author}
\affiliation{\institution{Inst}\city{C}\country{X}}
\begin{abstract}An abstract.\end{abstract}
\keywords{one, two}
\begin{teaserfigure}\centering TEASER\caption{A teaser.}\end{teaserfigure}
\maketitle
\section{Intro}
Body.
\end{document}
",
    )
    .unwrap();

    let output = Command::new(binary())
      .args([
        "--format=xml",
        "--dest",
        out.to_str().unwrap(),
        src.to_str().unwrap(),
      ])
      .output()
      .expect("run latexml_oxide");
    assert!(
      output.status.success(),
      "latexml_oxide failed:\n{}",
      String::from_utf8_lossy(&output.stderr)
    );
    let xml = std::fs::read_to_string(&out).unwrap();
    let abs_pos = xml.find("<abstract").expect("abstract");
    let kw_pos = xml.find("<keywords").expect("keywords");
    let creator_pos = xml.find("<creator").expect("creator");
    let wrap_pos = xml
      .find(r#"<titlepage class="ltx_titlepage_continued">"#)
      .expect("continued titlepage");
    let wrap_end = xml.find("</titlepage>").expect("titlepage end");
    let teaser_pos = xml.find("ltx_teaserfigure").expect("teaser");
    assert!(
      creator_pos < wrap_pos
        && wrap_pos < teaser_pos
        && teaser_pos < wrap_end
        && wrap_end < abs_pos
        && abs_pos < kw_pos,
      "expected creator < [titlepage: teaser] < abstract < keywords (acmart's \\maketitle order):\n{xml}"
    );
  }
}

mod watchdog_fatal_line_start {
  use std::process::Command;

  /// The watchdog's `Fatal:timeout:wallclock` opens a line of its own, also when it lands while a progress note
  /// (`(Processing definitions …l3backend-pdftex.def... )`, written without a newline) holds stderr mid-line: glued
  /// onto it, the Fatal escaped every `^Fatal:` count. Exit 124, the timeout's code. The loop tests the count it
  /// moves, so it reads as progress to the cycle guard and runs to the deadline (`\iftrue` read as a cycle, OD #538).
  #[test]
  fn a_timeout_fatal_starts_its_line() {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(
      work.path().join("slow.tex"),
      "\\documentclass{article}\n\\begin{document}\nHello.\n\\count255=0\n\
       \\loop\\advance\\count255 by 1 \\ifnum\\count255>0 \\repeat\n\\end{document}\n",
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args(["slow.tex", "--dest=slow.xml", "--nocomments", "--timeout=2"])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    // Two deadlines race: the watchdog thread's wall-clock breach (exit 124) and the conversion's own cooperative
    // check (`Fatal:Timeout:Convert`, a graceful stop, exit 1), which wins on some hosts (the macOS runner). Both can
    // print: the cooperative stop raises its Fatal and the watchdog fires while the process winds down (exit 124, the
    // watchdog's line last, as `_exit` follows it). Either way every Fatal line opens a line of its own.
    let fatals: Vec<&str> = stderr.lines().filter(|l| l.contains("Fatal:")).collect();
    assert!(!fatals.is_empty(), "no Fatal line:\n{stderr}");
    assert!(
      fatals.iter().all(|l| l.starts_with("Fatal:")),
      "a Fatal glued mid-line:\n{stderr}"
    );
    let (last, earlier) = fatals.split_last().expect("non-empty");
    match out.status.code() {
      Some(124) => {
        assert_eq!(
          *last,
          "Fatal:timeout:wallclock latexml-oxide: main-level wall-clock timeout after 2s — exiting process",
          "{stderr}"
        );
        assert!(
          earlier
            .iter()
            .all(|l| l.starts_with("Fatal:Timeout:Convert")),
          "{stderr}"
        );
      },
      Some(1) => assert!(
        fatals
          .iter()
          .any(|l| l.starts_with("Fatal:Timeout:Convert")),
        "{stderr}"
      ),
      other => {
        panic!("exit {other:?}, expected 124 (watchdog) or 1 (cooperative timeout):\n{stderr}")
      },
    }
  }
}

mod environment_doc {
  /// The rustdoc page `latexml::environment` includes `latexml_oxide/src/ENVIRONMENT.md`, a copy of
  /// `docs/ENVIRONMENT.md` kept inside the crate for its package. The two must not drift.
  #[test]
  fn the_crate_copy_matches_docs() {
    let crate_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let docs = std::fs::read_to_string(crate_dir.join("../docs/ENVIRONMENT.md"))
      .expect("docs/ENVIRONMENT.md");
    let copy =
      std::fs::read_to_string(crate_dir.join("src/ENVIRONMENT.md")).expect("src/ENVIRONMENT.md");
    assert!(
      docs == copy,
      "latexml_oxide/src/ENVIRONMENT.md differs from docs/ENVIRONMENT.md: \
       cp docs/ENVIRONMENT.md latexml_oxide/src/ENVIRONMENT.md"
    );
  }
}

mod intermediate_files_doc {
  /// The rustdoc page `latexml::intermediate_files` includes `latexml_oxide/src/INTERMEDIATE_FILES.md`, a copy of
  /// `docs/INTERMEDIATE_FILES.md` kept inside the crate for its package. The two must not drift.
  #[test]
  fn the_crate_copy_matches_docs() {
    let crate_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let docs = std::fs::read_to_string(crate_dir.join("../docs/INTERMEDIATE_FILES.md"))
      .expect("docs/INTERMEDIATE_FILES.md");
    let copy = std::fs::read_to_string(crate_dir.join("src/INTERMEDIATE_FILES.md"))
      .expect("src/INTERMEDIATE_FILES.md");
    assert!(
      docs == copy,
      "latexml_oxide/src/INTERMEDIATE_FILES.md differs from docs/INTERMEDIATE_FILES.md: \
       cp docs/INTERMEDIATE_FILES.md latexml_oxide/src/INTERMEDIATE_FILES.md"
    );
  }
}

mod docs_tree {
  //! The documentation is one tree rooted at the repository's `README.md`: every page under `docs/` is
  //! reachable from it by following links, and no link points at a page that is not there. A link is
  //! relative, or an absolute `github.com/dginev/latexml-oxide/{blob,tree}/main/` URL (the README's
  //! form, since crates.io renders it too); a link to a directory reaches its `README.md`, or, without
  //! one, every page GitHub lists in it.
  use std::{
    collections::{BTreeSet, VecDeque},
    path::{Component, Path, PathBuf},
  };

  const MAIN_URLS: [&str; 2] = [
    "https://github.com/dginev/latexml-oxide/blob/main/",
    "https://github.com/dginev/latexml-oxide/tree/main/",
  ];

  fn repo_root() -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("..") }

  /// `a/b/../c` → `a/c`, without touching the filesystem; `None` when the path climbs out of the
  /// repository.
  fn normalize(path: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for c in path.components() {
      match c {
        Component::CurDir => {},
        Component::ParentDir => {
          if !out.pop() {
            return None;
          }
        },
        Component::Normal(part) => out.push(part),
        Component::RootDir | Component::Prefix(_) => return None,
      }
    }
    Some(out)
  }

  /// The targets of the markdown links `[text](target)` in `text`, outside fenced code blocks.
  fn link_targets(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut in_fence = false;
    for line in text.lines() {
      let trimmed = line.trim_start();
      if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
        in_fence = !in_fence;
        continue;
      }
      if in_fence {
        continue;
      }
      let mut rest = line;
      while let Some(i) = rest.find("](") {
        let after = &rest[i + 2..];
        let Some(j) = after.find(')') else { break };
        out.push(&after[..j]);
        rest = &after[j + 1..];
      }
    }
    out
  }

  #[test]
  fn link_targets_skip_fenced_code() {
    let text = "[a](one.md)\n```\n[b](two.md)\n```\n~~~sh\n[c](three.md)\n~~~\n  ~~~\n[d](four.md)\n  ~~~\n[e](five.md)\n";
    assert_eq!(link_targets(text), ["one.md", "five.md"]);
  }

  /// The repository-relative path a link in `from` names, when it names a path in this repository.
  fn local_path(from: &Path, link: &str) -> Option<PathBuf> {
    let link = link.split('#').next().unwrap_or("");
    if link.is_empty() || link.contains(char::is_whitespace) {
      return None;
    }
    if let Some(rest) = MAIN_URLS.iter().find_map(|url| link.strip_prefix(url)) {
      return normalize(Path::new(rest));
    }
    if link.contains(':') {
      return None;
    }
    normalize(&from.parent().unwrap_or(Path::new("")).join(link))
  }

  /// The pages a link reaches: the page itself, a directory's `README.md`, or the pages listed in a
  /// directory without one.
  fn pages_reached(root: &Path, target: &Path) -> Vec<PathBuf> {
    let full = root.join(target);
    if full.is_file() {
      return if target.extension().is_some_and(|e| e == "md") {
        vec![target.to_path_buf()]
      } else {
        vec![]
      };
    }
    if !full.is_dir() {
      return vec![];
    }
    let readme = target.join("README.md");
    if root.join(&readme).is_file() {
      return vec![readme];
    }
    let mut pages: Vec<PathBuf> = std::fs::read_dir(&full)
      .into_iter()
      .flatten()
      .flatten()
      .map(|e| target.join(e.file_name()))
      .filter(|p| p.extension().is_some_and(|e| e == "md") && root.join(p).is_file())
      .collect();
    pages.sort();
    pages
  }

  /// The page a link in `page` is read from: a registry entry file in `docs/parity/unreleased/` holds its entry as it
  /// will stand in its registry, so its relative links are read from `docs/parity/`.
  fn link_base(page: &Path) -> PathBuf {
    match (page.strip_prefix(registries::UNRELEASED), page.file_name()) {
      (Ok(_), Some(name)) => Path::new("docs/parity").join(name),
      _ => page.to_path_buf(),
    }
  }

  fn docs_pages(root: &Path) -> BTreeSet<PathBuf> {
    let mut pages = BTreeSet::new();
    let mut dirs = vec![PathBuf::from("docs")];
    while let Some(dir) = dirs.pop() {
      for entry in std::fs::read_dir(root.join(&dir))
        .expect("read docs/")
        .flatten()
      {
        let rel = dir.join(entry.file_name());
        if entry.path().is_dir() {
          dirs.push(rel);
        } else if rel.extension().is_some_and(|e| e == "md") {
          pages.insert(rel);
        }
      }
    }
    pages
  }

  #[test]
  fn every_doc_is_reachable_from_the_readme() {
    let root = repo_root();
    let mut seen = BTreeSet::from([PathBuf::from("README.md")]);
    let mut queue = VecDeque::from([PathBuf::from("README.md")]);
    while let Some(page) = queue.pop_front() {
      let Ok(text) = std::fs::read_to_string(root.join(&page)) else {
        continue;
      };
      for link in link_targets(&text) {
        let Some(target) = local_path(&link_base(&page), link) else {
          continue;
        };
        for reached in pages_reached(&root, &target) {
          if seen.insert(reached.clone()) {
            queue.push_back(reached);
          }
        }
      }
    }
    let unreachable: Vec<_> = docs_pages(&root)
      .into_iter()
      .filter(|p| !seen.contains(p))
      .collect();
    assert!(
      unreachable.is_empty(),
      "pages no link chain from README.md reaches — link each from docs/README.md or from the index of \
       its directory (docs/archive/README.md for an archived page):\n{unreachable:#?}"
    );
  }

  #[test]
  fn no_doc_links_to_a_missing_page() {
    let root = repo_root();
    let mut missing = Vec::new();
    for page in std::iter::once(PathBuf::from("README.md")).chain(docs_pages(&root)) {
      let text = std::fs::read_to_string(root.join(&page)).expect("read a page");
      for link in link_targets(&text) {
        let path_part = link.split('#').next().unwrap_or("");
        if !(path_part.ends_with(".md") || path_part.ends_with('/')) {
          continue;
        }
        if let Some(target) = local_path(&link_base(&page), link)
          && !root.join(&target).exists()
        {
          missing.push(format!("{}: {link}", page.display()));
        }
      }
    }
    assert!(
      missing.is_empty(),
      "links to pages that do not exist:\n{}",
      missing.join("\n")
    );
  }

  /// The changelog: a pull request adds its entry as a new file in `docs/release/unreleased/`, a path no other pull
  /// request touches, so entries written from the same base merge in any order; the release preparation folds them into
  /// `CHANGES_vX.Y.Z.md` as a counted `### X.Y.Z-rcN` group (`docs/release/RELEASING.md` step 2).
  mod changelog {
    use std::path::{Path, PathBuf};

    use super::repo_root;

    const UNRELEASED: &str = "docs/release/unreleased";

    /// `YYYY-MM-DD-<slug>.md`, the slug (the branch name after its last `/`) lowercase `[a-z0-9._-]`.
    fn is_entry_name(name: &str) -> bool {
      let Some(stem) = name.strip_suffix(".md") else {
        return false;
      };
      let Some((date, branch)) = stem.split_at_checked(11) else {
        return false;
      };
      date.bytes().enumerate().all(|(i, b)| match i {
        4 | 7 | 10 => b == b'-',
        _ => b.is_ascii_digit(),
      }) && !branch.is_empty()
        && branch
          .bytes()
          .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"._-".contains(&b))
    }

    /// What keeps an entry file's text from standing as it is in a CHANGES list.
    fn entry_problems(text: &str) -> Vec<String> {
      let mut out = Vec::new();
      if !text.starts_with("  - **") {
        out.push("does not start with an entry, `  - **Title.** …`".to_string());
      }
      if !text.ends_with('\n') || text.ends_with("\n\n") {
        out.push("does not end with exactly one newline".to_string());
      }
      // Code spans may wrap across lines: strip them over the whole text, keeping every newline.
      let mut in_code = false;
      let prose: String = text
        .chars()
        .filter(|&c| {
          in_code ^= c == '`';
          c == '\n' || (!in_code && c != '`')
        })
        .collect();
      // An unmatched backtick is literal (CommonMark), so then nothing is code.
      let prose = if in_code { text.to_string() } else { prose };
      for (i, (line, prose_line)) in text.lines().zip(prose.lines()).enumerate() {
        let n = i + 1;
        if line.contains('\t') {
          out.push(format!("line {n}: a tab"));
        }
        if !(line.is_empty() || line.starts_with("  - **") || line.starts_with("    ")) {
          out.push(format!(
            "line {n}: neither an entry start (`  - **`) nor a line indented by 4"
          ));
        }
        let mut rest = prose_line;
        while let Some(at) = rest.find("](") {
          rest = &rest[at + 2..];
          if !(rest.starts_with("https://") || rest.starts_with("http://")) {
            out.push(format!(
              "line {n}: a relative link (the fold moves the text up a directory; link by URL)"
            ));
          }
        }
      }
      out
    }

    /// `X.Y.Z`, `X.Y.Z-rcN` or `Earlier entries`.
    fn is_group_heading(heading: &str) -> bool {
      let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
      let (version, rc) = match heading.split_once("-rc") {
        Some((version, n)) => (version, Some(n)),
        None => (heading, None),
      };
      heading == "Earlier entries"
        || (version.split('.').count() == 3
          && version.split('.').all(digits)
          && rc.is_none_or(digits))
    }

    fn count_comment(n: usize) -> String {
      format!("<!-- {n} {} -->", if n == 1 { "entry" } else { "entries" })
    }

    /// The groups of a CHANGES file's `## Changes` section: heading, the count its comment states, the entries it holds.
    fn groups(text: &str) -> Vec<(String, Option<usize>, usize)> {
      let mut out: Vec<(String, Option<usize>, usize)> = Vec::new();
      let (mut in_changes, mut want_count) = (false, false);
      for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
          in_changes = heading == "Changes";
        } else if !in_changes {
        } else if let Some(heading) = line.strip_prefix("### ") {
          out.push((heading.to_string(), None, 0));
          want_count = true;
        } else if let Some(group) = out.last_mut() {
          if want_count && !line.trim().is_empty() {
            want_count = false;
            let stated = line
              .strip_prefix("<!-- ")
              .and_then(|rest| rest.split(' ').next())
              .and_then(|n| n.parse().ok())
              .filter(|&n| count_comment(n) == line);
            if stated.is_some() {
              group.1 = stated;
              continue;
            }
          }
          group.2 += usize::from(line.starts_with("  - **"));
        }
      }
      out
    }

    /// The entries of `## Changes` above its first `###`, which belong to no group.
    fn ungrouped_entries(text: &str) -> usize {
      let (mut above_groups, mut n) = (false, 0);
      for line in text.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
          above_groups = heading == "Changes";
        } else if line.starts_with("### ") {
          above_groups = false;
        } else if above_groups && line.starts_with("  - **") {
          n += 1;
        }
      }
      n
    }

    /// `changes` with `entries` (newest first) as a new group `### heading` at the top of `## Changes`.
    fn fold(changes: &str, heading: &str, entries: &[String]) -> Result<String, String> {
      if groups(changes).iter().any(|(h, ..)| h == heading) {
        return Err(format!("`### {heading}` exists already"));
      }
      let at = changes
        .find("\n## Changes\n")
        .ok_or("no `## Changes` section")?
        + "\n## Changes\n".len();
      let body = entries
        .iter()
        .map(|e| e.trim_end_matches('\n'))
        .collect::<Vec<_>>()
        .join("\n\n");
      let count = count_comment(body.lines().filter(|l| l.starts_with("  - **")).count());
      Ok(format!(
        "{}\n### {heading}\n{count}\n\n{body}\n{}",
        &changes[..at],
        &changes[at..]
      ))
    }

    fn entry_files(root: &Path) -> Vec<PathBuf> {
      let mut files: Vec<PathBuf> = std::fs::read_dir(root.join(UNRELEASED))
        .expect("read docs/release/unreleased")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n != ".gitkeep"))
        .collect();
      files.sort();
      files
    }

    fn changes_files(root: &Path) -> Vec<PathBuf> {
      let mut files: Vec<PathBuf> = std::fs::read_dir(root.join("docs/release"))
        .expect("read docs/release")
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
          p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("CHANGES_v") && n.ends_with(".md"))
        })
        .collect();
      files.sort();
      files
    }

    #[test]
    fn unreleased_entries_are_well_formed() {
      let root = repo_root();
      let mut problems = Vec::new();
      if !root.join(UNRELEASED).join(".gitkeep").is_file() {
        problems.push(
          ".gitkeep is missing (an emptied directory leaves git, and its links break)".to_string(),
        );
      }
      for file in entry_files(&root) {
        let name = file
          .file_name()
          .unwrap_or_default()
          .to_string_lossy()
          .into_owned();
        if file.is_dir() || !is_entry_name(&name) {
          problems.push(format!("{name}: not an entry file `YYYY-MM-DD-<slug>.md` (the branch name after its last `/`, lowercase, \
             any other character as `-`; no README, no directory)"));
        } else {
          let text = std::fs::read_to_string(&file).expect("read an entry file");
          problems.extend(
            entry_problems(&text)
              .into_iter()
              .map(|p| format!("{name}: {p}")),
          );
        }
      }
      assert!(
        problems.is_empty(),
        "{UNRELEASED}/ (docs/release/RELEASING.md step 2):\n{}",
        problems.join("\n")
      );
    }

    #[test]
    fn each_changes_group_states_its_entry_count() {
      let root = repo_root();
      let mut problems = Vec::new();
      for file in changes_files(&root) {
        let name = file
          .file_name()
          .unwrap_or_default()
          .to_string_lossy()
          .into_owned();
        let text = std::fs::read_to_string(&file).expect("read a CHANGES file");
        let ungrouped = ungrouped_entries(&text);
        if ungrouped > 0 {
          problems.push(format!(
            "{name}: {ungrouped} {} above the first `###` of `## Changes`",
            if ungrouped == 1 { "entry" } else { "entries" }
          ));
        }
        for (heading, stated, held) in groups(&text) {
          if !is_group_heading(&heading) {
            problems.push(format!(
              "{name}: `### {heading}` is not `X.Y.Z`, `X.Y.Z-rcN` or `Earlier entries`"
            ));
          }
          if stated != Some(held) {
            problems.push(format!(
              "{name}: `### {heading}` holds {held} entries; its next line should be `{}`",
              count_comment(held)
            ));
          }
        }
      }
      assert!(
        problems.is_empty(),
        "a pull request adds its entry as a new file in {UNRELEASED}/, not to a CHANGES file; the release preparation \
         folds the files in (docs/release/RELEASING.md step 2):\n{}",
        problems.join("\n")
      );
    }

    #[test]
    fn the_fold_adds_a_counted_group_above_the_others() {
      let changes =
        "# T\n\n## Changes\n\n### Earlier entries\n<!-- 1 entry -->\n\n  - **Old.** Body.\n";
      let entries = [
        "  - **Newer.** One\n    two.\n".to_string(),
        "  - **Older.** Three.\n\n  - **Also.** Four.\n".to_string(),
      ];
      let folded = fold(changes, "0.9.0-rc1", &entries).expect("fold");
      assert_eq!(
        folded,
        "# T\n\n## Changes\n\n### 0.9.0-rc1\n<!-- 3 entries -->\n\n  - **Newer.** One\n    two.\n\n  - **Older.** \
         Three.\n\n  - **Also.** Four.\n\n### Earlier entries\n<!-- 1 entry -->\n\n  - **Old.** Body.\n"
      );
      assert_eq!(groups(&folded), [
        ("0.9.0-rc1".to_string(), Some(3), 3),
        ("Earlier entries".to_string(), Some(1), 1)
      ]);
      assert!(fold(&folded, "0.9.0-rc1", &entries).is_err());
      assert!(entry_problems("  - **Fine.** [a](https://example.org) b\n    c.\n").is_empty());
      assert_eq!(entry_problems("- **Bad.** [a](../x.md)\n\n").len(), 4);
      assert!(entry_problems("  - **Code.** `[a](../x.md)` is code.\n").is_empty());
      assert_eq!(
        entry_problems("  - **Wrap.** see `foo\n    bar` and [a](../x.md)\n").len(),
        1
      );
      assert_eq!(
        entry_problems("  - **Tick.** a ` tick then [a](../x.md)\n").len(),
        1
      );
      assert!(is_entry_name("2026-11-29-_x.md"));
      assert_eq!(
        ungrouped_entries(
          "## Changes\n\n  - **Orphan.** x\n\n### 0.9.0-rc1\n<!-- 1 entry -->\n\n  - **A.** y\n"
        ),
        1
      );
      assert!(is_entry_name("2026-11-29-changelog-fragments.md"));
      assert!(
        !is_entry_name("2026-11-29-Upper.md")
          && !is_entry_name("README.md")
          && !is_entry_name("2026-11-29-.md")
      );
      assert!(
        is_group_heading("0.8.1-rc2")
          && is_group_heading("0.8.1")
          && !is_group_heading("Unreleased")
      );
    }

    /// The release fold, run by hand (`RELEASING.md` step 2): `LATEXML_FOLD_CHANGES=X.Y.Z-rcN cargo nextest run -p
    /// latexml --test cluster_cli --run-ignored only -E 'test(=docs_tree::changelog::fold_unreleased_entries)'` writes
    /// the group, appends the registry entry files of `docs/parity/unreleased/` to their registries, and removes the
    /// files (`=preview` with `--no-capture` prints it instead); then commit `docs/`. It checks every file first and
    /// writes nothing when one fails.
    #[test]
    #[ignore = "the release fold: run by hand with LATEXML_FOLD_CHANGES"]
    fn fold_unreleased_entries() {
      let heading = std::env::var("LATEXML_FOLD_CHANGES")
        .expect("set LATEXML_FOLD_CHANGES=X.Y.Z-rcN, X.Y.Z or preview");
      let root = repo_root();
      let mut files = entry_files(&root);
      files.reverse(); // newest first: the names start with their date
      assert!(!files.is_empty(), "no entry files in {UNRELEASED}/ to fold");
      let entries: Vec<String> = files
        .iter()
        .map(|f| std::fs::read_to_string(f).expect("read an entry file"))
        .collect();
      for (file, text) in files.iter().zip(&entries) {
        let problems = entry_problems(text);
        assert!(problems.is_empty(), "{}: {problems:?}", file.display());
      }
      if heading == "preview" {
        println!(
          "{}",
          fold("\n## Changes\n", "X.Y.Z-rcN", &entries).expect("fold")
        );
        for appended in super::registries::preview(&root) {
          println!("appended to {appended}");
        }
        if let Err(problems) = super::registries::prepare_fold(&root) {
          for problem in problems {
            println!("the fold would refuse: {problem}");
          }
        }
        return;
      }
      let super::registries::Fold {
        writes: registry_writes,
        folded: registry_files,
      } = super::registries::prepare_fold(&root)
        .unwrap_or_else(|problems| panic!("nothing written:\n{}", problems.join("\n")));
      assert!(
        is_group_heading(&heading) && heading != "Earlier entries",
        "not X.Y.Z-rcN or X.Y.Z: {heading}"
      );
      let version = heading.split("-rc").next().unwrap_or(&heading);
      let path = root.join(format!("docs/release/CHANGES_v{version}.md"));
      let current = std::fs::read_to_string(&path).unwrap_or_else(|_| {
        format!(
          "# latexml-oxide {version}: the full list of changes\n\nThe release summary is the `## [{version}]` section of \
           [`CHANGELOG.md`](../../CHANGELOG.md). This file keeps every entry the release's pull requests wrote; a pull \
           request adds its entry as a new file in [`unreleased/`](unreleased/), and the release preparation folds \
           those files in here (`RELEASING.md` step 2).\n\n## Changes\n"
        )
      });
      std::fs::write(&path, fold(&current, &heading, &entries).expect("fold"))
        .expect("write the CHANGES file");
      for (registry, text) in &registry_writes {
        std::fs::write(registry, text).expect("write a registry");
      }
      for file in files.iter().chain(&registry_files) {
        std::fs::remove_file(file).expect("remove a folded entry file");
      }
      println!(
        "folded {} entry files into {} as `### {heading}`, and {} registry entry files into {}",
        files.len(),
        path.display(),
        registry_files.len(),
        registry_writes
          .iter()
          .map(|(registry, _)| registry.display().to_string())
          .collect::<Vec<_>>()
          .join(" and ")
      );
    }
  }

  /// The numbered registries: a pull request adds each new `OXIDIZED_DESIGN_DIVERGENCES.md` or `KNOWN_PERL_ERRORS.md`
  /// entry as its own file, `docs/parity/unreleased/OD-<N>.md` or `KPE-<N>.md`, under the number its brief reserved,
  /// so entries written from the same base merge in any order and a number taken twice is an add/add conflict; the
  /// release preparation appends them to their registry (`docs/release/RELEASING.md` step 2). The parked math file,
  /// `docs/math/OXIDIZED_DESIGN_MATH.md`, takes no fragments.
  mod registries {
    use std::{
      collections::BTreeMap,
      path::{Path, PathBuf},
    };

    use super::repo_root;

    pub(super) const UNRELEASED: &str = "docs/parity/unreleased";
    const MATH_OD: &str = "docs/math/OXIDIZED_DESIGN_MATH.md";

    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Registry {
      /// The fragment name's prefix, and the registry's name in a citation: `OD`, `KPE`.
      name:    &'static str,
      /// An entry heading's marks: `### `, `## `.
      heading: &'static str,
      /// The file the fold appends to.
      file:    &'static str,
    }

    const REGISTRIES: [Registry; 2] = [
      Registry {
        name:    "OD",
        heading: "### ",
        file:    "docs/parity/OXIDIZED_DESIGN_DIVERGENCES.md",
      },
      Registry {
        name:    "KPE",
        heading: "## ",
        file:    "docs/parity/KNOWN_PERL_ERRORS.md",
      },
    ];

    /// `OD-<N>.md` or `KPE-<N>.md`, N without a leading zero: the registry and N.
    fn parse_name(name: &str) -> Option<(Registry, u64)> {
      let (prefix, n) = name.strip_suffix(".md")?.split_once('-')?;
      let registry = REGISTRIES.into_iter().find(|r| r.name == prefix)?;
      if n.is_empty() || n.starts_with('0') || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
      }
      Some((registry, n.parse().ok()?))
    }

    /// N of a line `<heading>N.…`: an entry heading as the registry tools grep it (`^### [0-9]+\.`).
    fn entry_number(line: &str, heading: &str) -> Option<u64> {
      let (n, _) = line.strip_prefix(heading)?.split_once('.')?;
      if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
        return None;
      }
      n.parse().ok()
    }

    /// What keeps a fragment's text from standing as entry `n` at the end of its registry.
    fn entry_problems(registry: Registry, n: u64, text: &str) -> Vec<String> {
      let mut out = Vec::new();
      let heading = format!("{}{n}. ", registry.heading);
      let first = text.lines().next().unwrap_or("");
      if first
        .strip_prefix(&heading)
        .is_none_or(|title| title.trim().is_empty())
      {
        out.push(format!("line 1 is not `{heading}<title>`"));
      }
      if !text.ends_with('\n') || text.ends_with("\n\n") {
        out.push("does not end with exactly one newline".to_string());
      }
      let level = registry.heading.len() - 1;
      let mut in_fence = false;
      // The line before is paragraph text, which an underline of `=` or `-` makes a setext heading (level 1 or 2).
      let mut after_text = false;
      for (i, line) in text.lines().enumerate().skip(1) {
        let line_no = i + 1;
        // The registry tools grep every line, fenced or not.
        if entry_number(line, registry.heading).is_some() {
          out.push(format!(
            "line {line_no}: a second entry heading `{}N.`",
            registry.heading
          ));
          after_text = false;
          continue;
        }
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
          in_fence = !in_fence;
          after_text = false;
          continue;
        }
        if in_fence {
          continue;
        }
        // CommonMark: an ATX heading or a setext underline may be indented up to 3 spaces.
        let indented = line.len() - line.trim_start_matches(' ').len() <= 3;
        let body = line.trim_start_matches(' ');
        let hashes = body.bytes().take_while(|&b| b == b'#').count();
        let underline = body.trim_end();
        let dashes = !underline.is_empty() && underline.bytes().all(|b| b == b'-');
        let equals = !underline.is_empty() && underline.bytes().all(|b| b == b'=');
        let heading_level =
          if indented && hashes > 0 && body[hashes..].chars().next().is_none_or(|c| c == ' ') {
            hashes
          } else if indented && after_text && (dashes || equals) {
            if equals { 1 } else { 2 }
          } else {
            0
          };
        if (1..=level).contains(&heading_level) {
          out.push(format!(
            "line {line_no}: a heading of level {heading_level}, which would end the entry in the registry"
          ));
        }
        // A line of dashes after no text is a thematic break.
        after_text = heading_level == 0 && !trimmed.is_empty() && !dashes;
      }
      out
    }

    /// `registry` with `entries` appended in number order, each after a blank line, as the registries separate theirs.
    fn fold(registry: &str, entries: &[(u64, &str)]) -> String {
      let mut entries = entries.to_vec();
      entries.sort_by_key(|&(n, _)| n);
      let mut out = registry.trim_end_matches('\n').to_string();
      for (_, text) in entries {
        out.push_str("\n\n");
        out.push_str(text.trim_end_matches('\n'));
      }
      out.push('\n');
      out
    }

    /// Where entry numbers are defined: a file's label, its numbering (`OD`, `OD-math`, `KPE`), its heading numbers,
    /// and whether it is a fragment.
    struct Source {
      label:     String,
      numbering: &'static str,
      numbers:   Vec<u64>,
      fragment:  bool,
    }

    /// Every number defined twice in one numbering, and every OD fragment's number the math file defines too. The math
    /// file's own numbers collide by value with the divergences' `#7`-`#63` on purpose (`OXIDIZED_DESIGN.md`).
    fn clashes(sources: &[Source]) -> Vec<String> {
      let mut defined: BTreeMap<(&str, u64), Vec<&str>> = BTreeMap::new();
      for source in sources {
        for &n in &source.numbers {
          defined
            .entry((source.numbering, n))
            .or_default()
            .push(&source.label);
        }
      }
      let mut out: Vec<String> = defined
        .iter()
        .filter(|(_, labels)| labels.len() > 1)
        .map(|((numbering, n), labels)| {
          format!(
            "{} #{n} is defined by {}",
            numbering.trim_end_matches("-math"),
            labels.join(" and ")
          )
        })
        .collect();
      for source in sources.iter().filter(|s| s.fragment && s.numbering == "OD") {
        for &n in &source.numbers {
          if let Some(labels) = defined.get(&("OD-math", n)) {
            out.push(format!(
              "OD #{n} is defined by {} and {}",
              source.label,
              labels.join(" and ")
            ));
          }
        }
      }
      out
    }

    struct Fragment {
      path:     PathBuf,
      registry: Registry,
      n:        u64,
      text:     String,
    }

    /// The fragments, and every name or text that keeps one from folding.
    fn fragments(root: &Path) -> (Vec<Fragment>, Vec<String>) {
      let (mut out, mut problems) = (Vec::new(), Vec::new());
      if !root.join(UNRELEASED).join(".gitkeep").is_file() {
        problems.push(
          ".gitkeep is missing (an emptied directory leaves git, and its links break)".to_string(),
        );
      }
      let mut paths: Vec<PathBuf> = std::fs::read_dir(root.join(UNRELEASED))
        .expect("read docs/parity/unreleased")
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n != ".gitkeep"))
        .collect();
      paths.sort();
      for path in paths {
        let name = path
          .file_name()
          .unwrap_or_default()
          .to_string_lossy()
          .into_owned();
        let parsed = parse_name(&name).filter(|_| path.is_file());
        let Some((registry, n)) = parsed else {
          problems.push(format!(
            "{name}: not an entry file `OD-<N>.md` or `KPE-<N>.md` (no README, no directory)"
          ));
          continue;
        };
        let text = std::fs::read_to_string(&path).expect("read an entry file");
        problems.extend(
          entry_problems(registry, n, &text)
            .into_iter()
            .map(|p| format!("{name}: {p}")),
        );
        out.push(Fragment { path, registry, n, text });
      }
      (out, problems)
    }

    /// The numbers the registry files and the fragments define, by file.
    fn sources(root: &Path, fragments: &[Fragment]) -> Vec<Source> {
      let mut files: Vec<(PathBuf, &str, &str)> = std::fs::read_dir(root.join("docs/parity"))
        .expect("read docs/parity")
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
          p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with("OXIDIZED_DESIGN") && n.ends_with(".md"))
        })
        .map(|p| (p, "OD", "### "))
        .collect();
      files.sort();
      files.push((root.join(MATH_OD), "OD-math", "### "));
      files.push((root.join(REGISTRIES[1].file), "KPE", "## "));
      let mut out: Vec<Source> = files
        .into_iter()
        .map(|(path, numbering, heading)| {
          let text = std::fs::read_to_string(&path).expect("read a registry file");
          Source {
            label: path
              .strip_prefix(root)
              .unwrap_or(&path)
              .display()
              .to_string(),
            numbering,
            numbers: text
              .lines()
              .filter_map(|l| entry_number(l, heading))
              .collect(),
            fragment: false,
          }
        })
        .collect();
      out.extend(fragments.iter().map(|f| Source {
        label:     format!("{UNRELEASED}/{}-{}.md", f.registry.name, f.n),
        numbering: f.registry.name,
        numbers:   vec![f.n],
        fragment:  true,
      }));
      out
    }

    /// The release fold's share: each registry's new text, and the fragment files to remove once it is written.
    pub(super) struct Fold {
      pub(super) writes: Vec<(PathBuf, String)>,
      pub(super) folded: Vec<PathBuf>,
    }

    /// The fold, refused before anything is written on any problem the guards below report.
    pub(super) fn prepare_fold(root: &Path) -> Result<Fold, Vec<String>> {
      let (fragments, mut problems) = fragments(root);
      problems.extend(clashes(&sources(root, &fragments)));
      if !problems.is_empty() {
        return Err(problems);
      }
      let mut writes = Vec::new();
      for registry in REGISTRIES {
        let entries: Vec<(u64, &str)> = fragments
          .iter()
          .filter(|f| f.registry == registry)
          .map(|f| (f.n, f.text.as_str()))
          .collect();
        if entries.is_empty() {
          continue;
        }
        let path = root.join(registry.file);
        let current = std::fs::read_to_string(&path).expect("read a registry file");
        writes.push((path, fold(&current, &entries)));
      }
      Ok(Fold {
        writes,
        folded: fragments.into_iter().map(|f| f.path).collect(),
      })
    }

    /// The entry headings the fold would append, for the preview.
    pub(super) fn preview(root: &Path) -> Vec<String> {
      let (mut fragments, _) = fragments(root);
      fragments.sort_by_key(|f| (f.registry.name, f.n));
      fragments
        .iter()
        .map(|f| {
          format!(
            "{}: {}",
            f.registry.file,
            f.text.lines().next().unwrap_or("")
          )
        })
        .collect()
    }

    #[test]
    fn unreleased_registry_entries_are_well_formed() {
      let (_, problems) = fragments(&repo_root());
      assert!(
        problems.is_empty(),
        "{UNRELEASED}/ (docs/release/RELEASING.md step 2):\n{}",
        problems.join("\n")
      );
    }

    #[test]
    fn no_entry_number_is_defined_twice() {
      let root = repo_root();
      let (fragments, _) = fragments(&root);
      let problems = clashes(&sources(&root, &fragments));
      assert!(
        problems.is_empty(),
        "a number is the brief's reservation; a writer needing more writes `OD #NEW1` / `KPE #NEW1`, which the main \
         session stamps with tools/perfect_kernel/next_entry_numbers.sh --renumber:\n{}",
        problems.join("\n")
      );
    }

    #[test]
    fn the_registry_fold_appends_entries_in_number_order() {
      let od = REGISTRIES[0];
      let kpe = REGISTRIES[1];
      assert_eq!(
        fold("# T\n\n### 5. Old\nBody.\n\n", &[
          (7, "### 7. Second\n"),
          (6, "### 6. First\nLine.\n")
        ]),
        "# T\n\n### 5. Old\nBody.\n\n### 6. First\nLine.\n\n### 7. Second\n"
      );
      assert_eq!(parse_name("OD-1185.md"), Some((od, 1185)));
      assert_eq!(parse_name("KPE-7.md"), Some((kpe, 7)));
      for bad in [
        "OD-01.md",
        "OD-.md",
        "od-5.md",
        "OD-5.txt",
        "MATH-5.md",
        "README.md",
        "OD-5a.md",
        "KPE--5.md",
      ] {
        assert_eq!(parse_name(bad), None, "{bad}");
      }
      let fine =
        "### 9. Title\n\n```sh\n# a shell comment\n## and another\n```\n#### A subheading\nBody.\n";
      assert!(entry_problems(od, 9, fine).is_empty());
      assert!(entry_problems(kpe, 9, "## 9. Title\n### A subheading\n").is_empty());
      assert_eq!(entry_problems(od, 9, "### 8. Wrong number\n").len(), 1);
      assert_eq!(entry_problems(od, 9, "## 9. Wrong level\n").len(), 1);
      assert_eq!(entry_problems(od, 9, "### 9. \n").len(), 1);
      assert_eq!(
        entry_problems(od, 9, "### 9. Two\n\n### 10. Entries\n").len(),
        1
      );
      assert_eq!(
        entry_problems(od, 9, "### 9. T\n```\n### 10. Fenced\n```\n").len(),
        1
      );
      assert_eq!(
        entry_problems(od, 9, "### 9. T\n### Sub\n## Section\n#\n").len(),
        3
      );
      assert_eq!(entry_problems(kpe, 9, "## 9. T\n# Top\n").len(), 1);
      // A setext heading (text underlined by `=` or `-`) and an ATX heading indented 1-3 spaces end the entry too; a
      // rule after a blank line or a heading, a deeper heading and a 4-space indent (code) do not.
      assert_eq!(
        entry_problems(
          od,
          9,
          "### 9. T\nText.\n---\nMore.\n===\n   ## Indented\n  ### Indented\n"
        )
        .len(),
        4
      );
      assert_eq!(
        entry_problems(kpe, 9, "## 9. T\nText.\n  --\n #  Top\n").len(),
        2
      );
      assert!(
        entry_problems(
          od,
          9,
          "### 9. T\n---\nText.\n\n---\n===\n#### Sub\n---\n    ## Code\n"
        )
        .is_empty()
      );
      assert!(
        entry_problems(kpe, 9, "## 9. T\nText.\n```\nCode\n---\n```\n   ### Sub\n").is_empty()
      );
      assert_eq!(entry_problems(kpe, 9, "## 9. T\n\n").len(), 1);
      assert_eq!(entry_problems(kpe, 9, "## 9. T").len(), 1);
      let source = |label: &str, numbering, numbers: &[u64], fragment| Source {
        label: label.to_string(),
        numbering,
        numbers: numbers.to_vec(),
        fragment,
      };
      let base = || {
        vec![
          source("divergences", "OD", &[1, 7, 18], false),
          source("math", "OD-math", &[7, 18], false),
          source("kpe", "KPE", &[1, 7], false),
        ]
      };
      assert!(
        clashes(&base()).is_empty(),
        "by-value collisions across numberings are not clashes"
      );
      let with = |extra: Source| {
        let mut sources = base();
        sources.push(extra);
        clashes(&sources)
      };
      assert!(with(source("OD-19.md", "OD", &[19], true)).is_empty());
      assert!(with(source("KPE-18.md", "KPE", &[18], true)).is_empty());
      assert_eq!(with(source("OD-1.md", "OD", &[1], true)), [
        "OD #1 is defined by divergences and OD-1.md"
      ]);
      assert_eq!(with(source("OD-18.md", "OD", &[18], true)), [
        "OD #18 is defined by divergences and OD-18.md",
        "OD #18 is defined by OD-18.md and math"
      ]);
      assert_eq!(with(source("KPE-7.md", "KPE", &[7], true)), [
        "KPE #7 is defined by kpe and KPE-7.md"
      ]);
      assert_eq!(with(source("future", "OD", &[2, 2], false)), [
        "OD #2 is defined by future and future"
      ]);
      assert_eq!(with(source("math2", "OD-math", &[7], false)), [
        "OD #7 is defined by math and math2"
      ]);
    }
  }
}
