//! The streaming (fragmented) core pipeline — the sprint's parity gate.
//!
//! Streaming mode interleaves digest→build in fragments, spills closed
//! subtrees to disk, finishes them in a second, streaming pass, and splices
//! the processed segments back at their placeholders during serialization.
//! Perl is strictly digest-all→build-all, so this is a sanctioned divergence
//! (OXIDIZED_DESIGN) that must be INVISIBLE in the output: byte-identical
//! XML, or it cannot ship.
//!
//! Both assertions matter, in this order:
//!   1. the streaming machinery actually ENGAGED (yields + spills happened —
//!      a predicate that never fires would pass any comparison vacuously,
//!      exactly the false-negative the signal-integrity rule forbids);
//!   2. the output is byte-identical to the eager conversion.
//!
//! The fixture spans the constructs the edge-case catalog calls out:
//! sectioning at three depths (the spill spine), labels + refs across
//! fragments, display math with equation numbers, a tabular alignment, a
//! footnote pair inside one paragraph, verbatim, a group crossing content,
//! and non-ASCII text.

use latexml::converter::Converter;
use latexml_core::common::{Config, OutputFormat};

/// Convert in a fresh thread (State is thread-local), eager or streaming.
/// Returns (xml, yields, spilled_segments).
fn convert(source: &str, streaming: Option<usize>) -> (String, usize, usize) {
  let source = source.to_string();
  std::thread::Builder::new()
    .stack_size(64 * 1024 * 1024)
    .spawn(move || {
      latexml::util::test::init_test_rss_cap();
      let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
      let cfg = Config {
        format: OutputFormat::XML,
        streaming,
        // The contrib dispatcher the binaries install (see cluster/mod.rs):
        // without it, contrib-provided bindings resolve to nothing here while
        // working in production, and a fixture needing one degrades — in
        // MODE-DEPENDENT shapes, which reads as a phantom streaming
        // divergence (witness omnibus_natbib_bbl_sideload: 101 errors, an
        // empty eager doc, a partial streamed one).
        extra_bindings_dispatch: Some(std::rc::Rc::new(latexml_contrib::dispatch)),
        ..Config::default()
      };
      let mut c = Converter::from_config(cfg);
      c.initialize_session().expect("initialize");
      let r = c.convert(source.clone());
      let errors = latexml::util::test::error_count(&r.log);
      assert_eq!(
        errors, 0,
        "{source}: {errors} errors (streaming={streaming:?}):\n{}",
        r.log
      );
      let outcome = (
        r.result.expect("conversion produced XML"),
        latexml_core::stomach::fragment_yield_count(),
        latexml_core::document::spilled_segment_count(),
      );
      // See 114_streaming_corpus: free the thread's engine before exit.
      latexml_core::reset_thread_engine();
      outcome
    })
    .expect("spawn conversion thread")
    .join()
    .expect("conversion thread panicked")
}

/// The math-dense variant of the byte-identity gate: many formulas across
/// yield seams — chained ambiguous relations, elisions, XMDual-heavy
/// fractions/arrays, and `\label`/`\ref` between fragments (the idstore/XMRef
/// path). Guards the per-segment `parse_math` lifecycle: the deferred-discard
/// queue and idstore snapshot must be empty at every healthy segment
/// boundary, so the stale-state entry sweep (`sweep_stale_math_state`, the
/// pooled-worker dead-docref panic fix) stays a no-op and cannot touch memory
/// a later fragment's parse still needs.
#[test]
fn streaming_math_dense_is_byte_identical_to_eager() {
  let source = "tests/streaming/math_dense.tex";

  let (eager_xml, eager_yields, eager_spills) = convert(source, None);
  assert_eq!(eager_yields, 0, "eager must not yield");
  assert_eq!(eager_spills, 0, "eager must not spill");

  let (streamed_xml, yields, spills) = convert(source, Some(3));
  assert!(yields > 0, "streaming must actually yield");
  assert!(spills > 0, "streaming must actually spill closed subtrees");
  assert_eq!(
    eager_xml, streamed_xml,
    "math-dense streaming output must be byte-identical to eager"
  );
}

