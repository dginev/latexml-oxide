//! A format dump for the TeX tree this process reads.
//!
//! A dump is the format: the state `latex.ltx` (and the L3 kernel it loads) or `plain.tex` leaves,
//! built from one TeX tree's files. Packages come raw from the tree the process reads, so a dump
//! built from another tree is the wrong format for them — `expl3.sty` refuses a format whose L3
//! kernel date differs from its own ("Mismatched LaTeX support files", expl3.sty:64-78). The 2609
//! release ran a dump built from `/usr/local/texlive/2025` with `/usr/share/texlive`'s packages, and
//! 12,144 papers ended as Error (witnesses 2607.28725, 2609.40175).
//!
//! Every dump records the files it was built from, and the loaders pass over one this tree does not
//! have (`latexml_engine::dump_paths::dump_matches_tree`). When no dump found matches, the format
//! is built here once, as `--init` and fmtutil build it, into a per-user cache keyed by the engine
//! build and the tree's files, and that dump is used. When it cannot be built, the format embedded in
//! the binary serves (`latexml_engine::embedded_dumps`), as it does without a TeX tree; in a binary
//! that embeds none, the engine's own definitions, `LoadFormat`'s branch for a missing dump (Perl
//! Package.pm:2755-2766).

use std::{
  path::{Path, PathBuf},
  sync::{
    Mutex, Once, OnceLock, PoisonError,
    atomic::{AtomicBool, Ordering},
  },
  time::{Duration, Instant},
};

use latexml_core::util::private_files::{
  private_dir, private_to_user, publish_read_only, trusted_dir, user_id,
};
use latexml_engine::dump_paths;

/// Marks, per format (`.failed.<kind>`), a cache directory where it could not be built, holding the
/// reason: later processes take the fallback at once instead of building again. The mark lapses
/// after [`FAILED_LAPSE`]; removing it retries at once.
const FAILED: &str = ".failed";

/// Counts, per format (`.attempts.<kind>`), the builds into a cache directory that have not
/// succeeded in a row, with the last one's reason: written before a build, as one that dies with
/// its process (killed, or a panic in a binary built to abort) records nothing after; removed by a
/// success, or replaced by the [`FAILED`] mark. A build an interrupt cancels puts it back as it was
/// ([`cancel_builds_on_interrupt`]).
const ATTEMPTS: &str = ".attempts";

/// Builds of a format that may fail in a row before it is marked [`FAILED`]: a format that does not
/// build is not tried by every process, and one passing failure (a full disk, no thread) is not
/// taken for it.
const MAX_ATTEMPTS: u32 = 2;

/// How long a [`FAILED`] mark holds: a failure that passes (the disk is cleared, the tree repaired)
/// is not kept for good.
const FAILED_LAPSE: Duration = Duration::from_secs(24 * 60 * 60);

/// How long a process waits for another one building into the same directory — far longer than a
/// build takes, even on a loaded host.
const LOCK_WAIT: Duration = Duration::from_secs(300);

/// Stamps a cache directory with when it was last used, for [`prune`].
const LAST_USED: &str = ".last_used";

/// Held, shared, by each process using a cache directory for as long as it runs (it reads its dumps
/// again for each conversion); a pruner removes only a directory it can lock exclusively.
const IN_USE: &str = ".inuse";

/// The lock a build into a cache directory holds (exclusive), and a stamp of its use (shared).
const LOCK: &str = ".lock";

/// The formats a cache directory holds dumps of.
const KINDS: [&str; 2] = ["plain", "latex"];

/// How stale a use stamp (a cache directory's [`LAST_USED`], an executable's digest) may grow
/// before a use refreshes it: a file is written once a day, not by every process.
const STAMP_REFRESH: Duration = Duration::from_secs(24 * 60 * 60);

/// Holds the executables' digests, by file identity ([`executable_digest`]).
const BINARIES: &str = ".binaries";

/// How long a cache directory of another build or tree may go unused before it is pruned.
const PRUNE_AFTER: Duration = Duration::from_secs(30 * 24 * 60 * 60);

/// The cache directories of other builds or trees kept however long unused: the last used, as a
/// user switching between a few binaries or trees keeps them.
const KEEP_NEWEST: usize = 3;

/// How often the cache is pruned: [`LAST_PRUNE`] stamps the last sweep, [`PRUNE_LOCK`] keeps it to
/// one process at a time. Both in the private [`BINARIES`]: the base is often group-writable, where
/// another user could put a link to a file of this user's in their place, which opening would truncate.
const PRUNE_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
const LAST_PRUNE: &str = ".last_prune";
const PRUNE_LOCK: &str = ".prune.lock";

/// The prefix of a pruned directory on its way out (`.trash-<removal time>-<pid>-<name>`); one a
/// killed pruner left is removed [`TRASH_LAPSE`] after its removal time (a rename keeps the
/// directory's modification time).
const TRASH: &str = ".trash-";
const TRASH_LAPSE: Duration = Duration::from_secs(60 * 60);

/// The cache directory this process uses, stamped again at each later conversion, and its [`IN_USE`]
/// lock, held to the process's end: a long-running `--server`'s is not pruned while it runs.
static CACHE_IN_USE: OnceLock<CacheInUse> = OnceLock::new();

struct CacheInUse {
  dir:    PathBuf,
  _inuse: Option<std::fs::File>,
}

/// The exit status of a process an interrupt ends while it builds a format: a shell's for Ctrl+C
/// (128 + SIGINT).
const INTERRUPTED: i32 = 130;

/// Whether an interrupt cancels a build ([`cancel_builds_on_interrupt`]).
static CANCEL_ON_INTERRUPT: AtomicBool = AtomicBool::new(false);

/// The build this process is running, as an interrupt would undo it ([`cancel_in_flight_build`]).
static IN_FLIGHT: Mutex<Option<InFlight>> = Mutex::new(None);

/// What a running build has left in its cache directory.
struct InFlight {
  /// The build's [`ATTEMPTS`] note, and what it held before the build (`None`: no note).
  attempts: PathBuf,
  before:   Option<String>,
  /// The dump being written.
  partial:  PathBuf,
}

/// Makes an interrupt that ends this process while it builds a format dump a cancellation, not a
/// failed build (issue 988): the build's attempt note goes back to what it held before the build,
/// its partial dump is removed, and the process exits with status 130. The next process builds the
/// format again, where an interrupted build used to count towards marking it failed (`.failed.<kind>`), so two
/// interrupts left every conversion for a day on the engine's own definitions. The interrupts are
/// Ctrl+C and, on Unix, SIGTERM and SIGHUP (on Windows, Ctrl+Break and closing the console). For a
/// front end its user interrupts (the `latexml_oxide` CLI's conversions); an embedder that handles
/// signals itself leaves it off. The handler is installed when the process starts its first build,
/// so a process that builds nothing keeps its default interrupt. One that builds keeps the handler
/// to its end: a later SIGTERM or SIGHUP ends it with status 130, not by the signal, since neither
/// ctrlc nor a safe `signal`/`sigaction` can put the default action back. A process that ignores or
/// handles any of these signals already (`nohup`, a shell's background job) keeps them as they are,
/// and an interrupted build there counts as before.
pub fn cancel_builds_on_interrupt() { CANCEL_ON_INTERRUPT.store(true, Ordering::Release); }

/// Installs, once per process, the CLI interrupt handler (Ctrl+C / SIGINT, and on Unix SIGTERM and
/// SIGHUP; on Windows Ctrl+Break and closing the console). Undoes any in-flight format build
/// (issue 988), finishes any active log mirror with a `Fatal:interrupt:signal` + `Status:conversion:3`
/// tail, kills registered child processes, removes registered scratch paths (unpacked archives,
/// staging directories, page-spill directories, font copies), and exits with status 130.
///
/// Safe to call up front from a CLI binary (`latexml_oxide`) so conversions clean up even when the
/// format cache is already warm, and still called lazily if a caller only enabled
/// [`cancel_builds_on_interrupt`].
pub fn install_interrupt_handler() {
  static INSTALLED: Once = Once::new();
  INSTALLED.call_once(|| {
    // `try_`: a signal the process already ignores or handles stays so (ctrlc's `MultipleHandlers`).
    let installed = ctrlc::try_set_handler(|| {
      if !latexml_core::watchdog::try_claim_exit(INTERRUPTED) {
        latexml_core::watchdog::park_if_exiting();
        return;
      }
      // The record stays locked until the process ends, so the build cannot record an outcome after
      // its undo (`set_in_flight` waits).
      let mut slot = IN_FLIGHT.lock().unwrap_or_else(PoisonError::into_inner);
      if let Some(build) = slot.take() {
        undo(build);
        if latexml_core::util::logger::stderr_admits(log::Level::Info) {
          latexml_core::watchdog::write_stderr_unlocked(format_args!(
            "[format_dumps] interrupted: the format build was cancelled; the next conversion builds it again\n"
          ));
        }
      }
      latexml_core::util::logger::write_log_mirror_unlocked(format_args!(
        "Fatal:interrupt:signal latexml-oxide: interrupted by signal — exiting process\n\
         Status:conversion:3\n"
      ));
      latexml_core::watchdog::kill_registered_children();
      latexml_core::watchdog::remove_registered_paths();
      // `_exit`: the converting thread still runs, and `exit` would run libxml2's destructor under it (#973).
      // The note/log mirror are written unbuffered and all registered scratch paths are removed.
      latexml_core::watchdog::exit_now(INTERRUPTED);
    });
    if let Err(e @ ctrlc::Error::System(_)) = installed {
      note(log::Level::Warn, format_args!(
        "[format_dumps] cannot take the interrupt ({e}): a build interrupted now counts as one that failed"
      ));
    }
  });
}

/// A line of `level` on stderr, as a logged record of it would print: `--quiet` hides an Info or Warning note,
/// never an Error (OXIDIZED_DESIGN_DIVERGENCES #1158).
fn note(level: log::Level, args: std::fmt::Arguments) {
  if level <= log::Level::Error || latexml_core::util::logger::stderr_admits(level) {
    eprintln!("{args}");
  }
}

/// Undoes the format build this process is running, if any (the interrupt handler's undo, without
/// its exit). Whether a build was running.
#[cfg(test)]
fn cancel_in_flight_build() -> bool {
  let build = IN_FLIGHT
    .lock()
    .unwrap_or_else(PoisonError::into_inner)
    .take();
  build.map(undo).is_some()
}

