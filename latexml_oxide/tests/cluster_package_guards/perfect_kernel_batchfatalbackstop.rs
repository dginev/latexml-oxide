//! FATALBACKSTOP (DG 2026-12-18): a resource Fatal a binding catches still stops the reading, as Perl's `Fatal` yanks
//! the input at the raise, eval or not (Common/Error.pm:286, :313, :345-348). `error::record_last_fatal` stashes it,
//! `stomach::check_timeout` raises it at the next digestion step, and `finish_digestion_fatal` takes it (OD #251).

/// One row per catch shape: an expansion a binding macro catches (siunitx's unit reader, the witness 2507.15382), a
/// primitive's optional argument (`\color[model]`), a digestion (listings' `backgroundcolor`), a Rhai script's
/// `try`/`catch` (OD #1028's reconciliation), and a script that catches it again where the next step raises it (the
/// stash is re-armed until the digestion's end takes it). Each loops in pdflatex too; each ends as the uncaught loop does: one
/// Fatal, the "not recovering" Warning, no document (a resource Fatal keeps only completed bodies, OD #251).
#[test]
fn a_caught_resource_fatal_stops_the_reading() {
  type Row<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)]);
  let rows: [Row; 5] = [
    (
      "siunitx unit",
      include_str!(
        "../../../tools/perfect_kernel/repros/expansion-primitives/caught_loop_fatal_in_a_siunitx_unit_stops_reading.tex"
      ),
      &[],
    ),
    (
      "color model",
      include_str!(
        "../../../tools/perfect_kernel/repros/expansion-primitives/caught_loop_fatal_in_a_color_model_stops_reading.tex"
      ),
      &[],
    ),
    (
      "listings background",
      include_str!(
        "../../../tools/perfect_kernel/repros/expansion-primitives/caught_loop_fatal_in_a_listings_background_stops_reading.tex"
      ),
      &[],
    ),
    (
      "Rhai try/catch",
      include_str!(
        "../../../tools/perfect_kernel/repros/rhai-bindings/caught_loop_fatal_in_a_script_stops_reading.tex"
      ),
      &[(
        "lxcaughtloop.sty.rhai",
        include_str!("../../../tools/perfect_kernel/repros/rhai-bindings/lxcaughtloop.sty.rhai"),
      )],
    ),
    (
      "Rhai try/catch, caught again",
      include_str!(
        "../../../tools/perfect_kernel/repros/rhai-bindings/caught_loop_fatal_caught_again_in_a_script_stops_reading.tex"
      ),
      &[(
        "lxcaughtloop.sty.rhai",
        include_str!("../../../tools/perfect_kernel/repros/rhai-bindings/lxcaughtloop.sty.rhai"),
      )],
    ),
  ];
  let mut failures = Vec::new();
  for (name, tex, files) in rows {
    // (a lower pushback limit than the default 5,000,000, for the test's sake: the loop is the same)
    let (log, xml, status, code) = latexml::util::test::convert_files_with_status(
      tex,
      files,
      Some("[pushbacklimit=200000]latexml.sty"),
    );
    let fatals: Vec<&str> = log.lines().filter(|l| l.starts_with("Fatal:")).collect();
    let errors = log.lines().filter(|l| l.starts_with("Error:")).count();
    let warnings: Vec<&str> = log.lines().filter(|l| l.starts_with("Warning:")).collect();
    if fatals != ["Fatal:Timeout:PushbackLimit Pushback limit of 200000 exceeded, infinite loop?"]
      || errors != 0
      || warnings
        != [
          "Warning:recovery:digest_internal digest_internal: resource failure (Timeout/PushbackLimit) — not recovering",
        ]
      || code != 3
      || !status.ends_with("1 fatal error")
      || xml.trim() != r#"<?xml version="1.0" encoding="UTF-8"?>"#
    {
      failures.push(format!(
        "{name}: fatals {fatals:#?}, {errors} Error: lines, warnings {warnings:#?}, status {status:?} ({code})\n{xml}\n{log}"
      ));
    }
  }
  assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// No-regression (the brief's probe-run guard): a resource Fatal a binding catches inside the title-page check's
