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
  use latexml_core::{
    common::error::{ErrorTarget, get_status_code, get_status_message, initialize_report},
    document::Document,
    state, stomach, watchdog,
  };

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
      return;
    }
    stomach::take_streaming_restart_signal();
    let formulas = [sum(2), sum(2)];
    let xml = finished_under(&formulas, || stomach::set_memory_cap(Some(1)));
    assert_eq!(read(&xml), [false, false], "{xml}");
    assert_eq!(stomach::take_streaming_restart_signal(), None);

    initialize_report();
    // (a reading within 10 ms of the last is skipped)
    std::thread::sleep(std::time::Duration::from_millis(20));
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

  /// Where no watchdog runs, the deadline stops the parsing: no formula past it is read.
  #[test]
  fn the_deadline_stops_math_parsing_and_keeps_the_document() {
    let _engine = crate::util::preset::new_test_engine();
    initialize_report();
    let xml = finished_under(&[sum(2), sum(2), sum(2)], || {
      stomach::set_timeout(1);
      std::thread::sleep(std::time::Duration::from_millis(1100));
    });
    assert_eq!(read(&xml), [false, false, false], "{xml}");
  }
}