/// Undoes a format build: its attempt note goes back to what it held before the build and its
/// partial dump is removed.
fn undo(build: InFlight) {
  match build.before {
    Some(before) => {
      let _ = std::fs::write(&build.attempts, before);
    },
    None => {
      let _ = std::fs::remove_file(&build.attempts);
    },
  }
  // (On Windows a file the build still has open stays; the next build removes it, `remove_partial_dumps`.)
  let _ = std::fs::remove_file(&build.partial);
}

/// Records the build this process starts or ends ([`IN_FLIGHT`]).
fn set_in_flight(build: Option<InFlight>) {
  *IN_FLIGHT.lock().unwrap_or_else(PoisonError::into_inner) = build;
}

/// Ensures each format has a dump built from this process's TeX tree, building any that has none
/// into the cache. Once per process, before the first session loads a format; nothing to do without
/// a TeX tree, under `LATEXML_NODUMP`, or while a format is being built (`--init`, or the thread
/// building one here). A format that cannot be built is reported once, as a Warning on stderr (not
/// under `--quiet`) and in each conversion's log (`converter::note_format_build_failure`), and
/// loads from `dump_paths::format_fallback`. A build changes the process's working directory while
/// it runs (see `build`), so it belongs before the process converts anything.
pub fn ensure_format_dumps() {
  if dump_paths::building_format() {
    return;
  }
  static ENSURED: OnceLock<()> = OnceLock::new();
  ENSURED.get_or_init(|| {
    // Once per TeX tree, not the document's work: off the conversion's `--timeout`, which a busy host's build outlasted
    // and, killed twice, marked the format failed. Bounded (under a non-zero `--timeout`) by the lock wait and a build.
    let ensured = latexml_core::watchdog::off_the_clock(
      "the format build",
      LOCK_WAIT + Duration::from_secs(300),
      ensure,
    );
    if let Err(failures) = ensured {
      let (kinds, mut reasons): (Vec<_>, Vec<_>) = failures.into_iter().unzip();
      // (one reason may hold for both formats)
      reasons.dedup();
      let reason = reasons.join("; ");
      // A Warning, as each conversion logs it (`converter::note_format_build_failure`).
      note(
        log::Level::Warn,
        format_args!(
          "[format_dumps] {reason}: the format loads from {}",
          dump_paths::format_fallback()
        ),
      );
      dump_paths::set_format_build_failure(kinds, reason);
    }
  });
  if let Some(in_use) = CACHE_IN_USE.get() {
    refresh_last_used(&in_use.dir);
  }
}

