use std::{
  cell::{Cell, RefCell},
  fs::File,
  sync::{
    Arc, PoisonError, RwLock,
    atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
  },
};

use log::{Level, LevelFilter, Metadata, Record, SetLoggerError, max_level};

mod layout;
pub use layout::{name_text, note_text, record_line, record_text, stage_text};

// ANSI SGR escape sequences (drop-in replacement for the
// unmaintained `ansi_term` crate; bytes match `ansi_term::Colour::*.paint(...)`).
const ANSI_RESET: &str = "\x1b[0m";
const ANSI_GREEN: &str = "\x1b[32m";
const ANSI_YELLOW: &str = "\x1b[33m";
const ANSI_RED: &str = "\x1b[31m";
const ANSI_WHITE: &str = "\x1b[37m";

fn paint(color: &str, text: &str) -> String { format!("{color}{text}{ANSI_RESET}") }

/// Whether to emit ANSI color escapes on stderr. Colors are a convenience for
/// an interactive terminal ONLY; when stderr is redirected to a file or pipe
/// (the canvas/auto-upgrade path: `cortex_worker ... > log.txt 2>&1`) they are
/// noise that breaks line-anchored error parsing — a naive `grep '^Error:'`
/// matches `\x1b[31mError:` ZERO times and silently reports "0 errors" on a
/// failed paper (the false-negative that masked real Rust-only regressions; see
/// CLAUDE.md "canvas signal integrity"). So: colorize iff stderr is a TTY and
/// `NO_COLOR` is unset. Cached once — stderr's terminal-ness can't change
/// mid-process. Note the captured LOG_BUFFER (`.latexml.log`) is already
/// ANSI-stripped independently; this makes the *redirected stderr* match it.
fn stderr_use_color() -> bool {
  use std::{io::IsTerminal, sync::OnceLock};
  static USE_COLOR: OnceLock<bool> = OnceLock::new();
  *USE_COLOR
    .get_or_init(|| std::io::stderr().is_terminal() && std::env::var_os("NO_COLOR").is_none())
}

/// The STDERR verbosity gate, decoupled from the log-file floor.
///
/// Perl LaTeXML separates the two: the log file (`$LOG`) receives every message
/// while it is open, but STDERR prints only when `$USE_STDERR && $VERBOSITY >= 0`
/// (`Common/Error.pm` `_printline`). `--quiet` lowers THIS (to `Error`: Info and
/// Warnings off the console) without lowering what the log keeps — so `(Loading …)`
/// progress notes and `Info:` records still reach `.latexml.log`, which is what
/// BookML's makefile dependency tracking reads (issue #763). `--verbose` raises it
/// (to `Debug`). Unlike Perl, `Error`/`Fatal` reach STDERR at every verbosity
/// (DG 2026-08-02, OXIDIZED_DESIGN_DIVERGENCES #1158).
///
/// Stored as the `LevelFilter` discriminant (`Off`=0 … `Trace`=5). Process-global
/// like `max_level`: one shared stderr descriptor across `cortex_worker`'s pool.
static STDERR_LEVEL: AtomicUsize = AtomicUsize::new(LevelFilter::Info as usize);

/// Un-featured `Debug` records are admitted (`--verbose`). Without it a `Debug` record passes only when its target
/// is a `--debug` feature: Perl guards its trace `Debug()` calls `if $LaTeXML::DEBUG{feature}` (`Common/Error.pm` L467).
static DEBUG_ALL: AtomicBool = AtomicBool::new(false);

/// Whether un-featured `Debug` records are logged (`--verbose`; see `DEBUG_ALL`).
#[inline]
pub fn debug_all() -> bool { DEBUG_ALL.load(Ordering::Relaxed) }

/// The current STDERR verbosity (`STDERR_LEVEL`): `--quiet` `Error`, the default `Info`, `--verbose` `Debug`.
pub fn stderr_level() -> LevelFilter {
  match STDERR_LEVEL.load(Ordering::Relaxed) {
    0 => LevelFilter::Off,
    1 => LevelFilter::Error,
    2 => LevelFilter::Warn,
    3 => LevelFilter::Info,
    4 => LevelFilter::Debug,
    _ => LevelFilter::Trace,
  }
}

/// Does the current STDERR verbosity admit a record of `level`? `Error`/`Fatal`
/// are handled unconditionally by the caller (the project's deliberate
/// always-emit-errors divergence); this governs the verbosity-gated levels.
pub fn stderr_admits(level: Level) -> bool { level.to_level_filter() <= stderr_level() }

/// Whether STDERR currently shows `Info`-level progress notes — Perl
/// `$VERBOSITY >= 0`. The `Note!`/`NoteSTDERR!` macros gate their STDERR echo on
/// this, decoupled from the log-file floor so `--quiet` silences the console note
/// while the log keeps it (issue #763).
pub fn stderr_shows_info() -> bool { stderr_admits(Level::Info) }

struct LatexmlLogger;
static LOGGER: LatexmlLogger = LatexmlLogger;

thread_static! {
  /// Thread-local log capture buffer. When enabled, log messages are
  /// appended here (without ANSI colors) in addition to stderr.
  static LOG_BUFFER: RefCell<Option<String>> = RefCell::new(None);
}

/// A file that receives a copy of every text appended to a bound [`LOG_BUFFER`], so that a conversion ended by the
/// watchdog, an allocation failure or a signal leaves its log (the CLI and `cortex_worker`'s harness children set it).
/// Process-global because those exits are taken from other threads than the converting one.
static LOG_MIRROR: RwLock<Option<Arc<File>>> = RwLock::new(None);
/// Whether [`LOG_MIRROR`] is set: the lock-free test every logged text takes first.
static LOG_MIRROR_ON: AtomicBool = AtomicBool::new(false);
/// Whether [`LOG_MIRROR`] currently sits at the start of a line (no trailing partial progress note).
static LOG_MIRROR_AT_LINE_START: AtomicBool = AtomicBool::new(true);
/// Bytes written to [`LOG_MIRROR`] since it was last emptied.
static LOG_MIRROR_BYTES: AtomicU64 = AtomicU64::new(0);
/// The size at which the mirror file is emptied and restarted, so it keeps the most recent text
/// of a runaway log within this bound (`0` = unbounded).
static LOG_MIRROR_CAP: AtomicU64 = AtomicU64::new(0);

/// Mirror the captured log into `file`, emptying it whenever it would grow past `cap_bytes` (`0` = unbounded); `None`
/// stops mirroring and releases the file. On Unix `file` must be opened for appending (`O_APPEND`): writes then land at
/// the end after `ftruncate(0)` too, with no `lseek`.
pub fn set_log_mirror(file: Option<Arc<File>>, cap_bytes: u64) {
  let has_file = file.is_some();
  let previous = {
    let mut slot = LOG_MIRROR.write().unwrap_or_else(PoisonError::into_inner);
    LOG_MIRROR_CAP.store(cap_bytes, Ordering::Release);
    LOG_MIRROR_BYTES.store(0, Ordering::Release);
    LOG_MIRROR_AT_LINE_START.store(true, Ordering::Release);
    let prev = std::mem::replace(&mut *slot, file);
    LOG_MIRROR_ON.store(has_file, Ordering::Release);
    prev
  };
  drop(previous);
}

/// Empty the log mirror (a new conversion or streaming rerun begins).
pub fn reset_log_mirror() {
  if !LOG_MIRROR_ON.load(Ordering::Acquire) {
    return;
  }
  let guard = LOG_MIRROR.read().unwrap_or_else(PoisonError::into_inner);
  if !LOG_MIRROR_ON.load(Ordering::Acquire) {
    return;
  }
  if let Some(file) = guard.as_deref() {
    truncate_file(file);
    LOG_MIRROR_BYTES.store(0, Ordering::Release);
    LOG_MIRROR_AT_LINE_START.store(true, Ordering::Release);
  }
}

/// Copy `text` (just appended to a bound log buffer) to the log mirror, if one is set.
fn mirror_log_text(text: &str) {
  if text.is_empty() || !LOG_MIRROR_ON.load(Ordering::Acquire) {
    return;
  }
  let guard = LOG_MIRROR.read().unwrap_or_else(PoisonError::into_inner);
  if !LOG_MIRROR_ON.load(Ordering::Acquire) {
    return;
  }
  let Some(file) = guard.as_deref() else {
    return;
  };
  let len = text.len() as u64;
  let cap = LOG_MIRROR_CAP.load(Ordering::Acquire);
  if cap > 0 && LOG_MIRROR_BYTES.fetch_add(len, Ordering::AcqRel) + len > cap {
    truncate_file(file);
    LOG_MIRROR_BYTES.store(len, Ordering::Release);
  }
  // Mark mid-line *before* writing a partial line so a concurrent breach hook never glues `Fatal:`
  // onto the tail of an in-flight progress note.
  let ends_nl = text.ends_with('\n');
  if !ends_nl {
    LOG_MIRROR_AT_LINE_START.store(false, Ordering::Release);
  }
  write_file(file, text.as_bytes());
  if ends_nl {
    LOG_MIRROR_AT_LINE_START.store(true, Ordering::Release);
  }
}