/// One time budget holds for the segments and the spine: it counts the formulas of both, and where it stops math parsing
/// the segments not reached are finished with the rest (2309.15933 and 2402.12051, streamed, ended with no document).
#[test]
fn the_time_budget_of_a_streamed_run_is_the_whole_documents() {
  use std::{cell::Cell, time::Duration};

  use latexml_math_parser::formula_reads;
  const READ: usize = 5;
  std::thread_local!(static STOP_AT: Cell<usize> = const { Cell::new(0) });
  let (xml, log, status, spills) = std::thread::Builder::new()
    .stack_size(64 * 1024 * 1024)
    .spawn(|| {
      latexml::util::test::init_test_rss_cap();
      let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
      let mut c = Converter::from_config(Config {
        format: OutputFormat::XML,
        streaming: Some(3),
        extra_bindings_dispatch: Some(std::rc::Rc::new(latexml_contrib::dispatch)),
        ..Config::default()
      });
      c.initialize_session().expect("initialize");
      STOP_AT.set(formula_reads() + READ);
      latexml_core::watchdog::set_time_left_override(Some(|| {
        let running = formula_reads() < STOP_AT.get();
        Duration::from_secs(if running { 1000 } else { 1 })
      }));
      let r = c.convert(String::from("tests/streaming/math_dense.tex"));
      latexml_core::watchdog::set_time_left_override(None);
      let spills = latexml_core::document::spilled_segment_count();
      latexml_core::reset_thread_engine();
      (r.result, r.log, r.status_code, spills)
    })
    .expect("spawn conversion thread")
    .join()
    .expect("conversion thread panicked");
  let xml = xml.expect("the document is written");
  assert!(spills > 1, "streaming must actually spill: {spills}");
  assert_eq!(status, 3, "{log}");
  let formulas = xml.matches("<XMath").count();
  let fatals: Vec<&str> = log.lines().filter(|l| l.contains("Fatal:")).collect();
  assert_eq!(fatals.len(), 1, "{log}");
  assert!(
    fatals[0].contains("Fatal:Timeout:TimeBudget")
      && fatals[0].contains(&format!("{} of {formulas} formulas", formulas - READ)),
    "{formulas} formulas: {log}"
  );
  let parsed = xml.split("<Math ").skip(1);
  assert_eq!(
    parsed
      .filter(|m| m[..m.find('>').expect("a start tag")].contains(" text="))
      .count(),
    READ,
    "{xml}"
  );
  assert!(!xml.contains(" _"), "every segment is finalized: {xml}");
}

/// The pace of the formulas leaves out the work on the segments between them: where only that takes time, every formula is
/// read (2308.09670, 1906.02170 and 2101.02031 lost over nine tenths of theirs, though they ended in time).
#[test]
fn the_time_budget_leaves_out_the_work_between_the_segments() {
  use std::{cell::Cell, time::Duration};

  // 300 s pass before each segment's formulas and none within them; 5 s are left at the end.
  std::thread_local!(static SEGMENTS: Cell<(u32, u64)> = const { Cell::new((0, 0)) });
  let (xml, log, status, segments) = std::thread::Builder::new()
    .stack_size(64 * 1024 * 1024)
    .spawn(|| {
      latexml::util::test::init_test_rss_cap();
      let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
      let mut c = Converter::from_config(Config {
        format: OutputFormat::XML,
        streaming: Some(3),
        extra_bindings_dispatch: Some(std::rc::Rc::new(latexml_contrib::dispatch)),
        ..Config::default()
      });
      c.initialize_session().expect("initialize");
      latexml_core::watchdog::set_time_left_override(Some(|| {
        let formulas = latexml_core::telemetry::with(|t| t.formulae);
        let (counted, mut segments) = SEGMENTS.get();
        if formulas > counted {
          segments += 1;
          SEGMENTS.set((formulas, segments));
        }
        Duration::from_secs(1000_u64.saturating_sub(300 * segments).max(5))
      }));
      let r = c.convert(String::from("tests/streaming/math_dense.tex"));
      latexml_core::watchdog::set_time_left_override(None);
      latexml_core::reset_thread_engine();
      (r.result, r.log, r.status_code, SEGMENTS.get().1)
    })
    .expect("spawn conversion thread")
    .join()
    .expect("conversion thread panicked");
  assert!(
    segments > 4,
    "formulas are read after the time ran low: {segments}"
  );
  assert_eq!(status, 0, "{log}");
  let xml = xml.expect("the document is written");
  assert_eq!(
    xml.matches(" text=").count(),
    xml.matches("<Math ").count(),
    "{xml}"
  );
}