/// The formats that could not be had for this TeX tree, each with its reason.
type Failures = Vec<(&'static str, String)>;

/// `reason` for each of `kinds`.
fn fail_all(kinds: &[&'static str], reason: &str) -> Failures {
  kinds
    .iter()
    .map(|kind| (*kind, reason.to_string()))
    .collect()
}

fn ensure() -> Result<(), Failures> {
  if std::env::var_os("LATEXML_NODUMP").is_some() || dump_paths::ini_mode() {
    return Ok(());
  }
  let kinds: Vec<&'static str> = ["plain", "latex"]
    .into_iter()
    .filter(|kind| dump_paths::runtime_source_stamps(kind).is_some())
    .collect();
  if kinds.is_empty() {
    return Ok(());
  }
  // A dump the configuration names, installs or keeps beside the sources is used before the cache's.
  let wanted: Vec<&'static str> = kinds
    .into_iter()
    .filter(|kind| !dump_paths::format_dump_on_disk(kind))
    .collect();
  if wanted.is_empty() {
    return Ok(());
  }
  // Only the dump's file name carries the year.
  let year = dump_paths::detect_ambient_texlive_year().unwrap_or(2000);
  let dir = match cache_dir() {
    Ok(dir) => dir,
    Err(reason) => return Err(fail_all(&wanted, &reason)),
  };
  // Before its dumps are found: a pruner re-reads the stamp under the lock the refresh takes, and
  // removes no directory whose `.inuse` a process holds.
  refresh_last_used(&dir);
  let mut in_use = if trusted_dir(&dir) {
    hold_in_use(&dir)
  } else {
    None
  };
  let ensured = ensure_in(&dir, year, wanted);
  if trusted_dir(&dir) {
    refresh_last_used(&dir);
    // A directory this process has just made.
    if in_use.is_none() {
      in_use = hold_in_use(&dir);
    }
    let _ = CACHE_IN_USE.set(CacheInUse {
      _inuse: in_use,
      dir:    dir.clone(),
    });
  }
  if let Some(base) = dir.parent() {
    prune(base, &dir);
  }
  ensured
}

/// Finds the `wanted` dumps in the cache directory `dir`, building those it does not hold.
fn ensure_in(dir: &Path, year: u32, wanted: Vec<&'static str>) -> Result<(), Failures> {
  // Each kind uses the cache's dump on its own merits.
  let use_cached = |kind: &str| match cached_dump(dir, kind, year) {
    Some((path, found_year)) => {
      dump_paths::set_rebuilt_dump(kind, path, found_year);
      true
    },
    None => false,
  };
  let missing: Vec<&'static str> = wanted
    .into_iter()
    .filter(|kind| !use_cached(kind))
    .collect();
  if missing.is_empty() {
    return Ok(());
  }
  private_dir(dir).map_err(|reason| fail_all(&missing, &reason))?;
  let mut failures = Failures::new();
  let missing: Vec<&'static str> = missing
    .into_iter()
    .filter(|kind| match failed_before(dir, kind) {
      Some(reason) => {
        failures.push((*kind, reason));
        false
      },
      None => true,
    })
    .collect();
  if !missing.is_empty() {
    // What the builds so far have left, to tell whether one failed while this process waited. (A
    // build that fails between this read and its release of the lock goes unseen: the window is
    // the few instructions between its last write and its unlock.)
    let seen: Vec<Option<String>> = missing
      .iter()
      .map(|kind| attempts_text(dir, kind))
      .collect();
    // One process builds; the others wait for it and find the dump, or its failure.
    let _lock = match lock_dir(dir) {
      Ok(lock) => lock,
      Err(reason) => {
        failures.extend(fail_all(&missing, &reason));
        return Err(failures);
      },
    };
    // No other process builds here while this one holds the lock: a partial dump is a killed
    // build's.
    remove_partial_dumps(dir);
    for (kind, seen) in missing.into_iter().zip(seen) {
      // Built by the process this one waited for.
      if use_cached(kind) {
        continue;
      }
      if let Some(reason) = failed_before(dir, kind) {
        failures.push((kind, reason));
        continue;
      }
      // A build that failed while this process waited is not tried again at once: a passing
      // failure would likely recur, and a later process retries it.
      let now = attempts_text(dir, kind);
      if now.is_some() && now != seen {
        failures.push((kind, previous_attempts(dir, kind).1));
        continue;
      }
      if let Err(reason) = attempt(kind, year, dir, &use_cached) {
        failures.push((kind, reason));
      }
    }
  }
  if failures.is_empty() {
    Ok(())
  } else {
    Err(failures)
  }
}

/// Builds the `kind` dump into `dir`, counting it until it succeeds and marking the format
/// [`FAILED`] after [`MAX_ATTEMPTS`] builds in a row that did not.
fn attempt(
  kind: &'static str,
  year: u32,
  dir: &Path,
  use_cached: &dyn Fn(&str) -> bool,
) -> Result<(), String> {
  let (failed, last_reason) = previous_attempts(dir, kind);
  if failed >= MAX_ATTEMPTS {
    return Err(mark_failed(dir, kind, &last_reason));
  }
  // Installed before the build leaves anything to undo, so an interrupt always finds what it left.
  if CANCEL_ON_INTERRUPT.load(Ordering::Acquire) {
    install_interrupt_handler();
  }
  {
    // What an interrupt undoes is recorded and its note written under one lock: an interrupt
    // meanwhile waits, then undoes both (it could otherwise undo before the note was written).
    let mut slot = IN_FLIGHT.lock().unwrap_or_else(PoisonError::into_inner);
    *slot = Some(InFlight {
      attempts: kind_file(dir, ATTEMPTS, kind),
      before:   attempts_text(dir, kind),
      partial:  partial_dump(dir, kind, year),
    });
    if let Err(reason) = note_attempt(
      dir,
      kind,
      failed + 1,
      &format!("the {kind} format build died with its process"),
    ) {
      *slot = None;
      return Err(reason);
    }
  }
  note(
    log::Level::Info,
    format_args!(
      "[format_dumps] no {kind} dump matches this TeX tree; building one into {} (once for this tree; later \
     conversions reuse it)",
      dir.display()
    ),
  );
  let built = build(kind, year, dir);
  // The build has ended (a published dump cleared the record as it was published, `publish`): what
  // follows records its outcome, which an interrupt no longer undoes.
  set_in_flight(None);
  let built = built.and_then(|()| {
    if use_cached(kind) {
      Ok(())
    } else {
      Err(format!(
        "the {kind} dump built into {} does not match this TeX tree",
        dir.display()
      ))
    }
  });
  match built {
    Ok(()) => {
      let _ = std::fs::remove_file(kind_file(dir, ATTEMPTS, kind));
      Ok(())
    },
    Err(reason) => {
      let _ = note_attempt(dir, kind, failed + 1, &reason);
      if failed + 1 >= MAX_ATTEMPTS {
        Err(mark_failed(dir, kind, &reason))
      } else {
        Err(reason)
      }
    },
  }
}

/// `dir`'s `marker` file (`.attempts`, `.failed`) for the `kind` format.
fn kind_file(dir: &Path, marker: &str, kind: &str) -> PathBuf {
  dir.join(format!("{marker}.{kind}"))
}

/// What the builds of the `kind` format into `dir` that have not succeeded have recorded.
fn attempts_text(dir: &Path, kind: &str) -> Option<String> {
  std::fs::read_to_string(kind_file(dir, ATTEMPTS, kind)).ok()
}

/// The builds of the `kind` format into `dir` that have not succeeded in a row so far, and the last
/// one's reason.
fn previous_attempts(dir: &Path, kind: &str) -> (u32, String) {
  let Some(text) = attempts_text(dir, kind) else {
    return (0, String::new());
  };
  let (count, reason) = text.split_once('\t').unwrap_or((&text, ""));
  let reason = if reason.is_empty() {
    format!("the {kind} format build did not succeed")
  } else {
    reason.to_string()
  };
  (count.trim().parse().unwrap_or(1), reason)
}

/// Records that the `count`th build of the `kind` format into `dir` in a row has not succeeded
/// (yet), and why.
fn note_attempt(dir: &Path, kind: &str, count: u32, reason: &str) -> Result<(), String> {
  let path = kind_file(dir, ATTEMPTS, kind);
  std::fs::write(&path, format!("{count}\t{reason}"))
    .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Marks the `kind` format as one that could not be built into `dir`, and says so. The mark holds
/// the reason in place of the count, so removing it gives the format fresh attempts.
fn mark_failed(dir: &Path, kind: &str, reason: &str) -> String {
  let path = kind_file(dir, FAILED, kind);
  if std::fs::write(&path, reason).is_ok() {
    let _ = std::fs::remove_file(kind_file(dir, ATTEMPTS, kind));
  }
  failure_message(&path, reason)
}

/// The failure a [`FAILED`] mark at `path` records, with how to retry.
fn failure_message(path: &Path, reason: &str) -> String {
  format!(
    "no dump matches this TeX tree and none could be built ({reason}; remove {} to retry)",
    path.display()
  )
}

/// Where dumps built here go: `$LATEXML_FORMAT_CACHE`, else the user's cache directory
/// (`$XDG_CACHE_HOME`, `~/.cache`, when absolute and this user can make and write it there), else the
/// temp dir under the user's id — one
/// directory per engine build and TeX tree, so a process reuses what an earlier one built. The build
/// is the executable's content ([`executable_digest`]) beside the version: the embedded git revision
/// is the one `build.rs` last saw, and a dump is the engine's as much as the tree's. Absolute, as the
/// build runs in it.
fn cache_dir() -> Result<PathBuf, String> {
  let base = cache_base(|name| std::env::var_os(name), usable_base)?;
  let tree: String = ["plain", "latex"]
    .into_iter()
    .filter_map(dump_paths::runtime_source_stamps)
    .flatten()
    .map(|stamp| format!("{:08x}", stamp.checksum))
    .collect::<Vec<_>>()
    .join("-");
  let build = build_key(&running_executable()?, |exe| executable_digest(&base, exe))?;
  Ok(base.join(format!("{}-{build}-{tree}", crate::identity::VERSION)))
}

/// The build part of a cache key: the first 16 hex digits of the executable's `digest`; for an
/// executable this user cannot read (installed 0711), `m<size>.<modification time>` in hex, the key
/// before issue 1023, which a digest prefix never equals.
fn build_key(
  exe: &Path,
  digest: impl FnOnce(&Path) -> Result<String, String>,
) -> Result<String, String> {
  match digest(exe) {
    Ok(digest) => Ok(digest[..16].to_string()),
    Err(unreadable) => {
      let meta = std::fs::metadata(exe).map_err(|_| unreadable)?;
      let modified = meta
        .modified()
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_nanos());
      Ok(format!("m{:x}.{modified:x}", meta.len()))
    },
  }
}

/// Whether `name` is a cache key: `<version>-<build>-<tree>`, the build a digest prefix (16 hex
/// digits) or `m<size>.<mtime>` ([`build_key`]), or before issue 1023 `<size>-<mtime>` or nothing,
/// and the tree one or more 8-digit checksums. A directory of another name is not the cache's.
fn is_cache_key(name: &str) -> bool {
  let hex = |s: &str| !s.is_empty() && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
  let version = |segments: &[&str]| {
    segments.first().is_some_and(|first| {
      first.starts_with(|c: char| c.is_ascii_digit())
        && segments
          .iter()
          .all(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.'))
    })
  };
  let build_and_version = |head: &[&str]| match head {
    [rest @ .., build] if build.len() == 16 && hex(build) => version(rest),
    [rest @ .., build]
      if build
        .strip_prefix('m')
        .and_then(|b| b.split_once('.'))
        .is_some_and(|(size, mtime)| hex(size) && hex(mtime)) =>
    {
      version(rest)
    },
    [rest @ .., size, mtime] if hex(size) && hex(mtime) && version(rest) => true,
    [rest @ .., ""] => version(rest),
    _ => false,
  };
  let segments: Vec<&str> = name.split('-').collect();
  (1..segments.len()).any(|k| {
    let (head, tree) = segments.split_at(segments.len() - k);
    tree.iter().all(|s| s.len() == 8 && hex(s)) && build_and_version(head)
  })
}

/// Whether `name` is a file the cache writes into a cache directory: its locks and stamps, a format's
/// dump (`<kind>.<year>.dump.txt`), a build's partial dump (`.<dump>.<pid>.partial`), and a format's
/// attempt note and failure mark (`.attempts.<kind>`, `.failed.<kind>`; `.failed` before 0.8.0).
fn is_cache_file(name: &str) -> bool {
  let dump = |name: &str| {
    name
      .strip_suffix(".dump.txt")
      .and_then(|stem| stem.split_once('.'))
      .is_some_and(|(kind, year)| {
        KINDS.contains(&kind) && !year.is_empty() && year.bytes().all(|b| b.is_ascii_digit())
      })
  };
  let partial = || {
    name
      .strip_prefix('.')
      .and_then(|name| name.strip_suffix(".partial"))
      .and_then(|name| name.rsplit_once('.'))
      .is_some_and(|(dump_name, pid)| {
        dump(dump_name) && !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit())
      })
  };
  let marker = |marker: &str| {
    name
      .strip_prefix(marker)
      .and_then(|kind| kind.strip_prefix('.'))
      .is_some_and(|kind| KINDS.contains(&kind))
  };
  [LOCK, LAST_USED, IN_USE, FAILED].contains(&name)
    || dump(name)
    || partial()
    || marker(ATTEMPTS)
    || marker(FAILED)
}

/// Whether the directory `dir` holds only files the cache writes ([`is_cache_file`]), and its lock or
/// use stamp: what a pruner may remove whole. A file or directory of anyone else's keeps it.
fn holds_only_cache_files(dir: &Path) -> bool {
  let Ok(entries) = std::fs::read_dir(dir) else {
    return false;
  };
  let mut stamped = false;
  for entry in entries {
    let Ok(entry) = entry else {
      return false;
    };
    let name = entry.file_name();
    let Some(name) = name.to_str() else {
      return false;
    };
    if !entry.file_type().is_ok_and(|kind| kind.is_file()) || !is_cache_file(name) {
      return false;
    }
    stamped |= name == LOCK || name == LAST_USED;
  }
  stamped
}

/// The directory holding the cache's directories, from the environment `var` reads: a user's cache
/// directory (`%LOCALAPPDATA%` on Windows) only where `usable` (`HOME=/` under `docker run --user`, whose `/.cache` cannot be made),
/// `$LATEXML_FORMAT_CACHE` as given.
fn cache_base(
  var: impl Fn(&str) -> Option<std::ffi::OsString>,
  usable: impl Fn(&Path) -> bool,
) -> Result<PathBuf, String> {
  let absolute_var = |name: &str| var(name).map(PathBuf::from).filter(|dir| dir.is_absolute());
  let base = var("LATEXML_FORMAT_CACHE")
    .map(PathBuf::from)
    .unwrap_or_else(|| {
      [
        absolute_var("XDG_CACHE_HOME").map(|dir| dir.join("latexml-oxide/formats")),
        absolute_var("LOCALAPPDATA")
          .filter(|_| cfg!(windows))
          .map(|dir| dir.join("latexml-oxide/formats")),
        absolute_var("HOME").map(|dir| dir.join(".cache/latexml-oxide/formats")),
      ]
      .into_iter()
      .flatten()
      .find(|dir| usable(dir))
      .unwrap_or_else(|| std::env::temp_dir().join(format!("latexml-oxide-formats-{}", user_id())))
    });
  std::path::absolute(&base)
    .map_err(|e| format!("cannot place the format cache {}: {e}", base.display()))
}

/// Whether `dir` can hold the cache's directories: made if it was not there, and writable by this
/// user (not on a read-only mount). Each cache directory in it is still made private ([`private_dir`]).
fn usable_base(dir: &Path) -> bool {
  #[cfg(unix)]
  let writable = |dir: &Path| rustix::fs::access(dir, rustix::fs::Access::WRITE_OK).is_ok();
  #[cfg(not(unix))]
  let writable =
    |dir: &Path| std::fs::metadata(dir).is_ok_and(|meta| !meta.permissions().readonly());
  std::fs::create_dir_all(dir).is_ok() && writable(dir)
}

/// The file this process runs from. On Linux `/proc/self/exe`, which still opens the running image
/// after the file was replaced or removed (a fleet binary swapped under its workers).
fn running_executable() -> Result<PathBuf, String> {
  if cfg!(target_os = "linux") && Path::new("/proc/self/exe").exists() {
    return Ok(PathBuf::from("/proc/self/exe"));
  }
  std::env::current_exe().map_err(|e| format!("cannot find this executable: {e}"))
}

/// The SHA-256 of the executable at `exe`, in hex: a copy keeps it, and two builds differ in it
/// whatever their size and modification time (issue 1023; mtime-normalising packagers give every
/// file one time). Remembered in `<base>/.binaries`, by the file's identity
/// ([`file_identity`]), so each file is read once.
fn executable_digest(base: &Path, exe: &Path) -> Result<String, String> {
  use std::io::Read;

  use sha2::{Digest, Sha256};
  let unreadable = |e: std::io::Error| format!("cannot read {}: {e}", exe.display());
  let mut file = std::fs::File::open(exe).map_err(unreadable)?;
  // The identity of the file read here, not of a path that may meanwhile name another.
  let meta = file.metadata().map_err(unreadable)?;
  let memo_dir = base.join(BINARIES);
  let memo = memo_dir.join(file_identity(exe, &meta));
  if trusted_dir(&memo_dir) && private_to_user(&memo) {
    let remembered = std::fs::read_to_string(&memo).unwrap_or_default();
    if remembered.len() == 64 && remembered.bytes().all(|b| b.is_ascii_hexdigit()) {
      touch_if_stale(&memo);
      return Ok(remembered);
    }
  }
  let mut hasher = Sha256::new();
  let mut buf = vec![0u8; 1 << 20];
  loop {
    match file.read(&mut buf).map_err(unreadable)? {
      0 => break,
      n => hasher.update(&buf[..n]),
    }
  }
  let digest = hex(&hasher.finalize());
  // Remembered where it can be; a cache it cannot write hashes the executable each time.
  if private_dir(&memo_dir).is_ok() {
    let partial = memo.with_extension(format!("{}.partial", std::process::id()));
    // Not under the umask: a file another user could write is not read back (`private_to_user`).
    let written = std::fs::write(&partial, &digest)
      .and_then(|()| publish_read_only(&partial))
      .and_then(|()| std::fs::rename(&partial, &memo));
    if written.is_err() {
      let _ = std::fs::remove_file(&partial);
    }
  }
  Ok(digest)
}

/// Names a file by what changes when it is replaced or rewritten: on Unix its device, inode, size,
/// modification and change times; elsewhere the fields std exposes there (path, size, modification
/// and creation times). Hashed, to make a file name.
fn file_identity(exe: &Path, meta: &std::fs::Metadata) -> String {
  use sha2::{Digest, Sha256};
  #[cfg(unix)]
  let identity = {
    use std::os::unix::fs::MetadataExt;
    let _ = exe;
    format!(
      "{}:{}:{}:{}.{}:{}.{}",
      meta.dev(),
      meta.ino(),
      meta.size(),
      meta.mtime(),
      meta.mtime_nsec(),
      meta.ctime(),
      meta.ctime_nsec()
    )
  };
  #[cfg(not(unix))]
  let identity = {
    let nanos = |time: std::io::Result<std::time::SystemTime>| {
      time
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_nanos())
    };
    format!(
      "{}:{}:{}:{}",
      exe.display(),
      meta.len(),
      nanos(meta.modified()),
      nanos(meta.created())
    )
  };
  hex(&Sha256::digest(identity.as_bytes()))[..32].to_string()
}

/// Lowercase hex of `bytes`.
fn hex(bytes: &[u8]) -> String {
  use std::fmt::Write as _;
  bytes.iter().fold(String::new(), |mut out, byte| {
    let _ = write!(out, "{byte:02x}");
    out
  })
}

/// Sets the modification time of `path` to now when it is older than [`STAMP_REFRESH`]: one write
/// a day marks a file in use. Whether `path` is now fresh.
fn touch_if_stale(path: &Path) -> bool {
  if age(path).is_some_and(|age| age < STAMP_REFRESH) {
    return true;
  }
  open_to_lock(path, true)
    .and_then(|file| file.set_modified(std::time::SystemTime::now()))
    .is_ok()
}

/// How long ago `path` was modified.
fn age(path: &Path) -> Option<Duration> {
  std::fs::metadata(path)
    .and_then(|meta| meta.modified())
    .ok()
    .and_then(|time| time.elapsed().ok())
}

/// When the cache directory `dir` was last used: its [`LAST_USED`] stamp; without one (a directory
/// being built, or one a version before the stamp uses) the later of the directory's modification
/// time and its dumps' last read.
fn last_used(dir: &Path) -> Option<std::time::SystemTime> {
  let modified = |path: &Path| {
    std::fs::metadata(path)
      .and_then(|meta| meta.modified())
      .ok()
  };
  if let Some(stamp) = modified(&dir.join(LAST_USED)) {
    return Some(stamp);
  }
  let read = std::fs::read_dir(dir)
    .into_iter()
    .flatten()
    .flatten()
    .filter(|entry| entry.file_name().to_string_lossy().ends_with(".dump.txt"))
    .filter_map(|entry| entry.metadata().and_then(|meta| meta.accessed()).ok());
  modified(dir).into_iter().chain(read).max()
}

/// Marks the cache directory `dir` used now, if it is this user's and its stamp is older than
/// [`STAMP_REFRESH`]. Under a shared lock on `dir`'s `.lock`, which a pruner holds exclusively while
/// it reads the stamp and removes the directory: so a directory is either removed before this
/// process reads its dumps, which it then does not find, or stamped, and not removed. A `.lock` it
/// cannot open (a link, a FIFO) it stamps without: a pruner cannot open it either, and leaves `dir`.
fn refresh_last_used(dir: &Path) {
  let stamp = dir.join(LAST_USED);
  if age(&stamp).is_some_and(|age| age < STAMP_REFRESH) || !trusted_dir(dir) {
    return;
  }
  let lock = open_to_lock(&dir.join(LOCK), true);
  // Held exclusively by a pruner for an instant, or by a build into `dir`, which this waits for as
  // `lock_dir` does.
  if let Ok(lock) = &lock {
    lock_shared_waiting(lock);
  }
  if dir.is_dir() {
    touch_if_stale(&stamp);
  }
}

/// Takes a shared lock on `file`, waiting up to [`LOCK_WAIT`] while another process holds it
/// exclusively; past that, goes on without it.
fn lock_shared_waiting(file: &std::fs::File) {
  let deadline = Instant::now() + LOCK_WAIT;
  while let Err(std::fs::TryLockError::WouldBlock) = file.try_lock_shared() {
    if Instant::now() >= deadline {
      break;
    }
    std::thread::sleep(Duration::from_millis(100));
  }
}

/// Opens the cache directory `dir`'s [`IN_USE`] file and holds it shared ([`CACHE_IN_USE`] keeps
/// it to the process's end): a process that keeps reading the directory's dumps is never pruned,
/// whatever its stamp (a version before the stamp, or a clock gone wrong). One it cannot open (a
/// link, a FIFO) it goes on without: a pruner cannot open it either, and leaves `dir`.
fn hold_in_use(dir: &Path) -> Option<std::fs::File> {
  let path = dir.join(IN_USE);
  // A pruner may move the directory to the trash between the open and the lock: the lock is then
  // on the trashed file, and the directory, if made again, is opened afresh.
  for _ in 0..3 {
    let file = open_to_lock(&path, true).ok()?;
    lock_shared_waiting(&file);
    if same_file(&file, &path) {
      return Some(file);
    }
  }
  None
}

/// Whether the open `file` is still the file at `path`.
#[cfg(unix)]
fn same_file(file: &std::fs::File, path: &Path) -> bool {
  use std::os::unix::fs::MetadataExt;
  match (file.metadata(), std::fs::symlink_metadata(path)) {
    (Ok(open), Ok(named)) => open.dev() == named.dev() && open.ino() == named.ino(),
    _ => false,
  }
}
/// Off Unix a directory holding an open file is not renamed.
#[cfg(not(unix))]
fn same_file(_file: &std::fs::File, path: &Path) -> bool { path.is_file() }

/// Opens the file at `path` to lock or stamp it, made if `create` and never truncated, following no
/// symbolic link and waiting on no FIFO: anything but a regular file is an error.
fn open_to_lock(path: &Path, create: bool) -> std::io::Result<std::fs::File> {
  let mut options = std::fs::OpenOptions::new();
  options.write(true).create(create).truncate(false);
  #[cfg(unix)]
  {
    use std::os::unix::fs::OpenOptionsExt;
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
  }
  let file = options.open(path)?;
  if file.metadata()?.is_file() {
    Ok(file)
  } else {
    Err(std::io::Error::other(format!(
      "{} is not a regular file",
      path.display()
    )))
  }
}

/// Removes, at most once per [`PRUNE_EVERY`], the cache directories of other builds or trees in
/// `base` that have gone unused for [`PRUNE_AFTER`] ([`sweep`]). One process sweeps at a time
/// ([`PRUNE_LOCK`]); a cache directory this user does not own, or one another user could write to,
/// is left alone. `base` need only be this user's: it is made under the umask, often group-writable,
/// so the sweep's own files are in the private [`BINARIES`].
fn prune(base: &Path, current: &Path) {
  let binaries = base.join(BINARIES);
  let last_prune = binaries.join(LAST_PRUNE);
  if !owned_by_user(base) || age(&last_prune).is_some_and(|age| age < PRUNE_EVERY) {
    return;
  }
  if private_dir(&binaries).is_err() {
    return;
  }
  let Ok(lock) = open_to_lock(&binaries.join(PRUNE_LOCK), true) else {
    return;
  };
  if lock.try_lock().is_err()
    || age(&last_prune).is_some_and(|age| age < PRUNE_EVERY)
    || !touch_if_stale(&last_prune)
  {
    return;
  }
  sweep(base, current, std::time::SystemTime::now());
}

/// Whether `path` is a directory of this user's, not a symbolic link.
#[cfg(unix)]
fn owned_by_user(path: &Path) -> bool {
  use std::os::unix::fs::MetadataExt;
  std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir() && meta.uid() == user_id())
}
/// No ownership to check off Unix.
#[cfg(not(unix))]
fn owned_by_user(path: &Path) -> bool { path.is_dir() }