/// Seal the active log mirror and append `args` (at most 1 KiB) to it, without allocating or hanging on a contested
/// lock: it waits briefly for a mirror write in flight, and later writes and resets do nothing, so that a closing
/// `Fatal:`/`Status:conversion:3` stays the end of the file.
pub fn write_log_mirror_unlocked(args: std::fmt::Arguments) {
  if !LOG_MIRROR_ON.swap(false, Ordering::AcqRel) {
    return;
  }
  let mut write_guard = None;
  for attempt in 0..50 {
    match LOG_MIRROR.try_write() {
      Ok(guard) => {
        write_guard = Some(guard);
        break;
      },
      Err(std::sync::TryLockError::Poisoned(err)) => {
        write_guard = Some(err.into_inner());
        break;
      },
      Err(std::sync::TryLockError::WouldBlock) => {
        if attempt < 4 {
          std::hint::spin_loop();
        } else if attempt < 49 {
          std::thread::sleep(std::time::Duration::from_millis(1));
        }
      },
    }
  }
  let read_guard;
  let file = if let Some(ref guard) = write_guard {
    LOG_MIRROR_ON.store(false, Ordering::Release);
    let Some(file) = guard.as_deref() else {
      return;
    };
    file
  } else {
    read_guard = match LOG_MIRROR.try_read() {
      Ok(guard) => guard,
      Err(std::sync::TryLockError::Poisoned(err)) => err.into_inner(),
      Err(std::sync::TryLockError::WouldBlock) => return,
    };
    let Some(file) = read_guard.as_deref() else {
      return;
    };
    file
  };
  struct StackLine {
    bytes: [u8; 1024],
    len:   usize,
  }
  impl std::fmt::Write for StackLine {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
      let take = text.len().min(self.bytes.len() - self.len);
      self.bytes[self.len..self.len + take].copy_from_slice(&text.as_bytes()[..take]);
      self.len += take;
      Ok(())
    }
  }
  let mut line = StackLine { bytes: [0; 1024], len: 0 };
  if !LOG_MIRROR_AT_LINE_START.load(Ordering::Acquire) {
    line.bytes[0] = b'\n';
    line.len = 1;
  }
  let _ = std::fmt::write(&mut line, args);
  if line.len > 0 && write_file_unlocked(file, &line.bytes[..line.len]) {
    LOG_MIRROR_AT_LINE_START.store(line.bytes[line.len - 1] == b'\n', Ordering::Release);
  }
}

/// Truncate the mirror to 0 bytes; a failure is ignored because the mirror is best-effort and must
/// never disturb the conversion.
#[cfg(unix)]
fn truncate_file(file: &File) { let _ = rustix::fs::ftruncate(file, 0); }
#[cfg(not(unix))]
fn truncate_file(file: &File) {
  use std::io::{Seek, SeekFrom};
  let _guard = NON_UNIX_MIRROR_LOCK
    .lock()
    .unwrap_or_else(PoisonError::into_inner);
  let _ = file.set_len(0);
  let _ = (&*file).seek(SeekFrom::Start(0));
}

#[cfg(not(unix))]
static NON_UNIX_MIRROR_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// `write(2)` until `bytes` are written, retried on EINTR, given up on any other error or a
/// zero-length write.
#[cfg(unix)]
fn write_file(file: &File, mut bytes: &[u8]) {
  while !bytes.is_empty() {
    match rustix::io::write(file, bytes) {
      Err(rustix::io::Errno::INTR) => continue,
      Ok(0) | Err(_) => return,
      Ok(n) => bytes = &bytes[n..],
    }
  }
}
#[cfg(not(unix))]
fn write_file(file: &File, bytes: &[u8]) {
  use std::io::{Seek, SeekFrom, Write};
  let _guard = NON_UNIX_MIRROR_LOCK
    .lock()
    .unwrap_or_else(PoisonError::into_inner);
  let _ = (&*file).seek(SeekFrom::End(0));
  let _ = (&*file).write_all(bytes);
}

#[cfg(unix)]
fn write_file_unlocked(file: &File, bytes: &[u8]) -> bool {
  write_file(file, bytes);
  true
}
#[cfg(not(unix))]
fn write_file_unlocked(file: &File, bytes: &[u8]) -> bool {
  use std::io::{Seek, SeekFrom, Write};
  // Brief bounded spin-wait so a concurrent in-flight `write_file` on Windows does not drop the
  // breach tail right before `exit_now` (nothing under `NON_UNIX_MIRROR_LOCK` allocates).
  for attempt in 0..20 {
    if let Ok(_guard) = NON_UNIX_MIRROR_LOCK.try_lock() {
      let _ = (&*file).seek(SeekFrom::End(0));
      return (&*file).write_all(bytes).is_ok();
    }
    if attempt < 19 {
      std::thread::sleep(std::time::Duration::from_millis(1));
    }
  }
  false
}

/// Does stderr currently sit at the start of a line?
///
/// A diagnostic record must begin on a fresh line so CorTeX's line-anchored
/// parser (`^Error:`/`^Warning:`/`^Info:`) matches and the record never glues
/// onto an in-flight progress note like `(Loading "foo.sty"… )`, which is
/// written WITHOUT a trailing newline. That guarantee used to be bought with an
/// unconditional leading `\n` on every record — which emits a BLANK line
/// whenever stderr was already at line start, i.e. almost always.
///
/// Measured on the 131 MB witness: **1,440,571 of 3,142,509 captured stderr
/// lines (45.8%) were blank**, matching the record count almost exactly. The
/// `LOG_BUFFER` path never had this bug — it tests `ends_with('\n')` — so the
/// on-disk `.latexml.log` and the captured stderr disagreed on line count.
///
/// Tracking line-start state reproduces the guarantee at half the bytes.
///
/// **Process-global, not per-thread, and mutated under the stderr lock.**
/// stderr is one shared descriptor: `cortex_worker --pool-size N` runs N
/// conversion threads in one process, and `logger::capture` exists precisely to
/// run conversions on worker threads. A per-thread flag would let thread A skip
/// its leading newline believing the cursor is at line start while thread B had
/// left it mid-line — gluing a record onto B's output, where CorTeX's
/// `^Error:`/`^Warning:` anchor then misses it entirely. That is a silent
/// error-count loss, the exact failure this project's signal-integrity rule
/// forbids (false negatives hide regressions). The unconditional leading `\n`
/// was robust to that by construction, so the replacement has to be too:
/// check-write-set happens as one critical section holding the stderr lock.
static STDERR_AT_LINE_START: AtomicBool = AtomicBool::new(true);

/// Whether stderr sits at the start of a line (`STDERR_AT_LINE_START`): read without the stderr lock by
/// [`crate::watchdog::write_stderr_unlocked`], which must not wait on a stuck thread.
pub fn stderr_at_line_start() -> bool { STDERR_AT_LINE_START.load(Ordering::Acquire) }

/// Records where a write that bypassed the logger (`watchdog::write_stderr_unlocked`) left stderr's cursor.
pub fn set_stderr_at_line_start(at_line_start: bool) {
  STDERR_AT_LINE_START.store(at_line_start, Ordering::Release);
}

/// Perl `print STDERR _freshline(\*STDERR), $text`: a direct STDERR write at any verbosity, on a fresh line. One write
/// under the (reentrant) stderr lock, so a capture buffer shared by a test's threads never splits a line.
pub fn stderr_fresh_line(text: &str) {
  // (parked here once another thread has claimed the exit: that one's line is the process's last)
  let _printing = crate::watchdog::printing();
  let _stderr = std::io::stderr().lock();
  let lead = if STDERR_AT_LINE_START.load(Ordering::Acquire) {
    ""
  } else {
    "\n"
  };
  stderr_echo(&format!("{lead}{text}"));
  STDERR_AT_LINE_START.store(text.ends_with('\n'), Ordering::Release);
}

/// A note's line on stderr, laid out by [`note_text`]; the caller asks the verbosity ([`stderr_shows_info`]).
pub fn note_to_stderr(note: &str) { stderr_fresh_line(&format!("{}\n", note_text(note))); }

