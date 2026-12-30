//! A claimed exit: the thread that claimed it ends the process, and every other thread stops at its next log line. The
//! line that names the exit's reason (a memory or time breach, a signal's closing line) is then the last the process
//! prints, which a fleet classifies a run by, and the sweep of the run's scratch meets little made after it.

use std::{
  cell::Cell,
  sync::atomic::{AtomicUsize, Ordering},
  thread,
  time::{Duration, Instant},
};

use super::{EXITING, PARKED, exit_now, registry, remove_paths};

/// A thread's part in the process's end.
#[derive(Clone, Copy, PartialEq)]
enum Part {
  /// It converts, renders or waits: it stops once an exit is claimed.
  None,
  /// It claimed the normal end and hands on the result ([`super::claim_normal_end`]).
  HandsOn,
  /// It claimed the exit: it writes the last lines, runs the pre-exit hook and the sweep, and never parks.
  Ends,
}

std::thread_local! {
  /// This thread's [`Part`] (const-initialized, no destructor: an allocation-failure hook sets it without allocating).
  static PART: Cell<Part> = const { Cell::new(Part::None) };
  /// The stderr writes this thread has under way ([`printing`]).
  static PRINTING_HERE: Cell<usize> = const { Cell::new(0) };
}

/// The stderr writes under way in all threads ([`printing`]).
static PRINTING: AtomicUsize = AtomicUsize::new(0);

/// How long a claimed exit waits for the writes under way before its own line: one to a pipe nobody reads never ends.
const PRINT_GRACE: Duration = Duration::from_millis(100);

fn part() -> Part { PART.try_with(Cell::get).unwrap_or(Part::Ends) }

/// The calling thread has claimed the normal end.
pub(super) fn hands_on() { let _ = PART.try_with(|part| part.set(Part::HandsOn)); }

/// The calling thread has claimed the exit. It waits (allocating nothing, at most `PRINT_GRACE`) for the lines other
/// threads are writing: every later one parks, so what this thread prints next ends the process's output.
pub(super) fn ends_the_process() {
  let _ = PART.try_with(|part| part.set(Part::Ends));
  let own = PRINTING_HERE.try_with(Cell::get).unwrap_or(0);
  let deadline = Instant::now() + PRINT_GRACE;
  while PRINTING.load(Ordering::SeqCst) > own && Instant::now() < deadline {
    thread::sleep(Duration::from_millis(1));
  }
}

/// Parks the calling thread until the claimed exit ends the process; past a minute it exits itself, with `code`.
fn park(code: i32) -> ! {
  let deadline = Instant::now() + Duration::from_secs(60);
  while let Some(left) = deadline.checked_duration_since(Instant::now()) {
    thread::park_timeout(left);
  }
  exit_now(code)
}

/// [`super::park_if_exiting`]: the thread that ends the process is the one that never parks.
pub(super) fn park_if_exiting() {
  let code = EXITING.load(Ordering::SeqCst);
  if code > 0 && part() != Part::Ends {
    PARKED.store(true, Ordering::Release);
    park(code);
  }
}

/// [`super::await_claimed_exit`]: the sweep's bound is the longest a claimed exit that makes progress goes on.
pub(super) fn await_claimed_exit() {
  if EXITING.load(Ordering::SeqCst) > 0 && part() != Part::Ends {
    thread::sleep(SWEEP_BOUND);
  }
}

/// Parks a thread about to log a line once another thread has claimed the exit. The logger calls it before it takes
/// any lock; the thread that ends the process goes on, as its pre-exit hook writes the log's last lines.
pub fn park_before_printing() {
  let code = EXITING.load(Ordering::SeqCst);
  if code > 0 && part() != Part::Ends {
    stop_printing(code);
  }
}

fn stop_printing(code: i32) -> ! {
  // (an interrupt waits for the last write of the thread that hands on: `take_over_normal_end`)
  if part() == Part::HandsOn {
    PARKED.store(true, Ordering::Release);
  }
  park(code)
}

/// A write to stderr under way: a claimed exit waits for it, at most 100 ms, before it prints its own line.
pub struct Printing(());

/// Announces a write to stderr, or parks ([`park_before_printing`]). Announced first and asked second, as the claim is
/// made first and the writes counted second: no line begins after the count was read as none.
pub fn printing() -> Printing {
  PRINTING.fetch_add(1, Ordering::SeqCst);
  let _ = PRINTING_HERE.try_with(|here| here.set(here.get() + 1));
  let announced = Printing(());
  let code = EXITING.load(Ordering::SeqCst);
  if code > 0 && part() != Part::Ends {
    drop(announced);
    stop_printing(code);
  }
  announced
}

impl Drop for Printing {
  fn drop(&mut self) {
    let _ = PRINTING_HERE.try_with(|here| here.set(here.get().saturating_sub(1)));
    PRINTING.fetch_sub(1, Ordering::SeqCst);
  }
}

/// How long an exit's sweep goes on while files come back, the gap between its passes, and the quiet rounds in a row
/// that end it.
const SWEEP_BOUND: Duration = Duration::from_secs(2);
const SWEEP_GAP: Duration = Duration::from_millis(5);
const SWEEP_QUIET: u32 = 5;

/// Sweep passes made, for the test that registers a path after the last one.
#[cfg(test)]
static SWEEP_PASSES: AtomicUsize = AtomicUsize::new(0);