/// The seconds to the deadline once so many formulas are read.
type Clock = fn(usize) -> u64;

/// `math_dense` with `left(formulas read)` seconds to the deadline: the XML, the log, the status, and what `then` returns
/// on the engine the conversion leaves live.
fn on_a_clock<T: Send + 'static>(
  config: Config,
  left: Clock,
  then: fn() -> T,
) -> (String, String, usize, T) {
  use std::cell::Cell;

  use latexml_core::watchdog::set_time_left_override;
  use latexml_math_parser::formula_reads;
  std::thread_local!(static CLOCK: Cell<(usize, Clock)> = const { Cell::new((0, |_| 0)) });
  let (streaming, post_follows) = (config.streaming, config.post_follows);
  std::thread::Builder::new()
    .stack_size(64 * 1024 * 1024)
    .spawn(move || {
      latexml::util::test::init_test_rss_cap();
      let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
      let mut c = Converter::from_config(Config {
        format: OutputFormat::XML,
        extra_bindings_dispatch: Some(std::rc::Rc::new(latexml_contrib::dispatch)),
        streaming,
        post_follows,
        ..Config::default()
      });
      c.initialize_session().expect("initialize");
      CLOCK.set((formula_reads(), left));
      set_time_left_override(Some(|| {
        let (first, left) = CLOCK.get();
        std::time::Duration::from_secs(left(formula_reads() - first))
      }));
      let r = c.convert(String::from("tests/streaming/math_dense.tex"));
      let after = then();
      set_time_left_override(None);
      latexml_core::reset_thread_engine();
      let xml = r.result.expect("the document is written");
      (xml, r.log, r.status_code, after)
    })
    .expect("spawn conversion thread")
    .join()
    .expect("conversion thread panicked")
}

/// The time post-processing needs is kept only where it follows (`Config::post_follows`): with XML output the same clock
/// lets every formula be read (2204.05240 lost 9,010 of 9,485 with 52 of its 60 s left).
#[test]
fn the_time_budget_keeps_time_for_post_processing_only_where_it_follows() {
  // Five seconds a formula, then 8 s that stay: too few for the page, enough for the XML.
  let left = |read: usize| 40_u64.saturating_sub(5 * read as u64).max(8);
  for streaming in [None, Some(3)] {
    let run = |post_follows| {
      let config = Config {
        streaming,
        post_follows,
        ..Config::default()
      };
      let (xml, log, status, ()) = on_a_clock(config, left, || ());
      (xml.matches(" text=").count(), xml, log, status)
    };
    let (parsed, xml, log, status) = run(false);
    assert_eq!(status, 0, "{log}");
    assert_eq!(parsed, xml.matches("<Math ").count(), "{xml}");
    let (parsed, _, log, status) = run(true);
    assert_eq!(status, 3, "{log}");
    assert_eq!(parsed, 6, "{log}");
    assert_eq!(log.matches("Fatal:Timeout:TimeBudget").count(), 1, "{log}");
  }
}

/// What a streamed run spilled is that document's: a second one read on its live engine, as a `.bib` is, has a budget of
/// its own (`bib_session`).
#[test]
fn the_time_budget_of_a_document_after_a_streamed_one_is_its_own() {
  use latexml::core_interface::{DigestionAPI, DigestionOptions};
  use latexml_core::common::DigestionMode;

  let config = Config {
    streaming: Some(3),
    ..Config::default()
  };
  // Six seconds a formula once the second document's four begin: 9 s are left for the last.
  let left = |read: usize| match read {
    0..FORMULAS => 1000,
    read => 27_u64.saturating_sub(6 * (read - FORMULAS) as u64),
  };
  let (first, log, status, second) = on_a_clock(config, left, || {
    assert!(latexml_core::document::spilled_segment_count() > 1);
    latexml_core::util::logger::bind_log();
    let mut core = latexml_core::Core { preload: Vec::new() };
    let source = String::from("literal:$a+b$, $a+c$, $b+c$ and $a+b+c$.");
    let digested = core.digest_file(source, DigestionOptions {
      mode: Some(DigestionMode::TeX),
      noinitialize: Some(true),
      ..DigestionOptions::default()
    });
    let document = core.convert_document(digested.expect("digested"));
    let xml = document.expect("converted").serialize_to_string();
    (xml, latexml_core::util::logger::flush_log())
  });
  assert_eq!(
    (status, first.matches("<XMath").count()),
    (0, FORMULAS),
    "{log}"
  );
  let (xml, log) = second;
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!(xml.matches(" text=").count(), 4, "{xml}");
}