/// Start capturing log output into the buffer (Perl: bind_log).
pub fn bind_log() { *LOG_BUFFER.borrow_mut() = Some(String::new()); }

/// Flush and return the captured log output, stopping capture (Perl: flush_log).
pub fn flush_log() -> String { LOG_BUFFER.borrow_mut().take().unwrap_or_default() }

/// The log captured so far, unflushed, for a panic hook: `None` when no log is bound or the panic holds the buffer.
pub fn try_with_log_text<R>(f: impl FnOnce(&str) -> R) -> Option<R> {
  LOG_BUFFER.try_borrow().ok()?.as_deref().map(f)
}

/// Append a progress note to the captured log (`.latexml.log`) only — the LOG
/// half of Perl `Note`/`NoteLog` (`Common/Error.pm`: `print $LOG _freshline($LOG),
/// strip_ansi($message), "\n" if $LOG`). The note, laid out by [`note_text`], lands
/// on its own fresh line with a single trailing newline, so CorTeX's line-anchored
/// parser and the `.latexml.log` stay clean (mirrors the diagnostic-record
/// freshline path below). No-op when no buffer is bound or output is suppressed —
/// unlike a `log::info!` record it is NOT gated on the stderr verbosity, because
/// the log is the verbose record (Perl writes it regardless of `$VERBOSITY`).
pub fn note_to_log(msg: &str) {
  if crate::common::error::is_log_output_suppressed() {
    return;
  }
  crate::common::error::print_deferred_notes();
  if let Ok(mut buf) = LOG_BUFFER.try_borrow_mut()
    && let Some(ref mut log) = *buf
  {
    let start = log.len();
    if !log.is_empty() && !log.ends_with('\n') {
      log.push('\n');
    }
    log.push_str(&note_text(msg));
    if !log.ends_with('\n') {
      log.push('\n');
    }
    mirror_log_text(&log[start..]);
  }
}

/// Diagnostics captured from a worker thread by [`capture`], for the main thread
/// to fold back in via [`replay_captured`]. Carries both the already-formatted
/// log text AND the `REPORT` count deltas — `LOG_BUFFER` and `REPORT` are BOTH
/// per-thread, so forwarding only the text would still leave
/// `status_code` blind to a worker's failures.
pub struct CapturedDiagnostics {
  pub log:    String,
  pub counts: crate::common::error::ReportCounts,
}

/// Run `f` on the CURRENT (worker) thread with diagnostic capture. Binds a fresh
/// thread-local log buffer for the duration so any `Error!`/`Warn!`/`Info!` `f`
/// emits (directly or deep inside a conversion helper) is recorded instead of
/// lost, and snapshots the worker's `REPORT` counters afterward. The returned
/// [`CapturedDiagnostics`] is replayed on the main thread by [`replay_captured`]
/// after the worker is joined, so the messages reach the bound `cortex.log` and
/// the failures register in `status_code`.
///
/// Assumes the worker thread has no pre-bound buffer (the spawned post-processing
/// pool threads start clean); it does not save/restore a prior binding.
///
/// INVARIANTS (unenforced by types; guard the fleet's canonical signal):
/// - one `capture` per thread lifetime — `bind_log()` CLOBBERS any pre-bound
///   buffer, and `snapshot_report_counts` does not reset, so reusing capture
///   on a pooled thread would drop earlier text and double-merge counts;
/// - callers must `replay_captured` the result on the MAIN thread exactly
///   once (a panicking worker never returns, losing its pre-panic capture —
///   the real-time stderr echo retains it, and the caller's worker_panicked
///   Error keeps status from reading clean).
pub fn capture<R>(f: impl FnOnce() -> R) -> (R, CapturedDiagnostics) {
  debug_assert!(
    LOG_BUFFER
      .try_borrow()
      .map(|b| b.is_none())
      .unwrap_or(false),
    "logger::capture on a thread with a pre-bound buffer — pooled-thread reuse?"
  );
  bind_log();
  let result = f();
  let log = flush_log();
  let counts = crate::common::error::snapshot_report_counts();
  (result, CapturedDiagnostics { log, counts })
}

/// Fold worker-thread diagnostics (from [`capture`]) into the main thread: append
/// the captured log text to the bound `LOG_BUFFER` and merge the count deltas
/// into the main `REPORT`. Call on the MAIN thread, in a deterministic order
/// (e.g. worker/job order), after the workers join. The worker already echoed
/// each line to the shared stderr fd in real time, so this does NOT re-print to
/// stderr — it only repairs the captured log + status tally.
pub fn replay_captured(d: CapturedDiagnostics) {
  debug_assert!(
    LOG_BUFFER.try_borrow().is_ok(),
    "replay_captured: LOG_BUFFER contended — captured text would be dropped"
  );
  // Not mirrored: a worker thread's own buffer already mirrored this text as it was written
  // (a render worker *process*'s replayed log, `render_workers.rs`, is not in the mirror).
  append_logged_text(&d.log);
  crate::common::error::merge_report_counts(d.counts);
}

/// Append to the bound log text already logged once (a worker's captured log, a session's log), on a fresh line;
/// not re-mirrored, as the mirror took it when it was first written.
pub fn append_logged_text(text: &str) {
  if !text.is_empty()
    && let Ok(mut buf) = LOG_BUFFER.try_borrow_mut()
    && let Some(ref mut log) = *buf
  {
    if !log.is_empty() && !log.ends_with('\n') {
      log.push('\n');
    }
    log.push_str(text);
  }
}

/// Strip ANSI escape sequences from a string for log file output.
fn strip_ansi(s: &str) -> String {
  // Match ESC[ ... m sequences
  let mut result = String::with_capacity(s.len());
  let mut in_escape = false;
  for c in s.chars() {
    if in_escape {
      if c == 'm' {
        in_escape = false;
      }
    } else if c == '\x1b' {
      in_escape = true;
    } else {
      result.push(c);
    }
  }
  result
}

/// Append a progress note to the capture buffer as INLINE flowing text — the
/// faithful Perl LaTeXML / tex.web terminal-progress format. `note_begin`
/// carries a leading '\n' so each stage opens on a fresh line; `note_end`
/// (` )`) and `note_progress` (`[1][2]…`, `N formulae …`) append inline so a
/// load's closing paren and the page markers stay on the SAME line as their
/// opener, and nested closes chain (`… 0.00 sec) 0.05 sec)`). A leading '\n'
/// is collapsed against an existing trailing '\n' (or buffer start) so we never
/// emit a blank line. Replaces the old unconditional `push('\n')` per note,
/// which put every `)` on its own line and doubled newlines into blank lines
/// (the reported `.latexml.log` noise on corpora.latexml.rs).
fn append_note(buf: &mut String, note: &str) {
  if note.starts_with('\n') && (buf.is_empty() || buf.ends_with('\n')) {
    buf.push_str(&note[1..]);
  } else {
    buf.push_str(note);
  }
}

/// prints a single line to STDERR. Through `eprintln!`, as `stderr_echo`, so a test harness's
/// output capture receives it.
#[macro_export]
macro_rules! println_stderr(
    ($($arg:tt)*) => ({
      ::std::eprintln!($($arg)*);
    })
);

/// prints a to STDERR without a line break, through `eprint!` like `println_stderr!`.
#[macro_export]
macro_rules! print_stderr(
    ($($arg:tt)*) => ({
      ::std::eprint!($($arg)*);
    })
);

/// The console echo of a log line: `eprint!`, the standard library's capture-aware stderr path.
/// Under libtest (`cargo test`) a test thread's `eprint!` output is captured with the test and
/// shown only when it fails; a direct `std::io::stderr()` write bypasses that capture, so every
/// passing test's `Info:`/`Warning:`/`Error:` lines interleaved on the terminal. Threads spawned
/// by a test (the conversion helpers' big-stack threads) inherit its capture. Outside a test
/// harness this is the plain stderr write it replaced, apart from `eprint!`'s panic on a failed
/// write (a closed pipe), which `println_stderr!` already had.
fn stderr_echo(text: &str) {
  ::std::eprint!("{text}");
}

impl log::Log for LatexmlLogger {
  fn enabled(&self, metadata: &Metadata) -> bool {
    metadata.level() <= max_level()
      && (metadata.level() <= Level::Info
        || debug_all()
        || crate::common::error::debug_enabled(metadata.target()))
  }

