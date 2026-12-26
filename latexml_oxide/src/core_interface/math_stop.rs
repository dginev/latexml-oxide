//! What becomes of a document whose math parsing a resource Fatal stopped: it is kept, as a stopped digestion's or
//! build's is.

use latexml_core::{
  common::error::{ErrorCategory, ErrorTarget, Result, emit_warn},
  state, stomach,
};

/// How a document's math parsing ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum MathParsed {
  /// Every formula was read.
  Whole,
  /// A Fatal stopped it; the document is finished, the formulas not reached left as under `--nomathparse`.
  Stopped,
  /// The deadline stopped it: the document is given back as it stands (`takes_the_cheap_partial`).
  OutOfTime,
}

/// Announces a resource Fatal that ended `parse_math`, and says how to go on; any other `Err` is the caller's.
pub(super) fn keep_the_document(parsed: Result<()>) -> Result<MathParsed> {
  let Err(e) = parsed else {
    return Ok(MathParsed::Whole);
  };
  if !matches!(e.target, ErrorTarget::Timeout)
    || matches!(e.category, ErrorCategory::StreamingRestart)
  {
    return Err(e);
  }
  let out_of_time = matches!(e.category, ErrorCategory::Convert);
  e.log_fatal();
  // (past a deadline the build latched, the watchdog may end the process before the document is written)
  let kept = if out_of_time {
    "the formulas not reached stay unparsed"
  } else {
    "keeping the document, the formulas not reached unparsed"
  };
  emit_warn(
    "internal",
    "core_interface",
    &format!(
      "math parsing stopped early ({:?}/{:?}) — {kept}",
      e.target, e.category
    ),
  );
  stomach::take_stashed_resource_fatal();
  super::take_the_latch_of_a_kept_document(&e);
  // (the segments and the spine still to come)
  state::set_nomathparse_flag(true);
  Ok(if out_of_time {
    MathParsed::OutOfTime
  } else {
    MathParsed::Stopped
  })
}

#[cfg(test)]
mod tests {
  use std::{cell::Cell, time::Duration};

  use latexml_core::{
    common::error::{ErrorTarget, get_status_code, get_status_message, initialize_report},
    document::Document,
    state, stomach, watchdog,
  };
  use latexml_math_parser::formula_reads;