/// speculative run is that run's: the run's `DiagnosticsHold` drops its stash with the discard, so the document is
/// not stopped by a Fatal the real `\maketitle` never raises (user ruling 2026-10-19; astro-ph0203021's sibling).
#[test]
fn a_probe_runs_caught_resource_fatal_is_its_own() {
  let (log, xml, _status, code) = latexml::util::test::convert_files_with_status(
    include_str!(
      "../../../tools/perfect_kernel/repros/rhai-bindings/caught_loop_fatal_in_a_title_page_probe_is_discarded.tex"
    ),
    &[(
      "lxcaughtloop.sty.rhai",
      include_str!("../../../tools/perfect_kernel/repros/rhai-bindings/lxcaughtloop.sty.rhai"),
    )],
    Some("[rawclasses,pushbacklimit=200000]latexml.sty"),
  );
  let diagnostics: Vec<&str> = log
    .lines()
    .filter(|l| l.starts_with("Fatal:") || l.starts_with("Error:") || l.starts_with("Warning:"))
    .collect();
  assert_eq!((diagnostics.as_slice(), code), (&[][..], 0), "{log}");
  latexml::util::test::assert_element(&xml, "title", &[], "<title>X</title>");
  latexml::util::test::assert_element(
    &xml,
    "creator",
    &[],
    r#"<creator role="author"><personname>A</personname></creator>"#,
  );
  latexml::util::test::assert_element(
    &xml,
    "para",
    &[r#"xml:id="p1""#],
    r#"<para xml:id="p1"><p>Text</p></para>"#,
  );
}

/// The title-page runs Perl never makes (a locked class command's run, replay or deposit) — the `\@maketitle` deposit (a loop color.sty's binding catches, one
/// a Rhai script catches, one uncaught: row DEPOSITRUNAWAY), the replay of a class's own `\maketitle` body, a refused
/// class setter's replay, a class `\title` run inside `{titlepage}` — drop a runaway limit raised in them with the run,
/// as the title-page check drops its own (`sect05.rs` `TitleRunStart`; user rulings 2026-10-19, 2026-12-18): the
/// document converts whole, with no diagnostic, and the run's Info says it ran away. One row per run site.
#[test]
fn a_title_page_runs_runaway_is_its_own() {
  let rhai: &[(&str, &str)] = &[(
    "lxcaughtloop.sty.rhai",
    include_str!("../../../tools/perfect_kernel/repros/rhai-bindings/lxcaughtloop.sty.rhai"),
  )];
  type Row<'a> = (&'a str, &'a str, &'a [(&'a str, &'a str)], bool);
  let rows: [Row; 6] = [
    (
      "deposit, caught by color.sty's binding",
      include_str!(
        "../../../tools/perfect_kernel/repros/sectioning-frontmatter/title_run_runaway_caught_in_the_deposit_is_dropped.tex"
      ),
      &[],
      true,
    ),
    (
      "deposit, caught by a script",
      include_str!(
        "../../../tools/perfect_kernel/repros/rhai-bindings/title_run_runaway_caught_by_a_script_in_the_deposit_is_dropped.tex"
      ),
      rhai,
      true,
    ),
    (
      "deposit, uncaught",
      include_str!(
        "../../../tools/perfect_kernel/repros/sectioning-frontmatter/title_run_runaway_in_the_deposit_is_dropped.tex"
      ),
      &[],
      true,
    ),
    (
      "class \\maketitle replay",
      include_str!(
        "../../../tools/perfect_kernel/repros/sectioning-frontmatter/title_run_runaway_in_the_class_maketitle_replay_is_dropped.tex"
      ),
      &[],
      true,
    ),
    (
      "class setter replay",
      include_str!(
        "../../../tools/perfect_kernel/repros/sectioning-frontmatter/title_run_runaway_in_a_class_setter_replay_is_dropped.tex"
      ),
      &[],
      true,
    ),
    (
      "class \\title in {titlepage}",
      include_str!(
        "../../../tools/perfect_kernel/repros/sectioning-frontmatter/title_run_runaway_in_a_titlepage_class_title_is_dropped.tex"
      ),
      &[],
      false,
    ),
  ];
  for (name, tex, files, has_author) in rows {
    // (a lower pushback limit than the default 5,000,000, for the test's sake: the loop is the same)
    let (log, xml, _status, code) = latexml::util::test::convert_files_with_status(
      tex,
      files,
      Some("[rawclasses,pushbacklimit=200000]latexml.sty"),
    );
    let diagnostics: Vec<&str> = log
      .lines()
      .filter(|l| l.starts_with("Fatal:") || l.starts_with("Error:") || l.starts_with("Warning:"))
      .collect();
    assert_eq!(
      (diagnostics.as_slice(), code),
      (&[][..], 0),
      "{name}\n{log}"
    );
    let infos: Vec<&str> = log.lines().filter(|l| l.starts_with("Info:")).collect();
    assert!(
      infos.iter().any(|l| l.contains(" ran away"))
        && !infos.iter().any(|l| l.contains("raised 0 error(s)")),
      "{name}\n{infos:#?}"
    );
    latexml::util::test::assert_element(&xml, "title", &[], "<title>X</title>");
    if has_author {
      latexml::util::test::assert_element(
        &xml,
        "creator",
        &[],
        r#"<creator role="author"><personname>A</personname></creator>"#,
      );
    } else {
      assert!(!xml.contains("<creator"), "{name}\n{xml}");
    }
    latexml::util::test::assert_element(
      &xml,
      "para",
      &[r#"xml:id="p1""#],
      r#"<para xml:id="p1"><p>Text</p></para>"#,
    );
  }
}

/// A resource Fatal a binding catches ends the box or the package being read where it is stashed
/// (`stomach::stashed_while_read`), as Perl's input ends on the gullet its `Fatal` emptied (Stomach.pm:141,
/// Gullet.pm:124-125, Error.pm:345-348): the `LXREAD` Warning after the caught loop is never raised (the reading loop of
/// an `\mbox`, boxes_lists.rs, and of a package read raw, content.rs `load_tex_definitions`). Then the document stops as
/// in `a_caught_resource_fatal_stops_the_reading`.
#[test]
fn a_caught_resource_fatal_ends_what_is_read() {
  let rows = [
    (
      "an \\mbox",
      include_str!(
        "../../../tools/perfect_kernel/repros/expansion-primitives/caught_loop_fatal_ends_the_box_being_read.tex"
      ),
    ),
    (
      "a package read raw",
      include_str!(
        "../../../tools/perfect_kernel/repros/expansion-primitives/caught_loop_fatal_ends_the_package_being_read.tex"
      ),
    ),
  ];
  for (name, tex) in rows {
    let (log, xml, status, code) = latexml::util::test::convert_files_with_status(
      tex,
      &[],
      Some("[rawstyles,pushbacklimit=200000]latexml.sty"),
    );
    let diagnostics: Vec<&str> = log
      .lines()
      .filter(|l| l.starts_with("Fatal:") || l.starts_with("Error:") || l.starts_with("Warning:"))
      .collect();
    assert_eq!(
      (diagnostics.as_slice(), code, xml.trim()),
      (
        &[
          "Fatal:Timeout:PushbackLimit Pushback limit of 200000 exceeded, infinite loop?",
          "Warning:recovery:digest_internal digest_internal: resource failure (Timeout/PushbackLimit) — not recovering",
        ][..],
        3,
        r#"<?xml version="1.0" encoding="UTF-8"?>"#
      ),
      "{name}: status {status:?}\n{log}"
    );
  }
}

/// Streamed (one top-level body a fragment, `Config::streaming`), a catch that is a whole top-level step is followed by
/// a fragment seam, and one in the digestion's last step by no further step: neither has a next read to raise the stash,
/// so `stream_pass1` hands the step's stash to `finish_digestion_fatal` before the build, as the eager steps and end do
/// (core_interface.rs). Each row stops as its uncaught `\loopy` at the same spot streams: the same diagnostics, the same
/// partial document.
#[test]
fn a_caught_resource_fatal_stops_a_streamed_reading() {
  let rows = [
    (
      "at a seam",
      include_str!(
        "../../../tools/perfect_kernel/repros/expansion-primitives/caught_loop_fatal_at_a_streaming_seam_stops_reading.tex"
      ),
      &["Before the loop."][..],
    ),
    (
      "in the last step",
      include_str!(
        "../../../tools/perfect_kernel/repros/expansion-primitives/caught_loop_fatal_in_the_last_streamed_step_stops_the_document.tex"
      ),
      &["Before the loop.", "After it.\n"][..],
    ),
  ];
  let streamed = |tex: &str| {
    let (log, xml, _, code) = latexml::util::test::convert_files_with_status_streamed(
      tex,
      &[],
      Some("[pushbacklimit=200000]latexml.sty"),
      1,
    );
    let diagnostics: Vec<String> = log
      .lines()
      .filter(|l| l.starts_with("Fatal:") || l.starts_with("Error:") || l.starts_with("Warning:"))
      .map(String::from)
      .collect();
    (diagnostics, code, xml)
  };
  for (name, tex, paragraphs) in rows {
    let caught = streamed(tex);
    let uncaught = streamed(&tex.replace(r"\color[\loopy]{1,0,0}", r"\loopy"));
    assert_eq!(caught, uncaught, "{name}");
    let doc = roxmltree::Document::parse(&caught.2).expect("well-formed partial");
    let texts: Vec<&str> = doc
      .descendants()
      .filter(|n| n.has_tag_name("p"))
      .filter_map(|n| n.text())
      .collect();
    assert_eq!(
      (caught.0.as_slice(), caught.1, texts.as_slice()),
      (
        &[
          "Fatal:Timeout:PushbackLimit Pushback limit of 200000 exceeded, infinite loop?",
          "Warning:recovery:digest_internal digest_internal: resource failure (Timeout/PushbackLimit) — not recovering",
          "Warning:internal:core_interface convert_streaming: digestion stopped by a resource fatal (Timeout/PushbackLimit) — keeping the document built so far",
          "Warning:internal:core_interface convert_streaming: fatal stop — emitting the cheap partial (pass 2 and the finalize tail skipped to avoid allocating at the memory ceiling)",
        ]
        .map(String::from)[..],
        3,
        paragraphs
      ),
      "{name}\n{}",
      caught.2
    );
  }
}