  fn log(&self, record: &Record) {
    if self.enabled(record.metadata()) {
      crate::watchdog::park_before_printing();
      let record_target = record.target();
      let details = record.args().to_string();
      if record_target == "note" {
        let note = details;
        // (a line inside a binding load not yet announced comes after its `(Loading …`, #945)
        crate::common::error::print_deferred_notes();
        // A note (e.g. `(Loading foo.sty… )`) is a live progress indicator — but when a capture
        // buffer is active it must ALSO land there so it reaches the flushed `cortex.log` and
        // CorTeX's `loaded_file` parser, which anchors on `^(Loading …`. `append_note` keeps it
        // INLINE (Perl-faithful: `(Loading X… )` on one line, `[1][2]…` chained) while preserving
        // the `^(Loading` anchor — every `note_begin` carries a leading '\n', so each load still
        // opens at line start. The following `Info:/Warning:` record re-asserts its own line break
        // (see the diagnostic-record path below), so the note can't glue onto its anchor.
        if let Ok(mut buf) = LOG_BUFFER.try_borrow_mut()
          && let Some(ref mut log) = *buf
        {
          let start = log.len();
          append_note(log, &note);
          mirror_log_text(&log[start..]);
        }
        // The LOG append above is the log-file record (Perl `$LOG` write, always).
        // The STDERR echo is the live console indicator and is gated on the
        // decoupled verbosity: `--quiet` silences the note here while the log
        // still keeps it (issue #763; Perl `ProgressSpinup` gates STDERR on
        // `$VERBOSITY >= 0`). Write and publish the cursor state under ONE stderr
        // lock, so a concurrent diagnostic record cannot observe a stale flag.
        if stderr_admits(record.level()) {
          let _printing = crate::watchdog::printing();
          let _stderr = std::io::stderr().lock();
          stderr_echo(&note);
          // A note carries no trailing newline of its own unless its text ends
          // in one (`note_begin` opens with a leading '\n'), so record where it
          // left the cursor for the next diagnostic record.
          STDERR_AT_LINE_START.store(note.ends_with('\n'), Ordering::Release);
        }
        return;
      }
      let category_object = &*name_text(record_target);
      // Following the reporting syntax at: https://math.nist.gov/~BMiller/LaTeXML/manual/errorcodes/
      // The severity word is the FULL Perl LaTeXML token (Info/Warning/Error/Fatal) — consumers
      // (CorTeX's log parser, the --server LSP) key on it, so it must match Perl exactly. In
      // particular WARN must serialize as `Warning` (not the abbreviated `Warn`): CorTeX maps an
      // unrecognized severity to Info, so `Warn:` silently misfiled every warning (see
      // LaTeXML/lib/LaTeXML/Common/Error.pm: `"Warning:" . $category . …`).
      let severity = if category_object.starts_with("Fatal:") {
        ""
      } else {
        match record.level() {
          Level::Info => "Info",
          Level::Warn => "Warning",
          Level::Error => "Error",
          Level::Debug => "Debug",
          Level::Trace => "Trace",
        }
      };

      // Tally every printed diagnostic record that was NOT emitted by a
      // counting macro (those count at raise time, even under output
      // suppression — the MAX_ERRORS cap depends on that). This is the
      // lossless half of the tally contract: any `Warning:`/`Error:` line
      // this backend prints from a raw `log::warn!`/`log::error!` call now
      // registers in `REPORT`, so the final "Conversion complete: N
      // warnings" agrees with what a reader greps from the log. Witness:
      // the 131 MB witness logged 12,105 `Warning:` lines (12,103 of them
      // the math parser's raw `log_math_warn!`) and reported "2 warnings".
      {
        use crate::common::error::{LogStatus, note_status_from_logger};
        let status = if category_object.starts_with("Fatal:") {
          Some(LogStatus::Fatal)
        } else {
          match record.level() {
            Level::Warn => Some(LogStatus::Warning),
            Level::Error => Some(LogStatus::Error),
            Level::Info => Some(LogStatus::Info),
            Level::Debug => Some(LogStatus::Debug),
            // No Trace counter exists; Trace records stay uncounted.
            Level::Trace => None,
          }
        };
        if let Some(status) = status {
          note_status_from_logger(status);
        }
      }
      let message = if severity.is_empty() {
        s!("{} ", category_object)
      } else {
        s!("{}:{} ", severity, category_object)
      };
      let painted_message = match record.level() {
        Level::Info => message,
        Level::Warn => paint(ANSI_YELLOW, &message),
        Level::Error => paint(ANSI_RED, &message),
        Level::Debug => paint(ANSI_GREEN, &message),
        _ => paint(ANSI_WHITE, &message),
      } + &record_text(&details);

      if !hold_record(record.level(), &painted_message) {
        write_record(record.level(), painted_message);
      }
    }
  }

  fn flush(&self) {}
}

/// Write one formatted diagnostic record: the log-file buffer (always) and the
/// STDERR echo (gated). The tail of [`LatexmlLogger::log`], shared with
/// [`DiagnosticsHold::commit`], which writes records it held back.
fn write_record(level: Level, painted_message: String) {
  crate::watchdog::park_before_printing();
  crate::common::error::print_deferred_notes();
  // Capture to log buffer if active (strip ANSI for clean log text).
  // A diagnostic record (Info/Warning/Error/Fatal) must start on a fresh
  // line so CorTeX's line-anchored parser (^Error:/^Warning:/^Info:)
  // matches and the record never glues onto an in-flight progress note
  // (notes no longer force a trailing newline — see append_note).
  if let Ok(mut buf) = LOG_BUFFER.try_borrow_mut()
    && let Some(ref mut log) = *buf
  {
    let start = log.len();
    if !log.is_empty() && !log.ends_with('\n') {
      log.push('\n');
    }
    log.push_str(&strip_ansi(&painted_message));
    // Exactly one trailing newline — a multi-detail message (e.g.
    // `Info:…loaded …\n\tat …\n\tIn …`) already ends with '\n', so an
    // unconditional push would double it into a blank line before the next
    // `(Loading …` note.
    if !log.ends_with('\n') {
      log.push('\n');
    }
    mirror_log_text(&log[start..]);
  }

  // Use `\n` (not `\r`) to guarantee each log line starts on a fresh
  // line in both TTY and file output. The previous `\r` prefix made
  // log lines visually overlay any in-flight progress indicator like
  // `(Loading "foo.sty" definitions... )` — convenient in a terminal
  // but produced `(...)<CR>Error:...` byte sequences in log files,
  // breaking line-anchored counts in canvas harnesses
  // (`grep -cE '^...Error:'` silently returned 0 even when errors
  // were present). Trade-off: progress indicators in a TTY no longer
  // get overwritten, but they were not really self-erasing anyway
  // (they always emitted ` )` to close their parens), so the visual
  // change is small.
  // Colorize for an interactive terminal only; when stderr is redirected
  // to a file/pipe, emit the ANSI-stripped text so on-disk logs stay
  // grep-clean (matches the captured `.latexml.log` buffer above).
  // Break onto a fresh line ONLY when a note left the cursor mid-line —
  // an unconditional leading '\n' was 45.8% of the witness's log (see
  // STDERR_AT_LINE_START). One critical section: read the flag, write, and
  // republish it while holding the stderr lock, so the "record starts at
  // line start" guarantee survives concurrent loggers.
  //
  // The LOG_BUFFER append above is the log-file record (Perl `$LOG`, always,
  // subject only to the Info floor). The STDERR echo is gated on the decoupled
  // console verbosity so `--quiet` reduces the console without touching the log
  // (issue #763) — EXCEPT `Error`/`Fatal`, which always reach STDERR (the
  // project's deliberate always-emit-errors divergence, since cortex aggregates
  // success rates from `Error:`/`Fatal:` lines; Perl prints nothing below
  // `$VERBOSITY` 0, `_printline`; OXIDIZED_DESIGN_DIVERGENCES #1158). `Error` is
  // the lowest `Level` value and Fatal records are emitted at `Level::Error`, so
  // `<= Error` captures both.
  // A `Debug` record that got here is wanted (`--verbose` or its feature); it prints at Perl's `$VERBOSITY >= 0`.
  let to_stderr = level <= Level::Error || stderr_admits(level.min(Level::Info));
  if to_stderr {
    let text = if stderr_use_color() {
      painted_message
    } else {
      strip_ansi(&painted_message)
    };
    stderr_fresh_line(&format!("{text}\n"));
  }
}

thread_static! {
  /// Diagnostic records held back by an active [`DiagnosticsHold`], in order.
  static HELD: RefCell<Option<Vec<(Level, String)>>> = RefCell::new(None);
}

/// Hold a formatted record when a [`DiagnosticsHold`] is active on this
/// thread; `false` means "write it now".
fn hold_record(level: Level, painted_message: &str) -> bool {
  match HELD.try_borrow_mut() {
    Ok(mut held) => match held.as_mut() {
      Some(records) => {
        records.push((level, painted_message.to_string()));
        true
      },
      None => false,
    },
    // Never lose a record to a contended cell: write it.
    Err(_) => false,
  }
}

