use std::{
  borrow::Cow, cell::RefCell, error::Error as ErrorTrait, fmt, io, rc::Rc, result, sync::LazyLock,
};

use rustc_hash::{FxHashMap, FxHashSet};

use crate::{
  common::arena::{SymHashMap, SymStr},
  definition::constructor::Constructor,
  token::{Catcode, Token},
  util::logger::{name_text, stage_text},
};

#[derive(Debug, Clone, Default)]
pub struct LogState {
  pub undefined:     SymHashMap<usize>,
  /// The undefined `\if…` names an Error was raised for: does the name read as a conditional
  /// ([`crate::state::generate_error_stub`])? Here, so that a dropped run takes it back with the Error.
  pub undefined_ifs: SymHashMap<bool>,
  /// The `<ltx:ERROR/>` each reported undefined name is digested as, one for all its uses: the digestion-loop guard
  /// knows a whatsit by its definition's address, and a loop over fresh ones never repeats (2509.22524).
  pub error_stubs:   FxHashMap<StubKey, Rc<Constructor>>,
  pub missing:       SymHashMap<usize>,
  pub debug:         usize,
  pub info:          usize,
  pub warning:       usize,
  pub error:         usize,
  pub fatal:         bool,
  pub status_code:   usize,
}

/// The token of a [`LogState::error_stubs`] entry, with the two origins its `==` leaves out (`Token::prov`, `loc`): the
/// stub's whatsit reverts to it.
pub type StubKey = (SymStr, Catcode, u16, u32);

/// The [`StubKey`] of `token`.
pub fn stub_key(token: &Token) -> StubKey {
  #[cfg(feature = "token-locators")]
  let loc = token.loc;
  #[cfg(not(feature = "token-locators"))]
  let loc = 0;
  (token.text, token.code, token.prov, loc)
}

pub enum LogStatus {
  Debug,
  Info,
  Warning,
  Error,
  Fatal,
  Undefined,
  Missing,
}

thread_static! {
  pub static REPORT: RefCell<LogState> = RefCell::new(LogState::default());
}

