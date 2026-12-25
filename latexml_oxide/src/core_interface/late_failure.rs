//! What becomes of a document a phase after the digestion fails on: the failure is the run's one Fatal, and what was
//! built is kept (Perl's `rescued_document`, LaTeXML.pm:277-283, Common/Error.pm:341).

use std::cell::Cell;

use latexml_core::{
  common::error::{Error, ErrorCategory, ErrorData, ErrorTarget, Result, emit_warn},
  document::Document,
  stomach,
};

/// The failure's `Fatal:` line and status, once; the Errors it would raise on its way up are dropped after it.
/// A stop that asks for the rerun under --streaming is no failure.
pub(super) fn announce(e: &Error) {
  if !matches!(e.category, ErrorCategory::StreamingRestart) {
    e.log_fatal();
  }
}

/// Keeps `document`, whose `phase` failed with `e`: finalized as Perl finalizes the rescued one, unless the memory or
/// the time ran out, where it stays as it stands.
pub(super) fn keep(document: &mut Document, phase: &str, e: &Error) {
  announce(e);
  emit_warn(
    "internal",
    "core_interface",
    &format!(
      "{phase} stopped early ({:?}/{:?}) — keeping the document built so far",
      e.target, e.category
    ),
  );
  stomach::take_stashed_resource_fatal();
  if !super::takes_the_cheap_partial(e) {
    super::take_the_latch_of_a_kept_document(e);
    // (a second failure is the same one: the document is written as far as the first pass got)
    if document.finalize().is_ok() {
      document.cleanup_unreferenced_xmtok_ids();
    }
  }
}

/// Whether the test hook `LATEXML_INJECT_FAILURE` (phases separated by commas) names `phase`.
pub(crate) fn is_injected(phase: &str) -> bool {
  cfg!(any(debug_assertions, feature = "test-utils"))
    && std::env::var("LATEXML_INJECT_FAILURE").is_ok_and(|at| at.split(',').any(|at| at == phase))
}

/// The failure a test asks for in `phase` ([`is_injected`]): libxml2's, given no memory.
pub(super) fn injected(phase: &str) -> Result<()> {
  if is_injected(phase) {
    return Err(().into());
  }
  Ok(())
}

/// A session that cannot start, for a test (`session`): every one after the run's first, as one after the deadline.
pub(crate) fn injected_session() -> Result<()> {
  thread_local! { static STARTED: Cell<bool> = const { Cell::new(false) } }
  if !(is_injected("session") && STARTED.replace(true)) {
    return Ok(());
  }
  let e = Error::from(ErrorData {
    target:   ErrorTarget::Timeout,
    category: ErrorCategory::Convert,
    message:  "LATEXML_INJECT_FAILURE".into(),
  });
  announce(&e);
  Err(e)
}

/// The restart watermark's stop, for a test, at the end of the build.
pub(super) fn injected_watermark() -> Result<()> {
  if is_injected("watermark") {
    stomach::note_streaming_restart_signal(stomach::RestartSignal::Watermark);
    return Err(Error::from(ErrorData {
      target:   ErrorTarget::Timeout,
      category: ErrorCategory::StreamingRestart,
      message:  "LATEXML_INJECT_FAILURE".into(),
    }));
  }
  Ok(())
}