/// A speculative scope's diagnostics, held until the caller decides whether
/// the scope's RESULT is kept. For work the engine runs on its own initiative
/// in a state the document never produces — the `\maketitle` deposit replays
/// a class's dropped title body with the title fields emptied — so that its
/// diagnostics are the document's exactly when its output is:
///
/// * [`commit`](Self::commit) writes the held records, in order, as if never
///   held (the counts were taken at raise time and stand);
/// * [`discard`](Self::discard) drops them AND restores the report counts —
///   and the runaway guards beside them — to the snapshot, so the log and the
///   status agree that nothing was raised (the whole-diagnostic rule of
///   `set_ignore_diagnostics`). Only diagnostics are rolled back, the
///   tally of undefined names too, so the document's own later use of an
///   undefined command raises its Error. The scope's other side effects (a
///   global assignment it made) stay.
///
/// Holds nest (a commit writes into the enclosing hold). Dropping an
/// unresolved hold commits it, so a panic or an early return cannot lose a
/// diagnostic. Progress notes (`(Loading …)`) are never held.
#[must_use = "resolve the hold with commit() or discard()"]
pub struct DiagnosticsHold {
  outer:       Option<Vec<(Level, String)>>,
  // (the scope runs without the enclosing stashed Fatal, `stomach::stash_fatal`, and drops its own with a discard)
  outer_stash: Option<crate::common::error::Error>,
  snapshot:    crate::common::error::DiagnosticGates,
  resolved:    bool,
}

impl DiagnosticsHold {
  /// Start holding this thread's diagnostic records.
  pub fn begin() -> Self {
    let snapshot = crate::common::error::save_diagnostic_gates();
    let outer = HELD.borrow_mut().replace(Vec::new());
    DiagnosticsHold {
      outer,
      outer_stash: crate::stomach::set_aside_stashed_fatal(),
      snapshot,
      resolved: false,
    }
  }

  /// Errors (a Fatal counts as one) raised since [`begin`](Self::begin), those dropped after a Fatal too.
  pub fn errors_raised(&self) -> usize {
    let now = crate::common::error::REPORT.borrow();
    let then = &self.snapshot.report;
    let muted = crate::common::error::muted_errors().saturating_sub(self.snapshot.muted_errors);
    now.error.saturating_sub(then.error) + usize::from(now.fatal && !then.fatal) + muted
  }

  /// Whether a Fatal was raised since [`begin`](Self::begin): counted (the report's flag set) or held as a record — what
  /// [`defer`](Self::defer) never sets aside, and a caller taking back its work must not [`discard`](Self::discard).
  pub fn fatal_raised(&self) -> bool {
    let fatal_now = {
      let now = crate::common::error::REPORT.borrow();
      now.fatal && !self.snapshot.report.fatal
    };
    fatal_now
      || HELD.borrow().as_ref().is_some_and(|records| {
        records
          .iter()
          .any(|(_, m)| strip_ansi(m).starts_with("Fatal:"))
      })
  }

  /// Warnings raised since [`begin`](Self::begin) (a suppressed one counted too).
  pub fn warnings_raised(&self) -> usize {
    let now = crate::common::error::REPORT.borrow();
    now.warning.saturating_sub(self.snapshot.report.warning)
  }

  /// The errors held since [`begin`](Self::begin), in order: each record's first line, without its colors.
  pub fn held_errors(&self) -> Vec<String> {
    HELD.borrow().as_ref().map_or_else(Vec::new, |records| {
      records
        .iter()
        .map(|(_, message)| strip_ansi(message))
        .filter(|message| message.starts_with("Error:"))
        .map(|message| message.lines().next().unwrap_or("").to_string())
        .collect()
    })
  }

  fn take_held(&mut self) -> Vec<(Level, String)> {
    self.resolved = true;
    let mut held = HELD.borrow_mut();
    let records = held.take().unwrap_or_default();
    *held = self.outer.take();
    records
  }

  /// The scope raised no diagnostic since [`begin`](Self::begin): nothing held, nothing counted (a suppressed
  /// Warning is counted without a record), no Error dropped after a Fatal.
  pub fn is_empty(&self) -> bool {
    let report = crate::common::error::REPORT.borrow();
    let then = &self.snapshot.report;
    HELD.borrow().as_ref().is_none_or(Vec::is_empty)
      && (
        report.debug,
        report.info,
        report.warning,
        report.error,
        report.fatal,
      ) == (then.debug, then.info, then.warning, then.error, then.fatal)
      && crate::common::error::muted_errors() == self.snapshot.muted_errors
  }

  /// The scope raised nothing but Debug messages (counted, never written): [`is_empty`](Self::is_empty) but for those.
  /// A held tag whose typesetting only traced itself holds nothing to defer (latexml_engine tags_refnums.rs
  /// `\lx@tag@intags@held`).
  /// (An Error dropped after a Fatal is not counted here, unlike [`is_empty`](Self::is_empty): it left nothing to
  /// defer.)
  pub fn is_empty_but_debug(&self) -> bool {
    let report = crate::common::error::REPORT.borrow();
    let then = &self.snapshot.report;
    HELD.borrow().as_ref().is_none_or(Vec::is_empty)
      && (report.info, report.warning, report.error, report.fatal)
        == (then.info, then.warning, then.error, then.fatal)
  }

  /// Keep the scope's diagnostics: write the held records.
  pub fn commit(mut self) { self.commit_records(); }

  /// Keep the scope's diagnostics, each Error as a Warning, for work on data no build of the document reads (a `.bib`
  /// field that does not nest, `stomach::digest_bib_field`). A Fatal stays Fatal.
  pub fn commit_errors_as_warnings(mut self) {
    if !self.fatal_raised()
      && let Some(records) = HELD.borrow_mut().as_mut()
    {
      let errors = records
        .iter_mut()
        .filter(|(level, _)| *level == Level::Error);
      let mut count = 0;
      for (level, message) in errors {
        *level = Level::Warn;
        *message = message
          .replacen("Error:", "Warning:", 1)
          .replacen(ANSI_RED, ANSI_YELLOW, 1);
        count += 1;
      }
      let mut report = crate::common::error::REPORT.borrow_mut();
      report.error = report.error.saturating_sub(count);
      report.warning += count;
    }
    self.commit_records();
  }

  /// Set the scope's diagnostics aside until their use ([`DeferredDiagnostics`]): records and counts are taken back as
  /// [`discard`](Self::discard) takes them — a later use of an undefined command raises its own error
  /// — and kept to be replayed ([`replay_shown_deferred`]). A Fatal is never deferred: it is committed (`None`).
  pub fn defer(mut self) -> Option<DeferredDiagnostics> {
    let (counts, missing, undefined) = {
      let now = crate::common::error::REPORT.borrow();
      let then = &self.snapshot.report;
      let held_fatal = HELD.borrow().as_ref().is_some_and(|records| {
        records
          .iter()
          .any(|(_, m)| strip_ansi(m).starts_with("Fatal:"))
      });
      if (now.fatal && !then.fatal) || held_fatal {
        drop(now);
        self.commit_records();
        return None;
      }
      // The undefined names the scope's errors recorded (not every `Error:undefined:` does: `\csname` and keyval
      // errors count no name), for replay to record exactly those.
      let undefined: Vec<(String, usize)> = now
        .undefined
        .0
        .iter()
        .filter_map(|(key, &n)| {
          let added = n.saturating_sub(then.undefined.get_sym(*key).copied().unwrap_or(0));
          (added > 0).then(|| (crate::common::arena::to_string(*key), added))
        })
        .collect();
      let missing: Vec<_> = now
        .missing
        .0
        .iter()
        .filter_map(|(key, &n)| {
          let added = n.saturating_sub(then.missing.get_sym(*key).copied().unwrap_or(0));
          (added > 0).then_some((*key, added))
        })
        .collect();
      // Errors (and the undefined names they report) are counted per replayed record; the rest by count, as a
      // suppressed Warning or Info leaves no record.
      let counts = crate::common::error::ReportCounts {
        debug:   now.debug.saturating_sub(then.debug),
        info:    now.info.saturating_sub(then.info),
        warning: now.warning.saturating_sub(then.warning),
        error:   0,
        fatal:   false,
      };
      (counts, missing, undefined)
    };
    let records = self.take_held();
    crate::stomach::restore_stashed_fatal(self.outer_stash.take(), false);
    crate::common::error::restore_diagnostic_gates(self.snapshot.clone());
    Some(DeferredDiagnostics {
      records,
      counts,
      missing,
      undefined,
    })
  }