thread_local! {
  /// Depth of diagnostic-macro emission on this thread (see [`macro_diag_guard`]).
  /// A depth counter, not a bool: `Error!` can raise `Fatal!` inside its own
  /// scope (the too-many-errors escalation), nesting two guards.
  static MACRO_DIAG_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// RAII marker: "the log record currently being emitted comes from a
/// diagnostic macro that already counted itself via [`note_status`]".
///
/// The tally has TWO producers which must never overlap: the macros
/// (`Info!`/`Warn!`/`Error!`/`Fatal!`/`Debug!`) count at RAISE time — even when
/// output is suppressed, which the `MAX_ERRORS` cap depends on — and the
/// logger backend counts every OTHER record it prints (raw `log::warn!` and
/// friends, which previously printed `Warning:` lines that no counter ever
/// saw: the 131 MB witness logged 12,105 `Warning:` lines and reported
/// "2 warnings"). This guard is how the logger tells the two apart.
pub struct MacroDiagGuard(());
impl Drop for MacroDiagGuard {
  fn drop(&mut self) { MACRO_DIAG_DEPTH.set(MACRO_DIAG_DEPTH.get().saturating_sub(1)); }
}
#[must_use = "the guard must live across the log emission it marks"]
pub fn macro_diag_guard() -> MacroDiagGuard {
  MACRO_DIAG_DEPTH.set(MACRO_DIAG_DEPTH.get() + 1);
  MacroDiagGuard(())
}

/// Count a diagnostic record observed by the logger backend, unless it was
/// emitted by a macro (already counted at raise time) or the report is
/// mid-borrow (a raw log call from inside a `report_mut!` scope must not
/// panic the conversion over a tally increment — matching the logger's own
/// `try_borrow` discipline for `LOG_BUFFER`).
pub fn note_status_from_logger(status: LogStatus) {
  if MACRO_DIAG_DEPTH.get() > 0 || REPORT.try_borrow_mut().is_err() {
    return;
  }
  note_status(status, None);
}

thread_local! {
  /// When true, Debug!/Info!/Warn! (and their emit_* forms) still count in
  /// the report but do **not** emit anything to stderr/log. `Error!`/`Fatal!`
  /// are NOT suppressible — they emit unconditionally (user decision
  /// 2026-08-03), so success-rate aggregation (cortex) never loses them.
  /// Used by tests/dump-builds that deliberately exercise noisy paths.
  static SUPPRESS_LOG_OUTPUT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Set or clear the log-output suppression flag. Returns the previous value.
pub fn set_suppress_log_output(suppress: bool) -> bool {
  let prev = SUPPRESS_LOG_OUTPUT.get();
  SUPPRESS_LOG_OUTPUT.set(suppress);
  prev
}

/// The log-output suppression flag set for a scope ([`set_suppress_log_output`]) and put back as it was when the
/// guard is dropped — at the scope's end, on an early return or while a panic unwinds — so a scope that fails cannot
/// leave the thread's later conversions silent (a speculative title-page run, sect05.rs
/// `title_page_probe_run`, under `cortex_worker`'s per-paper `catch_unwind`).
#[must_use = "the suppression ends when the guard is dropped"]
pub struct SuppressLogOutputGuard {
  prev: bool,
}

impl SuppressLogOutputGuard {
  /// Set the flag to `suppress` until the guard is dropped.
  pub fn new(suppress: bool) -> Self {
    SuppressLogOutputGuard {
      prev: set_suppress_log_output(suppress),
    }
  }
}

impl Drop for SuppressLogOutputGuard {
  fn drop(&mut self) { SUPPRESS_LOG_OUTPUT.set(self.prev); }
}

/// Clear the log-output suppression flag, the progress notes' silence ([`SilenceProgressNotesGuard`];
/// `reset_thread_engine`) and any [`DeferredNote`] a panic left: a fresh conversion on a reused thread logs.
pub fn reset_suppress_log_output() {
  SUPPRESS_LOG_OUTPUT.set(false);
  SILENCE_PROGRESS_NOTES.set(false);
  DEFERRED_NOTES.borrow_mut().clear();
}

/// Free the [`DeferredNote`] stack and the last error's key, for a thread about to exit (`crate::shrink_thread_engine`).
pub(crate) fn shrink_error_notes() {
  *DEFERRED_NOTES.borrow_mut() = Vec::new();
  *LAST_ERROR_KEY.borrow_mut() = None;
}

// Thread-local FATAL DEMOTION for bibliography post-processing (user
// policy 2026-07-04): with the live-state field interpretation, Warn!/
// Error! report at NATIVE severity and count normally (matching Perl's
// MergeStatus accounting, Common/Error.pm L669) — problems in bib fields
// are real conversion diagnostics. Only Fatal! is demoted: it notes and
// logs as an ERROR (`demoted_fatal:` target) instead of latching the
// document's sticky fatal — a broken bibliography must never lose the
// document. The Err return is unchanged, so the failing digestion still
// aborts (its caller degrades gracefully).
thread_local! {
  static DEMOTE_FATALS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Set or clear the fatal-demotion flag. Returns the previous value.
pub fn set_demote_fatals(demote: bool) -> bool {
  DEMOTE_FATALS.with(|c| {
    let prev = c.get();
    c.set(demote);
    prev
  })
}

/// Returns true if `Fatal!` is currently demoted to Error.
pub fn is_demote_fatals() -> bool { DEMOTE_FATALS.with(|c| c.get()) }

/// Returns true if log output is currently suppressed.
pub fn is_log_output_suppressed() -> bool { SUPPRESS_LOG_OUTPUT.get() }

thread_local! {
  static IGNORE_DIAGNOSTICS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Perl `$LaTeXML::IGNORE_ERRORS` (Common/Error.pm L362/L380/L396: `Error`,
/// `Warn` and `Info` all `return if $LaTeXML::IGNORE_ERRORS`): inside a probing
/// scope every diagnostic is dropped WHOLE — neither its line nor its count —
/// so the log and the status can never disagree about it. This is the only
/// sanctioned way to silence a scope; muting lines while keeping counts (or
/// the reverse) is exactly the log/status inconsistency the pipeline must not
/// produce. Returns the previous value; restore it on every exit path.
pub fn set_ignore_diagnostics(ignore: bool) -> bool {
  let prev = IGNORE_DIAGNOSTICS.get();
  IGNORE_DIAGNOSTICS.set(ignore);
  prev
}
/// Whether an `IGNORE_ERRORS`-style probing scope is active (see
/// `set_ignore_diagnostics`).
pub fn diagnostics_ignored() -> bool { IGNORE_DIAGNOSTICS.get() }

thread_local! {
  /// The Error and Fatal records an ignoring scope has dropped on this thread, so far.
  static IGNORED_RECORDS: std::cell::Cell<IgnoredRecords> =
    const { std::cell::Cell::new(IgnoredRecords { errors: 0, fatals: 0 }) };
}

/// A tally of the Error and Fatal records an ignoring scope dropped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IgnoredRecords {
  pub errors: usize,
  pub fatals: usize,
}

/// Perl `local $LaTeXML::IGNORE_ERRORS = 1` as a scope: ignores diagnostics
/// while alive and restores the previous state on drop — panic-safe, unlike a
/// manual restore after the probed call.
pub struct IgnoreDiagnosticsScope {
  previous:       bool,
  before:         IgnoredRecords,
  resource_fatal: bool,
}
impl IgnoreDiagnosticsScope {
  pub fn new() -> Self {
    Self {
      previous:       set_ignore_diagnostics(true),
      before:         IGNORED_RECORDS.get(),
      resource_fatal: resource_fatal_latched(),
    }
  }
  /// The Error and Fatal records dropped while this scope was alive: a scope that mutes a load can still say what
  /// it muted (#825).
  pub fn dropped(&self) -> IgnoredRecords {
    let now = IGNORED_RECORDS.get();
    IgnoredRecords {
      errors: now.errors - self.before.errors,
      fatals: now.fatals - self.before.fatals,
    }
  }
}
impl Default for IgnoreDiagnosticsScope {
  fn default() -> Self { Self::new() }
}
impl Drop for IgnoreDiagnosticsScope {
  fn drop(&mut self) {
    set_ignore_diagnostics(self.previous);
    // (a runaway limit the scope latched mutes nothing after it, as `restore_diagnostic_gates`)
    if !self.resource_fatal {
      unlatch_runaway();
    }
  }
}

thread_local! {
  /// The `target:category:message` of every `Fatal:` line written in this conversion, so the raise site
  /// (`Fatal!`/`fatal!`) and the catch sites (`Error::log_fatal`) together print each exactly once, however other
  /// Fatals interleave (a swallowing caller that meets a re-raised runaway and the cycle guard's Fatal by turns).
  static FATALS_LOGGED: RefCell<FxHashSet<String>> = RefCell::new(FxHashSet::default());
}

thread_static! {
  /// Per-thread tracker for the most recently emitted error's
  /// `category:object` signature, plus the count of how many
  /// consecutive errors share the same signature. Used to detect
  /// runaway loops where a single pathological control-sequence (like
  /// plain-TeX `\tabalign` invoked in math mode → unbounded `\halign`
  /// cell loop) keeps emitting the same error indefinitely. See
  /// `wisdom_tabalign_math_runaway.md` for the canonical witness.
  static LAST_ERROR_KEY: RefCell<Option<String>> = RefCell::new(None);
}
thread_local! {
  static CONSECUTIVE_ERROR_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Threshold for "same error fired this many times in a row → bail."
/// Set well above any legitimate same-error pattern (a paper with
/// 500+ identical errors would already be near-useless output) but
/// below a raised MAX_ERRORS cap (the default is 100; tikz_sty raises it
/// to 1000) so runaway papers don't accumulate huge noise logs. Empirically, the pathological
/// `\tabalign`-in-math-mode runaway hits >9000 consecutive same
/// errors; this catches that at 500 instead. The threshold was
/// tightened from an initial 2000 after verifying no test in the
/// 1112-test suite exceeds it.
pub const MAX_CONSECUTIVE_ERRORS: usize = 500;

/// Record an error signature; returns the new consecutive count.
/// Call from the Error! macro after note_status. Resets count to 1
/// on a different signature, increments on a match.
pub fn note_consecutive_error(key: &str) -> usize {
  let mut last = LAST_ERROR_KEY.borrow_mut();
  if last.as_deref() == Some(key) {
    let c = CONSECUTIVE_ERROR_COUNT.get() + 1;
    CONSECUTIVE_ERROR_COUNT.set(c);
    c
  } else {
    *last = Some(key.to_string());
    CONSECUTIVE_ERROR_COUNT.set(1);
    1
  }
}

/// The message of the consecutive-error cap's Fatal (the `Error!` macro) for the error signature `key`.
pub fn runaway_message(key: &str) -> String {
  format!("Runaway: same error '{key}' fired over {MAX_CONSECUTIVE_ERRORS} times in a row")
}

/// The consecutive-error cap's Fatal once the error cap latched (a `TooManyErrors` Fatal line, the total cap's or the
/// runaway's, is printed and counted): an `Err` marked logged, so no sink prints a line for it; the run's status is
/// the latched Fatal's.
pub fn runaway_reraise(key: &str) -> Error {
  let fatal = Error::from(ErrorData {
    target:   ErrorTarget::TooManyErrors,
    category: ErrorCategory::MaxLimit(MAX_CONSECUTIVE_ERRORS),
    message:  runaway_message(key),
  });
  fatal.mark_logged_fatal();
  fatal
}

/// A diagnostic's `what` field as the log line carries it: without leading blanks, and `fallback` when that leaves
/// nothing. A field of spaces (an `\@latex@error` prefix whose indent expanded, 2606.13031) leaves `Error:latex:`
/// followed by blanks, which a log reader keyed on `Error:<category>:<what>` misses; Perl prints it as it is. Trailing
/// blanks stay, as Perl's `(mycls)  Class mycls Warning` (OXIDIZED_DESIGN #1175).
pub fn message_object<'a>(object: &'a str, fallback: &'a str) -> &'a str {
  match object.trim_start() {
    "" => fallback,
    trimmed => trimmed,
  }
}

/// `target` (`[Fatal:]<category>:<object>`) with its object put through [`message_object`] (fallback `unknown`): the
/// net under every emission site.
fn record_target(target: &str) -> Cow<'_, str> {
  let body = target.strip_prefix("Fatal:").unwrap_or(target);
  let Some((category, object)) = body.split_once(':') else {
    return Cow::Borrowed(target);
  };
  let what = message_object(object, "unknown");
  // (by content, not length: a seven-blank object and its fallback `unknown` are the same length)
  if what == object {
    return Cow::Borrowed(target);
  }
  let fatal = if body.len() < target.len() {
    "Fatal:"
  } else {
    ""
  };
  Cow::Owned(format!("{fatal}{category}:{what}"))
}

/// The ONE emission primitive every diagnostic flows through (DRY pass,
/// user directive 2026-08-02): count on the emitting thread's `REPORT`,
/// then log with the pre-formatted `target`, respecting output suppression —
/// EXCEPT for `Error` and `Fatal` records, which are emitted UNCONDITIONALLY
/// (user decision 2026-08-03): frameworks such as cortex aggregate success
/// rates from `Error:`/`Fatal:` lines, so muting either would hide exactly
/// the signal they measure. Suppression mutes Debug/Info/Warning only.
/// The `MacroDiagGuard` marks the emission so the logger backend does not
/// count it a second time.
pub fn emit_record(status: LogStatus, target: &str, message: &str) {
  let _diag_guard = macro_diag_guard();
  let target = &*record_target(target);
  // Perl `IGNORE_ERRORS`: a probing scope drops the record whole (no line, no
  // count) — see `set_ignore_diagnostics`.
  if diagnostics_ignored() {
    let mut tally = IGNORED_RECORDS.get();
    match status {
      LogStatus::Error => tally.errors += 1,
      LogStatus::Fatal => tally.fatals += 1,
      _ => {},
    }
    IGNORED_RECORDS.set(tally);
    return;
  }
  // (an undefined name in a `.bib` field: `stomach::digesting_bib_field`)
  let status = match status {
    LogStatus::Error
      if target.starts_with("undefined:") && crate::stomach::digesting_bib_field() =>
    {
      LogStatus::Warning
    },
    status => status,
  };
  // After any Fatal, Error records are dropped, neither logged nor counted (Perl `Fatal` sets
  // `$LaTeXML::IGNORE_ERRORS = 1` after `hardYankProcessing`, Common/Error.pm L315; `Error` returns at L362).
  // Perl dies at the Fatal; our recovery keeps converting, so what still reaches this gate is teardown noise:
  // the group closers (sweep 82), the gullet's drain after an RSS-fuse trip (glossaries-extra-manual, sweep 96),
  // the 96 closers after 1702.08816's `Fatal:Stomach:Recursion`, the churn past the error cap (gckanbun 12.8k,
  // panda-doc 3.6k, sweep 13). The Fatal line, every pre-Fatal Error, Warnings and Info still report; a pre-Fatal Error
  // a hold deferred (an `\autoref` name's) replays at its use after the build (logger.rs `DeferredDiagnostics::replay`),
  // unless the error cap or a resource Fatal latched (replay keeps base's gate; row DEFERCAP).
  // (The `Error!` macro's escalation still runs at the site; with the count frozen only its consecutive-key branch can
  // return `Err(TooManyErrors)`: an alternating-key loop has no cap, as in Perl, Error.pm:362.)
  if matches!(status, LogStatus::Error) && errors_ignored_after_fatal() {
    MUTED_ERRORS.set(MUTED_ERRORS.get() + 1);
    return;
  }
  let level = match status {
    LogStatus::Debug => log::Level::Debug,
    LogStatus::Info => log::Level::Info,
    LogStatus::Warning => log::Level::Warn,
    _ => log::Level::Error,
  };
  let unconditional = matches!(status, LogStatus::Error | LogStatus::Fatal);
  note_status(status, None);
  if unconditional || !is_log_output_suppressed() {
    log::log!(target: target, level, "{message}");
  }
}

/// The single diagnostic vehicle, function form — for contexts that cannot
/// use the `Error!`/`Warn!`/`Info!` macros because those are return-based
/// (`Error!` escalates to `Fatal!`, which `return Err(...)`s, so it only
/// typechecks in `Result<_, error::Error>` functions).
///
/// Perl LaTeXML has exactly one emission vehicle per severity (`Error.pm`),
/// which is what lets its tally and cortex's aggregation be lossless by
/// construction. These functions restore that property for Rust's
/// non-`Result` contexts (post-processing drivers, workers, the LSP server):
/// they count, emit with a proper `category:object` target, respect output
/// suppression, and participate in the runaway circuit-breakers — everything
/// the raw `log::warn!`-family calls they replace silently skipped. Raw
/// `log::*!` diagnostics are BANNED in workspace crates (see
/// `tools/lint_raw_log_diag.sh`); the logger backend's own tally
/// (`note_status_from_logger`) remains only as the net for FOREIGN crates
/// logging through the `log` facade, which can never use this vehicle.
pub fn emit_info(category: &str, object: &str, message: &str) {
  emit_record(LogStatus::Info, &format!("{category}:{object}"), message);
}

/// See [`emit_info`].
pub fn emit_warn(category: &str, object: &str, message: &str) {
  emit_record(LogStatus::Warning, &format!("{category}:{object}"), message);
}

/// The state key of a box whose measure a binding approximates, its value the box's name: a `breakable` tcolorbox set
/// as one box (tcolorbox_sty.rs, Perl tcolorbox.sty.ltxml:21). Read by [`approximated_measure`].
pub const APPROXIMATED_MEASURE: &str = "lx_approximated_measure";
const APPROXIMATED_MEASURE_REPORTED: &str = "lx_approximated_measure_reported";

/// Where an arithmetic overflow (tex.web §104, §460; etex.ch `scan_expr`), an Error as TeX's (OXIDIZED_DESIGN #519),
/// is a Warning: inside a measure a binding approximates ([`APPROXIMATED_MEASURE`]) the size is ours, not the
/// author's (DG 2026-11-13). The detail naming the box, and whether it is the box's first overflow (its Warning; the
/// ones it cascades into an Info), or `None` outside one.
pub fn approximated_measure() -> Option<(String, bool)> {
  let name = crate::state::try_lookup_string(APPROXIMATED_MEASURE)?;
  let first = crate::state::try_lookup_string(APPROXIMATED_MEASURE_REPORTED).as_deref()
    != Some(name.as_str());
  if first {
    crate::state::try_assign_value_global(APPROXIMATED_MEASURE_REPORTED, name.clone().into());
  }
  Some((
    format!("in {name}, set as one box where TeX breaks it: the size is ours"),
    first,
  ))
}

/// See [`emit_info`]. Unlike the `Error!` macro this cannot escalate by
/// `return`ing — there is no `Err` channel in the contexts it serves — so
/// when the error count or the consecutive-error count crosses its cap it
/// emits the `Fatal:TooManyErrors` record and latches the sticky fatal
/// instead: the run continues (its caller has no unwind path) but the
/// conversion's verdict and status code report the fatal honestly.
pub fn emit_error(category: &str, object: &str, message: &str) {
  emit_record(LogStatus::Error, &format!("{category}:{object}"), message);
  note_error_cap(&format!("{category}:{object}"));
}

/// The error cap's bookkeeping after one counted Error (`key` = `category:object`): at the crossing of `MAX_ERRORS` or
/// of the consecutive-error limit, latch `TooManyErrors` and emit its Fatal (Perl Error.pm L362-372). Shared by
/// [`emit_error`] and a replayed deferred error (logger.rs `DeferredDiagnostics`).
pub fn note_error_cap(key: &str) {
  // Perl `IGNORE_ERRORS` (Error.pm L362): an ignored record does nothing,
  // not even cap bookkeeping.
  if is_demote_fatals() || diagnostics_ignored() || FATAL_MUTE.with(|m| m.borrow().is_some()) {
    return;
  }
  let maxerrors = match crate::state::try_lookup_int("MAX_ERRORS") {
    None => usize::MAX, // STATE contended: skip the check for this error
    Some(v) if v > 0 => v as usize,
    Some(_) => 100,
  };
  let consec = note_consecutive_error(key);
  // Once latched, `emit_record` drops the repeats and the count freezes at
  // the cap, so the crossing test below would stay true and re-fire the
  // `Fatal:TooManyErrors` line on every later call. One Fatal, like Perl.
  if too_many_errors_latched() {
    return;
  }
  let over_total = get_status(LogStatus::Error) > maxerrors;
  let over_consec = consec > MAX_CONSECUTIVE_ERRORS;
  // Latch exactly at the crossing, not on every error past it.
  if (over_total && get_status(LogStatus::Error) == maxerrors + 1)
    || (over_consec && consec == MAX_CONSECUTIVE_ERRORS + 1)
  {
    latch_too_many_errors();
    emit_fatal(
      "TooManyErrors",
      "MaxLimit",
      &format!(
        "Too many errors (> {})!",
        if over_total {
          maxerrors
        } else {
          MAX_CONSECUTIVE_ERRORS
        }
      ),
    );
  }
}

/// See [`emit_info`]. Latches the sticky fatal and emits the canonical
/// `Fatal:<category>:<object>` line — NEVER suppressed (see [`emit_record`]).
/// The CALLER owns any early-exit control flow (e.g. `latexml_post`'s
/// `Fatal!` returns its own `PostError` after this) — a fatal, unlike an
/// error, needs no cap bookkeeping.
pub fn emit_fatal(category: &str, object: &str, message: &str) {
  mute_errors_after_fatal(format!("{category}:{object}:{message}"));
  emit_record(
    LogStatus::Fatal,
    &format!("Fatal:{category}:{object}"),
    message,
  );
}

/// Reset the consecutive-error tracker (called from initialize_report).
fn reset_consecutive_error_tracker() {
  *LAST_ERROR_KEY.borrow_mut() = None;
  CONSECUTIVE_ERROR_COUNT.set(0);
  TOO_MANY_ERRORS_LATCHED.set(false);
  TOO_MANY_ERRORS_SPENT.set(false);
}

thread_local! {
  static TOO_MANY_ERRORS_LATCHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Latch the too-many-errors state: `emit_record` drops further Error-level
/// records until the next conversion resets the report. Set by the
/// `TooManyErrors` Fatal paths (the `Error!` macro cap and `emit_error`'s
/// latch); cleared in `reset_consecutive_error_tracker`.
pub fn latch_too_many_errors() { TOO_MANY_ERRORS_LATCHED.set(true); }
/// Whether the too-many-errors latch is set (see `latch_too_many_errors`).
pub fn too_many_errors_latched() -> bool { TOO_MANY_ERRORS_LATCHED.get() }

thread_local! {
  static TOO_MANY_ERRORS_SPENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The digestion's end has taken the latched error cap's Fatal (`core_interface::finish_digestion_fatal`, OD #251): an
/// `Error!` of the phases after it (the build of what was kept, the rewrites, the math) no longer raises it again, as
/// Perl's `Error` returns before its cap test once a Fatal set `IGNORE_ERRORS` (Common/Error.pm:362, :372). Until then
/// the re-raise ends a digestion that swallowed the Fatal, our stand-in for the input `hardYankProcessing` empties.
pub fn spend_too_many_errors() {
  if too_many_errors_latched() {
    TOO_MANY_ERRORS_SPENT.set(true);
  }
}
/// Whether the latched error cap's Fatal is spent (see `spend_too_many_errors`).
pub fn too_many_errors_spent() -> bool { TOO_MANY_ERRORS_SPENT.get() }

/// The whole diagnostic tally of this thread: the [`REPORT`] plus the gates
/// that live beside it — the consecutive-error runaway tracker, the
/// too-many-errors latch, the Fatal-line dedupe and the resource-Fatal latch. A
/// discarded speculative scope (`logger::DiagnosticsHold`) restores all of them
/// together, so the errors it dropped can neither count nor trip a cap that would
/// then mute the document's own errors.
#[derive(Clone, Default)]
pub struct DiagnosticGates {
  /// The report counters at the snapshot.
  pub report:       LogState,
  last_error_key:   Option<String>,
  consecutive:      usize,
  too_many_errors:  bool,
  too_many_spent:   bool,
  fatals_logged:    FxHashSet<String>,
  fatal_mute:       Option<String>,
  resource_fatal:   bool,
  /// The Errors dropped after a Fatal so far: a speculative run still sees its own as failures.
  pub muted_errors: usize,
}

/// Snapshot this thread's [`DiagnosticGates`].
pub fn save_diagnostic_gates() -> DiagnosticGates {
  DiagnosticGates {
    report:          REPORT.borrow().clone(),
    last_error_key:  LAST_ERROR_KEY.borrow().clone(),
    consecutive:     CONSECUTIVE_ERROR_COUNT.get(),
    too_many_errors: TOO_MANY_ERRORS_LATCHED.get(),
    too_many_spent:  TOO_MANY_ERRORS_SPENT.get(),
    fatals_logged:   FATALS_LOGGED.with(|c| c.borrow().clone()),
    fatal_mute:      FATAL_MUTE.with(|m| m.borrow().clone()),
    resource_fatal:  resource_fatal_latched(),
    muted_errors:    MUTED_ERRORS.get(),
  }
}

/// Restore this thread's [`DiagnosticGates`] from a snapshot.
pub fn restore_diagnostic_gates(gates: DiagnosticGates) {
  *REPORT.borrow_mut() = gates.report;
  *LAST_ERROR_KEY.borrow_mut() = gates.last_error_key;
  CONSECUTIVE_ERROR_COUNT.set(gates.consecutive);
  TOO_MANY_ERRORS_LATCHED.set(gates.too_many_errors);
  TOO_MANY_ERRORS_SPENT.set(gates.too_many_spent);
  FATALS_LOGGED.with(|c| *c.borrow_mut() = gates.fatals_logged);
  FATAL_MUTE.with(|m| *m.borrow_mut() = gates.fatal_mute);
  // (a runaway limit the scope latched is the scope's, however it ended; a limit of the conversion stays latched)
  if !gates.resource_fatal {
    unlatch_runaway();
  }
  MUTED_ERRORS.set(gates.muted_errors);
}
#[macro_export]
macro_rules! report {
  () => {
    (*$crate::common::error::REPORT).borrow()
  };
}
#[macro_export]
macro_rules! report_mut {
  () => {
    (*$crate::common::error::REPORT).borrow_mut()
  };
}

pub fn note_status(status: LogStatus, what: Option<&str>) {
  let mut report = REPORT.borrow_mut();
  use LogStatus::*;
  match status {
    Debug => report.debug += 1,
    Info => report.info += 1,
    Warning => report.warning += 1,
    Error => report.error += 1,
    Fatal => {
      // Diagnostic for "phantom fatals" (a fatal counted in the final summary
      // with no `Fatal:` line in the log — an `Err` raised via `Fatal!` that
      // some caller swallowed without `log_fatal`): dump a backtrace at the
      // moment the tally first flips. Witness math0402448.
      if !report.fatal && debug_fatal_enabled() {
        eprintln!("[debug-fatal] LogStatus::Fatal first noted here:");
        eprintln!("{}", std::backtrace::Backtrace::force_capture());
      }
      report.fatal = true;
    },
    Undefined => {
      // `what` may be lent from the arena; `entry` pins it, which under a lend never moves the buffer (the former
      // re-entrant pin did, and a `\special_relax` family-token name became a phantom undefined).
      let entry = report
        .undefined
        .entry(what.unwrap_or_default())
        .or_insert(0);
      *entry += 1;
    },
    Missing => {
      let entry = report.missing.entry(what.unwrap_or_default()).or_insert(0);
      *entry += 1;
    },
  }
}

/// Record how the undefined `\if…` name `cs` reads ([`LogState::undefined_ifs`]).
pub fn note_undefined_if(cs: &str, conditional: bool) {
  REPORT.borrow_mut().undefined_ifs.insert(cs, conditional);
}

pub fn get_status(status: LogStatus) -> usize {
  let report = REPORT.borrow();
  use LogStatus::*;
  match status {
    Debug => report.debug,
    Info => report.info,
    Warning => report.warning,
    Error => report.error,
    Fatal => {
      if report.fatal {
        1
      } else {
        0
      }
    },
    Undefined => report.undefined.0.values().sum(),
    Missing => report.missing.0.values().sum(),
  }
}

/// One shared probe for the `LATEXML_DEBUG_FATAL` diagnostics (first-fatal
/// backtrace, gullet pushback dump, recent-token ring). LazyLock-cached so hot
/// paths pay a single bool test, and a single seam if the env contract grows
/// (PR #249 review P3-13).
pub fn debug_fatal_enabled() -> bool {
  use std::sync::OnceLock;
  static FLAG: OnceLock<bool> = OnceLock::new();
  *FLAG.get_or_init(|| std::env::var_os("LATEXML_DEBUG_FATAL").is_some())
}

pub fn initialize_report() {
  // The rest of a conversion's thread-local state dies with it too (a persistent worker's next paper starts clean).
  crate::reset_conversion_state();
  let mut report = REPORT.borrow_mut();
  *report = LogState::default();
  reset_consecutive_error_tracker();
  LAST_RESOURCE_FATAL.with(|c| *c.borrow_mut() = None);
  RESOURCE_FATAL_SEEN.with(|c| c.set(false));
  FATALS_LOGGED.with(|c| c.borrow_mut().clear());
  FATAL_MUTE.with(|m| *m.borrow_mut() = None);
  MUTED_ERRORS.set(0);
  // A probing scope that unwound without its restore must not silence the
  // next conversion.
  IGNORE_DIAGNOSTICS.set(false);
  drop(report);
  log_session_records();
}

/// Logs and counts the warnings held for the session ([`warn_at_session_start`]), and logs its held Info lines
/// ([`info_at_session_start`]), into the log now bound, in the order raised. The report's reset does it; a run that
/// never resets it (an XML input's post-processing) calls it once its log is bound.
pub fn log_session_records() {
  for (status, target, message) in
    SESSION_RECORDS.with(|held| std::mem::take(&mut *held.borrow_mut()))
  {
    emit_record(status, &target, &message);
  }
}

/// A record held for the session: its status, its `category:object` and its message.
type HeldRecord = (LogStatus, String, String);

thread_local! {
  /// Warnings and Info lines raised on this thread before its conversion's report starts.
  static SESSION_RECORDS: RefCell<Vec<HeldRecord>> = const { RefCell::new(Vec::new()) };
}

/// Drop the records held for a source that never reached its report (its archive unpacked, then its job failed before
/// the session): a persistent worker's next paper must not log them as its own. Called as each archive is unpacked.
pub fn clear_session_records() { SESSION_RECORDS.with(|held| held.borrow_mut().clear()) }

/// A Warning raised before its conversion's report starts (a source archive is unpacked, a command-line option is
/// checked, before the session): held, then logged and counted by the next [`initialize_report`] on this thread, or
/// by [`log_session_records`] where post-processing opens the log of a run that has no report reset.
pub fn warn_at_session_start(category: &str, object: &str, message: String) {
  hold_for_session(LogStatus::Warning, category, object, message);
}

/// An Info line raised before its conversion's report starts (the main-file detection stopped following a candidate's
/// inputs): held and logged as [`warn_at_session_start`]'s Warnings are.
pub fn info_at_session_start(category: &str, object: &str, message: String) {
  hold_for_session(LogStatus::Info, category, object, message);
}

fn hold_for_session(status: LogStatus, category: &str, object: &str, message: String) {
  SESSION_RECORDS.with(|held| {
    held
      .borrow_mut()
      .push((status, format!("{category}:{object}"), message))
  });
}

/// Clear the arena-`SymStr`-keyed report maps (`undefined`, `missing`). MUST be
/// called whenever the arena is reset (see `crate::reset_thread_engine`): their
/// keys are arena interner ids, so after `arena::reset()` a stale key resolves to
/// whatever string now occupies that id — e.g. a `\special_relax` family-token
/// name — producing phantom "undefined macro" reports across conversions.
pub fn reset_arena_keyed_reports() {
  let mut report = REPORT.borrow_mut();
  report.undefined = Default::default();
  report.undefined_ifs = Default::default();
  report.error_stubs = Default::default();
  report.missing = Default::default();
}

/// Run `f` (which resets the string arena) while preserving `REPORT`'s
/// `undefined` and `missing` tallies: their `SymStr` keys are materialized to
/// owned strings before `f` and re-interned into the fresh arena afterwards, so
/// [`get_status_message`] / [`conversion_verdict`] remain byte-identical after
/// dropping the core engine's arena between core and post-processing.
pub fn preserve_arena_keyed_reports_across(f: impl FnOnce()) {
  let (undef, miss) = {
    let mut report = REPORT.borrow_mut();
    report.undefined_ifs = Default::default(); // (nothing is expanded after `f`)
    report.error_stubs = Default::default();
    let u: Vec<(String, usize)> = report
      .undefined
      .0
      .drain()
      .map(|(k, v)| (crate::common::arena::to_string(k), v))
      .collect();
    let m: Vec<(String, usize)> = report
      .missing
      .0
      .drain()
      .map(|(k, v)| (crate::common::arena::to_string(k), v))
      .collect();
    (u, m)
  };
  f();
  if !undef.is_empty() || !miss.is_empty() {
    let mut report = REPORT.borrow_mut();
    for (s, count) in undef {
      *report.undefined.entry(&s).or_insert(0) += count;
    }
    for (s, count) in miss {
      *report.missing.entry(&s).or_insert(0) += count;
    }
  }
}

thread_local! {
  /// Latch for the most recent RESOURCE-class fatal (`ErrorTarget::Timeout`
  /// with a unit category: token/pushback/if limits, cycle-guard recursion,
  /// memory budget, conversion deadline). Some layers flatten `Error` into a
  /// plain string on the way up (the marpa semantics boundary turns it into
  /// `marpa::error::Error`), destroying the structured identity — which made
  /// resource fatals indistinguishable from semantic parse rejections and
  /// produced "phantom fatals" (counted in the summary, never logged, parse
  /// grinding on). The `Fatal!` macro records here at raise time; consumers
  /// `take` it to re-classify a flattened error. PR #249 review P1-4.
  static LAST_RESOURCE_FATAL: RefCell<Option<Error>> = const { RefCell::new(None) };
  /// Sticky companion of `LAST_RESOURCE_FATAL` (which consumers `take`): has a
  /// resource fatal been raised in this conversion? Once it has, the
  /// document is aborted and the recovery pass only drains what is pending;
  /// the group-closer errors that draining raises (`stomach::egroup` /
  /// `endgroup` / `end_mode_opt`) are teardown noise, not findings — 11-13
  /// non-deterministic `Attempt to close a group that switched to mode`
  /// lines after glossaries-user's MemoryBudget Fatal (sweep 82), a phantom
  /// regression. Cleared in `initialize_report`.
  static RESOURCE_FATAL_SEEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether a resource-class Fatal (timeout, memory budget, runaway limits)
/// has been raised in this conversion — see `RESOURCE_FATAL_SEEN`.
pub fn resource_fatal_latched() -> bool { RESOURCE_FATAL_SEEN.with(|c| c.get()) }

thread_local! {
  /// Perl's `$LaTeXML::IGNORE_ERRORS = 1` once a Fatal is printed (Common/Error.pm:315): the key of that Fatal.
  /// Separate from the resource latch, which the frontmatter probes unlatch; a discarded probe restores it with its
  /// `DiagnosticGates`; cleared in `initialize_report`.
  static FATAL_MUTE: RefCell<Option<String>> = const { RefCell::new(None) };
  static MUTED_ERRORS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The Errors dropped after a Fatal on this thread so far (see `DiagnosticGates::muted_errors`).
pub fn muted_errors() -> usize { MUTED_ERRORS.get() }

fn mute_errors_after_fatal(key: String) {
  if !diagnostics_ignored() {
    FATAL_MUTE.with(|m| {
      m.borrow_mut().get_or_insert(key);
    });
  }
}

/// Whether Error records are dropped: after any Fatal (Perl `Error` returns at Common/Error.pm:362), or once the error
/// cap or a resource Fatal latched (those latch under an ignoring scope too).
pub fn errors_ignored_after_fatal() -> bool {
  FATAL_MUTE.with(|m| m.borrow().is_some()) || too_many_errors_latched() || resource_fatal_latched()
}

/// A Fatal a script binding catches is the script's to handle (DG 2026-11-14, OD #1028): when it set the mute, the
/// later Errors print again; a Fatal the script lets through mutes them at its sink's `log_fatal`.
pub fn unmute_errors_after_caught_fatal(e: &Error) {
  let key = e.fatal_key();
  FATAL_MUTE.with(|m| {
    let mut mute = m.borrow_mut();
    if mute.as_deref() == Some(key.as_str()) {
      *mute = None;
    }
  });
}

/// A copy of `e` when it is a resource-class Fatal — Timeout-target with a payload-free category (payload-carrying
/// `ErrorCategory` variants are not cloneable and are never resource-class).
pub fn resource_fatal_copy(e: &Error) -> Option<Error> {
  use ErrorCategory as C;
  if !matches!(e.target, ErrorTarget::Timeout) {
    return None;
  }
  let category = match &e.category {
    C::TokenLimit => C::TokenLimit,
    C::PushbackLimit => C::PushbackLimit,
    C::Recursion => C::Recursion,
    C::IfLimit => C::IfLimit,
    C::GroupLimit => C::GroupLimit,
    C::MemoryBudget => C::MemoryBudget,
    C::TimeBudget => C::TimeBudget,
    C::Convert => C::Convert,
    _ => return None,
  };
  Some(Error::from(ErrorData {
    target: ErrorTarget::Timeout,
    category,
    message: e.message.clone(),
  }))
}

/// Record a fatal into the resource-fatal latch (resource-class Fatals only, [`resource_fatal_copy`]), and stash it
/// (`stomach::stash_fatal`): a binding that catches the `Err` does not read on, as Perl's `Fatal` yanks the input at
/// the raise, eval or not (Common/Error.pm:286, :313, :345-348; DG 2026-12-18; 2507.15382). The token list being read
/// ends there (`stomach::fatal_stashed`) and the next step that reads the document raises it. An ignoring scope's
/// Fatal dies unformatted without the yank (Error.pm:282). (A demoted Fatal is not stashed either, but nothing
/// demotes now: `set_demote_fatals` has no caller.)
pub fn record_last_fatal(e: &Error) {
  let Some(latched) = resource_fatal_copy(e) else {
    return;
  };
  if !diagnostics_ignored()
    && !is_demote_fatals()
    && let Some(stashed) = resource_fatal_copy(e)
  {
    crate::stomach::stash_fatal(stashed);
  }
  LAST_RESOURCE_FATAL.with(|c| *c.borrow_mut() = Some(latched));
  RESOURCE_FATAL_SEEN.with(|c| c.set(true));
}

/// Unlatch the latched resource Fatal, its stash too, when it is a runaway limit of the expansion in progress (the
/// pushback, a recursion, the open groups), for a run the document never makes, discarded with it. A limit of the
/// conversion (its deadline, its memory, token or conditional budget) stays the document's. Whether it was a runaway.
pub fn unlatch_runaway_fatal() -> bool {
  let runaway = unlatch_runaway();
  if runaway {
    crate::stomach::set_aside_stashed_fatal();
  }
  runaway
}

/// [`unlatch_runaway_fatal`], the stash left as it is (a discarded hold puts the enclosing scope's back itself).
fn unlatch_runaway() -> bool {
  use ErrorCategory as C;
  let runaway = LAST_RESOURCE_FATAL.with(|c| {
    matches!(c.borrow().as_ref(), Some(e) if matches!(e.category, C::PushbackLimit | C::Recursion | C::GroupLimit))
  });
  if runaway {
    LAST_RESOURCE_FATAL.with(|c| *c.borrow_mut() = None);
    RESOURCE_FATAL_SEEN.with(|c| c.set(false));
  }
  runaway
}

/// Take (and clear) the latched resource fatal, if any. Returns the
/// structured `Error` so a boundary that received only a flattened string can
/// propagate the real thing.
pub fn take_last_resource_fatal() -> Option<Error> {
  LAST_RESOURCE_FATAL.with(|c| c.borrow_mut().take())
}

/// A copy of the latched resource fatal when it is the memory fuse's: the document is being finished at the ceiling.
pub fn latched_memory_fatal() -> Option<Error> {
  LAST_RESOURCE_FATAL.with(|c| {
    c.borrow()
      .as_ref()
      .filter(|e| matches!(e.category, ErrorCategory::MemoryBudget))
      .and_then(resource_fatal_copy)
  })
}

/// Build a status message matching Perl's `getStatusMessage()`.
/// Format: "N warnings; M errors; K fatal error; L undefined macros[\foo, \bar]; P missing
/// files[x.sty]" Returns "No obvious problems" when no issues detected.
/// The canonical machine-readable conversion-status line, `Status:conversion:N`.
///
/// The contract every multi-phase executable ends its log with: the cortex
/// framework derives a task's final severity from the LAST such line in the
/// log (and defaults to Fatal when it is absent), so `code` must be the
/// combined `max(core, post)` verdict. Shared here so the CLI, the worker and
/// the archive `status` member can never drift in format.
pub fn conversion_status_line(code: usize) -> String { format!("Status:conversion:{code}") }

/// The human-readable end-of-run verdict: `Conversion complete|failed: <counts>`.
///
/// `failed` iff `code` is fatal (>= 3), mirroring Perl LaTeXML's summary
/// line. Callers pass their combined `max(core, post)` code; the counts come
/// from the shared REPORT counter via [`get_status_message`].
pub fn conversion_verdict(code: usize) -> String { verdict(code, &get_status_message()) }

fn verdict(code: usize, message: &str) -> String {
  let outcome = if code >= 3 { "failed" } else { "complete" };
  format!("Conversion {outcome}: {message}")
}

/// What one session of a run counted (a joined submission has a session per file), the names it holds as text: a
/// later session's arena may number them anew.
pub struct SessionCounts {
  counts:    ReportCounts,
  undefined: Vec<(String, usize)>,
  missing:   Vec<(String, usize)>,
}

/// This thread's counts, before the next session's report resets them.
pub fn session_counts() -> SessionCounts {
  let named = |names: &SymHashMap<usize>| {
    names
      .iter()
      .map(|(name, count)| (crate::common::arena::to_string(*name), *count))
      .collect()
  };
  let report = REPORT.borrow();
  SessionCounts {
    counts:    snapshot_report_counts(),
    undefined: named(&report.undefined),
    missing:   named(&report.missing),
  }
}

/// [`conversion_verdict`] over the `earlier` sessions of the run too. The run's last word: the report holds the sum
/// from here on.
pub fn conversion_verdict_of_sessions(code: usize, earlier: Vec<SessionCounts>) -> String {
  let mut fatals = get_status(LogStatus::Fatal);
  for session in earlier {
    fatals += usize::from(session.counts.fatal);
    merge_report_counts(session.counts);
    let mut report = REPORT.borrow_mut();
    for (name, count) in session.undefined {
      *report.undefined.entry(&name).or_insert(0) += count;
    }
    for (name, count) in session.missing {
      *report.missing.entry(&name).or_insert(0) += count;
    }
  }
  verdict(code, &status_message(fatals))
}

pub fn get_status_message() -> String { status_message(get_status(LogStatus::Fatal)) }

/// [`get_status_message`] of the report, with the Fatals of `fatals` sessions (one at most in each).
fn status_message(fatals: usize) -> String {
  let report = REPORT.borrow();
  let mut parts = Vec::new();
  if report.warning > 0 {
    parts.push(format!(
      "{} warning{}",
      report.warning,
      if report.warning > 1 { "s" } else { "" }
    ));
  }
  if report.error > 0 {
    parts.push(format!(
      "{} error{}",
      report.error,
      if report.error > 1 { "s" } else { "" }
    ));
  }
  if fatals > 0 {
    parts.push(format!(
      "{fatals} fatal error{}",
      if fatals > 1 { "s" } else { "" }
    ));
  }
  // (sorted, and so are the missing files: a hash map's order follows the symbols' interning history, which any
  // work done before an error changes — the frontmatter observer's rehearsal, a new definition; Perl State.pm:771
  // lists `keys %{$$status{undefined}}`, a random hash order)
  let mut undef_keys: Vec<String> = report
    .undefined
    .keys()
    .map(|k| name_text(&crate::common::arena::to_string(*k)).into_owned())
    .collect();
  undef_keys.sort_unstable();
  if !undef_keys.is_empty() {
    parts.push(format!(
      "{} undefined macro{}[{}]",
      undef_keys.len(),
      if undef_keys.len() > 1 { "s" } else { "" },
      undef_keys.join(", ")
    ));
  }
  let mut miss_keys: Vec<String> = report
    .missing
    .keys()
    .map(|k| name_text(&crate::common::arena::to_string(*k)).into_owned())
    .collect();
  miss_keys.sort_unstable();
  if !miss_keys.is_empty() {
    parts.push(format!(
      "{} missing file{}[{}]",
      miss_keys.len(),
      if miss_keys.len() > 1 { "s" } else { "" },
      miss_keys.join(", ")
    ));
  }
  if parts.is_empty() {
    "No obvious problems".to_string()
  } else {
    parts.join("; ")
  }
}

/// Compute the status code from the report state (Perl getStatusCode).
/// 3 = fatal, 2 = errors, 1 = warnings, 0 = clean.
pub fn get_status_code() -> usize {
  let report = REPORT.borrow();
  if report.fatal {
    3
  } else if report.error > 0 {
    2
  } else if report.warning > 0 {
    1
  } else {
    0
  }
}

/// A thread-portable snapshot of the `REPORT`'s integer status counters
/// (everything EXCEPT the arena-`SymStr`-keyed `undefined`/`missing` maps,
/// whose keys are interner ids local to one thread's arena). Used to forward a
/// worker thread's diagnostic tally back to the main thread: `REPORT` is
/// per-thread, so an `Error!`/`Warn!` raised on a spawned post-processing
/// worker increments only that worker's counters and is invisible to the
/// main-thread `status_code` unless merged here. See
/// [`crate::util::logger::capture`] / [`crate::util::logger::replay_captured`].
#[derive(Default, Clone, Copy)]
pub struct ReportCounts {
  pub debug:   usize,
  pub info:    usize,
  pub warning: usize,
  pub error:   usize,
  pub fatal:   bool,
}

/// Snapshot the current thread's `REPORT` integer counters.
pub fn snapshot_report_counts() -> ReportCounts {
  let r = REPORT.borrow();
  ReportCounts {
    debug:   r.debug,
    info:    r.info,
    warning: r.warning,
    error:   r.error,
    fatal:   r.fatal,
  }
}

/// Overwrite the current thread's `REPORT` counters with a prior snapshot.
/// The isolation primitive for RECURSIVE/auxiliary digestions whose
/// diagnostics must not count against the document (Perl analog: the
/// recursive MakeBibliography session keeps its tally out of the outer
/// document). Pair with [`set_suppress_log_output`] so neither the lines
/// nor the counts leak: snapshot -> suppress -> digest -> restore.
pub fn restore_report_counts(c: ReportCounts) {
  let mut r = REPORT.borrow_mut();
  r.debug = c.debug;
  r.info = c.info;
  r.warning = c.warning;
  r.error = c.error;
  r.fatal = c.fatal;
}

/// Add a worker thread's [`ReportCounts`] into the current (main) thread's
/// `REPORT`. Only the integer counts + the sticky `fatal` flag are merged; the
/// arena-keyed `undefined`/`missing` maps are NOT (a worker has its own
/// thread-local arena, so those keys are not portable).
pub fn merge_report_counts(c: ReportCounts) {
  let mut r = REPORT.borrow_mut();
  r.debug += c.debug;
  r.info += c.info;
  r.warning += c.warning;
  r.error += c.error;
  r.fatal |= c.fatal;
}

//======================================================================
// Debuggable features (Perl: `DebuggableFeature($name)` registration +
// `$LaTeXML::DEBUG{$name}` gating, enabled by the CLI's `--debug NAME`).
// Process-global (not thread-local): the CLI parses args on one thread
// and may convert on another (e.g. the big-stack worker in
// bin/latexml_oxide.rs); reads only occur on gated debug paths.
//======================================================================

static KNOWN_DEBUG_FEATURES: LazyLock<std::sync::RwLock<std::collections::BTreeSet<String>>> =
  LazyLock::new(|| std::sync::RwLock::new(std::collections::BTreeSet::new()));
static ENABLED_DEBUG_FEATURES: LazyLock<std::sync::RwLock<FxHashSet<String>>> =
  LazyLock::new(|| std::sync::RwLock::new(FxHashSet::default()));

/// Perl: `DebuggableFeature($name)` — register a feature name so it can
/// be listed/validated for `--debug`.
pub fn debuggable_feature(name: &str) {
  if let Ok(mut known) = KNOWN_DEBUG_FEATURES.write() {
    known.insert(name.to_string());
  }
}

/// All registered feature names (sorted), for `--debug` diagnostics.
pub fn known_debug_features() -> Vec<String> {
  KNOWN_DEBUG_FEATURES
    .read()
    .map(|k| k.iter().cloned().collect())
    .unwrap_or_default()
}

/// Perl: `$LaTeXML::DEBUG{$name} = 1` — called by the CLI per `--debug NAME`. Raises the `log` floor to `Debug`
/// so the feature's records pass; un-featured ones stay `--verbose`'s (`util/logger.rs` `DEBUG_ALL`).
pub fn enable_debug_feature(name: &str) {
  if let Ok(mut enabled) = ENABLED_DEBUG_FEATURES.write() {
    enabled.insert(name.to_string());
  }
  log::set_max_level(log::max_level().max(log::LevelFilter::Debug));
}

/// Perl `CheckDebuggable` (`Common/Error.pm` L483-492), at the end of a run: name the `--debug` features no loaded
/// module declared. Tests the declaration, not its description (KNOWN_PERL_ERRORS #1224).
pub fn check_debuggable() {
  let known = known_debug_features();
  let mut unknown: Vec<String> = ENABLED_DEBUG_FEATURES
    .read()
    .map(|enabled| {
      enabled
        .iter()
        .filter(|f| !known.contains(f))
        .cloned()
        .collect()
    })
    .unwrap_or_default();
  if !unknown.is_empty() {
    unknown.sort();
    crate::util::logger::stderr_fresh_line(&format!(
      "The debugging feature(s) {} were never declared\n",
      unknown.join(", ")
    ));
    crate::util::logger::stderr_fresh_line(&format!(
      "Known debugging features: {}\n",
      known.join(", ")
    ));
  }
}

/// Whether any `--debug` feature is on.
pub fn any_debug_feature_enabled() -> bool {
  ENABLED_DEBUG_FEATURES
    .read()
    .map(|enabled| !enabled.is_empty())
    .unwrap_or(false)
}

/// Perl: truthiness of `$LaTeXML::DEBUG{$name}`.
pub fn debug_enabled(name: &str) -> bool {
  ENABLED_DEBUG_FEATURES
    .read()
    .map(|enabled| enabled.contains(name))
    .unwrap_or(false)
}

/// Would an un-featured `Debug`-status record actually reach the log right now? True only
/// under `--verbose` (`util/logger.rs` `debug_all`; a `--debug` feature does not admit them)
/// AND output is not suppressed.
/// The `Debug!` macro gates *message construction* on this: the 2026-08-23
/// audit measured up to ~26% of a build-bound conversion spent serializing
/// `node_to_string` subtrees into `Debug!` messages that `emit_record` then
/// discarded (PERFORMANCE.md, Open levers P0). An atomic load + thread-local
/// read — cheap enough for token-frequency call sites.
#[inline]
pub fn debug_record_enabled() -> bool {
  crate::util::logger::debug_all() && !is_log_output_suppressed()
}

/// Feature-gated debug logging — Perl's `Debug(...) if $LaTeXML::DEBUG{feature}`.
/// Usage: `DebugFeature!("frontmatter", "FRONT Add {}", entry)`.
/// Logs with the feature name as the `log` target (so output matches the
/// previous `log::debug!(target: "frontmatter", ...)` form) and counts a
/// Debug in the status report, like `Debug!`. NB deliberately does NOT
/// forward to `Debug!` — its 3-expr `(category, object, message)` arm
/// would mis-capture a format string with two arguments.
#[macro_export]
macro_rules! DebugFeature {
  ($feature:literal, $($arg:tt)*) => {{
    if $crate::common::error::debug_enabled($feature) {
      let __diag_guard = $crate::common::error::macro_diag_guard();
      $crate::common::error::note_status(
        $crate::common::error::LogStatus::Debug, None);
      use log::debug;
      debug!(target: $feature, $($arg)*);
    }
  }};
}

/// Debug-status diagnostics. **Lazy**: the argument expressions — which at
/// several sites build whole `node_to_string` subtree serializations — are
/// evaluated only when [`debug_record_enabled`] says the record would actually
/// be logged (2026-08-23 audit, PERFORMANCE.md Open levers P0). The Debug
/// status tally (`note_status`) is preserved unconditionally, so status counts
/// are identical to the eager form at every verbosity.
#[macro_export]
macro_rules! Debug {
  ($category:expr_2021, $object:expr_2021, $message:expr_2021) => {{
    if $crate::common::error::debug_record_enabled() {
      $crate::common::error::emit_record(
        $crate::common::error::LogStatus::Debug,
        &format!("{}:{}", $category, $object),
        &$crate::generate_message!($message))
    } else {
      $crate::common::error::note_status(
        $crate::common::error::LogStatus::Debug, None);
    }
  }};
 ($category:expr_2021, $object:expr_2021, $message:expr_2021, $($details:expr_2021),*) => {{
    if $crate::common::error::debug_record_enabled() {
      $crate::common::error::emit_record(
        $crate::common::error::LogStatus::Debug,
        &format!("{}:{}", $category, $object),
        &$crate::generate_message!($message, $($details),*))
    } else {
      $crate::common::error::note_status(
        $crate::common::error::LogStatus::Debug, None);
    }
  }};
  ($($simple:expr_2021),*) => {{
    $crate::common::error::note_status(
      $crate::common::error::LogStatus::Debug, None);
    if $crate::common::error::debug_record_enabled() {
      let __diag_guard = $crate::common::error::macro_diag_guard();
      use log::debug;
      debug!($($simple),*);
    }
  }};

}

#[macro_export]
macro_rules! Info {
  ($category:expr_2021, $object:expr_2021, $message:expr_2021) => {{
    $crate::common::error::emit_info(
      &format!("{}", $category), &format!("{}", $object),
      &$crate::generate_message!($message))
  }};
 ($category:expr_2021, $object:expr_2021, $message:expr_2021, $($details:expr_2021),*) => {{
    $crate::common::error::emit_info(
      &format!("{}", $category), &format!("{}", $object),
      &$crate::generate_message!($message, $($details),*))
  }};
  ($($simple:expr_2021),*) => {{
    let __diag_guard = $crate::common::error::macro_diag_guard();
    $crate::common::error::note_status(
      $crate::common::error::LogStatus::Info, None);
    use log::info;
    info!($($simple),*);
  }};

}

#[macro_export]
macro_rules! Warn {
  ($category:expr_2021, $object:expr_2021, $message:expr_2021) => {{
    $crate::common::error::emit_warn(
      &format!("{}", $category), &format!("{}", $object),
      &$crate::generate_message!($message))
  }};
 ($category:expr_2021, $object:expr_2021, $message:expr_2021, $($details:expr_2021),*) => {{
    $crate::common::error::emit_warn(
      &format!("{}", $category), &format!("{}", $object),
      &$crate::generate_message!($message, $($details),*))
  }}
}

#[macro_export]
macro_rules! Error {
  ($category:expr_2021, $object:expr_2021, $message:expr_2021) => {{
    $crate::Error!($category,$object,$message,"")
  }};
 ($category:expr_2021, $object:expr_2021, $message:expr_2021, $($details:expr_2021),*) => {{
    $crate::common::error::emit_record(
      $crate::common::error::LogStatus::Error,
      &format!("{}:{}", $category, $object),
      &$crate::generate_message!($message, $($details),*),
    );
    // In the fatal-demotion scope (bibliography post-processing) the
    // too-many/consecutive-error escalations are SKIPPED: their Fatal!
    // would demote back into an Error, turning the circuit-breaker into
    // an error multiplier (run-233 follow-up: 470 self-feeding
    // "Too many errors" lines on 2605.02213). The bib interpreter has its
    // own bounded failure latch instead.
    // An ignored record (Perl `IGNORE_ERRORS`, Error.pm L362) does nothing at
    // all — no count, no cap bookkeeping: 500 identical forward-reference
    // errors inside the degraded expl3 raw-load must not trip the consecutive
    // cap on the first error after the scope. Once the digestion's end took the cap's Fatal, the phases after it
    // raise it no more (`spend_too_many_errors`, 2203.12624: the salvage build stopped at its first dropped Error).
    if !$crate::common::error::is_demote_fatals()
      && !$crate::common::error::diagnostics_ignored()
      && !$crate::common::error::too_many_errors_spent()
    {
    // Borrow-safe read: an Error! can be raised from inside a `state_mut()`
    // scope (e.g. push_value's BUG branch, a constructor's after_digest),
    // where a plain `lookup_int` would panic "RefCell already mutably
    // borrowed" and abort the conversion (tikz-cd 2001.08973).
    let max_from_state = $crate::state::try_lookup_int("MAX_ERRORS");
    // Match Perl LaTeXML default of 100 errors before Fatal('too_many_errors').
    // Past 100 errors a paper has already failed comprehension; continuing
    // produces noise without information. Override via state for tests
    // or specific bindings (e.g. tikz_sty raises to 1000).
    let maxerrors = match max_from_state {
      // STATE contended: we cannot read the (possibly raised) cap, so skip the
      // too-many-errors check for *this* error rather than risk a spurious
      // Fatal from a stale default. The next uncontended error re-applies it.
      None => usize::MAX,
      Some(v) if v > 0 => v as usize,
      Some(_) => 100,
    };
    if $crate::common::error::get_status($crate::common::error::LogStatus::Error) > maxerrors {
      $crate::common::error::latch_too_many_errors();
      Fatal!(TooManyErrors, MaxLimit(maxerrors), format!("Too many errors (> {maxerrors})!"));
    }
    // Runaway-loop early-bail: if the same error signature has fired
    // MAX_CONSECUTIVE_ERRORS times in a row, we're stuck in a loop
    // (the canonical witness is plain-TeX `\tabalign` invoked in math
    // mode → unbounded `\halign` cell loop emitting `\hbox` end-mode
    // mismatches). Bail before MAX_ERRORS so logs stay short and
    // post-processing sees a clear cause. The threshold is well above
    // any legitimate same-error pattern (real papers max out at a few
    // hundred unique errors).
    let __consec_key = format!("{}:{}", $category, $object);
    let __consec = $crate::common::error::note_consecutive_error(&__consec_key);
    if __consec > $crate::common::error::MAX_CONSECUTIVE_ERRORS {
      // Raised again behind a caller that swallowed it (Perl dies at the first): the same Err, not a second line.
      if $crate::common::error::too_many_errors_latched() {
        return Err($crate::common::error::runaway_reraise(&__consec_key));
      }
      $crate::common::error::latch_too_many_errors();
      Fatal!(
        TooManyErrors,
        MaxLimit($crate::common::error::MAX_CONSECUTIVE_ERRORS),
        $crate::common::error::runaway_message(&__consec_key)
      );
    }
    }
  }}
}

// TODO: flesh out the messages
#[macro_export]
macro_rules! Fatal {
  ($target:expr_2021, $category:expr_2021, $message:expr_2021) => {{
    {
      use $crate::common::error::{Error as LatexmlError, ErrorCategory::*, ErrorTarget::*};
      let __fatal_err = LatexmlError::from($crate::common::error::ErrorData {
        target:   $target,
        category: $category,
        message:  $message.to_string(),
      });
      if $crate::common::error::is_demote_fatals() {
        // Demoted context (bibliography post-processing): count and log as
        // an ERROR — the problem is real and must be visible/accounted —
        // but never latch the document's sticky fatal. The Err return below
        // still aborts the failing digestion; its caller degrades
        // gracefully. A document must not be lost to a broken bibliography.
        $crate::common::error::emit_record(
          $crate::common::error::LogStatus::Error,
          "demoted_fatal",
          &format!("{}", $message),
        );
      } else {
        // Perl `Fatal` (Common/Error.pm L297+L312) counts AND prints in the
        // same call, before it dies. Log here, at the raise, so a caller
        // that swallows the `Err` (`let _ = digest(..)` in a binding) cannot
        // leave a counted-but-unlogged "phantom fatal"; the catch-site
        // `log_fatal` is idempotent for this same fatal.
        __fatal_err.log_fatal();
      }
      // Latch resource-class fatals so layers that flatten errors to strings
      // (e.g. the marpa semantics boundary) can still recover the STRUCTURED
      // identity downstream. See `take_last_resource_fatal`.
      $crate::common::error::record_last_fatal(&__fatal_err);
      return Err(__fatal_err);
    }
  }};
}

#[macro_export]
macro_rules! fatal {
  ($target:expr_2021, $category:expr_2021, $message:expr_2021) => {{
    use $crate::common::error::{Error as LatexmlError, ErrorCategory::*, ErrorTarget::*};
    let __fatal_err = LatexmlError::from($crate::common::error::ErrorData {
      target:   $target,
      category: $category,
      message:  $message.to_string(),
    });
    // Same contract as `Fatal!`: the `Fatal:` line and the sticky count are
    // written HERE, at the raise (Perl `Fatal` prints before it dies), so a
    // swallowed `Err` can neither lose the line nor the status.
    __fatal_err.log_fatal();
    // The RSS fuse and the conversion deadline (`stomach::check_timeout`)
    // raise through THIS form, so the resource-fatal latch must be recorded
    // here as in `Fatal!` — otherwise `resource_fatal_latched()` never fires
    // for a memory-budget abort and the post-Fatal closer noise it gates
    // (batch 56cm) is reported anyway (datatool-user +12,
    // glossaries-extra-manual +11 in sweep 84).
    $crate::common::error::record_last_fatal(&__fatal_err);
    return Err(__fatal_err);
  }};
}

/// A message's location line, `\n\tat <locator>`; nothing before the first mouth opens (Perl Error.pm:623).
pub fn location_line() -> String {
  crate::gullet::get_location_opt()
    .map(|at| format!("\n\t{at}"))
    .unwrap_or_default()
}

/// A record's message as Perl's `generateMessage` lays it out (Common/Error.pm:598-665): the first line, the location,
/// the message's further lines, the details, each on a TAB line, then the source line that raised it. A place the message
/// names itself after its first line (`\tat <file>`, a script binding's) stays before the location.
pub fn message_with_details(
  message: &str,
  location: &str,
  details: &[String],
  source: (&str, u32, u32),
) -> String {
  let message = message.trim_start_matches('\n');
  let mut head = message.find('\n').unwrap_or(message.len());
  while message[head..].starts_with("\n\tat ") {
    head = message[head + 1..]
      .find('\n')
      .map_or(message.len(), |end| head + 1 + end);
  }
  let (first, further) = (&message[..head], message[head..].trim_start_matches('\n'));
  let (file, line, column) = source;
  let mut laid_out = format!("{first}\n{location}");
  for text in std::iter::once(further).chain(details.iter().map(String::as_str)) {
    laid_out.push('\n');
    laid_out.push_str(text);
  }
  laid_out.push_str(&format!("\n\tIn {file}:{line}:{column}"));
  crate::util::logger::record_text(&laid_out)
}

/// [`message_with_details`] of a message and up to two details at the gullet's location (`$location` names another).
#[macro_export]
macro_rules! generate_message {
  ($message:expr_2021 $(, $detail:expr_2021)?) => {
    $crate::common::error::message_with_details(
      &format!("{}", $message),
      &$crate::common::error::location_line(),
      &[$(format!("{}", $detail))?],
      (file!(), line!(), column!()),
    )
  };
  ($message:expr_2021, $detail:expr_2021, $detail2:expr_2021) => {
    $crate::common::error::message_with_details(
      &format!("{}", $message),
      &$crate::common::error::location_line(),
      &[format!("{}", $detail), format!("{}", $detail2)],
      (file!(), line!(), column!()),
    )
  };
  ($message:expr_2021, $detail:expr_2021, $detail2:expr_2021, $location:expr_2021) => {
    $crate::common::error::message_with_details(
      &format!("{}", $message),
      &format!("\n\t{}", $location),
      &[format!("{}", $detail), format!("{}", $detail2)],
      (file!(), line!(), column!()),
    )
  };
}

/// Progress note to BOTH the log and stderr — Perl `Note` (`_printline`): the LOG
/// always (if a buffer is bound, ANSI-stripped), STDERR only when the verbosity
/// admits it (`$USE_STDERR && $VERBOSITY>=0`). The STDERR gate is the decoupled
/// console verbosity ([`crate::util::logger::stderr_shows_info`]), NOT `max_level`
/// — under `--quiet` the log-file floor keeps `max_level` at `Info`, but the
/// console note must still be silenced (issue #763).
#[macro_export]
macro_rules! Note {
  ($input:expr_2021) => {{
    let msg = $input;
    $crate::util::logger::note_to_log(&msg.to_string());
    if !$crate::common::error::is_log_output_suppressed()
      && $crate::util::logger::stderr_shows_info()
    {
      // (on a fresh line, as Perl's `_freshline`: not glued to a progress note's ` )`)
      $crate::util::logger::note_to_stderr(&msg.to_string());
    }
  }};
}

/// Progress note to the LOG only — Perl `NoteLog` (`print $LOG … if $LOG`). Always
/// written to the bound log buffer (the log is the verbose record), never stderr.
#[macro_export]
macro_rules! NoteLog {
  ($input:expr_2021) => {
    $crate::util::logger::note_to_log(&($input).to_string());
  };
}

/// Progress note to STDERR only — Perl `NoteSTDERR` (`if $USE_STDERR &&
/// $VERBOSITY>=0`). Never touches the log. Gated on the decoupled console
/// verbosity ([`crate::util::logger::stderr_shows_info`]), not `max_level`
/// (issue #763).
#[macro_export]
macro_rules! NoteSTDERR {
  ($input:expr_2021) => {
    if !$crate::common::error::is_log_output_suppressed()
      && $crate::util::logger::stderr_shows_info()
    {
      let msg = $input;
      // A binding's message lands inside its `(Loading …` note, as a logged line does (#945).
      $crate::common::error::print_deferred_notes();
      $crate::util::logger::note_to_stderr(&msg.to_string());
    }
  };
}

pub type Result<T> = result::Result<T, Error>;

pub struct Error(Box<ErrorData>);

/// As a plain struct would print, since this text reaches the log (`Error:document:convert`) and a panic message:
/// the box is no part of what an error says.
impl fmt::Debug for Error {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Error")
      .field("target", &self.target)
      .field("category", &self.category)
      .field("message", &self.message)
      .finish()
  }
}

/// What an [`struct@Error`] says. Boxed there so that a `Result` costs a pointer: the interpreter's hottest calls
/// (`read_token`, `read_x_token`, an argument's read) return `Result`s, and at this struct's size each went through
/// stack memory instead of registers (`clippy::result_large_err`).
#[derive(Debug)]
pub struct ErrorData {
  pub target:   ErrorTarget,
  pub category: ErrorCategory,
  pub message:  String,
}

impl From<ErrorData> for Error {
  fn from(data: ErrorData) -> Self { Error(Box::new(data)) }
}

impl std::ops::Deref for Error {
  type Target = ErrorData;

  fn deref(&self) -> &ErrorData { &self.0 }
}

impl std::ops::DerefMut for Error {
  fn deref_mut(&mut self) -> &mut ErrorData { &mut self.0 }
}
impl ErrorTrait for Error {}

#[derive(Debug)]
pub enum ErrorCategory {
  Init,
  Io(io::Error),
  NotFound,
  Unexpected,
  Expected,
  Misdefined,
  Unknown,
  MissingFile,
  Malformed,
  Libxml,
  Convert,
  Recursion,
  EoF,
  Endgroup,
  FailedParse,
  MaxLimit(usize),
  Generic(Box<dyn ErrorTrait + Send + Sync>),
  Filename(String),
  ToDo,
  TokenLimit,
  PushbackLimit,
  IfLimit,
  /// More groups open than `state::GROUP_DEPTH_LIMIT`.
  GroupLimit,
  MemoryBudget,
  /// Math parsing stopped so that the document is written before the time limit (`stomach::time_budget`).
  TimeBudget,
  /// A budgeted run of digestion read all it may ([`crate::gullet::read_budget`]): the run ends, nothing else does. No
  /// Fatal: never logged, never latched.
  ReadBudget,
  /// Not a failure: an eager digestion stopped at the streaming-restart
  /// watermark so the CLI can rerun the document under `--streaming` before
  /// the memory fuse (batch 56dz). Reported as an Info, never a Fatal.
  StreamingRestart,
  /// A binding's own object, logged as spelled (Perl `Fatal(…, $object, …)`, Error.pm:271).
  Named(String),
}

#[derive(Debug)]
pub enum ErrorTarget {
  Package,
  Parameter,
  ParamSpec,
  Prototype,
  Converter,
  Mouth,
  Core,
  State,
  Stomach,
  Codegen,
  Macro,
  XMath,
  MathParser,
  Document,
  Definition,
  TexPool,
  Internal,
  TargetUnexpected,
  TooManyErrors,
  Timeout,
  /// A binding's own category, logged as spelled (Perl `Fatal($category, …)`, Error.pm:271): a runtime binding's.
  Named(String),
}

impl ErrorTarget {
  /// The category slot of a `Fatal:<category>:<object>` line.
  pub fn log_name(&self) -> String {
    match self {
      ErrorTarget::Named(name) => name.clone(),
      other => format!("{other:?}"),
    }
  }
}

impl ErrorCategory {
  /// The object slot of a `Fatal:<category>:<object>` line.
  pub fn log_name(&self) -> String {
    match self {
      ErrorCategory::Named(name) => name.clone(),
      other => format!("{other:?}"),
    }
  }
}

impl fmt::Display for ErrorCategory {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    use ErrorCategory::*;
    match self {
      Init => write!(f, "Init"),
      Io(err) => err.fmt(f),
      NotFound => write!(f, "No matching cities with a population were found."),
      MissingFile => write!(f, "missing file"),
      Misdefined => write!(f, "misdefined"),
      Unknown => write!(f, "unknown"),
      Malformed => write!(f, "malformed"),
      Expected => write!(f, "expected"),
      Unexpected => write!(f, "unexpected"),
      Libxml => write!(f, "libxml error"),
      Recursion => write!(f, "<recursion>"),
      EoF => write!(f, "<EOF>"),
      ToDo => write!(f, "TODO"),
      Convert => write!(f, "conversion"),
      Endgroup => write!(f, "<endgroup>"),
      FailedParse => write!(f, "failed to parse"),
      MaxLimit(num) => write!(f, "{}", num),
      Generic(err) => err.fmt(f),
      Filename(name) => write!(f, "file:{name}"),
      TokenLimit => write!(f, "token_limit"),
      PushbackLimit => write!(f, "pushback_limit"),
      IfLimit => write!(f, "if_limit"),
      GroupLimit => write!(f, "group_limit"),
      MemoryBudget => write!(f, "memory_budget"),
      TimeBudget => write!(f, "time_budget"),
      ReadBudget => write!(f, "read_budget"),
      StreamingRestart => write!(f, "streaming-restart"),
      Named(name) => write!(f, "{name}"),
    }
  }
}
impl fmt::Display for Error {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    write!(
      f,
      "Error:{}:{:?} {}",
      self.category, self.target, self.message
    )
  }
}

impl Error {
  pub fn log_fatal(&self) {
    // One primitive does both halves: the `Fatal:<target>:<category>` line
    // AND the sticky `LogStatus::Fatal` latch. Without the latch,
    // `Fatal:Timeout:MemoryBudget` etc. printed but the runtime status_code
    // stayed at 0 — canvas would classify the worker as OK with an empty
    // HTML output. R35.A.
    //
    // Idempotent per fatal: `Fatal!`/`fatal!` log at the raise and the
    // converter/post sinks call this again on the propagated `Err`; the
    // same `target:category:message` prints once. A fatal built by hand
    // (`Error { .. }` literals) is logged here for the first time.
    let key = self.fatal_key();
    mute_errors_after_fatal(key.clone());
    if self.is_logged_fatal() {
      return;
    }
    emit_record(
      LogStatus::Fatal,
      &s!(
        "Fatal:{}:{}",
        self.target.log_name(),
        self.category.log_name()
      ),
      &self.message,
    );
    // (a probing scope dropped it, so the same one raised outside is still to print: Perl Common/Error.pm:282 dies there
    // without a record; 2408.05811, 2603.23669)
    if !diagnostics_ignored() {
      FATALS_LOGGED.with(|c| c.borrow_mut().insert(key));
    }
  }
  fn fatal_key(&self) -> String {
    s!(
      "{}:{}:{}",
      self.target.log_name(),
      self.category.log_name(),
      self.message
    )
  }
  /// Whether `log_fatal` printed this Fatal in this conversion: an `Err` carrying an already-reported Fatal.
  pub fn is_logged_fatal(&self) -> bool {
    let key = self.fatal_key();
    FATALS_LOGGED.with(|c| c.borrow().contains(&key))
  }
  /// Record this Fatal as printed, so a sink's `log_fatal` does not print it (a stashed Fatal raised later,
  /// `stomach::check_timeout`'s; the runaway re-raise, `runaway_reraise`).
  pub fn mark_logged_fatal(&self) {
    let key = self.fatal_key();
    FATALS_LOGGED.with(|c| c.borrow_mut().insert(key));
  }
  pub fn todo() -> Self {
    Error::from(ErrorData {
      target:   ErrorTarget::Internal,
      category: ErrorCategory::ToDo,
      message:  String::from(
        "This section of the code is not yet implemented / ported over from Perl.",
      ),
    })
  }
}

#[macro_export]
macro_rules! unported {
  () => {{ ::latexml_core::common::error::Error::todo() }};
}

impl From<io::Error> for Error {
  fn from(err: io::Error) -> Error {
    Error::from(ErrorData {
      target:   ErrorTarget::Mouth,
      category: ErrorCategory::Io(err),
      message:  s!("IO error"),
    })
  }
}

impl From<Box<dyn ErrorTrait>> for Error {
  fn from(err: Box<dyn ErrorTrait>) -> Error {
    let message = err.to_string();
    Error::from(ErrorData {
      target: ErrorTarget::Document,
      category: ErrorCategory::Generic(From::from(message.clone())),
      message,
    })
  }
}
impl From<Box<dyn ErrorTrait + Send + Sync>> for Error {
  fn from(err: Box<dyn ErrorTrait + Send + Sync>) -> Error {
    Error::from(ErrorData {
      target:   ErrorTarget::Document,
      message:  err.to_string(),
      category: ErrorCategory::Generic(err),
    })
  }
}

impl From<String> for Error {
  fn from(err: String) -> Error {
    Error::from(ErrorData {
      target:   ErrorTarget::Document,
      category: ErrorCategory::Generic(From::from(err.clone())),
      message:  err,
    })
  }
}

impl<'a> From<&'a str> for Error {
  fn from(err: &'a str) -> Error {
    Error::from(ErrorData {
      target:   ErrorTarget::Document,
      category: ErrorCategory::Generic(From::from(err.to_owned())),
      message:  err.to_owned(),
    })
  }
}

impl From<()> for Error {
  fn from(_e: ()) -> Error {
    Error::from(ErrorData {
      target:   ErrorTarget::Document,
      category: ErrorCategory::Libxml,
      message:  s!("LibXML error"),
    })
  }
}

//%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%%
// Progress Reporting
//**********************************************************************
// Progress reporting.

thread_local! {
  /// When true, the progress notes ([`note_begin`]/[`note_end`], [`note_progress`], [`note_progress_detailed`]) log
  /// nothing: a digestion the conversion discards reads a file (an `\input` in an author field rehearsed by the
  /// frontmatter observer, OXIDIZED_DESIGN_DIVERGENCES #837) or skips a `{comment}`, and its log must be the one without
  /// the rehearsal. Not Perl's (it has no rehearsal).
  static SILENCE_PROGRESS_NOTES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The progress notes silenced for a scope and put back as they were when the guard is dropped (a panic unwinding
/// included).
#[must_use = "the silence ends when the guard is dropped"]
pub struct SilenceProgressNotesGuard {
  prev: bool,
}

impl SilenceProgressNotesGuard {
  /// Silence the progress notes until the guard is dropped.
  pub fn new() -> Self {
    let prev = SILENCE_PROGRESS_NOTES.get();
    SILENCE_PROGRESS_NOTES.set(true);
    SilenceProgressNotesGuard { prev }
  }
}

impl Default for SilenceProgressNotesGuard {
  fn default() -> Self { Self::new() }
}

impl Drop for SilenceProgressNotesGuard {
  fn drop(&mut self) { SILENCE_PROGRESS_NOTES.set(self.prev); }
}

/// Advance the progress indicator by one step.
///
/// Perl `Common/Error.pm:ProgressStep` L430-433 ticks a terminal spinner. This
/// port draws no spinner — conversion steps go by faster than a spinner can
/// usefully render — so the call is a deliberate no-op, kept as the seam Perl
/// bindings call through. The reporting that does reach the log is
/// [`note_progress`] and the [`note_begin`]/[`note_end`] pair.
pub fn progress_step(_note: &str) {
  // should we also do a spinner? It's often too fast to spin
  // _spinnerstep(note)
}

pub fn note_progress(stuff: &str) {
  use log::info;
  if SILENCE_PROGRESS_NOTES.get() {
    return;
  }
  info!(target: "note", "{}", name_text(stuff));
}

// TODO: Rethink this reporting
pub fn note_progress_detailed(stuff: &str) {
  use log::debug;
  if SILENCE_PROGRESS_NOTES.get() {
    return;
  }
  debug!(target: "note", "{}", name_text(stuff));
}

/// Open a named progress stage, logging `(stage...`.
///
/// Perl `Common/Error.pm:ProgressSpinup` L435ff. Pair every call with
/// [`note_end`], which closes the parenthesis — the nesting of those
/// parentheses is what makes a conversion log readable as a phase tree.
/// Perl also stamps a `NOTE_TIMERS` entry here so the close can report elapsed
/// time; this port logs the structure without the timing (per-phase wall times
/// are the telemetry module's job; OXIDIZED_DESIGN #1102).
pub fn note_begin(stage: &str) {
  if SILENCE_PROGRESS_NOTES.get() {
    return;
  }
  // $state->assignMapping('NOTE_TIMERS', $stage, [Time::HiRes::gettimeofday]);
  use log::info;
  info!(target: "note", "\n({}...", stage_text(stage));
}

/// Close the progress stage opened by [`note_begin`], logging the matching `)`.
///
/// Perl `Common/Error.pm:ProgressSpindown` additionally prints the stage's
/// elapsed time from its `NOTE_TIMERS` entry; see [`note_begin`] for why this
/// port does not.
pub fn note_end(_stage: &str) {
  if SILENCE_PROGRESS_NOTES.get() {
    return;
  }
  // if (my $start = $state && $state->lookupMapping('NOTE_TIMERS', $stage)) {
  //   $state->assignMapping('NOTE_TIMERS', $stage, undef);

  // my $elapsed = Time::HiRes::tv_interval($start, [Time::HiRes::gettimeofday]);
  // info!(target: "note", " %.2f sec)", elapsed);
  use log::info;
  info!(target: "note", " )");
}

thread_static! {
  /// A stage of a [`DeferredNote`]: its text, and whether its `(stage...` is printed (`None`: silenced when it began).
  static DEFERRED_NOTES: RefCell<Vec<(String, Option<bool>)>> = RefCell::new(Vec::new());
}

/// A progress stage that may not happen: a binding load, whose dispatcher both finds the binding and runs it, where
/// Perl opens `(Loading <path>...` once `FindFile` found the `.ltxml` (`Core/Mouth/Binding.pm:31`, `Package.pm:2336`).
/// Its `(stage...` prints before the first line logged inside it ([`print_deferred_notes`]) or at its end if it
/// happened, so what it triggers nests inside it (#945); a stage that did not happen and logged nothing leaves no
/// trace (one that logged a line and then declined still shows its note).
#[must_use = "the stage ends when the note is dropped"]
pub struct DeferredNote {
  depth:    usize,
  happened: bool,
}

impl DeferredNote {
  /// Begin the stage (a [`note_begin`] held back until it is known to happen).
  pub fn begin(stage: &str) -> Self {
    let silenced = SILENCE_PROGRESS_NOTES.get();
    let mut notes = DEFERRED_NOTES.borrow_mut();
    notes.push((stage.to_string(), (!silenced).then_some(false)));
    DeferredNote {
      depth:    notes.len() - 1,
      happened: false,
    }
  }

  /// End the stage; `happened` says the stage took place (a binding was found), so its note prints if it has not.
  pub fn end(mut self, happened: bool) { self.happened = happened; }
}

impl Drop for DeferredNote {
  fn drop(&mut self) {
    let unprinted = matches!(
      DEFERRED_NOTES.borrow().get(self.depth),
      Some((_, Some(false)))
    );
    if self.happened && unprinted {
      print_deferred_notes();
    }
    let stage = {
      let mut notes = DEFERRED_NOTES.borrow_mut();
      let stage = notes.get(self.depth).cloned();
      notes.truncate(self.depth);
      stage
    };
    if let Some((stage, Some(true))) = stage {
      note_end(&stage);
    }
  }
}

/// Rename the innermost unprinted [`DeferredNote`]: a binding's dispatcher names the file it found
/// (a runtime `.rhai` binding's path, #560).
pub fn rename_deferred_note(stage: &str) {
  if let Some((text, Some(false))) = DEFERRED_NOTES.borrow_mut().last_mut() {
    *text = stage.to_string();
  }
}

/// Print every begun, unprinted [`DeferredNote`], outermost first: the logger calls it before it writes a line, so
/// the line lands inside them.
pub fn print_deferred_notes() {
  let pending: Vec<String> = DEFERRED_NOTES
    .borrow_mut()
    .iter_mut()
    .filter(|(_, printed)| *printed == Some(false))
    .map(|(stage, printed)| {
      *printed = Some(true);
      stage.clone()
    })
    .collect();
  for stage in pending {
    log::info!(target: "note", "\n({}...", stage_text(&stage));
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The text the log carries (`Error:document:convert`) and a panic prints.
  #[test]
  fn an_error_debugs_as_a_plain_struct() {
    let error = Error::from(ErrorData {
      target:   ErrorTarget::Mouth,
      category: ErrorCategory::Expected,
      message:  "m".into(),
    });
    assert_eq!(
      format!("{error:?}"),
      r#"Error { target: Mouth, category: Expected, message: "m" }"#
    );
  }

  // These tests share a thread-local `REPORT`, so each test must
  // `initialize_report()` first. They must NOT run truly in parallel
  // over the same thread, but cargo's default harness only runs tests
  // in parallel on separate threads (each with its own thread-local),
  // so this is safe.

  #[test]
  fn initialize_report_clears_state() {
    note_status(LogStatus::Warning, None);
    initialize_report();
    assert_eq!(get_status(LogStatus::Warning), 0);
  }

  #[test]
  fn note_status_increments_counters() {
    initialize_report();
    note_status(LogStatus::Warning, None);
    note_status(LogStatus::Warning, None);
    note_status(LogStatus::Error, None);
    assert_eq!(get_status(LogStatus::Warning), 2);
    assert_eq!(get_status(LogStatus::Error), 1);
    assert_eq!(get_status(LogStatus::Fatal), 0);
  }

  /// One `<ltx:ERROR/>` stub per undefined name, and one per provenance of its token, which its whatsit reverts to;
  /// each reset of the names reported, and a dropped run, takes the stubs with them.
  #[test]
  fn an_undefined_name_has_one_stub_until_its_report_is_reset() {
    use crate::{
      common::store::Stored,
      state::{StubSite, generate_error_stub},
    };
    let stub = |token: Token| match generate_error_stub(&token, StubSite::Input) {
      Ok(Stored::Constructor(stub)) => stub,
      other => panic!("no constructor: {other:?}"),
    };
    let mut from_a_field = T_CS!("\\stubbedA");
    from_a_field.prov = 7;
    initialize_report();
    let first = stub(T_CS!("\\stubbedA"));
    assert!(Rc::ptr_eq(&first, &stub(T_CS!("\\stubbedA"))));
    assert!(!Rc::ptr_eq(&first, &stub(T_CS!("\\stubbedB"))));
    assert_eq!(stub(from_a_field).cs.prov, 7);
    assert_eq!(stub(T_CS!("\\stubbedA")).cs.prov, 0);
    assert_eq!(REPORT.borrow().error_stubs.len(), 3);
    let gates = save_diagnostic_gates();
    stub(T_CS!("\\stubbedC"));
    restore_diagnostic_gates(gates);
    assert_eq!(REPORT.borrow().error_stubs.len(), 3);
    for reset in [initialize_report, reset_arena_keyed_reports, || {
      preserve_arena_keyed_reports_across(|| {})
    }] {
      stub(T_CS!("\\stubbedA"));
      reset();
      assert!(REPORT.borrow().error_stubs.is_empty());
    }
  }

  /// Each Fatal prints once per conversion, however two of them come back by turns (a swallowing caller meeting the
  /// runaway re-raise and the cycle guard's Fatal on each pass); a new conversion prints it again.
  #[test]
  fn each_fatal_prints_once_however_two_alternate() {
    let fatal = |target, category| {
      Error::from(ErrorData {
        target,
        category,
        message: "m".into(),
      })
    };
    let fatal_lines = |log: String| log.lines().filter(|l| l.starts_with("Fatal:")).count();
    let _ = crate::util::logger::init(log::LevelFilter::Warn);
    initialize_report();
    crate::util::logger::bind_log();
    let runaway = runaway_reraise("expected:<relationaltoken>");
    for _ in 0..3 {
      runaway.log_fatal();
      fatal(ErrorTarget::Timeout, ErrorCategory::Recursion).log_fatal();
      fatal(ErrorTarget::Mouth, ErrorCategory::Expected).log_fatal();
    }
    assert_eq!(fatal_lines(crate::util::logger::flush_log()), 2);
    initialize_report();
    crate::util::logger::bind_log();
    fatal(ErrorTarget::Timeout, ErrorCategory::Recursion).log_fatal();
    assert_eq!(fatal_lines(crate::util::logger::flush_log()), 1);
  }

  /// The lowercase `fatal!` form (the RSS fuse, the conversion deadline)
  /// latches too; a non-resource target still does not.
  #[test]
  fn lowercase_fatal_macro_latches_resource_fatals() {
    initialize_report();
    fn fuse() -> Result<()> {
      fatal!(Timeout, MemoryBudget, "Memory budget exceeded (synthetic)");
    }
    let err = fuse().unwrap_err();
    assert!(matches!(err.category, ErrorCategory::MemoryBudget));
    assert!(
      resource_fatal_latched(),
      "the fuse's fatal must set the latch"
    );
    let latched = take_last_resource_fatal().expect("latch holds the fuse's fatal");
    assert!(matches!(latched.category, ErrorCategory::MemoryBudget));
    initialize_report();
    assert!(!resource_fatal_latched(), "cleared per conversion");
    fn missing() -> Result<()> {
      fatal!(Mouth, MissingFile, "Can't find file x");
    }
    let _ = missing();
    assert!(
      !resource_fatal_latched(),
      "a Mouth-target fatal is not a resource fatal"
    );
    initialize_report();
  }

  /// An ignoring scope drops its Error and Fatal records whole and tallies them (#825: expl3_sty.rs reports what
  /// the no-dump expl3-code.tex reload muted); a nested scope tallies only its own, and counting stops at its end.
  #[test]
  fn an_ignoring_scope_tallies_what_it_drops() {
    initialize_report();
    let outer = IgnoreDiagnosticsScope::new();
    emit_record(LogStatus::Error, "undefined:\\x", "synthetic");
    emit_record(LogStatus::Warning, "w:w", "synthetic");
    {
      let inner = IgnoreDiagnosticsScope::new();
      emit_record(LogStatus::Error, "undefined:\\y", "synthetic");
      emit_record(LogStatus::Fatal, "Fatal:Internal:Unexpected", "synthetic");
      assert_eq!(inner.dropped(), IgnoredRecords { errors: 1, fatals: 1 });
    }
    assert!(
      diagnostics_ignored(),
      "the inner scope restores the outer one's ignoring"
    );
    assert_eq!(outer.dropped(), IgnoredRecords { errors: 2, fatals: 1 });
    drop(outer);
    assert_eq!(get_status(LogStatus::Error), 0, "dropped, not counted");
    assert_eq!(get_status(LogStatus::Fatal), 0, "dropped, not counted");
    let after = IgnoreDiagnosticsScope::new();
    drop(after);
    emit_record(LogStatus::Error, "undefined:\\z", "synthetic");
    assert_eq!(
      get_status(LogStatus::Error),
      1,
      "outside a scope a record counts"
    );
    initialize_report();
  }

  /// Once a resource Fatal is latched, an `Error!` raised by the recovery
  /// drain is neither counted nor logged (the one rule the six stomach
  /// closer guards were instances of; Perl `IGNORE_ERRORS`); before the
  /// latch it is.
  #[test]
  fn errors_are_silent_once_a_resource_fatal_is_latched() {
    initialize_report();
    let before = get_status(LogStatus::Error);
    emit_record(
      LogStatus::Error,
      "expected:\\fi",
      "Missing \\fi (synthetic)",
    );
    assert_eq!(
      get_status(LogStatus::Error),
      before + 1,
      "counted before any Fatal"
    );
    fn raise() -> Result<()> {
      Fatal!(Timeout, MemoryBudget, "Memory budget exceeded (synthetic)");
    }
    let _ = raise();
    assert!(resource_fatal_latched());
    let after_fatal = get_status(LogStatus::Error);
    emit_record(
      LogStatus::Error,
      "expected:\\fi",
      "Missing \\fi (synthetic drain)",
    );
    assert_eq!(
      get_status(LogStatus::Error),
      after_fatal,
      "not counted after the latch"
    );
    initialize_report();
  }

  /// Any Fatal mutes the Errors after it (Perl Common/Error.pm:315, :362), but a Fatal of a discarded probe
  /// (`DiagnosticsHold::discard`, the frontmatter rehearsal's) or of an ignoring scope does not outlive it.
  #[test]
  fn any_fatal_mutes_later_errors_unless_its_probe_is_discarded() {
    fn raise(message: &str) -> Result<()> {
      Fatal!(Stomach, Recursion, message);
    }
    let error_counted = || {
      let before = get_status(LogStatus::Error);
      emit_error("expected:\\fi", "x", "Missing \\fi (synthetic)");
      get_status(LogStatus::Error) > before
    };
    initialize_report();
    let hold = crate::util::logger::DiagnosticsHold::begin();
    let _ = raise("in a discarded probe");
    assert!(!error_counted(), "muted inside the probe");
    hold.discard();
    assert!(
      error_counted(),
      "a discarded probe's Fatal does not mute the document's Errors"
    );
    {
      let _scope = IgnoreDiagnosticsScope::new();
      let _ = raise("in an ignoring scope");
    }
    assert!(error_counted(), "an ignored Fatal does not mute");
    // (a Fatal a script catches, `script_bindings::rhai_err`; one it lets through reaches its sink's `log_fatal`)
    let caught = raise("caught by a script").unwrap_err();
    unmute_errors_after_caught_fatal(&caught);
    assert!(error_counted(), "a caught Fatal does not mute");
    caught.log_fatal();
    assert!(!error_counted(), "a Fatal let through mutes at its sink");
    initialize_report();
    let _ = raise("the document's");
    assert!(
      !resource_fatal_latched() && !error_counted(),
      "any Fatal mutes"
    );
    let hold = crate::util::logger::DiagnosticsHold::begin();
    assert!(
      !error_counted() && hold.errors_raised() == 1,
      "a probe still sees its own muted Error"
    );
    hold.discard();
    initialize_report();
    assert!(error_counted(), "cleared per conversion");
    initialize_report();
  }

  /// A discarded scope puts the resource-Fatal latch back as it found it: its own runaway limit (here the open groups)
  /// mutes nothing after it; one latched before it, and a limit of the conversion (the memory budget), stay.
  #[test]
  fn a_discarded_scope_restores_the_resource_fatal_latch() {
    use crate::util::logger::DiagnosticsHold;
    fn groups() -> Result<()> {
      Fatal!(Timeout, GroupLimit, "synthetic");
    }
    fn memory() -> Result<()> {
      Fatal!(Timeout, MemoryBudget, "synthetic");
    }
    let latched_after = |before: &[fn() -> Result<()>], inside: fn() -> Result<()>| {
      initialize_report();
      for raise in before {
        let _ = raise();
      }
      let hold = DiagnosticsHold::begin();
      let _ = inside();
      assert!(resource_fatal_latched());
      hold.discard();
      resource_fatal_latched()
    };
    assert!(!latched_after(&[], groups), "the scope's own runaway");
    assert!(latched_after(&[groups], groups), "latched before the scope");
    assert!(latched_after(&[], memory), "the conversion's memory budget");
    initialize_report();
  }

  /// The Errors a hold drops after a Fatal are its own like its counted ones: a discarded inner hold takes them back
  /// from an enclosing hold's `errors_raised`, and `is_empty` sees them (`footnote_number`); `is_empty_but_debug`
  /// does not, as they leave nothing to defer. The count resets per conversion.
  #[test]
  fn a_discarded_inner_hold_takes_back_its_muted_errors() {
    use crate::util::logger::DiagnosticsHold;
    fn raise() -> Result<()> {
      Fatal!(Stomach, Recursion, "the document's");
    }
    let muted_error = || emit_error("expected:\\fi", "x", "Missing \\fi (synthetic)");
    initialize_report();
    let _ = raise();
    let outer = DiagnosticsHold::begin();
    let inner = DiagnosticsHold::begin();
    muted_error();
    assert!(!inner.is_empty() && inner.is_empty_but_debug());
    inner.discard();
    assert_eq!(
      outer.errors_raised(),
      0,
      "the inner hold's muted Error is taken back"
    );
    muted_error();
    assert_eq!(outer.errors_raised(), 1);
    outer.discard();
    muted_error();
    assert_eq!(muted_errors(), 1);
    initialize_report();
    assert_eq!(muted_errors(), 0, "reset per conversion");
  }

  fn fatal_lines(log: &str) -> usize { log.matches("Fatal:").count() }

  /// `Fatal!` prints its `Fatal:` line AT THE RAISE (Perl `Fatal` prints
  /// before it dies), so a caller that swallows the `Err` cannot leave a
  /// counted-but-unlogged "phantom fatal"; the catch-site `log_fatal` on the
  /// same fatal is a no-op. Witness 1903.01633 (`base_utilities.rs`), the 11
  /// `let _ = digest(..)` sites in bindings.
  #[test]
  fn fatal_macro_logs_its_line_at_the_raise_exactly_once() {
    let _ = crate::util::logger::init(log::LevelFilter::Warn);
    initialize_report();
    crate::util::logger::bind_log();
    fn raise() -> Result<()> {
      Fatal!(Internal, EoF, "synthetic fatal, swallowed by the caller");
    }
    let err = raise().unwrap_err();
    assert_eq!(
      fatal_lines(&crate::util::logger::flush_log()),
      1,
      "logged at the raise"
    );
    assert_eq!(get_status(LogStatus::Fatal), 1, "and counted");
    crate::util::logger::bind_log();
    err.log_fatal();
    assert_eq!(
      fatal_lines(&crate::util::logger::flush_log()),
      0,
      "the sink does not print it twice"
    );
    // The lowercase form (RSS fuse, deadline) has the same contract.
    crate::util::logger::bind_log();
    fn raise_lower() -> Result<()> {
      fatal!(Internal, EoF, "synthetic lowercase fatal");
    }
    let _ = raise_lower();
    assert_eq!(fatal_lines(&crate::util::logger::flush_log()), 1);
    initialize_report();
  }

  /// Perl `IGNORE_ERRORS`: a probing scope drops line AND count together.
  #[test]
  fn ignored_diagnostics_scope_drops_line_and_count_together() {
    let _ = crate::util::logger::init(log::LevelFilter::Warn);
    initialize_report();
    crate::util::logger::bind_log();
    let prev = set_ignore_diagnostics(true);
    emit_record(LogStatus::Error, "undefined:\\probe", "probe (ignored)");
    emit_record(LogStatus::Warning, "expected:probe", "probe (ignored)");
    set_ignore_diagnostics(prev);
    emit_record(LogStatus::Error, "undefined:\\real", "real");
    let log = crate::util::logger::flush_log();
    assert_eq!(get_status(LogStatus::Error), 1);
    assert_eq!(get_status(LogStatus::Warning), 0);
    assert!(
      !log.contains("probe"),
      "ignored records leave no line:\n{log}"
    );
    assert!(log.contains("undefined:\\real"), "{log}");
    initialize_report();
  }

  /// A Fatal an ignoring scope dropped is not printed: no line, no count, no mute after it; the same one raised outside
  /// prints, counts and ends with status 3, once however often it is raised (row NEVERREACHEDFALSE: 2408.05811's
  /// deadline met in a probe, then in the document).
  #[test]
  fn a_fatal_an_ignoring_scope_dropped_is_still_to_print() {
    let _ = crate::util::logger::init(log::LevelFilter::Warn);
    fn deadline() -> Result<()> {
      Fatal!(Timeout, Convert, "synthetic deadline");
    }
    fn recursion() -> Result<()> {
      Fatal!(Timeout, Recursion, "synthetic runaway");
    }
    let logged = |raise: &dyn Fn()| {
      crate::util::logger::bind_log();
      raise();
      fatal_lines(&crate::util::logger::flush_log())
    };
    for raise in [deadline, recursion] {
      initialize_report();
      let inside = logged(&|| {
        let _scope = IgnoreDiagnosticsScope::new();
        raise().unwrap_err().log_fatal();
      });
      assert_eq!((inside, get_status(LogStatus::Fatal)), (0, 0), "dropped");
      let outside = logged(&|| {
        raise().unwrap_err().log_fatal();
        raise().unwrap_err().log_fatal();
      });
      assert_eq!((outside, get_status_code()), (1, 3), "printed once");
    }
    // (a runaway the probe caught is the probe's; the conversion's deadline stays the document's)
    initialize_report();
    {
      let _scope = IgnoreDiagnosticsScope::new();
      let _ = recursion();
    }
    emit_error("expected:\\fi", "x", "after the probe");
    assert_eq!(
      get_status(LogStatus::Error),
      1,
      "the probe's runaway mutes nothing after it"
    );
    {
      let _scope = IgnoreDiagnosticsScope::new();
      let _ = deadline();
    }
    assert!(resource_fatal_latched());
    initialize_report();
  }

  /// A speculative scope's diagnostics (`DiagnosticsHold`): a discard drops
  /// its lines AND restores its counts; a commit writes the held lines in
  /// order, counted once; a nested hold commits into the enclosing one.
  #[test]
  fn diagnostics_hold_commits_or_discards_lines_and_counts_together() {
    use crate::util::logger::DiagnosticsHold;
    let _ = crate::util::logger::init(log::LevelFilter::Warn);
    initialize_report();
    crate::util::logger::bind_log();
    let hold = DiagnosticsHold::begin();
    emit_record(LogStatus::Error, "recursion:\\q_no_value", "speculative");
    emit_record(LogStatus::Warning, "expected:held", "speculative");
    latch_too_many_errors();
    assert_eq!(hold.errors_raised(), 1);
    assert_eq!(hold.discard(), 2);
    assert_eq!(get_status(LogStatus::Error), 0);
    assert_eq!(get_status(LogStatus::Warning), 0);
    // The runaway gates are restored too: a latch the discarded scope tripped
    // must not mute the document's own errors.
    assert!(!too_many_errors_latched());
    assert_eq!(CONSECUTIVE_ERROR_COUNT.get(), 0);
    let outer = DiagnosticsHold::begin();
    emit_record(LogStatus::Warning, "expected:first", "kept");
    let inner = DiagnosticsHold::begin();
    emit_record(LogStatus::Error, "undefined:\\second", "kept");
    assert_eq!(inner.errors_raised(), 1);
    inner.commit();
    assert!(
      !crate::util::logger::flush_log().contains("kept"),
      "an inner commit writes into the enclosing hold"
    );
    crate::util::logger::bind_log();
    outer.commit();
    let log = crate::util::logger::flush_log();
    assert!(!log.contains("speculative"), "{log}");
    let first = log.find("expected:first").expect("first record written");
    let second = log
      .find("undefined:\\second")
      .expect("second record written");
    assert!(first < second, "held records keep their order:\n{log}");
    assert_eq!(get_status(LogStatus::Error), 1);
    assert_eq!(get_status(LogStatus::Warning), 1);
    initialize_report();
  }

  /// A `what` field of spaces (an `\@latex@error` prefix whose indent expanded, 2606.13031) is never printed blank:
  /// `make_generic_message` falls back to its command, every other site to `unknown` (OXIDIZED_DESIGN #1175).
  #[test]
  fn a_blank_what_field_is_never_logged() {
    assert_eq!(
      message_object("                ", "\\GenericError"),
      "\\GenericError"
    );
    assert_eq!(message_object(" (mycls) ", "\\ClassError"), "(mycls) ");
    assert_eq!(record_target("latex:   "), "latex:unknown");
    assert_eq!(record_target("latex:       "), "latex:unknown");
    assert_eq!(record_target("latex: "), "latex:unknown");
    assert!(matches!(
      record_target("latex:(mycls) "),
      Cow::Borrowed("latex:(mycls) ")
    ));
    assert_eq!(record_target("Fatal:timeout: "), "Fatal:timeout:unknown");
    assert!(matches!(
      record_target("undefined:\\num"),
      Cow::Borrowed("undefined:\\num")
    ));
    let _ = crate::util::logger::init(log::LevelFilter::Warn);
    initialize_report();
    crate::util::logger::bind_log();
    emit_error(
      "latex",
      "                ",
      "LaTeX Error: Unicode character ^^B (U+0002)",
    );
    let log = crate::util::logger::flush_log();
    initialize_report();
    let line = log
      .lines()
      .find(|l| l.starts_with("Error:"))
      .unwrap_or_default();
    assert!(line.starts_with("Error:latex:unknown LaTeX Error"), "{log}");
  }

  /// The function-form cap fires `Fatal:TooManyErrors` exactly once.
  #[test]
  fn emit_error_fires_the_too_many_errors_fatal_once() {
    let _ = crate::util::logger::init(log::LevelFilter::Warn);
    initialize_report();
    crate::util::logger::bind_log();
    for _ in 0..(MAX_CONSECUTIVE_ERRORS + 60) {
      emit_error("unexpected", "}", "synthetic repeat");
    }
    let log = crate::util::logger::flush_log();
    assert_eq!(
      log.matches("Fatal:TooManyErrors").count(),
      1,
      "{}",
      log.len()
    );
    // With `MAX_ERRORS` unset the total cap (100) fires before the consecutive one.
    assert!(log.contains("(> 100)"), "{}", log.len());
    assert!(too_many_errors_latched());
    initialize_report();
  }

  /// Past the cap every `Error!` raised `Err(TooManyErrors)` again (its record dropped): the build of what a Fatal kept
  /// stopped at its first Error (2203.12624). Once the digestion's end spent the cap, an `Error!` returns `Ok`.
  #[test]
  fn an_error_past_the_spent_cap_raises_nothing() {
    let _ = crate::util::logger::init(log::LevelFilter::Warn);
    initialize_report();
    crate::util::logger::bind_log();
    fn raise(i: usize) -> Result<()> {
      Error!("unexpected", format!("\\e{i}"), "synthetic distinct error");
      Ok(())
    }
    let outcomes: Vec<bool> = (0..102).map(|i| raise(i).is_err()).collect();
    assert_eq!(
      outcomes.iter().position(|&err| err),
      Some(100),
      "the 101st raises the cap"
    );
    assert!(outcomes[101], "the cap re-raises until it is spent");
    spend_too_many_errors();
    assert!(raise(102).is_ok() && raise(103).is_ok());
    let log = crate::util::logger::flush_log();
    assert_eq!(log.matches("Fatal:TooManyErrors").count(), 1, "{log}");
    assert_eq!(log.matches("Error:unexpected").count(), 101, "{log}");
    initialize_report();
    assert!(!too_many_errors_spent());
  }

  #[test]
  fn fatal_macro_latches_resource_fatals() {
    // The `Fatal!` macro must record Timeout-target fatals in the
    // resource-fatal latch so boundaries that flatten errors to strings
    // (marpa semantics) can recover the structured identity (P1-4).
    initialize_report();
    fn raise() -> Result<()> {
      Fatal!(
        Timeout,
        TokenLimit,
        "Token limit of 5 exceeded, infinite loop?"
      );
    }
    let err = raise().unwrap_err();
    assert!(matches!(err.target, ErrorTarget::Timeout));
    let latched = take_last_resource_fatal().expect("latch must hold the fatal");
    assert!(matches!(latched.target, ErrorTarget::Timeout));
    assert!(matches!(latched.category, ErrorCategory::TokenLimit));
    assert_eq!(latched.message, "Token limit of 5 exceeded, infinite loop?");
    // take() clears the latch.
    assert!(take_last_resource_fatal().is_none());
    // Non-Timeout fatals are NOT latched (the latch serves resource fatals).
    fn raise_other() -> Result<()> {
      Fatal!(Internal, EoF, "fell off the end");
    }
    let _ = raise_other().unwrap_err();
    assert!(take_last_resource_fatal().is_none());
    // initialize_report clears a stale latch.
    let _ = raise().unwrap_err();
    initialize_report();
    assert!(take_last_resource_fatal().is_none());
  }

  #[test]
  fn fatal_status_is_sticky_and_returns_1() {
    initialize_report();
    note_status(LogStatus::Fatal, None);
    note_status(LogStatus::Fatal, None);
    // get_status for Fatal returns 0 or 1, not a counter.
    assert_eq!(get_status(LogStatus::Fatal), 1);
  }

  #[test]
  fn get_status_code_priority_order() {
    initialize_report();
    assert_eq!(get_status_code(), 0, "clean state → 0");
    note_status(LogStatus::Warning, None);
    assert_eq!(get_status_code(), 1, "warning → 1");
    note_status(LogStatus::Error, None);
    assert_eq!(get_status_code(), 2, "error wins over warning → 2");
    note_status(LogStatus::Fatal, None);
    assert_eq!(get_status_code(), 3, "fatal wins over error → 3");
  }

  #[test]
  fn status_message_clean_is_no_obvious_problems() {
    initialize_report();
    assert_eq!(get_status_message(), "No obvious problems");
  }

  #[test]
  fn status_message_plural_warnings() {
    initialize_report();
    note_status(LogStatus::Warning, None);
    let m = get_status_message();
    assert_eq!(m, "1 warning", "singular form");

    note_status(LogStatus::Warning, None);
    let m = get_status_message();
    assert_eq!(m, "2 warnings", "plural form");
  }

  #[test]
  fn status_message_multiple_categories_joined() {
    initialize_report();
    note_status(LogStatus::Warning, None);
    note_status(LogStatus::Warning, None);
    note_status(LogStatus::Error, None);
    let m = get_status_message();
    assert!(
      m.contains("2 warnings") && m.contains("1 error") && m.contains("; "),
      "got {m:?}"
    );
  }

  #[test]
  fn suppress_log_output_returns_prior_value() {
    let prior = set_suppress_log_output(true);
    assert!(is_log_output_suppressed());
    let prior2 = set_suppress_log_output(false);
    assert!(prior2, "round-trip prior value");
    assert!(!is_log_output_suppressed());
    // Clean up to original state.
    set_suppress_log_output(prior);
  }

  /// The guard puts the flag back on drop — also when the scope panics (77i r3: a speculative title-page run that
  /// panicked left the thread's later conversions without Info/Warning lines).
  #[test]
  fn suppress_log_output_guard_restores_on_drop_and_unwind() {
    set_suppress_log_output(false);
    {
      let _guard = SuppressLogOutputGuard::new(true);
      assert!(is_log_output_suppressed());
    }
    assert!(!is_log_output_suppressed());
    let unwound = std::panic::catch_unwind(|| {
      let _guard = SuppressLogOutputGuard::new(true);
      panic!("speculative run panicked");
    });
    assert!(unwound.is_err());
    assert!(!is_log_output_suppressed());
    set_suppress_log_output(true);
    reset_suppress_log_output();
    assert!(!is_log_output_suppressed());
  }
}