/// Removes every registered path, directories with their contents: for the exits that skip destructors. In an exit that
/// has been claimed the other threads still run until each parks (at its next log line, registration or archive entry),
/// and one makes or registers a path meanwhile: the sweep repeats, and ends only after `SWEEP_QUIET` rounds in which a
/// pass found nothing and the registry gave nothing new. At `SWEEP_BOUND` a last pass takes what was collected.
pub fn remove_registered_paths() {
  let mut paths = std::mem::take(&mut *registry());
  if EXITING.load(Ordering::Acquire) <= 0 {
    remove_paths(&paths);
    return;
  }
  let deadline = Instant::now() + SWEEP_BOUND;
  let mut quiet = 0;
  while quiet < SWEEP_QUIET {
    let found = remove_paths(&paths);
    #[cfg(test)]
    SWEEP_PASSES.fetch_add(1, Ordering::SeqCst);
    thread::sleep(SWEEP_GAP);
    let mut late = std::mem::take(&mut *registry());
    let news = !late.is_empty();
    paths.append(&mut late);
    quiet = if found || news { 0 } else { quiet + 1 };
    if Instant::now() >= deadline {
      remove_paths(&paths);
      break;
    }
  }
}

#[cfg(test)]
mod tests {
  use super::{
    super::{EXIT_OOM, EXIT_TIMEOUT, remove_on_exit, try_claim_exit, write_stderr_unlocked},
    *,
  };

  /// Once an exit is claimed, the line that names its reason is the last the process prints: the other threads, here
  /// four that log records and notes without pause, park at their next line while the sweep still runs (a render
  /// worker's `Fatal:oom:rss` was followed by three progress lines, and its parent quoted those). Run here, it is the
  /// child.
  #[test]
  fn the_line_that_names_a_claimed_exit_is_the_last_printed() {
    const CHILD: &str = "LATEXML_WATCHDOG_LAST_LINE_CHILD";
    const LINE: &str = "Fatal:oom:rss the breach's own line";
    if let Some(tree) = std::env::var_os(CHILD) {
      let _ = crate::util::logger::init(log::LevelFilter::Info);
      for worker in 0..4 {
        thread::spawn(move || {
          loop {
            crate::common::error::emit_info(
              "test",
              "progress",
              &format!("worker {worker} converts"),
            );
            crate::util::logger::note_to_stderr("a progress note");
          }
        });
      }
      thread::sleep(Duration::from_millis(50));
      let _on_exit = remove_on_exit(std::path::Path::new(&tree));
      assert!(try_claim_exit(EXIT_OOM));
      write_stderr_unlocked(format_args!("{LINE}\n"));
      remove_registered_paths();
      exit_now(EXIT_OOM);
    }
    let tree = std::env::temp_dir().join(format!("lx-last-line-{}", std::process::id()));
    std::fs::create_dir(&tree).unwrap();
    let out = std::process::Command::new(std::env::current_exe().unwrap())
      .args([
        "watchdog::ending::tests::the_line_that_names_a_claimed_exit_is_the_last_printed",
        "--exact",
        "--nocapture",
        "--test-threads=1",
      ])
      .env(CHILD, &tree)
      .output()
      .unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    let printed: Vec<&str> = stderr.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(out.status.code(), Some(EXIT_OOM), "{stderr}");
    assert!(!tree.exists(), "the sweep ran");
    assert!(
      printed.len() > 100,
      "the workers printed: {}",
      printed.len()
    );
    assert_eq!(
      printed.iter().filter(|l| **l == LINE).count(),
      1,
      "the breach's line, once"
    );
    assert_eq!(
      printed.last(),
      Some(&LINE),
      "{} line(s) after the breach's: {:?}",
      printed.iter().rev().take_while(|l| **l != LINE).count(),
      &printed[printed.len().saturating_sub(4)..]
    );
  }

  /// A path registered while the sweep waits after its last pass is removed too: the sweep ends only when the registry
  /// gave nothing new (S3 of the 2026-12-30 review: an empty page-spill directory left beside the output in 7 of 228
  /// stopped runs). The child registers its second tree after the pass that would have been the last; it reruns up to
  /// three times, as a loaded host may hold that thread back past the sweep.
  #[test]
  fn a_claimed_exit_sweeps_what_is_registered_after_a_pass() {
    const CHILD: &str = "LATEXML_WATCHDOG_LATE_PATH_CHILD";
    if let Some(tree) = std::env::var_os(CHILD) {
      let late = std::path::PathBuf::from(tree);
      assert!(try_claim_exit(EXIT_TIMEOUT));
      thread::spawn(move || {
        while SWEEP_PASSES.load(Ordering::SeqCst) < SWEEP_QUIET as usize {
          std::hint::spin_loop();
        }
        // (registered, then parked: as every thread that makes scratch after the claim)
        let _on_exit = remove_on_exit(&late);
      });
      remove_registered_paths();
      exit_now(0);
    }
    let swept = (0..3).any(|run| {
      let tree = std::env::temp_dir().join(format!("lx-late-path-{}-{run}", std::process::id()));
      std::fs::create_dir(&tree).unwrap();
      let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
          "watchdog::ending::tests::a_claimed_exit_sweeps_what_is_registered_after_a_pass",
          "--exact",
          "--test-threads=1",
        ])
        .env(CHILD, &tree)
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap();
      assert_eq!(status.code(), Some(0));
      std::fs::remove_dir_all(&tree).is_err()
    });
    assert!(swept, "the tree registered after a pass is left");
  }
}