  fn commit_records(&mut self) {
    crate::stomach::restore_stashed_fatal(self.outer_stash.take(), true);
    for (level, message) in self.take_held() {
      if !hold_record(level, &message) {
        write_record(level, message);
      }
    }
  }

  /// Drop the scope's diagnostics, records and counts alike — with the
  /// runaway gates beside the counts ([`DiagnosticGates`]). Returns how many
  /// records were dropped.
  ///
  /// [`DiagnosticGates`]: crate::common::error::DiagnosticGates
  pub fn discard(mut self) -> usize {
    let dropped = self.take_held().len();
    crate::stomach::restore_stashed_fatal(self.outer_stash.take(), false);
    crate::common::error::restore_diagnostic_gates(self.snapshot.clone());
    dropped
  }
}

impl Drop for DiagnosticsHold {
  fn drop(&mut self) {
    if !self.resolved {
      self.commit_records();
    }
  }
}

/// Diagnostics a [`DiagnosticsHold`] set aside ([`DiagnosticsHold::defer`]) for work done ahead of its use: written and
/// counted only when replayed. An `\autoref` name is built at its target but typeset — and its errors
/// raised, in TeX — only where an `\autoref` prints it (ruling 7e; [`replay_shown_deferred`]; witness
/// biblatex-gost-examples, hyperref's Russian `\cyr…` names under TU).
pub struct DeferredDiagnostics {
  records:   Vec<(Level, String)>,
  counts:    crate::common::error::ReportCounts,
  missing:   Vec<(crate::common::arena::SymStr, usize)>,
  undefined: Vec<(String, usize)>,
}

impl DeferredDiagnostics {
  /// Write them all here, counted as raised now.
  pub fn write(self) { self.replay(&mut rustc_hash::FxHashSet::default()) }

  /// Write the records as if raised now, through the accounting of a live diagnostic: an Error is dropped once the
  /// error cap or a resource Fatal has latched, counted, and checked against the cap (after any Fatal only counted:
  /// `note_error_cap` returns early on the mute); an undefined command is
  /// reported once per document (`undefined` names already replayed). The
  /// records keep the target's location.
  fn replay(mut self, undefined_seen: &mut rustc_hash::FxHashSet<String>) {
    use crate::common::error::{
      LogStatus, note_error_cap, note_status, resource_fatal_latched, too_many_errors_latched,
    };
    for (level, message) in self.records {
      let plain = strip_ansi(&message);
      let key = plain.split_whitespace().next().unwrap_or("");
      let mut parts = key.splitn(3, ':');
      let (_, category, object) = (
        parts.next(),
        parts.next().unwrap_or(""),
        parts.next().unwrap_or(""),
      );
      if level == Level::Error {
        // Not the after-Fatal mute: a held record was raised before any Fatal (one after it never reaches a hold,
        // `error::emit_record`; a Fatal in the hold commits it, `defer`), and the replay comes after the build.
        if too_many_errors_latched() || resource_fatal_latched() {
          continue;
        }
        if category == "undefined" && !undefined_seen.insert(object.to_string()) {
          continue;
        }
      }
      if !hold_record(level, &message) {
        write_record(level, message);
      }
      if level == Level::Error {
        note_status(LogStatus::Error, None);
        // As the live raise recorded it: only a name the scope's errors put on the undefined list.
        if category == "undefined"
          && let Some((name, n)) = self
            .undefined
            .iter_mut()
            .find(|(name, n)| name_text(name) == object && *n > 0)
        {
          *n -= 1;
          note_status(LogStatus::Undefined, Some(name));
        }
        note_error_cap(&format!("{category}:{object}"));
      }
    }
    crate::common::error::merge_report_counts(self.counts);
    let mut report = crate::common::error::REPORT.borrow_mut();
    for (key, n) in self.missing {
      *report.missing.0.entry(key).or_default() += n;
    }
  }
}

thread_static! {
  /// The job's deferred diagnostics by id, until replayed or dropped.
  static DEFERRED: RefCell<Vec<Option<DeferredDiagnostics>>> = RefCell::new(Vec::new());
}
/// Label → (role of the held tag, deferred id) its target answers for.
type HeldByLabel = rustc_hash::FxHashMap<String, Vec<(String, usize)>>;
thread_static! {
  /// The deferred diagnostics each label's target answers for.
  static DEFERRED_AT_LABEL: RefCell<Option<HeldByLabel>> = RefCell::new(None);
}
thread_static! {
  /// Every reference to a label, with the `show` that prints its target's tags.
  static LABEL_USES: RefCell<Vec<(String, String)>> = RefCell::new(Vec::new());
}

/// Keep deferred diagnostics; their id.
pub fn keep_deferred(deferred: DeferredDiagnostics) -> usize {
  let mut kept = DEFERRED.borrow_mut();
  kept.push(Some(deferred));
  kept.len() - 1
}

/// Whether any deferred diagnostics are kept: a held tag may wait in the document (sect11.rs `settle_held_tags`).
pub fn deferred_kept() -> bool { !DEFERRED.borrow().is_empty() }

/// The target of `label` answers for deferred diagnostics `id`, raised by its (or its ancestor's) tag of `role`.
pub fn defer_to_label(label: &str, role: &str, id: usize) {
  DEFERRED_AT_LABEL
    .borrow_mut()
    .get_or_insert_with(Default::default)
    .entry(label.to_string())
    .or_default()
    .push((role.to_string(), id));
}

/// A reference to `label` prints its target's tags as `show` names them.
pub fn note_label_use(label: &str, show: &str) {
  LABEL_USES
    .borrow_mut()
    .push((label.to_string(), show.to_string()));
}

/// Replay the deferred diagnostics of every tag a reference prints — a held tag of role R answering for a label,
/// referenced with a `show` naming R (a word of it: CrossRef's show words, `autoref`, `typerefnum`…; a looser split
/// than CrossRef's, so it can only replay more) — once each; the rest are dropped unraised, as TeX never typesets them.
/// Run once the document is built (forward references included); empties the job's registries.
pub fn replay_shown_deferred() {
  let uses = std::mem::take(&mut *LABEL_USES.borrow_mut());
  let at_label = DEFERRED_AT_LABEL.borrow_mut().take().unwrap_or_default();
  let mut deferred = std::mem::take(&mut *DEFERRED.borrow_mut());
  // A command the document already reported undefined (a later live use)
  // is not reported again: once per document.
  let mut undefined_seen: rustc_hash::FxHashSet<String> = crate::common::error::REPORT
    .borrow()
    .undefined
    .0
    .keys()
    .map(|key| crate::common::arena::to_string(*key))
    .collect();
  for (label, show) in &uses {
    let Some(held) = at_label.get(label) else {
      continue;
    };
    for (role, id) in held {
      let shown = show
        .split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| word.eq_ignore_ascii_case(role));
      if shown && let Some(diagnostics) = deferred.get_mut(*id).and_then(Option::take) {
        diagnostics.replay(&mut undefined_seen);
      }
    }
  }
}

/// Free the log capture buffer, the held records and the deferred diagnostics, for a thread about to exit
/// (`crate::shrink_thread_engine`): they are leaked per-thread statics.
pub(crate) fn shrink() {
  LOG_BUFFER.borrow_mut().take();
  HELD.borrow_mut().take();
  *DEFERRED.borrow_mut() = Vec::new();
  DEFERRED_AT_LABEL.borrow_mut().take();
  *LABEL_USES.borrow_mut() = Vec::new();
}

/// Forget the job's deferred diagnostics (each conversion's `initialize_report`), the empty held tags it was waiting
/// on too: a persistent worker's next paper starts at none.
pub fn reset_deferred_diagnostics() {
  DEFERRED.borrow_mut().clear();
  DEFERRED_AT_LABEL.borrow_mut().take();
  LABEL_USES.borrow_mut().clear();
  EMPTY_HELD_TAGS.set(0);
}

thread_local! {
  /// How many empty held tags are kept in the document, waiting for their target to settle them
  /// ([`note_empty_held_tag`]).
  static EMPTY_HELD_TAGS: Cell<usize> = const { Cell::new(0) };
}

/// A held tag (`\lx@tag@intags@held`, latexml_engine tags_refnums.rs) that typeset nothing but holds diagnostics
/// (`_deferred`) is kept, empty, until its target closes, which ties them to its labels (latex_constructs sect11.rs
/// `tie_held_tags`) and then removes it ([`take_empty_held_tag`]); one no target closed over (a caption's tags folded
/// into a minipage panel) is settled once the document is built (sect11.rs `settle_held_tags`, tied to its
/// owner's labels only: an unlabelled owner drops it with its diagnostics). A form that errs
/// gives no content, and its errors are raised where a reference prints its role (cleveref_sty.rs
/// `\lx@cref@docformat`; 2008.12750, 2604.24399).
pub fn note_empty_held_tag() { EMPTY_HELD_TAGS.set(EMPTY_HELD_TAGS.get() + 1); }