/// Removes from `base`, as of `now`: the cache directories other than `current` unused for
/// [`PRUNE_AFTER`], except the [`KEEP_NEWEST`] last used; the executables' digests
/// ([`executable_digest`]) unread for as long; and the trash a pruner killed mid-removal left. A
/// cache directory is one named as a key ([`is_cache_key`]) holding only what the cache writes
/// ([`holds_only_cache_files`]): `$LATEXML_FORMAT_CACHE` may name a directory holding more.
fn sweep(base: &Path, current: &Path, now: std::time::SystemTime) {
  let older_than = |time: Option<std::time::SystemTime>, lapse: Duration| {
    time.is_some_and(|time| now.duration_since(time).is_ok_and(|age| age > lapse))
  };
  let Ok(entries) = std::fs::read_dir(base) else {
    return;
  };
  let mut caches = Vec::new();
  for entry in entries.flatten() {
    let path = entry.path();
    let Some(name) = entry.file_name().to_str().map(str::to_string) else {
      continue;
    };
    if !private_to_user(&path) || path == current {
      continue;
    }
    if name == BINARIES {
      for memo in std::fs::read_dir(&path).into_iter().flatten().flatten() {
        let memo_name = memo.file_name();
        let memo_name = memo_name.to_string_lossy();
        // A digest (`<identity>`, `<identity>.<pid>.partial`), not the sweep's own files.
        let digest = memo_name.split('.').next().is_some_and(|identity| {
          identity.len() == 32 && identity.bytes().all(|b| b.is_ascii_hexdigit())
        });
        if digest && older_than(memo.metadata().and_then(|m| m.modified()).ok(), PRUNE_AFTER) {
          let _ = std::fs::remove_file(memo.path());
        }
      }
    } else if let Some(trashed) = name.strip_prefix(TRASH) {
      // `<removal time>-<pid>-<key>`, holding what is left of a cache directory.
      let removed = trashed
        .split_once('-')
        .and_then(|(secs, rest)| Some((secs.parse::<u64>().ok()?, rest.split_once('-')?)))
        .filter(|(_, (pid, key))| pid.parse::<u32>().is_ok() && is_cache_key(key))
        .map(|(secs, _)| std::time::UNIX_EPOCH + Duration::from_secs(secs));
      if removed.is_some()
        && older_than(removed, TRASH_LAPSE)
        && holds_only_cache_files_or_nothing(&path)
      {
        let _ = std::fs::remove_dir_all(&path);
      }
    } else if is_cache_key(&name) && holds_only_cache_files(&path) {
      caches.push((last_used(&path), path, name));
    }
  }
  caches.sort_by_key(|cache| std::cmp::Reverse(cache.0));
  for (used, dir, name) in caches.into_iter().skip(KEEP_NEWEST) {
    if older_than(used, PRUNE_AFTER) {
      remove_cache(base, &dir, &name, now, |dir| {
        older_than(last_used(dir), PRUNE_AFTER)
      });
    }
  }
}

