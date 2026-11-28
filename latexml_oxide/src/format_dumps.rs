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
//! build and the tree's files, and that dump is used. When it cannot be built, the format loads
//! from the engine's own definitions, `LoadFormat`'s branch for a missing dump (Perl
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
/// reason: later processes take the base branch at once instead of building again. The mark lapses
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
/// one process at a time.
const PRUNE_EVERY: Duration = Duration::from_secs(24 * 60 * 60);
const LAST_PRUNE: &str = ".last_prune";
const PRUNE_LOCK: &str = ".prune.lock";

/// The prefix of a pruned directory on its way out; one a killed pruner left is removed after
/// [`TRASH_LAPSE`].
const TRASH: &str = ".trash-";
const TRASH_LAPSE: Duration = Duration::from_secs(60 * 60);

/// The cache directory this process uses, stamped again at each later conversion (a long-running
/// `--server`'s is not pruned while it runs).
static CACHE_IN_USE: OnceLock<PathBuf> = OnceLock::new();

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

/// Installs, once per process, the interrupt handler [`cancel_builds_on_interrupt`] asks for.
fn install_interrupt_handler() {
  static INSTALLED: Once = Once::new();
  INSTALLED.call_once(|| {
    // `try_`: a signal the process already ignores or handles stays so (ctrlc's `MultipleHandlers`).
    let installed = ctrlc::try_set_handler(|| {
      // The record stays locked until the process ends, so the build cannot record an outcome after
      // its undo (`set_in_flight` waits).
      let mut slot = IN_FLIGHT.lock().unwrap_or_else(PoisonError::into_inner);
      if let Some(build) = slot.take() {
        undo(build);
        note(log::Level::Info, format_args!(
          "\n[format_dumps] interrupted: the format build was cancelled; the next conversion builds it again"
        ));
      }
      // `_exit`: the build's thread still runs, and `exit` would run libxml2's destructor under it (#973). The
      // note above is written (stderr is unbuffered) and the undo is on disk.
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
/// loads from the engine's definitions. A build changes the process's working directory while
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
    if let Err(reason) = ensured {
      // A Warning, as each conversion logs it (`converter::note_format_build_failure`).
      note(log::Level::Warn, format_args!(
        "[format_dumps] {reason}: the format loads from the engine's own definitions instead of a dump"
      ));
      dump_paths::set_format_build_failure(reason);
    }
  });
  if let Some(dir) = CACHE_IN_USE.get() {
    refresh_last_used(dir);
  }
}

fn ensure() -> Result<(), String> {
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
  // A dump the configuration names, installs or keeps beside the sources is used before the cache's;
  // the embedded one only after it, as reading it back costs every process a 4 MB dump.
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
    Err(_)
      if wanted
        .iter()
        .all(|kind| dump_paths::format_dump_available(kind)) =>
    {
      return Ok(());
    },
    Err(reason) => return Err(reason),
  };
  // Before its dumps are read: a pruner re-reads the stamp under the lock the refresh takes.
  refresh_last_used(&dir);
  let ensured = ensure_in(&dir, year, wanted);
  if trusted_dir(&dir) {
    refresh_last_used(&dir);
    let _ = CACHE_IN_USE.set(dir.clone());
  }
  if let Some(base) = dir.parent() {
    prune(base, &dir);
  }
  ensured
}

/// Finds the `wanted` dumps in the cache directory `dir`, building those it does not hold.
fn ensure_in(dir: &Path, year: u32, wanted: Vec<&'static str>) -> Result<(), String> {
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
    .filter(|kind| !use_cached(kind) && !dump_paths::format_dump_available(kind))
    .collect();
  if missing.is_empty() {
    return Ok(());
  }
  private_dir(dir)?;
  let mut reasons = Vec::new();
  let missing: Vec<&'static str> = missing
    .into_iter()
    .filter(|kind| match failed_before(dir, kind) {
      Some(reason) => {
        reasons.push(reason);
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
        reasons.push(reason);
        return Err(reasons.join("; "));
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
        reasons.push(reason);
        continue;
      }
      // A build that failed while this process waited is not tried again at once: a passing
      // failure would likely recur, and a later process retries it.
      let now = attempts_text(dir, kind);
      if now.is_some() && now != seen {
        reasons.push(previous_attempts(dir, kind).1);
        continue;
      }
      if let Err(reason) = attempt(kind, year, dir, &use_cached) {
        reasons.push(reason);
      }
    }
  }
  if reasons.is_empty() {
    Ok(())
  } else {
    Err(reasons.join("; "))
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
/// (`$XDG_CACHE_HOME`, `~/.cache`, when absolute), else the temp dir under the user's id — one
/// directory per engine build and TeX tree, so a process reuses what an earlier one built. The build
/// is the executable's content ([`executable_digest`]) beside the version: the embedded git revision
/// is the one `build.rs` last saw, and a dump is the engine's as much as the tree's. Absolute, as the
/// build runs in it.
fn cache_dir() -> Result<PathBuf, String> {
  let base = cache_base(|name| std::env::var_os(name))?;
  let tree: String = ["plain", "latex"]
    .into_iter()
    .filter_map(dump_paths::runtime_source_stamps)
    .flatten()
    .map(|stamp| format!("{:08x}", stamp.checksum))
    .collect::<Vec<_>>()
    .join("-");
  let build = executable_digest(&base, &running_executable()?)?;
  Ok(base.join(format!(
    "{}-{}-{tree}",
    crate::identity::VERSION,
    &build[..16]
  )))
}

/// The directory holding the cache's directories, from the environment `var` reads.
fn cache_base(var: impl Fn(&str) -> Option<std::ffi::OsString>) -> Result<PathBuf, String> {
  let absolute_var = |name: &str| var(name).map(PathBuf::from).filter(|dir| dir.is_absolute());
  let base = var("LATEXML_FORMAT_CACHE")
    .map(PathBuf::from)
    .or_else(|| absolute_var("XDG_CACHE_HOME").map(|dir| dir.join("latexml-oxide/formats")))
    .or_else(|| absolute_var("HOME").map(|dir| dir.join(".cache/latexml-oxide/formats")))
    .unwrap_or_else(|| std::env::temp_dir().join(format!("latexml-oxide-formats-{}", user_id())));
  std::path::absolute(&base)
    .map_err(|e| format!("cannot place the format cache {}: {e}", base.display()))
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
  std::fs::OpenOptions::new()
    .write(true)
    .create(true)
    .truncate(false)
    .open(path)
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

/// When the cache directory `dir` was last used: its [`LAST_USED`] stamp, or, before its first
/// stamp, the directory's own modification time (a directory being built is new).
fn last_used(dir: &Path) -> Option<std::time::SystemTime> {
  let modified = |path: &Path| {
    std::fs::metadata(path)
      .and_then(|meta| meta.modified())
      .ok()
  };
  modified(&dir.join(LAST_USED)).or_else(|| modified(dir))
}

/// Marks the cache directory `dir` used now, if it is this user's and its stamp is older than
/// [`STAMP_REFRESH`]. Under a shared lock on `dir`'s `.lock`, which a pruner holds exclusively while
/// it reads the stamp and removes the directory: so a directory is either removed before this
/// process reads its dumps, which it then does not find, or stamped, and not removed.
fn refresh_last_used(dir: &Path) {
  let stamp = dir.join(LAST_USED);
  if age(&stamp).is_some_and(|age| age < STAMP_REFRESH) || !trusted_dir(dir) {
    return;
  }
  let Ok(lock) = std::fs::OpenOptions::new()
    .write(true)
    .create(true)
    .truncate(false)
    .open(dir.join(".lock"))
  else {
    return;
  };
  let deadline = Instant::now() + LOCK_WAIT;
  // Held exclusively by a pruner for an instant, or by a build into `dir`, which this waits for as
  // `lock_dir` does.
  while let Err(std::fs::TryLockError::WouldBlock) = lock.try_lock_shared() {
    if Instant::now() >= deadline {
      break;
    }
    std::thread::sleep(Duration::from_millis(100));
  }
  if dir.is_dir() {
    touch_if_stale(&stamp);
  }
}

/// Removes, at most once per [`PRUNE_EVERY`], the cache directories of other builds or trees in
/// `base` that have gone unused for [`PRUNE_AFTER`] ([`sweep`]). One process sweeps at a time
/// (`.prune.lock`); a cache directory this user does not own, or one another user could write to,
/// is left alone. `base` need only be this user's: it is made under the umask, often group-writable.
fn prune(base: &Path, current: &Path) {
  let last_prune = base.join(LAST_PRUNE);
  if !owned_by_user(base) || age(&last_prune).is_some_and(|age| age < PRUNE_EVERY) {
    return;
  }
  let Ok(lock) = std::fs::File::create(base.join(PRUNE_LOCK)) else {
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
/// ([`executable_digest`]) unread for as long; and the trash a pruner killed mid-removal left.
fn sweep(base: &Path, current: &Path, now: std::time::SystemTime) {
  let older_than = |time: Option<std::time::SystemTime>, lapse: Duration| {
    time.is_some_and(|time| now.duration_since(time).is_ok_and(|age| age > lapse))
  };
  let modified = |path: &Path| {
    std::fs::symlink_metadata(path)
      .and_then(|meta| meta.modified())
      .ok()
  };
  let Ok(entries) = std::fs::read_dir(base) else {
    return;
  };
  let mut caches = Vec::new();
  for entry in entries.flatten() {
    let path = entry.path();
    let name = entry.file_name().to_string_lossy().into_owned();
    if !private_to_user(&path) || path == current {
      continue;
    }
    if name.starts_with(TRASH) {
      if older_than(modified(&path), TRASH_LAPSE) {
        let _ = std::fs::remove_dir_all(&path);
      }
    } else if name == BINARIES {
      for memo in std::fs::read_dir(&path).into_iter().flatten().flatten() {
        if older_than(modified(&memo.path()), PRUNE_AFTER) {
          let _ = std::fs::remove_file(memo.path());
        }
      }
    } else if path.is_dir()
      // Only what this cache made (`<version>-<build>-<tree>`, built under a `.lock`), when
      // `$LATEXML_FORMAT_CACHE` names a directory holding more.
      && name.starts_with(|c: char| c.is_ascii_digit())
      && (path.join(".lock").is_file() || path.join(LAST_USED).is_file())
    {
      caches.push((last_used(&path), path, name));
    }
  }
  caches.sort_by_key(|cache| std::cmp::Reverse(cache.0));
  for (used, dir, name) in caches.into_iter().skip(KEEP_NEWEST) {
    if older_than(used, PRUNE_AFTER) {
      remove_cache(base, &dir, &name, |dir| {
        older_than(last_used(dir), PRUNE_AFTER)
      });
    }
  }
}

/// Removes the cache directory `dir` (named `name`, in `base`) if no process holds its `.lock` and
/// it is still `unused` under the lock; renamed into the trash first, so no process finds it half
/// removed.
fn remove_cache(base: &Path, dir: &Path, name: &str, unused: impl Fn(&Path) -> bool) {
  let Ok(lock) = std::fs::OpenOptions::new()
    .write(true)
    .create(true)
    .truncate(false)
    .open(dir.join(".lock"))
  else {
    return;
  };
  if lock.try_lock().is_err() || !unused(dir) {
    return;
  }
  let trash = base.join(format!("{TRASH}{name}.{}", std::process::id()));
  // (On Windows a directory a process has a file open in is not renamed; it stays.)
  if std::fs::rename(dir, &trash).is_ok() {
    drop(lock);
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
  let file = std::fs::File::create(dir.join(".lock"))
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

  /// Sets the modification time of the file or directory at `path`.
  fn set_mtime(path: &Path, time: std::time::SystemTime) {
    std::fs::File::open(path)
      .and_then(|file| file.set_modified(time))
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
    let env = |vars: &'static [(&'static str, &'static str)]| {
      move |name: &str| {
        vars
          .iter()
          .find(|(var, _)| *var == name)
          .map(|(_, value)| std::ffi::OsString::from(value))
      }
    };
    const ALL: &[(&str, &str)] = &[
      ("LATEXML_FORMAT_CACHE", "/pinned/cache"),
      ("XDG_CACHE_HOME", "/xdg"),
      ("HOME", "/home/u"),
    ];
    assert_eq!(
      cache_base(env(ALL)).expect("place the cache"),
      PathBuf::from("/pinned/cache")
    );
    assert_eq!(
      cache_base(env(&ALL[1..])).expect("place the cache"),
      PathBuf::from("/xdg/latexml-oxide/formats")
    );
    assert_eq!(
      cache_base(env(&[("XDG_CACHE_HOME", "xdg"), ("HOME", "/home/u")])).expect("place the cache"),
      PathBuf::from("/home/u/.cache/latexml-oxide/formats")
    );
  }

  /// A cache directory `name` in `base`, last used `days` ago (`None`: never stamped, so as old as
  /// the directory).
  fn cache(base: &Path, name: &str, days: Option<u64>) -> PathBuf {
    let dir = base.join(name);
    private_dir(&dir).expect("create the cache directory");
    std::fs::write(dir.join(".lock"), "").expect("write the lock");
    if let Some(days) = days {
      let stamp = dir.join(LAST_USED);
      std::fs::write(&stamp, "").expect("write the stamp");
      set_mtime(
        &stamp,
        std::time::SystemTime::now() - Duration::from_secs(days * 24 * 60 * 60),
      );
    }
    dir
  }

  /// The sweep removes the cache directories of other builds or trees unused for 30 days, but the
  /// three last used; never the current one, however old its stamp, nor a new one with no stamp yet,
  /// nor a directory the cache did not make; and the trash a killed pruner left after an hour.
  #[test]
  fn caches_unused_for_a_month_are_pruned() {
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    let current = cache(base, "0.8.1-current-00000001", Some(90));
    let new = cache(base, "0.8.1-new-00000001", None);
    let kept = cache(base, "0.8.0-kept40-00000001", Some(40));
    let pruned: Vec<PathBuf> = [50, 60, 70]
      .iter()
      .map(|days| cache(base, &format!("0.7.6-pruned{days}-00000001"), Some(*days)))
      .collect();
    let recent = cache(base, "0.8.0-recent-00000001", Some(1));
    let theirs = base.join("notes");
    private_dir(&theirs).expect("create a directory of the user's");
    std::fs::write(theirs.join(".lock"), "").expect("write a file of the user's");
    set_mtime(&theirs, std::time::UNIX_EPOCH + Duration::from_secs(1));
    let trash = base.join(format!("{TRASH}0.7.4-x-00000001.1"));
    private_dir(&trash).expect("create the trash");
    set_mtime(
      &trash,
      std::time::SystemTime::now() - Duration::from_secs(2 * 60 * 60),
    );
    sweep(base, &current, std::time::SystemTime::now());
    // The three last used of the others are `new`, `recent` and `kept`.
    for dir in [&current, &new, &recent, &kept, &theirs] {
      assert!(dir.is_dir(), "{} was pruned", dir.display());
    }
    for dir in pruned.iter().chain([&trash]) {
      assert!(!dir.exists(), "{} was kept", dir.display());
    }
    let left: Vec<String> = std::fs::read_dir(base)
      .expect("read the cache")
      .map(|entry| {
        entry
          .expect("an entry")
          .file_name()
          .to_string_lossy()
          .into_owned()
      })
      .filter(|name| name.starts_with(TRASH))
      .collect();
    assert!(left.is_empty(), "trash left: {left:?}");
  }

  /// A cache directory a process holds the lock of — building into it, or stamping it — is not
  /// pruned, however old its stamp.
  #[test]
  fn a_locked_cache_is_not_pruned() {
    let base = tempfile::tempdir().expect("create tempdir");
    let base = base.path();
    let current = cache(base, "0.8.1-current-00000001", None);
    let others: Vec<PathBuf> = (0..KEEP_NEWEST)
      .map(|i| cache(base, &format!("0.8.1-other{i}-00000001"), None))
      .collect();
    let locked = cache(base, "0.7.6-locked-00000001", Some(60));
    let held = std::fs::File::open(locked.join(".lock")).expect("open the lock");
    held.lock_shared().expect("take the lock");
    sweep(base, &current, std::time::SystemTime::now());
    assert!(locked.is_dir(), "the locked cache was pruned");
    drop(held);
    sweep(base, &current, std::time::SystemTime::now());
    assert!(!locked.exists(), "the cache, unlocked, was kept");
    assert!(others.iter().all(|dir| dir.is_dir()));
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
    let current = cache(base, "0.8.1-current-00000001", None);
    let others: Vec<PathBuf> = (0..=KEEP_NEWEST as u64)
      .map(|i| cache(base, &format!("0.8.0-other{i}-00000001"), Some(40 + i)))
      .collect();
    prune(base, &current);
    assert!(base.join(LAST_PRUNE).is_file(), "no sweep");
    assert!(!others[KEEP_NEWEST].exists(), "the oldest cache was kept");
    assert!(others[..KEEP_NEWEST].iter().all(|dir| dir.is_dir()));
    let later = cache(base, "0.7.6-later-00000001", Some(90));
    prune(base, &current);
    assert!(later.is_dir(), "swept twice in a day");
  }
}