/// Whether an empty held tag is waiting for its target to settle it ([`note_empty_held_tag`]).
pub fn empty_held_tags_pending() -> bool { EMPTY_HELD_TAGS.get() > 0 }

/// One empty held tag ([`note_empty_held_tag`]) was removed.
pub fn take_empty_held_tag() { EMPTY_HELD_TAGS.set(EMPTY_HELD_TAGS.get().saturating_sub(1)); }

/// The document is built: every empty held tag is settled ([`note_empty_held_tag`]).
pub fn settled_empty_held_tags() { EMPTY_HELD_TAGS.set(0); }

/// initialize the logger at a given STDERR verbosity `level`
///
/// `level` is the **console** verbosity (`--quiet` ⇒ `Error`, default ⇒ `Info`,
/// `--verbose` ⇒ `Debug`, which also admits un-featured `Debug` records; a `--debug`
/// feature raises only the `max_level` floor, [`crate::common::error::enable_debug_feature`]). Perl decouples this from the log-file floor:
/// the `.latexml.log` keeps a minimum of `Info` regardless of `--quiet`, while
/// STDERR follows `level` (`Common/Error.pm` `_printline`; issue #763). So the
/// global `log` `max_level` is set to the MORE verbose of `level` and `Info` (the
/// floor), admitting to `LatexmlLogger::log` everything the log needs; the STDERR
/// echo is then gated separately on the `STDERR_LEVEL` atomic.
///
/// Returns the underlying `SetLoggerError` if another `log` global logger
/// is already installed (e.g. an embedder set up `tracing-log` first).
/// Callers can decide whether to ignore that — the in-process `bind_log` /
/// `flush_log` buffers are independent of the `log` crate sink and keep
/// working either way.
pub fn init(level: LevelFilter) -> Result<(), SetLoggerError> {
  // Global config (STDERR gate + log-file floor) is set unconditionally — it must
  // reflect the requested verbosity even if the logger was already installed (a
  // second `init` in-process returns `Err` from `set_logger`, which callers `.ok()`).
  STDERR_LEVEL.store(level as usize, Ordering::Relaxed);
  DEBUG_ALL.store(level >= LevelFilter::Debug, Ordering::Relaxed);
  let floor = if crate::common::error::any_debug_feature_enabled() {
    LevelFilter::Debug
  } else {
    LevelFilter::Info
  };
  log::set_max_level(level.max(floor));
  log::set_logger(&LOGGER)
}

#[cfg(test)]
mod tests {
  use super::*;

  /// A conversion's deferred diagnostics die with it: a persistent worker (cortex_worker) re-initializes the report
  /// per paper (`initialize_report`), so a paper that stopped before `finish_document` cannot replay its held errors
  /// into the next paper's log and status (60o review, ruling 7e). Each registry is guarded on its own: a stale
  /// use, a stale tie and a stale deferred set each meet a next paper reusing id 0 and `LABEL:a`.
  #[test]
  fn deferred_diagnostics_die_with_the_conversion() {
    use crate::common::error::{LogStatus, get_status, initialize_report};
    let held = || DeferredDiagnostics {
      records:   vec![(
        Level::Error,
        "Error:undefined:\\stale left by an earlier paper".to_string(),
      )],
      counts:    crate::common::error::ReportCounts::default(),
      missing:   Vec::new(),
      undefined: vec![("\\stale".to_string(), 1)],
    };
    // A stale use: the next paper ties its own held tag to `LABEL:a` but never references it.
    initialize_report();
    let id = keep_deferred(held());
    defer_to_label("LABEL:a", "autoref", id);
    note_label_use("LABEL:a", "autoref");
    initialize_report();
    let id = keep_deferred(held());
    defer_to_label("LABEL:a", "autoref", id);
    replay_shown_deferred();
    assert_eq!(get_status(LogStatus::Error), 0, "stale use");
    // A stale tie: the next paper references `LABEL:a`, whose target holds nothing.
    initialize_report();
    let id = keep_deferred(held());
    defer_to_label("LABEL:a", "autoref", id);
    initialize_report();
    keep_deferred(held());
    note_label_use("LABEL:a", "autoref");
    replay_shown_deferred();
    assert_eq!(get_status(LogStatus::Error), 0, "stale tie");
    // A stale deferred set: the next paper ties and references id 0 without holding anything.
    initialize_report();
    keep_deferred(held());
    initialize_report();
    defer_to_label("LABEL:a", "autoref", 0);
    note_label_use("LABEL:a", "autoref");
    replay_shown_deferred();
    assert_eq!(get_status(LogStatus::Error), 0, "stale deferred set");
  }

  /// A hold tells a Fatal raised in its scope (`fatal_raised`), which a caller taking its work back commits rather
  /// than discards — Fatal stays Fatal (review rev94a r5, the writer's re-part take-back); an Error alone is no Fatal.
  #[test]
  fn a_hold_tells_a_fatal_raised_in_it() {
    use crate::common::error::{LogStatus, get_status, initialize_report, note_status_from_logger};
    initialize_report();
    let hold = DiagnosticsHold::begin();
    note_status_from_logger(LogStatus::Error);
    assert!(!hold.fatal_raised(), "an Error is no Fatal");
    note_status_from_logger(LogStatus::Fatal);
    assert!(hold.fatal_raised());
    hold.commit();
    assert_eq!(
      get_status(LogStatus::Fatal),
      1,
      "committed, the Fatal stays"
    );
    let hold = DiagnosticsHold::begin();
    assert!(
      !hold.fatal_raised(),
      "one raised before the hold is not its own"
    );
    hold.discard();
    initialize_report();
  }

  #[test]
  fn append_note_inline_and_no_blank_lines() {
    // note_begin opens a fresh line; note_end / note_progress stay inline.
    let mut b = String::new();
    append_note(&mut b, "\n(Loading keyval.sty..."); // note_begin (buffer empty: no leading blank)
    append_note(&mut b, " )"); // note_end inline
    assert_eq!(b, "(Loading keyval.sty... )");
    append_note(&mut b, "\n(Loading graphics.sty..."); // mid-line: keep the break
    append_note(&mut b, " )");
    assert_eq!(b, "(Loading keyval.sty... )\n(Loading graphics.sty... )");
    // page markers chain inline
    append_note(&mut b, "\n410 formulae ...");
    append_note(&mut b, "[1]");
    append_note(&mut b, "[2]");
    assert!(b.ends_with("410 formulae ...[1][2]"));
    // a leading '\n' note after a buffer already at line-start collapses (no blank line)
    let mut c = String::from("Info:foo\n");
    append_note(&mut c, "\n(Building...");
    assert_eq!(c, "Info:foo\n(Building...");
  }

  /// The lossless-tally contract (user directive 2026-08-02): every printed
  /// diagnostic record counts exactly once, whether it came from a counting
  /// macro (raise-time count, logger skips) or a raw `log::warn!`-family call
  /// (logger counts). Defect this pins: the 131 MB witness logged 12,105
  /// `Warning:` lines — 12,103 from the math parser's raw `log_math_warn!` —
  /// and the final verdict said "2 warnings".
  ///
  /// One test, not several: the global logger and the thread-local `REPORT`
  /// are both process/thread state, and cargo runs sibling `#[test]`s on
  /// separate threads — but a SINGLE test body sees one thread and one
  /// deterministic sequence.
  #[test]
  fn raw_log_records_count_and_macro_records_do_not_double_count() {
    use crate::common::error::{
      LogStatus, get_status, initialize_report, macro_diag_guard, note_status,
      note_status_from_logger,
    };
    // Another test may have installed the logger already; counting rides
    // note_status_from_logger either way, so drive it exactly as
    // `LatexmlLogger::log` does rather than through the global sink.
    initialize_report();

    // Raw record: the logger's tally path counts it.
    note_status_from_logger(LogStatus::Warning);
    assert_eq!(get_status(LogStatus::Warning), 1, "raw warning must count");

    // Macro-emitted record: raise-time count happens under the guard, and
    // the logger's observation of the same record must be a no-op.
    {
      let _g = macro_diag_guard();
      note_status(LogStatus::Warning, None); // what the macro does
      note_status_from_logger(LogStatus::Warning); // what the logger then sees
    }
    assert_eq!(
      get_status(LogStatus::Warning),
      2,
      "a macro warning counts once, not twice"
    );

    // Nested guards (Error! escalating into Fatal!) keep the marker set.
    {
      let _outer = macro_diag_guard();
      {
        let _inner = macro_diag_guard();
      }
      note_status_from_logger(LogStatus::Error);
    }
    assert_eq!(
      get_status(LogStatus::Error),
      0,
      "the logger stays muted for the whole macro emission, even after a \
       nested guard drops"
    );

    // Raw error and a raw Fatal-target record (log_fatal's shape when some
    // future caller bypasses it): the error counts, the fatal latches.
    note_status_from_logger(LogStatus::Error);
    note_status_from_logger(LogStatus::Fatal);
    assert_eq!(get_status(LogStatus::Error), 1);
    assert_eq!(get_status(LogStatus::Fatal), 1, "raw fatal latches sticky");
    initialize_report();
  }