/// Whether the trashed directory `dir` holds nothing but files the cache writes: a pruner removes
/// some of them before it is killed.
fn holds_only_cache_files_or_nothing(dir: &Path) -> bool {
  std::fs::read_dir(dir).is_ok_and(|mut entries| {
    entries.all(|entry| {
      entry.is_ok_and(|entry| {
        entry.file_type().is_ok_and(|kind| kind.is_file())
          && entry.file_name().to_str().is_some_and(is_cache_file)
      })
    })
  })
}

/// Removes the cache directory `dir` (named `name`, in `base`) if no process holds its [`LOCK`] or
/// [`IN_USE`] and it is still `unused` under them; renamed into the trash first, so no process
/// finds it half removed.
fn remove_cache(
  base: &Path,
  dir: &Path,
  name: &str,
  now: std::time::SystemTime,
  unused: impl Fn(&Path) -> bool,
) {
  // Not created: opening a file the directory lacks would make it look new. A directory without an
  // `.inuse` has no process holding it (a version before it never makes one).
  let Ok(lock) = open_to_lock(&dir.join(LOCK), false) else {
    return;
  };
  if lock.try_lock().is_err() {
    return;
  }
  // Any other failure (no permission, a link) counts as held.
  let in_use = match open_to_lock(&dir.join(IN_USE), false) {
    Ok(in_use) => Some(in_use),
    Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
    Err(_) => return,
  };
  if in_use
    .as_ref()
    .is_some_and(|in_use| in_use.try_lock().is_err())
    || !unused(dir)
  {
    return;
  }
  let removed = now
    .duration_since(std::time::UNIX_EPOCH)
    .map_or(0, |since| since.as_secs());
  let trash = base.join(format!("{TRASH}{removed}-{}-{name}", std::process::id()));
  // Windows does not rename a directory any process has a file open in: ours are closed first, and
  // one taken since stops the rename. Elsewhere the locks are held across it.
  let locks = (lock, in_use);
  #[cfg(windows)]
  drop(locks);
  let renamed = std::fs::rename(dir, &trash).is_ok();
  #[cfg(not(windows))]
  drop(locks);
  // The contents are checked again in the trash: a file put in `dir` since the sweep looked stays,
  // and the trash with it.
  if renamed && holds_only_cache_files_or_nothing(&trash) {
    let _ = std::fs::remove_dir_all(&trash);
  }
}

/// The cache's `kind` dump for this tree and its year, if this user built it: a dump is loaded as
/// the format, so one in a directory or file another user could have written is not used.
fn cached_dump(dir: &Path, kind: &str, year: u32) -> Option<(PathBuf, u32)> {
  if !trusted_dir(dir) {
    return None;
  }
  dump_paths::resolve_versioned_in_dir(dir, kind, Some(year))
    .filter(|(path, _)| private_to_user(path))
}

/// The failure an earlier build of the `kind` format into `dir` recorded, if its mark has not lapsed
/// ([`FAILED_LAPSE`]); a lapsed mark is removed (no count is kept beside a mark, see `mark_failed`).
fn failed_before(dir: &Path, kind: &str) -> Option<String> {
  let path = kind_file(dir, FAILED, kind);
  let reason = std::fs::read_to_string(&path).ok()?;
  let lapsed = std::fs::metadata(&path)
    .and_then(|meta| meta.modified())
    .ok()
    .and_then(|marked| marked.elapsed().ok())
    .is_some_and(|age| age > FAILED_LAPSE);
  if lapsed {
    let _ = std::fs::remove_file(&path);
    return None;
  }
  Some(failure_message(&path, &reason))
}

/// Takes `dir`'s build lock, waiting up to [`LOCK_WAIT`] for a process building there.
fn lock_dir(dir: &Path) -> Result<std::fs::File, String> {
  let file = open_to_lock(&dir.join(LOCK), true)
    .map_err(|e| format!("cannot lock {}: {e}", dir.display()))?;
  let deadline = Instant::now() + LOCK_WAIT;
  loop {
    match file.try_lock() {
      Ok(()) => return Ok(file),
      Err(std::fs::TryLockError::WouldBlock) if Instant::now() < deadline => {
        std::thread::sleep(Duration::from_millis(100));
      },
      Err(std::fs::TryLockError::WouldBlock) => {
        return Err(format!(
          "another process has been building into {} for {} s",
          dir.display(),
          LOCK_WAIT.as_secs()
        ));
      },
      Err(std::fs::TryLockError::Error(e)) => {
        return Err(format!("cannot lock {}: {e}", dir.display()));
      },
    }
  }
}

/// The file this process's build writes the `kind` dump into, beside its final name in `dir`.
fn partial_dump(dir: &Path, kind: &str, year: u32) -> PathBuf {
  dir.join(format!(
    ".{}.{}.partial",
    dump_paths::dump_filename(kind, year),
    std::process::id()
  ))
}

/// Removes the partial dumps killed builds left in `dir`.
fn remove_partial_dumps(dir: &Path) {
  let Ok(entries) = std::fs::read_dir(dir) else {
    return;
  };
  for entry in entries.flatten() {
    if entry.file_name().to_string_lossy().ends_with(".partial") {
      let _ = std::fs::remove_file(entry.path());
    }
  }
}

/// Builds the `kind` dump into `dir` as `--init` does, on a thread of its own: the engine's state is
/// per thread, so the build starts from a fresh one, leaves the caller's untouched, and is released
/// when it ends. Like fmtutil, it runs in a directory holding no TeX files — `dir` — as kpathsea
/// searches `.` first and a document's own copy of a format file (`./expl3-code.tex`) must not go
/// into the format; the working directory is the process's, so it is `dir` for every thread until
/// the build ends, whatever the outcome. As `tools/make_formats.sh` does, a build that logs an
/// error or a fatal one is not kept. Written beside its final name and renamed, so a concurrent
/// reader never sees half a dump.
fn build(kind: &'static str, year: u32, dir: &Path) -> Result<(), String> {
  let dest = dir.join(dump_paths::dump_filename(kind, year));
  let partial = partial_dump(dir, kind, year);
  let partial_name = partial.to_string_lossy().into_owned();
  let init_file = if kind == "latex" {
    "latex.ltx"
  } else {
    "plain.tex"
  };
  let previous = std::env::current_dir().map_err(|e| format!("no working directory: {e}"))?;
  let workdir = dir.to_path_buf();
  let joined = std::thread::Builder::new()
    .name(format!("{kind}-format"))
    .stack_size(256 * 1024 * 1024)
    .spawn(move || -> Result<(), String> {
      dump_paths::set_building_format(true);
      std::env::set_current_dir(&workdir)
        .map_err(|e| format!("cannot enter {}: {e}", workdir.display()))?;
      let opts = latexml_core::common::Config {
        bindings_dispatch: Some(std::rc::Rc::new(latexml_package::dispatch)),
        extra_bindings_dispatch: Some(std::rc::Rc::new(latexml_contrib::dispatch)),
        ..latexml_core::common::Config::default()
      };
      let mut converter = crate::converter::Converter::from_config(opts.clone());
      let result = converter
        .prepare_session(&opts)
        .map_err(|e| format!("cannot prepare the {kind} format build: {e}"))
        .and_then(|()| crate::ini_tex::dump_format(&mut converter, init_file, Some(&partial_name)))
        .and_then(|_| {
          let counts = latexml_core::common::error::snapshot_report_counts();
          if counts.fatal || counts.error > 0 {
            Err(format!(
              "building the {kind} format logged {} error(s){}",
              counts.error,
              if counts.fatal { " and a fatal one" } else { "" }
            ))
          } else {
            Ok(())
          }
        });
      drop(converter);
      latexml_core::reset_thread_engine();
      result
    })
    .map_err(|e| format!("cannot start the {kind} format build: {e}"))?
    .join();
  let returned = std::env::set_current_dir(&previous);
  let built = joined
    .map_err(|_| format!("the {kind} format build panicked"))
    .and_then(|built| built)
    .and_then(|()| returned.map_err(|e| format!("cannot return to {}: {e}", previous.display())))
    .and_then(|()| publish(kind, &partial, &dest));
  if built.is_err() {
    let _ = std::fs::remove_file(&partial);
  }
  built
}

/// Publishes the finished `kind` dump at `partial` as `dest`. The build's [`IN_FLIGHT`] record is
/// cleared under the same lock as the rename: an interrupt in between would put the attempt note
/// from before the build back beside the finished dump; one now waits, and finds nothing to undo.
fn publish(kind: &str, partial: &Path, dest: &Path) -> Result<(), String> {
  publish_read_only(partial)
    .map_err(|e| format!("cannot set the {kind} dump's permissions: {e}"))?;
  let mut slot = IN_FLIGHT.lock().unwrap_or_else(PoisonError::into_inner);
  std::fs::rename(partial, dest)
    .map_err(|e| format!("cannot move the {kind} dump to {}: {e}", dest.display()))?;
  *slot = None;
  Ok(())
}

#[cfg(test)]
mod tests {
  use super::*;

  /// The tests share the process's [`IN_FLIGHT`] record: one at a time under `cargo test`.
  static SERIAL: Mutex<()> = Mutex::new(());