  /// A formula of `terms` summands.
  fn sum(terms: usize) -> String {
    let plus = r#"<XMTok role="ADDOP" meaning="plus">+</XMTok>"#;
    let items = vec![r#"<XMTok role="ID">a</XMTok>"#; terms].join(plus);
    format!(r#"<Math mode="inline"><XMath>{items}</XMath></Math>"#)
  }

  /// A paragraph for each of `formulas`, finished after `stop` set the budget: the output.
  fn finished_under(formulas: &[String], stop: impl FnOnce()) -> String {
    let paragraphs: String = formulas.iter().map(|f| format!("<p>{f}</p>")).collect();
    let xml = format!(r#"<document xmlns="http://dlmf.nist.gov/LaTeXML">{paragraphs}</document>"#);
    let parsed = libxml::parser::Parser::default()
      .parse_string(&xml)
      .expect("the source");
    let mut document = Document::from_xml_document(parsed, Default::default()).expect("wrapped");
    state::set_nomathparse_flag(false);
    stop();
    super::super::finish_document(&mut document).expect("the document is kept");
    stomach::set_memory_cap(None);
    stomach::set_timeout(0);
    watchdog::set_time_left_override(None);
    document.serialize_to_string()
  }

  /// Which formulas have a reading. The run stopped with one Fatal, and the document is finalized.
  fn read(xml: &str) -> Vec<bool> {
    assert!(state::get_nomathparse_flag(), "no later segment is parsed");
    assert_eq!(get_status_code(), 3, "a Fatal's status");
    let status = get_status_message();
    assert!(status.contains("1 fatal error"), "{status}");
    xml
      .split("<Math ")
      .skip(1)
      .map(|formula| formula[..formula.find('>').expect("a start tag")].contains(" text="))
      .collect()
  }

  /// The memory is read before each formula: the first of three takes more than was left, and the second is not read
  /// (1805.03107: libmarpa aborted the process; read at every 1,024th formula, one of 600 passed the ceiling).
  #[test]
  fn the_memory_limit_stops_math_parsing_at_the_next_formula() {
    let _engine = crate::util::preset::new_test_engine();
    initialize_report();
    // (what the first parse of a process loads is not the formula's)
    finished_under(&[sum(2)], || {});
    if watchdog::process_rss_kb().is_none() {
      latexml_core::util::test_skip::skip_this("this platform states no resident set size");
      return;
    }
    let xml = finished_under(&[sum(300), sum(2), sum(2)], || {
      let now = watchdog::process_rss_kb().expect("read above");
      stomach::set_memory_cap(Some((now + 8 * 1024) * 1024));
    });
    assert_eq!(read(&xml), [true, false, false], "{xml}");
    assert_eq!(xml.matches("XMApp>").count(), 2, "the rest as built");
    assert!(!xml.contains(" _"), "finalized");
  }

  /// After a build the fuse stopped, the formulas are still checked, and the Fatal is the build's own.
  #[test]
  fn a_build_stopped_for_memory_stops_math_parsing_without_a_second_fatal() {
    let _engine = crate::util::preset::new_test_engine();
    initialize_report();
    let xml = finished_under(&[sum(2), sum(2)], || {
      let built: latexml_core::common::error::Result<()> =
        (|| latexml_core::fatal!(Timeout, MemoryBudget, "Memory budget exceeded"))();
      assert!(matches!(built, Err(e) if matches!(e.target, ErrorTarget::Timeout)));
      stomach::set_memory_cap(Some(1));
    });
    assert_eq!(read(&xml), [false, false], "{xml}");
  }

  /// The document a stop in math parsing leaves is the result: no rerun under --streaming, which would discard it, is
  /// asked for. A stop of the digestion keeps the one it asked for.
  #[test]
  fn only_a_stop_of_the_digestion_asks_for_a_rerun() {
    let _engine = crate::util::preset::new_test_engine();
    initialize_report();
    if watchdog::process_rss_kb().is_none() {
      latexml_core::util::test_skip::skip_this("this platform states no resident set size");
      return;
    }
    stomach::take_streaming_restart_signal();
    let formulas = [sum(2), sum(2)];
    let xml = finished_under(&formulas, || stomach::set_memory_cap(Some(1)));
    assert_eq!(read(&xml), [false, false], "{xml}");
    assert_eq!(stomach::take_streaming_restart_signal(), None);

    initialize_report();
    // (a reading within 10 ms of the last is skipped)
    std::thread::sleep(Duration::from_millis(20));
    let xml = finished_under(&formulas, || {
      stomach::set_memory_cap(Some(1));
      let digested = (0..1024).try_for_each(|_| stomach::check_timeout());
      assert!(digested.is_err(), "the fuse stops the digestion");
    });
    assert_eq!(read(&xml), [false, false], "{xml}");
    assert_eq!(
      stomach::take_streaming_restart_signal(),
      Some(stomach::RestartSignal::Fuse)
    );
  }

  thread_local! {
    static TIME_FOR: Cell<usize> = const { Cell::new(0) };
  }

  /// A clock with time for `formulas` more readings, then with one second left.
  fn time_for(formulas: usize) {
    TIME_FOR.set(formula_reads() + formulas);
    watchdog::set_time_left_override(Some(|| {
      Duration::from_secs(if formula_reads() < TIME_FOR.get() {
        1000
      } else {
        1
      })
    }));
  }

  /// Math parsing stops when the time left is what the document needs, and the document is written: on the base the
  /// watchdog ended the process with none (2309.15933, 1509.01908).
  #[test]
  fn the_time_budget_stops_math_parsing_in_time_to_write_the_document() {
    let _engine = crate::util::preset::new_test_engine();
    initialize_report();
    let _ = latexml_core::util::logger::init(log::LevelFilter::Warn);
    latexml_core::util::logger::bind_log();
    let formulas = [sum(2), sum(2), sum(2)];
    let xml = finished_under(&formulas, || time_for(1));
    assert_eq!(read(&xml), [true, false, false], "{xml}");
    assert_eq!(xml.matches("XMApp>").count(), 2, "the rest as built");
    assert!(!xml.contains(" _"), "finalized");
    let log = latexml_core::util::logger::flush_log();
    let fatals: Vec<&str> = log.lines().filter(|l| l.contains("Fatal:")).collect();
    assert_eq!(fatals.len(), 1, "{log}");
    assert!(
      fatals[0].contains("Fatal:Timeout:TimeBudget") && fatals[0].contains("2 of 3 formulas"),
      "{log}"
    );

    // With time for them all there is no Fatal, however little is left after the last.
    initialize_report();
    let xml = finished_under(&formulas, || time_for(3));
    assert_eq!(get_status_code(), 0);
    assert_eq!(xml.matches(" text=").count(), 3, "{xml}");
  }

  /// A formula is read after those in its text boxes: a stop there leaves it unread too.
  #[test]
  fn the_time_budget_stops_inside_a_formula_at_a_nested_one() {
    let _engine = crate::util::preset::new_test_engine();
    initialize_report();
    let nested = format!(
      r#"<Math mode="inline"><XMath><XMTok role="ID">c</XMTok><XMText>if {}</XMText></XMath></Math>"#,
      sum(2)
    );
    let xml = finished_under(&[nested, sum(2)], || time_for(1));
    assert_eq!(read(&xml), [false, false, false], "{xml}");
    assert!(!xml.contains(" _"), "finalized");
  }

  /// A build the memory fuse stopped keeps its Fatal the only one when the time runs out too.
  #[test]
  fn the_time_budget_adds_no_fatal_to_the_builds() {
    let _engine = crate::util::preset::new_test_engine();
    initialize_report();
    let xml = finished_under(&[sum(2), sum(2)], || {
      let built: latexml_core::common::error::Result<()> =
        (|| latexml_core::fatal!(Timeout, MemoryBudget, "Memory budget exceeded"))();
      assert!(built.is_err());
      time_for(1);
    });
    assert_eq!(read(&xml), [true, false], "{xml}");
  }

  /// Where no watchdog runs, the deadline stops the parsing: no formula past it is read.
  #[test]
  fn the_deadline_stops_math_parsing_and_keeps_the_document() {
    let _engine = crate::util::preset::new_test_engine();
    initialize_report();
    let xml = finished_under(&[sum(2), sum(2), sum(2)], || {
      stomach::set_timeout(1);
      std::thread::sleep(Duration::from_millis(1100));
    });
    assert_eq!(read(&xml), [false, false, false], "{xml}");
  }
}