  /// Suppression semantics (user decision 2026-08-03): Debug/Info/Warning
  /// records are muted under suppression, but Error and Fatal EMIT
  /// UNCONDITIONALLY — cortex-class frameworks aggregate success rates from
  /// `Error:`/`Fatal:` lines, and a suppressed error would vanish from that
  /// measurement while still counting locally. Counts accrue either way.
  #[test]
  fn suppression_never_mutes_error_or_fatal() {
    use crate::common::error::{
      LogStatus, emit_record, get_status, initialize_report, set_suppress_log_output,
    };
    initialize_report();
    let _ = log::set_logger(&LOGGER); // ok if another test installed it
    log::set_max_level(LevelFilter::Warn);
    let prev = set_suppress_log_output(true);

    bind_log();
    emit_record(LogStatus::Warning, "quiet:warn", "muted warning");
    emit_record(LogStatus::Error, "loud:error", "unmutable error");
    emit_record(LogStatus::Fatal, "Fatal:loud:fatal", "unmutable fatal");
    let captured = flush_log();

    set_suppress_log_output(prev);
    assert!(
      !captured.contains("muted warning"),
      "suppression must mute Warning records, captured:\n{captured}"
    );
    assert!(
      captured.contains("Error:loud:error unmutable error"),
      "Error must emit under suppression, captured:\n{captured}"
    );
    // (Fatal targets carry their own trailing space, so the formatter's
    // separator makes it two — match the pieces, not the join.)
    assert!(
      captured.contains("Fatal:loud:fatal") && captured.contains("unmutable fatal"),
      "Fatal must emit under suppression, captured:\n{captured}"
    );
    // Counts accrue regardless of emission.
    assert_eq!(get_status(LogStatus::Warning), 1);
    assert_eq!(get_status(LogStatus::Error), 1);
    assert_eq!(get_status(LogStatus::Fatal), 1);
    initialize_report();
  }

  #[test]
  fn strip_ansi_removes_color_codes() {
    // ESC [ ... m should vanish; other content preserved.
    let red = "\x1b[31mhello\x1b[0m";
    assert_eq!(strip_ansi(red), "hello");
  }

  #[test]
  fn strip_ansi_noop_on_plain() {
    assert_eq!(strip_ansi("plain text"), "plain text");
    assert_eq!(strip_ansi(""), "");
  }

  #[test]
  fn strip_ansi_multiple_sequences() {
    let s = "\x1b[31merror:\x1b[0m \x1b[33mwarning\x1b[0m";
    assert_eq!(strip_ansi(s), "error: warning");
  }

  #[test]
  fn strip_ansi_preserves_unicode() {
    let s = "\x1b[31mαβγ\x1b[0m";
    assert_eq!(strip_ansi(s), "αβγ");
  }

  #[test]
  fn strip_ansi_handles_incomplete_escape() {
    // Unterminated ESC[ sequence — we should not hang.
    // Current impl: scan until 'm' is found. If never found, consumes
    // the rest of the input. Document that behavior.
    let s = "\x1b[1;31m hello";
    // The scan consumes characters until 'm' is found → the 'm' in the
    // escape closes, then " hello" remains.
    assert_eq!(strip_ansi(s), " hello");
  }

  #[test]
  fn bind_log_and_flush_log_roundtrip() {
    // Before bind_log, flush_log returns empty.
    // After bind_log, the buffer is active but empty until a log
    // message arrives. Since we can't easily exercise the Log impl
    // without initializing a global logger, just verify the
    // capture-buffer lifecycle primitives.
    let before = flush_log();
    assert!(before.is_empty(), "no active buffer → empty flush");

    bind_log();
    let after = flush_log();
    assert!(
      after.is_empty(),
      "empty buffer is still empty after bind/flush with no log traffic"
    );
  }

  /// A terminal `write_log_mirror_unlocked` call (signal/watchdog/OOM) must seal the mirror
  /// against subsequent writes or resets and wait for any in-flight `mirror_log_text` read guard
  /// to finish first, so `Status:conversion:3` stays the final line of the log file.
  #[test]
  fn write_log_mirror_unlocked_seals_mirror_against_concurrent_writes() {
    use std::fs::OpenOptions;
    let dir = std::env::temp_dir().join(format!("lx-log-mirror-seal-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    struct CleanDir(std::path::PathBuf);
    impl Drop for CleanDir {
      fn drop(&mut self) {
        set_log_mirror(None, 0);
        let _ = std::fs::remove_dir_all(&self.0);
      }
    }
    let _clean = CleanDir(dir.clone());

    let open_mirror = |path: &std::path::Path| {
      let mut opts = OpenOptions::new();
      opts.create(true);
      #[cfg(unix)]
      opts.append(true);
      #[cfg(not(unix))]
      opts.write(true);
      Arc::new(opts.open(path).expect("open mirror file"))
    };

    // 1. Post-seal writes, resets, and duplicate terminal writes must not append past Status:conversion:3.
    let path1 = dir.join("seal1.log");
    set_log_mirror(Some(open_mirror(&path1)), 0);
    mirror_log_text("(Loading TeX.pool...");
    write_log_mirror_unlocked(format_args!(
      "Fatal:interrupt:signal stopped\nStatus:conversion:3\n"
    ));
    mirror_log_text(" )\n");
    reset_log_mirror();
    write_log_mirror_unlocked(format_args!("Fatal:duplicate\n"));
    set_log_mirror(None, 0);

    let log1 = std::fs::read_to_string(&path1).expect("read seal1.log");
    assert!(
      log1.contains("(Loading TeX.pool...\n"),
      "pre-seal text missing (reset_log_mirror truncated sealed file?):\n{log1}"
    );
    assert!(
      log1.ends_with("\nFatal:interrupt:signal stopped\nStatus:conversion:3\n"),
      "terminal tail did not stay at EOF:\n{log1}"
    );
    assert!(
      !log1.contains(" )\n") && !log1.contains("Fatal:duplicate"),
      "post-seal write leaked into sealed mirror:\n{log1}"
    );

    // 2. An in-flight `LOG_MIRROR` reader must finish before the terminal tail is written.
    let path2 = dir.join("seal2.log");
    let file2 = open_mirror(&path2);
    set_log_mirror(Some(Arc::clone(&file2)), 0);
    let held_read = LOG_MIRROR.read().unwrap_or_else(PoisonError::into_inner);
    let writer = std::thread::spawn(|| {
      write_log_mirror_unlocked(format_args!(
        "Fatal:interrupt:signal stopped\nStatus:conversion:3\n"
      ));
    });
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while LOG_MIRROR_ON.load(Ordering::Acquire) && std::time::Instant::now() < deadline {
      std::hint::spin_loop();
    }
    assert!(
      !LOG_MIRROR_ON.load(Ordering::Acquire),
      "terminal writer did not seal mirror before deadline"
    );
    LOG_MIRROR_AT_LINE_START.store(false, Ordering::Release);
    write_file(&file2, b"(in-flight)");
    drop(held_read);
    writer.join().expect("join terminal writer");
    set_log_mirror(None, 0);

    let log2 = std::fs::read_to_string(&path2).expect("read seal2.log");
    let in_flight_pos = log2
      .find("(in-flight)\n")
      .unwrap_or_else(|| panic!("in-flight write missing:\n{log2}"));
    let fatal_pos = log2
      .find("Fatal:interrupt:signal stopped\n")
      .unwrap_or_else(|| panic!("terminal tail missing:\n{log2}"));
    assert!(
      in_flight_pos < fatal_pos,
      "terminal writer did not wait for in-flight reader:\n{log2}"
    );
    assert!(
      log2.ends_with("\nFatal:interrupt:signal stopped\nStatus:conversion:3\n"),
      "terminal tail did not stay at EOF:\n{log2}"
    );
  }
}