  /// An interrupted build is undone (issue 988): its attempt note goes back to what it held before
  /// the build (none, or the count of earlier builds that did not succeed) and its partial dump is
  /// removed, so the next process builds the format again instead of counting the interrupted build
  /// towards marking it failed.
  #[test]
  fn an_interrupted_build_is_undone() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let dir = tempfile::tempdir().expect("create tempdir");
    let dir = dir.path();
    for before in [None, Some("1\tbuilding the latex format logged 3 error(s)")] {
      if let Some(text) = before {
        std::fs::write(kind_file(dir, ATTEMPTS, "latex"), text).expect("write the earlier note");
      }
      let count = previous_attempts(dir, "latex").0 + 1;
      let before_build = attempts_text(dir, "latex");
      note_attempt(
        dir,
        "latex",
        count,
        "the latex format build died with its process",
      )
      .expect("note the attempt");
      let partial = partial_dump(dir, "latex", 2025);
      std::fs::write(&partial, "half a dump").expect("write the partial dump");
      set_in_flight(Some(InFlight {
        attempts: kind_file(dir, ATTEMPTS, "latex"),
        before:   before_build,
        partial:  partial.clone(),
      }));
      assert!(cancel_in_flight_build());
      assert_eq!(attempts_text(dir, "latex").as_deref(), before);
      assert!(!partial.exists(), "the partial dump stayed");
      assert!(!cancel_in_flight_build(), "a build is undone once");
    }
  }

  /// A published dump is no longer the build's to undo: an interrupt after the rename used to put
  /// the attempt note from before the build back beside the finished dump (CLIHARD 1b).
  #[test]
  fn a_published_build_is_not_undone() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let dir = tempfile::tempdir().expect("create tempdir");
    let dir = dir.path();
    let before = "1\tbuilding the latex format logged 3 error(s)";
    std::fs::write(kind_file(dir, ATTEMPTS, "latex"), before).expect("write the earlier note");
    note_attempt(
      dir,
      "latex",
      2,
      "the latex format build died with its process",
    )
    .expect("note the attempt");
    let partial = partial_dump(dir, "latex", 2025);
    std::fs::write(&partial, "a dump").expect("write the dump");
    set_in_flight(Some(InFlight {
      attempts: kind_file(dir, ATTEMPTS, "latex"),
      before:   Some(before.to_string()),
      partial:  partial.clone(),
    }));
    let dest = dir.join(dump_paths::dump_filename("latex", 2025));
    publish("latex", &partial, &dest).expect("publish");
    assert!(!cancel_in_flight_build(), "the published build was undone");
    assert_eq!(
      attempts_text(dir, "latex").as_deref(),
      Some("2\tthe latex format build died with its process")
    );
    assert!(dest.is_file());
  }

  /// An executable of `len` bytes from `seed`, at `dir/name`.
  fn executable(dir: &Path, name: &str, seed: u8, len: usize) -> PathBuf {
    let path = dir.join(name);
    let bytes: Vec<u8> = (0..len)
      .map(|i| (i as u8).wrapping_mul(31) ^ seed)
      .collect();
    std::fs::write(&path, bytes).expect("write the executable");
    path
  }

  /// Sets the modification time of the file or directory at `path` (`std::fs::set_times` opens a directory with backup
  /// semantics on Windows, and asks for write-attributes access, which a read-only handle lacks there).
  fn set_mtime(path: &Path, time: std::time::SystemTime) {
    std::fs::set_times(path, std::fs::FileTimes::new().set_modified(time))
      .unwrap_or_else(|e| panic!("set the time of {}: {e}", path.display()));
  }

  /// A copy of the binary, with a modification time of its own, has the original's key (issue 1023:
  /// the same binary run from two paths built its formats twice; red on c5ca6e2ae1f, whose key held
  /// the executable's size and modification time). Each file is hashed once, then found by its
  /// identity in `.binaries`.
  #[test]
  fn a_copied_binary_keeps_its_cache_key() {
    let base = tempfile::tempdir().expect("create tempdir");
    let bin = tempfile::tempdir().expect("create tempdir");
    let original = executable(bin.path(), "latexml_oxide", 1, 3 << 20);
    let copy = bin.path().join("copy");
    std::fs::copy(&original, &copy).expect("copy the executable");
    set_mtime(
      &copy,
      std::time::SystemTime::now() - Duration::from_secs(3600),
    );
    let digest = executable_digest(base.path(), &original).expect("hash the original");
    assert_eq!(
      executable_digest(base.path(), &copy).expect("hash the copy"),
      digest
    );
    let memos = std::fs::read_dir(base.path().join(BINARIES))
      .expect("read the digests")
      .count();
    assert_eq!(memos, 2, "one digest per file");
    // Read back, not hashed again (a digest written under a 002 umask was not trusted).
    let identity = file_identity(&original, &std::fs::metadata(&original).expect("stat"));
    let memo = base.path().join(BINARIES).join(identity);
    assert!(
      private_to_user(&memo),
      "the digest is written for this user alone"
    );
    let remembered = "ab".repeat(32);
    std::fs::remove_file(&memo).expect("remove the digest");
    std::fs::write(&memo, &remembered).expect("write the digest");
    publish_read_only(&memo).expect("publish the digest");
    assert_eq!(
      executable_digest(base.path(), &original).expect("hash the original again"),
      remembered
    );
    // One another user could write is not.
    #[cfg(unix)]
    {
      use std::os::unix::fs::PermissionsExt;
      std::fs::set_permissions(&memo, std::fs::Permissions::from_mode(0o666)).expect("chmod");
      assert_eq!(
        executable_digest(base.path(), &original).expect("hash the original again"),
        digest
      );
    }
  }

  /// Two builds of one size and modification time have keys of their own, as a packager that gives
  /// every file one time makes them (Nix's 1970 mtime; red on c5ca6e2ae1f: one key, so one build
  /// loaded the other's dump).
  #[test]
  fn builds_of_one_size_and_time_have_their_own_cache_keys() {
    let base = tempfile::tempdir().expect("create tempdir");
    let bin = tempfile::tempdir().expect("create tempdir");
    let nix_time = std::time::UNIX_EPOCH + Duration::from_secs(1);
    let one = executable(bin.path(), "one", 1, 1 << 20);
    let two = executable(bin.path(), "two", 2, 1 << 20);
    set_mtime(&one, nix_time);
    set_mtime(&two, nix_time);
    assert_ne!(
      executable_digest(base.path(), &one).expect("hash one"),
      executable_digest(base.path(), &two).expect("hash two")
    );
  }

  /// `$LATEXML_FORMAT_CACHE` places the cache, before `$XDG_CACHE_HOME` and `$HOME`; a relative
  /// `$XDG_CACHE_HOME` is passed over (issue 1023's workaround keeps working).
  #[test]
  fn latexml_format_cache_places_the_cache() {
    // An absolute path on this platform: `/x` on Unix, `C:\x` on Windows (where `/x` has no drive,
    // so `$XDG_CACHE_HOME=/x` would be passed over as relative).
    let abs = |unix: &str| {
      if cfg!(windows) {
        PathBuf::from(format!("C:{}", unix.replace('/', "\\")))
      } else {
        PathBuf::from(unix)
      }
    };
    let env = |vars: Vec<(&'static str, PathBuf)>| {
      move |name: &str| {
        vars
          .iter()
          .find(|(var, _)| *var == name)
          .map(|(_, value)| value.clone().into_os_string())
      }
    };
    let all = vec![
      ("LATEXML_FORMAT_CACHE", abs("/pinned/cache")),
      ("XDG_CACHE_HOME", abs("/xdg")),
      ("HOME", abs("/home/u")),
    ];
    assert_eq!(
      cache_base(env(all.clone()), |_| true).expect("place the cache"),
      abs("/pinned/cache")
    );
    assert_eq!(
      cache_base(env(all[1..].to_vec()), |_| true).expect("place the cache"),
      abs("/xdg").join("latexml-oxide").join("formats")
    );
    assert_eq!(
      cache_base(
        env(vec![
          ("XDG_CACHE_HOME", PathBuf::from("xdg")),
          ("HOME", abs("/home/u"))
        ]),
        |_| true
      )
      .expect("place the cache"),
      abs("/home/u")
        .join(".cache")
        .join("latexml-oxide")
        .join("formats")
    );
  }

  /// A user's cache directory this user cannot make or write is passed over for the next, and the
  /// temp dir's last: `HOME=/` under `docker run --user`, whose `/.cache` cannot be made. A file where
  /// a directory is wanted stands in for `/`, as nothing can be made under it whoever runs the test.
  /// `$LATEXML_FORMAT_CACHE` is kept as given.
  #[test]
  fn an_unusable_cache_home_falls_back_to_the_temp_dir() {
    let scratch = tempfile::tempdir().expect("tempdir");
    let blocked = scratch.path().join("blocked");
    std::fs::write(&blocked, "").expect("write the file");
    let home = scratch.path().join("home");
    std::fs::create_dir(&home).expect("make the home");
    let env = |vars: Vec<(&'static str, PathBuf)>| {
      move |name: &str| {
        vars
          .iter()
          .find(|(var, _)| *var == name)
          .map(|(_, value)| value.clone().into_os_string())
      }
    };
    let temp = std::env::temp_dir().join(format!("latexml-oxide-formats-{}", user_id()));
    let place = |vars| cache_base(env(vars), usable_base).expect("place the cache");
    assert_eq!(place(vec![("HOME", blocked.clone())]), temp);
    assert_eq!(
      place(vec![
        ("XDG_CACHE_HOME", blocked.clone()),
        ("HOME", blocked.clone())
      ]),
      temp
    );
    let in_home = home.join(".cache").join("latexml-oxide").join("formats");
    assert_eq!(
      place(vec![
        ("XDG_CACHE_HOME", blocked.clone()),
        ("HOME", home.clone())
      ]),
      in_home
    );
    assert!(
      in_home.is_dir(),
      "the usable home's cache directory is made"
    );
    assert_eq!(
      place(vec![
        ("LATEXML_FORMAT_CACHE", blocked.join("pinned")),
        ("HOME", home.clone())
      ]),
      blocked.join("pinned")
    );
    #[cfg(unix)]
    {
      use std::os::unix::fs::{PermissionsExt, symlink};
      // A home whose `.cache` links to a directory elsewhere keeps it; one whose link dangles does not.
      let linked = scratch.path().join("linked");
      let elsewhere = scratch.path().join("elsewhere");
      std::fs::create_dir_all(&linked).expect("make the linked home");
      std::fs::create_dir(&elsewhere).expect("make the link's target");
      symlink(&elsewhere, linked.join(".cache")).expect("link the cache");
      let through_link = linked.join(".cache").join("latexml-oxide").join("formats");
      assert_eq!(place(vec![("HOME", linked)]), through_link);
      let dangling = scratch.path().join("dangling");
      std::fs::create_dir(&dangling).expect("make the dangling home");
      symlink(scratch.path().join("gone"), dangling.join(".cache")).expect("link to nothing");
      assert_eq!(place(vec![("HOME", dangling)]), temp);
      // A home this user cannot write (the superuser can).
      if user_id() != 0 {
        let read_only = scratch.path().join("read_only");
        std::fs::create_dir(&read_only).expect("make the read-only home");
        std::fs::set_permissions(&read_only, std::fs::Permissions::from_mode(0o500))
          .expect("make it read-only");
        assert_eq!(place(vec![("HOME", read_only.clone())]), temp);
        std::fs::set_permissions(&read_only, std::fs::Permissions::from_mode(0o700))
          .expect("make it writable again");
      }
    }
    // `HOME=/` itself, its `/.cache` reported unusable rather than made.
    if cfg!(unix) {
      let only_scratch = |dir: &Path| dir.starts_with(scratch.path()) && usable_base(dir);
      assert_eq!(
        cache_base(env(vec![("HOME", PathBuf::from("/"))]), only_scratch).expect("place the cache"),
        temp
      );
    }
  }

  /// A cache key (`<version>-<build>-<tree>`) with the build `n`.
  fn key(version: &str, n: u64) -> String { format!("{version}-{n:016x}-00000001-0000abcd") }

  /// `days` ago.
  fn days_ago(days: u64) -> std::time::SystemTime {
    std::time::SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60)
  }

  /// A cache directory `name` in `base`, last used `days` ago (`None`: never stamped, so as old as
  /// the directory).
  fn cache(base: &Path, name: &str, days: Option<u64>) -> PathBuf {
    let dir = base.join(name);
    private_dir(&dir).expect("create the cache directory");
    std::fs::write(dir.join(LOCK), "").expect("write the lock");
    if let Some(days) = days {
      let stamp = dir.join(LAST_USED);
      std::fs::write(&stamp, "").expect("write the stamp");
      set_mtime(&stamp, days_ago(days));
    }
    dir
  }

  /// Names of cache directories, old and new, and names that are not (issue 1023 review B1).
  #[test]
  fn only_cache_keys_name_cache_directories() {
    let version = crate::identity::VERSION;
    for name in [
      key(version, 0xda9a63d0ed92e3af),
      key("0.8.1-rc6", 7),
      // An unreadable executable's (`build_key`), and the key before issue 1023 (size, mtime).
      "0.8.1-m482b030.1870c1d8a2b1c000-7d8eda0f-3d2c3c06".to_string(),
      "0.8.0-482b030-1870c1d8a2b1c000-7d8eda0f-3d2c3c06-a418eeb3".to_string(),
      "0.8.0--7d8eda0f".to_string(),
      // A tree with every file of `dump_paths::format_sources`.
      format!("0.8.1-da9a63d0ed92e3af{}", "-7d8eda0f".repeat(6)),
    ] {
      assert!(is_cache_key(&name), "{name}");
    }
    for name in [
      "2023-notes",
      "0.9.1-x-0",
      "notes",
      "0.8.1-da9a63d0ed92e3af",
      "0.8.1-da9a63d0ed92e3af-7d8eda0",
      "v0.8.1-da9a63d0ed92e3af-7d8eda0f",
      "0.8.1-DA9A63D0ED92E3AF-7D8EDA0F",
    ] {
      assert!(!is_cache_key(name), "{name}");
    }
    for name in [
      ".lock",
      ".last_used",
      ".inuse",
      ".attempts.latex",
      ".failed.plain",
      ".failed",
      "latex.2025.dump.txt",
      ".plain.2025.dump.txt.4242.partial",
    ] {
      assert!(is_cache_file(name), "{name}");
    }
    for name in [
      "thesis.txt",
      "latex.dump.txt",
      "beamer.2025.dump.txt",
      ".attempts.beamer",
      ".latex.2025.dump.txt.partial",
    ] {
      assert!(!is_cache_file(name), "{name}");
    }
  }

  /// An executable this user cannot read (installed 0711) keys its cache by its size and
  /// modification time, as before issue 1023, under a name no digest takes (review S4: it had no
  /// cache at all, its build marked failed at every run).
  #[test]
  fn an_unreadable_executable_keeps_a_cache_key() {
    let bin = tempfile::tempdir().expect("create tempdir");
    let exe = executable(bin.path(), "latexml_oxide", 1, 1 << 10);
    let unreadable = |_: &Path| Err("cannot read it: Permission denied".to_string());
    let key = build_key(&exe, unreadable).expect("a key from the file's metadata");
    assert!(key.starts_with('m'), "{key}");
    assert_eq!(
      build_key(&exe, unreadable).expect("again"),
      key,
      "the key is stable"
    );
    assert!(is_cache_key(&format!("0.8.1-{key}-00000001")), "{key}");
    let digest = executable_digest(bin.path(), &exe).expect("hash it");
    assert_eq!(
      build_key(&exe, |_| Ok(digest.clone())).expect("a digest key"),
      digest[..16]
    );
    assert!(build_key(&bin.path().join("gone"), unreadable).is_err());
  }

  /// The sweep removes the cache directories of other builds or trees unused for 30 days, but the
  /// three last used; never the current one, however old its stamp, nor a new one with no stamp yet,
  /// nor a directory the cache did not make; and the trash a killed pruner left an hour after its
  /// removal.
  #[test]
  fn caches_unused_for_a_month_are_pruned() {
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    let current = cache(base, &key("0.8.1", 1), Some(90));
    let new = cache(base, &key("0.8.1", 2), None);
    let kept = cache(base, &key("0.8.0", 40), Some(40));
    let pruned: Vec<PathBuf> = [50, 60, 70]
      .iter()
      .map(|days| cache(base, &key("0.7.6", *days), Some(*days)))
      .collect();
    let recent = cache(base, &key("0.8.0", 1), Some(1));
    let theirs = base.join("notes");
    private_dir(&theirs).expect("create a directory of the user's");
    std::fs::write(theirs.join(LOCK), "").expect("write a file of the user's");
    set_mtime(&theirs, std::time::UNIX_EPOCH + Duration::from_secs(1));
    let removed = days_ago(0) - Duration::from_secs(2 * 60 * 60);
    let since = |time: std::time::SystemTime| {
      time
        .duration_since(std::time::UNIX_EPOCH)
        .expect("after 1970")
        .as_secs()
    };
    let trash = base.join(format!("{TRASH}{}-1-{}", since(removed), key("0.7.4", 1)));
    private_dir(&trash).expect("create the trash");
    // Trashed less than an hour ago, though the directory itself is old (a rename keeps its time).
    let fresh_trash = base.join(format!(
      "{TRASH}{}-1-{}",
      since(days_ago(0)),
      key("0.7.4", 2)
    ));
    private_dir(&fresh_trash).expect("create the trash");
    set_mtime(&fresh_trash, days_ago(60));
    // In `.binaries`, a digest unread for 30 days goes; the sweep's own lock and stamp stay, however
    // old (removing a held `.prune.lock` would let a second sweep run).
    let binaries = base.join(BINARIES);
    private_dir(&binaries).expect("create the digests");
    let [old_digest, digest, prune_lock, last_prune] =
      [&"a".repeat(32), &"b".repeat(32), PRUNE_LOCK, LAST_PRUNE].map(|name| binaries.join(name));
    for (file, days) in [
      (&old_digest, 40),
      (&digest, 1),
      (&prune_lock, 90),
      (&last_prune, 90),
    ] {
      std::fs::write(file, "").expect("write the file");
      set_mtime(file, days_ago(days));
    }
    sweep(base, &current, std::time::SystemTime::now());
    assert!(!old_digest.exists(), "a digest unread for 40 days was kept");
    for file in [&digest, &prune_lock, &last_prune] {
      assert!(file.is_file(), "{} was removed", file.display());
    }
    // The three last used of the others are `new`, `recent` and `kept`.
    for dir in [&current, &new, &recent, &kept, &theirs, &fresh_trash] {
      assert!(dir.is_dir(), "{} was pruned", dir.display());
    }
    for dir in pruned.iter().chain([&trash]) {
      assert!(!dir.exists(), "{} was kept", dir.display());
    }
  }

  /// Only a directory named as a cache key and holding nothing but what the cache writes is pruned
  /// (review B1: a user's `2023-notes/` holding a `.lock` beside `thesis.txt`, in the directory
  /// `$LATEXML_FORMAT_CACHE` named, was removed with what it held); a user's `.trash-` directory is
  /// not the cache's trash.
  #[test]
  fn only_the_caches_own_directories_are_pruned() {
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    let current = cache(base, &key("0.8.1", 1), None);
    for i in 0..KEEP_NEWEST as u64 {
      cache(base, &key("0.9.0", 10 + i), Some(i));
    }
    let notes = cache(base, "2023-notes", Some(300));
    std::fs::write(notes.join("thesis.txt"), "a thesis").expect("write the user's file");
    let only_cache_files = cache(base, "0.9.1-x-0", Some(300));
    let beside = cache(base, &key("0.7.0", 1), Some(300));
    std::fs::write(beside.join("thesis.txt"), "a thesis").expect("write the user's file");
    let nested = cache(base, &key("0.7.0", 2), Some(300));
    private_dir(&nested.join("drafts")).expect("create the user's directory");
    let their_trash = base.join(format!("{TRASH}notes"));
    private_dir(&their_trash).expect("create the user's directory");
    std::fs::write(their_trash.join("thesis.txt"), "a thesis").expect("write the user's file");
    set_mtime(&their_trash, std::time::UNIX_EPOCH + Duration::from_secs(1));
    let named_as_trash = base.join(format!("{TRASH}1-1-{}", key("0.7.0", 4)));
    private_dir(&named_as_trash).expect("create the user's directory");
    std::fs::write(named_as_trash.join("thesis.txt"), "a thesis").expect("write the user's file");
    let pruned = cache(base, &key("0.7.0", 3), Some(300));
    sweep(base, &current, std::time::SystemTime::now());
    for dir in [
      &notes,
      &only_cache_files,
      &beside,
      &nested,
      &their_trash,
      &named_as_trash,
    ] {
      assert!(dir.is_dir(), "{} was pruned", dir.display());
    }
    assert!(notes.join("thesis.txt").is_file());
    assert!(beside.join("thesis.txt").is_file());
    assert!(!pruned.exists(), "the cache's own directory was kept");
  }

  /// A cache directory a process holds the lock of — building into it, or stamping it — or holds
  /// in use is not pruned, however old its stamp.
  #[test]
  fn a_locked_cache_is_not_pruned() {
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    let current = cache(base, &key("0.8.1", 1), None);
    let others: Vec<PathBuf> = (0..KEEP_NEWEST as u64)
      .map(|i| cache(base, &key("0.8.1", 10 + i), None))
      .collect();
    let locked = cache(base, &key("0.7.6", 1), Some(60));
    let held = std::fs::File::open(locked.join(LOCK)).expect("open the lock");
    held.lock_shared().expect("take the lock");
    sweep(base, &current, std::time::SystemTime::now());
    assert!(locked.is_dir(), "the locked cache was pruned");
    drop(held);
    sweep(base, &current, std::time::SystemTime::now());
    assert!(!locked.exists(), "the cache, unlocked, was kept");
    assert!(others.iter().all(|dir| dir.is_dir()));
  }

  /// A cache directory a running process holds `.inuse` of is not pruned, however old its stamp
  /// (review S3: a `--server` reads its dumps again for each conversion).
  #[test]
  fn a_cache_in_use_is_not_pruned() {
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    let current = cache(base, &key("0.8.1", 1), None);
    for i in 0..KEEP_NEWEST as u64 {
      cache(base, &key("0.8.1", 10 + i), None);
    }
    let in_use = cache(base, &key("0.7.6", 1), Some(60));
    let held = hold_in_use(&in_use).expect("hold it in use");
    sweep(base, &current, std::time::SystemTime::now());
    assert!(in_use.is_dir(), "the cache in use was pruned");
    drop(held);
    #[cfg(unix)]
    a_moved_file_is_not_the_directorys(base);
    sweep(base, &current, std::time::SystemTime::now());
    assert!(!in_use.exists(), "the cache, no longer in use, was kept");
  }

  #[cfg(unix)]
  fn a_moved_file_is_not_the_directorys(base: &Path) {
    // A lock taken on a file since moved to the trash is not the directory's (Gemini, FMTCACHEKEY:
    // a pruner may rename the directory between a reader's open and its lock).
    let moved = cache(base, &key("0.7.6", 2), None);
    let file = std::fs::File::create(moved.join(IN_USE)).expect("open .inuse");
    assert!(same_file(&file, &moved.join(IN_USE)));
    std::fs::rename(&moved, base.join("moved")).expect("move it");
    std::fs::create_dir(&moved).expect("make it again");
    std::fs::write(moved.join(IN_USE), "").expect("write .inuse");
    assert!(
      !same_file(&file, &moved.join(IN_USE)),
      "a moved file is the directory's"
    );
    std::fs::remove_dir_all(&moved).expect("remove it");
  }

  /// A cache directory whose `.inuse` the pruner cannot open counts as held, never as idle.
  #[cfg(unix)]
  #[test]
  fn a_cache_whose_use_cannot_be_read_is_not_pruned() {
    use std::os::unix::fs::PermissionsExt;
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    let current = cache(base, &key("0.8.1", 1), None);
    for i in 0..KEEP_NEWEST as u64 {
      cache(base, &key("0.8.1", 10 + i), None);
    }
    let unreadable = cache(base, &key("0.7.6", 1), Some(60));
    let in_use = unreadable.join(IN_USE);
    std::fs::write(&in_use, "").expect("write .inuse");
    std::fs::set_permissions(&in_use, std::fs::Permissions::from_mode(0o000)).expect("chmod");
    sweep(base, &current, std::time::SystemTime::now());
    assert!(
      unreadable.is_dir(),
      "a cache whose .inuse could not be opened was pruned"
    );
    std::fs::set_permissions(&in_use, std::fs::Permissions::from_mode(0o644)).expect("chmod");
  }

  /// A cache directory with no stamp (a version before it) counts as used when its dump was last
  /// read, though the directory is old (review S3).
  #[test]
  fn an_unstamped_cache_read_lately_is_not_pruned() {
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    let current = cache(base, &key("0.8.1", 1), None);
    for i in 0..KEEP_NEWEST as u64 {
      cache(base, &key("0.8.1", 10 + i), Some(i));
    }
    let unstamped = |n: u64, read: std::time::SystemTime| {
      let dir = cache(base, &key("0.8.0", n), None);
      let dump = dir.join("latex.2025.dump.txt");
      std::fs::write(&dump, "a dump").expect("write the dump");
      std::fs::File::options()
        .write(true)
        .open(&dump)
        .and_then(|file| {
          file.set_times(
            std::fs::FileTimes::new()
              .set_accessed(read)
              .set_modified(days_ago(90)),
          )
        })
        .expect("set the dump's times");
      set_mtime(&dir, days_ago(90));
      dir
    };
    let read_lately = unstamped(1, days_ago(2));
    let unread = unstamped(2, days_ago(60));
    sweep(base, &current, std::time::SystemTime::now());
    assert!(read_lately.is_dir(), "the cache read lately was pruned");
    assert!(!unread.exists(), "the cache unread for 60 days was kept");
  }

  /// A process prunes the cache once a day, in a cache it owns though the umask made it
  /// group-writable (0775; a check for a private base kept it from ever pruning there).
  #[cfg(unix)]
  #[test]
  fn the_cache_is_pruned_once_a_day() {
    use std::os::unix::fs::PermissionsExt;
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    std::fs::set_permissions(base, std::fs::Permissions::from_mode(0o775)).expect("chmod");
    let current = cache(base, &key("0.8.1", 1), None);
    let others: Vec<PathBuf> = (0..=KEEP_NEWEST as u64)
      .map(|i| cache(base, &key("0.8.0", 40 + i), Some(40 + i)))
      .collect();
    prune(base, &current);
    assert!(base.join(BINARIES).join(LAST_PRUNE).is_file(), "no sweep");
    assert!(!others[KEEP_NEWEST].exists(), "the oldest cache was kept");
    assert!(others[..KEEP_NEWEST].iter().all(|dir| dir.is_dir()));
    let later = cache(base, &key("0.7.6", 90), Some(90));
    prune(base, &current);
    assert!(later.is_dir(), "swept twice in a day");
  }

  /// The sweep's stamp and lock are kept in the private `.binaries`, so links another user plants
  /// in their old place in a group-writable base are not followed (review B2: opening `.prune.lock`
  /// truncated the file it linked to).
  #[cfg(unix)]
  #[test]
  fn links_in_the_base_are_not_followed() {
    use std::os::unix::fs::PermissionsExt;
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    std::fs::set_permissions(base, std::fs::Permissions::from_mode(0o775)).expect("chmod");
    let victim_dir = tempfile::tempdir().expect("create tempdir");
    let victim = victim_dir.path().join("victim.txt");
    std::fs::write(&victim, "precious").expect("write the victim");
    let old = std::time::UNIX_EPOCH + Duration::from_secs(1);
    set_mtime(&victim, old);
    for name in [PRUNE_LOCK, LAST_PRUNE] {
      std::os::unix::fs::symlink(&victim, base.join(name)).expect("plant the link");
    }
    let current = cache(base, &key("0.8.1", 1), None);
    prune(base, &current);
    assert!(base.join(BINARIES).join(LAST_PRUNE).is_file(), "no sweep");
    assert_eq!(
      std::fs::read_to_string(&victim).expect("read the victim"),
      "precious"
    );
    assert_eq!(
      std::fs::metadata(&victim)
        .and_then(|meta| meta.modified())
        .expect("stat the victim"),
      old,
      "the victim was touched"
    );
  }

  /// A FIFO or a link planted as the cache directory's `.lock`, `.inuse` or `.last_used` neither
  /// stops a conversion nor is followed: each is opened as the pruner opens it, a regular file or
  /// nothing (issue 1023 re-review: a FIFO `.inuse` hung a conversion past `--timeout`; a linked
  /// `.lock` was truncated by a build).
  #[cfg(unix)]
  #[test]
  fn fifos_and_links_in_the_cache_directory_are_not_opened() {
    let victims = tempfile::tempdir().expect("create tempdir");
    let victim = victims.path().join("victim.txt");
    std::fs::write(&victim, "precious").expect("write the victim");
    let old = std::time::UNIX_EPOCH + Duration::from_secs(1);
    set_mtime(&victim, old);
    let dangling = victims.path().join("made.txt");
    let fifo = |path: &Path| {
      let made = std::process::Command::new("mkfifo").arg(path).status();
      assert!(
        made.is_ok_and(|status| status.success()),
        "mkfifo {}",
        path.display()
      );
    };
    let link = |target: &Path, path: &Path| {
      std::os::unix::fs::symlink(target, path).expect("plant the link");
    };
    type Plant<'a> = &'a dyn Fn(&Path);
    let plants: [(&str, Plant); 3] = [
      ("FIFOs", &|dir| {
        fifo(&dir.join(LOCK));
        fifo(&dir.join(IN_USE));
      }),
      ("links", &|dir| {
        link(&victim, &dir.join(LOCK));
        link(&victim, &dir.join(IN_USE));
        link(&victim, &dir.join(LAST_USED));
      }),
      ("dangling links", &|dir| {
        link(&dangling, &dir.join(LOCK));
        link(&dangling, &dir.join(IN_USE));
      }),
    ];
    for (what, plant) in plants {
      let base = tempfile::tempdir().expect("create tempdir");
      let dir = cache(base.path(), &key("0.8.1", 1), None);
      std::fs::remove_file(dir.join(LOCK)).expect("remove the lock");
      plant(&dir);
      let (done, finished) = std::sync::mpsc::channel();
      let in_thread = dir.clone();
      std::thread::spawn(move || {
        refresh_last_used(&in_thread);
        let held = hold_in_use(&in_thread).is_some();
        let locked = lock_dir(&in_thread).is_ok();
        let _ = done.send((held, locked));
      });
      let (held, locked) = finished
        .recv_timeout(Duration::from_secs(20))
        .unwrap_or_else(|_| panic!("{what}: a lock or stamp file was waited on"));
      assert!(!held && !locked, "{what}: a file not regular was locked");
      assert_eq!(
        std::fs::read_to_string(&victim).expect("read the victim"),
        "precious",
        "{what}"
      );
      assert_eq!(
        std::fs::metadata(&victim)
          .and_then(|meta| meta.modified())
          .expect("stat the victim"),
        old,
        "{what}: the victim was touched"
      );
      assert!(!dangling.exists(), "{what}: a dangling link was followed");
    }
  }

  /// A file put in a cache directory after the sweep found it holding only the cache's files stays,
  /// and the trash with it: the trash is checked again before it is removed (re-review nit).
  #[test]
  fn a_file_put_in_a_cache_being_pruned_stays() {
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    let current = cache(base, &key("0.8.1", 1), None);
    let name = key("0.7.6", 1);
    let old = cache(base, &name, Some(60));
    assert!(holds_only_cache_files(&old));
    let now = std::time::SystemTime::now();
    // Under the pruner's locks, just before the rename.
    remove_cache(base, &old, &name, now, |dir| {
      std::fs::write(dir.join("thesis.txt"), "a thesis").is_ok()
    });
    let trash: Vec<PathBuf> = std::fs::read_dir(base)
      .expect("read the base")
      .flatten()
      .filter(|entry| entry.file_name().to_string_lossy().starts_with(TRASH))
      .map(|entry| entry.path())
      .collect();
    assert_eq!(
      trash.len(),
      1,
      "the trash holding the user's file was removed"
    );
    sweep(base, &current, now + TRASH_LAPSE * 2);
    assert_eq!(
      std::fs::read_to_string(trash[0].join("thesis.txt")).expect("read the user's file"),
      "a thesis"
    );
  }
}