/// The formulas of `math_dense`.
const FORMULAS: usize = 30;

/// The math parser's `d`-token evidence is the whole document's in both modes: the lone `\rho_t\,dt` of the first
/// section reads as a differential from the integral of the last, though pass 2 parses its segment before the spine
/// that holds the evidence (`Document::spill_observer`, `latexml_math_parser::read_differential_evidence`).
#[test]
fn streaming_differential_evidence_is_the_whole_documents() {
  let source = "tests/streaming/differential_evidence_follows.tex";
  let (eager_xml, ..) = convert(source, None);
  let (streamed_xml, yields, spills) = convert(source, Some(3));
  assert!(
    yields > 0 && spills > 0,
    "streaming must actually yield and spill"
  );
  assert!(
    eager_xml.contains(r#"text="rho _ t * differential-d@(t)""#),
    "the lone dt reads the document's evidence:\n{eager_xml}"
  );
  assert_eq!(
    eager_xml, streamed_xml,
    "streamed output must be byte-identical to eager"
  );
}

#[test]
fn streaming_is_byte_identical_to_eager() {
  let source = "tests/streaming/streaming_gate.tex";

  let (eager_xml, eager_yields, eager_spills) = convert(source, None);
  assert_eq!(eager_yields, 0, "eager must not yield");
  assert_eq!(eager_spills, 0, "eager must not spill");

  let (streamed_xml, yields, spills) = convert(source, Some(3));
  assert!(yields > 0, "streaming must actually yield");
  assert!(spills > 0, "streaming must actually spill closed subtrees");
  if eager_xml != streamed_xml {
    // Locate the first divergence for a diagnosable failure.
    let byte = eager_xml
      .bytes()
      .zip(streamed_xml.bytes())
      .position(|(a, b)| a != b)
      .unwrap_or_else(|| eager_xml.len().min(streamed_xml.len()));
    let lo = byte.saturating_sub(200);
    panic!(
      "streaming output diverges from eager at byte {byte}\n--- eager ---\n{}\n--- streamed ---\n{}",
      &eager_xml[lo..(byte + 200).min(eager_xml.len())],
      &streamed_xml[lo..(byte + 200).min(streamed_xml.len())],
    );
  }
}

/// A streamed conversion (budget 3) asked to serialize into `handoff`. Returns (result, handoff_file, log,
/// spilled segments, nested splices).
fn convert_with_handoff(
  source: &str,
  handoff: String,
) -> (Option<String>, Option<String>, String, usize, usize) {
  let source = source.to_string();
  std::thread::Builder::new()
    .stack_size(64 * 1024 * 1024)
    .spawn(move || {
      latexml::util::test::init_test_rss_cap();
      let _ = latexml_core::util::logger::init(log::LevelFilter::Info);
      let cfg = Config {
        format: OutputFormat::XML,
        streaming: Some(3),
        extra_bindings_dispatch: Some(std::rc::Rc::new(latexml_contrib::dispatch)),
        handoff_file: Some(handoff),
        ..Config::default()
      };
      let mut c = Converter::from_config(cfg);
      c.initialize_session().expect("initialize");
      let r = c.convert(source);
      let outcome = (
        r.result,
        r.handoff_file,
        r.log,
        latexml_core::document::spilled_segment_count(),
        latexml_core::document::nested_splice_count(),
      );
      latexml_core::reset_thread_engine();
      outcome
    })
    .expect("spawn conversion thread")
    .join()
    .expect("conversion thread panicked")
}

/// A split run's core result goes to post through `Config::handoff_file`, serialized there without a `String`
/// (issue 777: Nasser's whole book died reallocating its 1 GiB core XML to 2 GiB). The file holds
/// `serialize_to_string`'s bytes, trailing-newline trim included, on a streamed document whose assembly splices
/// segments nested in other segments (`splice_segment_text`).
#[test]
fn streaming_handoff_file_is_byte_identical_to_the_string() {
  let source = "tests/streaming/streaming_gate.tex";
  let (eager_xml, ..) = convert(source, None);
  let dir = tempfile::tempdir().expect("tempdir");
  // A directory that does not exist yet: the converter creates it, as the page writer would.
  let path = dir.path().join("site").join("handoff.xml");
  let (result, handoff_file, log, spills, nested) =
    convert_with_handoff(source, path.to_string_lossy().into_owned());
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert!(
    spills > 0 && nested > 0,
    "the assembly must splice nested segments: {spills} spilled, {nested} nested"
  );
  assert_eq!(
    result.as_deref(),
    Some(""),
    "no String result beside the file"
  );
  assert_eq!(
    handoff_file.as_deref(),
    Some(path.to_string_lossy().as_ref())
  );
  let written = std::fs::read_to_string(&path).expect("the handoff file");
  assert!(
    written == eager_xml,
    "the handoff file must hold the String's bytes"
  );
}

/// A handoff file that cannot be written (here its directory is a regular file) is reported at Info, as post's own
/// staging failure is, and the result falls back to the `String`: the same bytes, no error, no file left behind.
#[test]
fn unwritable_handoff_file_falls_back_to_the_string() {
  let source = "tests/streaming/streaming_gate.tex";
  let (eager_xml, ..) = convert(source, None);
  let dir = tempfile::tempdir().expect("tempdir");
  let blocker = dir.path().join("not-a-dir");
  std::fs::write(&blocker, "").expect("blocker written");
  let path = blocker.join("handoff.xml");
  let (result, handoff_file, log, ..) =
    convert_with_handoff(source, path.to_string_lossy().into_owned());
  assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
  assert_eq!(latexml::util::test::warning_count(&log), 0, "{log}");
  assert!(
    log.contains("Info:serialize:handoff could not serialize the core result to"),
    "the failure must be reported:\n{log}"
  );
  assert_eq!(handoff_file, None);
  assert!(
    result.as_deref() == Some(eager_xml.as_str()),
    "the String result"
  );
  let left: Vec<_> = std::fs::read_dir(dir.path())
    .expect("readdir")
    .filter_map(|e| e.ok().map(|e| e.file_name()))
    .collect();
  assert_eq!(left, ["not-a-dir"], "no handoff file left behind");
}

/// A handoff whose write fails mid-file (a symlink to `/dev/full`: created, then `ENOSPC` on the first chunk) takes
/// the same fallback, and the partial file goes: `serialize_to_file`'s removal, which a failed directory never reaches.
#[test]
#[cfg_attr(not(unix), allow(clippy::needless_return))] // the skip is the whole body off Unix
fn handoff_write_error_removes_the_partial_file() {
  if cfg!(not(target_os = "linux")) || !std::path::Path::new("/dev/full").exists() {
    eprintln!("SKIP handoff_write_error_removes_the_partial_file: needs Linux's /dev/full");
    return;
  }
  #[cfg(unix)]
  {
    let source = "tests/streaming/streaming_gate.tex";
    let (eager_xml, ..) = convert(source, None);
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("handoff.xml");
    std::os::unix::fs::symlink("/dev/full", &path).expect("symlink");
    let (result, handoff_file, log, ..) =
      convert_with_handoff(source, path.to_string_lossy().into_owned());
    assert_eq!(latexml::util::test::error_count(&log), 0, "{log}");
    assert_eq!(latexml::util::test::warning_count(&log), 0, "{log}");
    assert!(
      log.lines().any(
        |l| l.starts_with("Info:serialize:handoff could not serialize")
          && l.contains("(os error 28)")
      ),
      "the write error must be reported:\n{log}"
    );
    assert_eq!(handoff_file, None);
    assert!(
      result.as_deref() == Some(eager_xml.as_str()),
      "the String result"
    );
    assert!(
      std::fs::symlink_metadata(&path).is_err(),
      "the partial file is removed"
    );
  }
}
