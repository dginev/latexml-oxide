//! `cortex_worker --harness` returns a `Status:conversion:3` result, naming the cause, for the task
//! of a child that dies mid-conversion (`bin/cortex_worker/exit_report.rs`).
//!
//! Each case runs a one-worker harness against an in-test dispatcher (a ROUTER ventilator that
//! leases one task, a PULL sink) and makes the child die as production children do: the watchdog's
//! timeout, an allocation past `RLIMIT_AS`, a SIGSEGV, the governor's SIGTERM, a SIGKILL. The
//! faults come from `CORTEX_WORKER_TEST_FAULT`, compiled into debug-assertion builds only. The
//! report must arrive under the child's own worker identity (the dispatcher's attempt key), carry
//! the child's partial log, and end in the cause's Fatal line and `Status:conversion:3`. And a
//! child that returns its own result, then exits cleanly, must get no second, harness, result.
#![cfg(debug_assertions)]

use std::{
  fs,
  io::Read,
  path::{Path, PathBuf},
  process::{Child, Command, Stdio},
  sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
  },
  thread,
  time::{Duration, Instant},
};

const TASK_ID: &str = "4242";
const SERVICE: &str = "exit_report_test";

/// What the sink received for the leased task.
struct Report {
  identity: String,
  service:  String,
  taskid:   String,
  log:      String,
  status:   String,
}

/// An in-test dispatcher: leases [`TASK_ID`] to the first request, mock-replies to the rest, and
/// collects what the sink receives.
struct Dispatcher {
  source:      String,
  sink:        String,
  leased_to:   Arc<std::sync::Mutex<Option<String>>>,
  /// While set, the lease waits: the child that asked is alive, blocked on the reply.
  hold:        Arc<AtomicBool>,
  stop:        Arc<AtomicBool>,
  ventilator:  Option<thread::JoinHandle<()>>,
  sink_socket: zmq::Socket,
  _context:    zmq::Context,
}

impl Dispatcher {
  fn start() -> Self { Self::start_holding(false) }

  /// A dispatcher whose lease waits for [`Dispatcher::release`] when `hold`.
  fn start_holding(hold: bool) -> Self {
    let context = zmq::Context::new();
    let router = context.socket(zmq::ROUTER).unwrap();
    router.bind("tcp://127.0.0.1:*").unwrap();
    let source = router.get_last_endpoint().unwrap().unwrap();
    let sink_socket = context.socket(zmq::PULL).unwrap();
    sink_socket.bind("tcp://127.0.0.1:*").unwrap();
    let sink = sink_socket.get_last_endpoint().unwrap().unwrap();
    router.set_rcvtimeo(200).unwrap();
    let leased_to = Arc::new(std::sync::Mutex::new(None));
    let hold = Arc::new(AtomicBool::new(hold));
    let stop = Arc::new(AtomicBool::new(false));
    let (leased, holding, stopping) =
      (Arc::clone(&leased_to), Arc::clone(&hold), Arc::clone(&stop));
    let ventilator = thread::spawn(move || {
      while !stopping.load(Ordering::Acquire) {
        let Ok(request) = router.recv_multipart(0) else {
          continue;
        };
        let identity = request[0].clone();
        let mut leased = leased.lock().unwrap();
        if leased.is_none() {
          *leased = Some(String::from_utf8_lossy(&identity).into_owned());
          drop(leased);
          while holding.load(Ordering::Acquire) && !stopping.load(Ordering::Acquire) {
            thread::sleep(Duration::from_millis(10));
          }
          router
            .send_multipart([identity, TASK_ID.as_bytes().to_vec(), task_archive()], 0)
            .unwrap();
        } else {
          router
            .send_multipart([identity, b"0".to_vec(), Vec::new()], 0)
            .unwrap();
        }
      }
    });
    Dispatcher {
      source,
      sink,
      leased_to,
      hold,
      stop,
      ventilator: Some(ventilator),
      sink_socket,
      _context: context,
    }
  }

  /// Let a held lease go.
  fn release(&self) { self.hold.store(false, Ordering::Release); }

  /// The next result the sink receives, within `timeout`.
  fn receive(&self, timeout: Duration) -> Option<Report> {
    self
      .sink_socket
      .set_rcvtimeo(timeout.as_millis() as i32)
      .unwrap();
    let frames = self.sink_socket.recv_multipart(0).ok()?;
    assert_eq!(frames.len(), 4, "one data frame");
    let text = |i: usize| String::from_utf8_lossy(&frames[i]).into_owned();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(frames[3].clone())).unwrap();
    let mut member = |name: &str| {
      let mut text = String::new();
      archive
        .by_name(name)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
      text
    };
    Some(Report {
      identity: text(0),
      service:  text(1),
      taskid:   text(2),
      log:      member("cortex.log"),
      status:   member("status"),
    })
  }
}

impl Drop for Dispatcher {
  fn drop(&mut self) {
    self.stop.store(true, Ordering::Release);
    if let Some(handle) = self.ventilator.take() {
      let _ = handle.join();
    }
  }
}

/// A small task archive (the faults fire before it is unpacked).
fn task_archive() -> Vec<u8> {
  let mut bytes = std::io::Cursor::new(Vec::new());
  let mut zip = zip::ZipWriter::new(&mut bytes);
  zip
    .start_file("main.tex", zip::write::SimpleFileOptions::default())
    .unwrap();
  std::io::Write::write_all(
    &mut zip,
    b"\\documentclass{article}\\begin{document}x\\end{document}",
  )
  .unwrap();
  zip.finish().unwrap();
  bytes.into_inner()
}

/// A running harness, terminated (SIGTERM, then reaped) when dropped.
struct Harness {
  child: Child,
  tmp:   tempfile::TempDir,
  log:   PathBuf,
}

impl Harness {
  fn start(
    dispatcher: &Dispatcher,
    fault: &str,
    timeout_secs: u64,
    mem_limit_mb: u64,
    extra: &[&str],
  ) -> Self {
    Self::start_with_env(dispatcher, fault, timeout_secs, mem_limit_mb, extra, &[])
  }

  /// [`Harness::start`] with extra environment for the harness and its children.
  fn start_with_env(
    dispatcher: &Dispatcher,
    fault: &str,
    timeout_secs: u64,
    mem_limit_mb: u64,
    extra: &[&str],
    env: &[(&str, &str)],
  ) -> Self {
    let tmp = tempfile::tempdir().unwrap();
    let log = tmp.path().join("harness.log");
    let child = Command::new(env!("CARGO_BIN_EXE_cortex_worker"))
      // The governor on (a SIGTERM is its shed), at a floor no host reaches.
      .args([
        "--harness",
        "--workers",
        "1",
        "--mem-pressure-floor-mb",
        "1",
      ])
      .args(["--service", SERVICE])
      .args(["--source-address", &dispatcher.source])
      .args(["--sink-address", &dispatcher.sink])
      .args(["--timeout", &timeout_secs.to_string()])
      .args(["--child-mem-limit-mb", &mem_limit_mb.to_string()])
      .args(extra)
      .envs((!fault.is_empty()).then_some(("CORTEX_WORKER_TEST_FAULT", fault)))
      .env("TMPDIR", tmp.path())
      .envs(env.iter().copied())
      .stdin(Stdio::null())
      .stdout(Stdio::null())
      .stderr(fs::File::create(&log).unwrap())
      .spawn()
      .unwrap();
    Harness { child, tmp, log }
  }

  /// The pid of the child converting [`TASK_ID`], once its claim names the task and its log mirror
  /// has the fault's warning (so a signal now ends a conversion that has a partial log).
  fn converting_child(&self, within: Duration) -> Option<i32> {
    let deadline = Instant::now() + within;
    while Instant::now() < deadline {
      if let Some(dir) = self.exit_report_dir() {
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
          let name = entry.file_name().to_string_lossy().into_owned();
          if let Some(pid) = name
            .strip_prefix("child-")
            .and_then(|n| n.strip_suffix(".claim"))
            && fs::read_to_string(entry.path())
              .unwrap_or_default()
              .contains(&format!("task {TASK_ID}\n"))
            && fs::read_to_string(dir.join(format!("child-{pid}.log")))
              .unwrap_or_default()
              .contains("test_fault")
          {
            // `child-<pid>-<nonce>`
            return pid.split('-').next().and_then(|pid| pid.parse().ok());
          }
        }
      }
      thread::sleep(Duration::from_millis(50));
    }
    None
  }

  fn output(&self) -> String { fs::read_to_string(&self.log).unwrap_or_default() }

  /// pericortex's per-task directories (`cortex_task*`, in the harness's private TMPDIR or a slot's)
  /// still holding the leased archive: the dead child's, which its exit should have swept.
  fn leased_archive_dirs(&self) -> Vec<PathBuf> {
    let mut tmpdirs = vec![self.tmp.path().to_path_buf()];
    tmpdirs.extend(self.slot_tmpdirs());
    tmpdirs
      .iter()
      .flat_map(|tmp| task_dirs(tmp))
      .filter(|dir| dir.join(format!("{TASK_ID}.zip")).exists())
      .collect()
  }

  /// The slots' TMPDIRs (`slot-NN` in the exit-report directory).
  fn slot_tmpdirs(&self) -> Vec<PathBuf> {
    self
      .exit_report_dir()
      .and_then(|dir| fs::read_dir(dir).ok())
      .into_iter()
      .flatten()
      .flatten()
      .filter(|e| e.file_name().to_string_lossy().starts_with("slot-"))
      .map(|e| e.path())
      .collect()
  }

  /// The pids of the children holding a claim (live or not yet reaped by the reporter).
  fn claiming_pids(&self) -> Vec<i32> {
    self
      .exit_report_dir()
      .and_then(|dir| fs::read_dir(dir).ok())
      .into_iter()
      .flatten()
      .flatten()
      .filter_map(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        name
          .strip_prefix("child-")?
          .strip_suffix(".claim")?
          .split('-')
          .next()?
          .parse()
          .ok()
      })
      .collect()
  }

  /// The harness's exit-report directory (the only `cortex_harness_*` in its private TMPDIR).
  fn exit_report_dir(&self) -> Option<PathBuf> {
    fs::read_dir(self.tmp.path())
      .ok()?
      .flatten()
      .find(|e| {
        e.file_name()
          .to_string_lossy()
          .starts_with("cortex_harness_")
      })
      .map(|e| e.path())
  }
}

impl Drop for Harness {
  fn drop(&mut self) {
    // SAFETY: signalling the harness this test spawned.
    unsafe {
      libc::kill(self.child.id() as i32, libc::SIGTERM);
    }
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
      if let Ok(Some(_)) = self.child.try_wait() {
        return;
      }
      thread::sleep(Duration::from_millis(50));
    }
    let _ = self.child.kill();
    let _ = self.child.wait();
  }
}

/// pericortex's per-task directories (`cortex_task*`) in `tmp`.
fn task_dirs(tmp: &Path) -> Vec<PathBuf> {
  fs::read_dir(tmp)
    .into_iter()
    .flatten()
    .flatten()
    .map(|entry| entry.path())
    .filter(|dir| {
      dir
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with("cortex_task"))
    })
    .collect()
}

/// Poll `probe` every 50 ms until it yields, or `within` passes.
fn wait_for<T>(within: Duration, mut probe: impl FnMut() -> Option<T>) -> Option<T> {
  let deadline = Instant::now() + within;
  while Instant::now() < deadline {
    if let Some(found) = probe() {
      return Some(found);
    }
    thread::sleep(Duration::from_millis(50));
  }
  None
}

/// Run one case: start a harness whose child meets `fault`, optionally signal the converting child,
/// and return the report the sink receives with the harness's output (for failure messages).
fn report_for(
  fault: &str,
  timeout_secs: u64,
  mem_limit_mb: u64,
  signal: Option<libc::c_int>,
) -> (Report, String, String, Harness) {
  let dispatcher = Dispatcher::start();
  let harness = Harness::start(&dispatcher, fault, timeout_secs, mem_limit_mb, &[]);
  if let Some(signal) = signal {
    let pid = harness
      .converting_child(Duration::from_secs(120))
      .unwrap_or_else(|| panic!("no child claimed the task:\n{}", harness.output()));
    // SAFETY: signalling the harness's child, as the governor or the kernel would.
    unsafe {
      libc::kill(pid, signal);
    }
  }
  let report = dispatcher
    .receive(Duration::from_secs(180))
    .unwrap_or_else(|| panic!("no result reached the sink:\n{}", harness.output()));
  let leased_to = dispatcher.leased_to.lock().unwrap().clone().unwrap();
  let output = harness.output();
  (report, leased_to, output, harness)
}

/// [`report_for`] for a child that dies of `fault` on its own, once its exit has swept pericortex's
/// directory for the leased archive (its `cortex_task*`, in the child's slot): the exit skips the
/// `TempDir`'s drop, and a cortex_worker run without the harness has no respawn to empty its TMPDIR
/// (565,483 such directories on the fleet by 2026-10-14). The respawn empties the slot about a second
/// after the reap, so the check must precede it: a marker planted in the slot while the child waits on
/// its lease, and still there after the check, shows no respawn did the sweep.
fn report_after_exit_sweep(
  fault: &str,
  timeout_secs: u64,
  mem_limit_mb: u64,
) -> (Report, String, String, Harness) {
  let dispatcher = Dispatcher::start_holding(true);
  let harness = Harness::start(&dispatcher, fault, timeout_secs, mem_limit_mb, &[]);
  wait_for(Duration::from_secs(120), || {
    dispatcher.leased_to.lock().unwrap().clone()
  })
  .unwrap_or_else(|| {
    panic!(
      "no child asked for the task:
{}",
      harness.output()
    )
  });
  let pid = match harness.claiming_pids().as_slice() {
    [pid] => *pid,
    pids => panic!("one child claims: {pids:?}\n{}", harness.output()),
  };
  let marker = harness
    .exit_report_dir()
    .expect("the exit-report directory")
    .join("slot-01")
    .join("planted-in-the-dying-childs-slot");
  fs::write(&marker, b"").unwrap();
  assert!(
    running(pid),
    "the child waiting on its lease is alive:\n{}",
    harness.output()
  );
  dispatcher.release();
  wait_for(Duration::from_secs(timeout_secs + 120), || {
    (!running(pid)).then_some(())
  })
  .unwrap_or_else(|| panic!("the child did not die of {fault}:\n{}", harness.output()));
  let leased = harness.leased_archive_dirs();
  assert!(
    marker.exists(),
    "the slot was respawned before the check, which then proves nothing about the exit's sweep:\n{}",
    harness.output()
  );
  assert!(
    leased.is_empty(),
    "the leased archive's directory outlived the exit: {leased:?}"
  );
  let report = dispatcher
    .receive(Duration::from_secs(180))
    .unwrap_or_else(|| panic!("no result reached the sink:\n{}", harness.output()));
  let leased_to = dispatcher.leased_to.lock().unwrap().clone().unwrap();
  let output = harness.output();
  (report, leased_to, output, harness)
}

/// Whether process `pid` runs: neither reaped nor a zombie (`/proc/<pid>/stat`'s state field).
fn running(pid: i32) -> bool {
  fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|stat| {
    stat
      .rsplit_once(") ")
      .and_then(|(_, rest)| rest.chars().next())
      .is_some_and(|state| state != 'Z' && state != 'X')
  })
}

/// Whether a report carries CorTeX's retryable tag (user ruling 2026-10-12: a timeout, a shed
/// and an unrecorded death go back to the dispatcher's retry budget).
fn retry_tagged(report: &Report) -> bool {
  report
    .log
    .lines()
    .any(|line| line.starts_with("Info:cortex:retryable "))
}

/// The checks every report must pass, then its Fatal line.
fn fatal_of(report: &Report, leased_to: &str, output: &str) -> String {
  assert_eq!(report.taskid, TASK_ID, "{output}");
  assert_eq!(report.service, SERVICE, "{output}");
  assert_eq!(
    report.identity, leased_to,
    "the report must come under the identity the task was leased to (the dispatcher's attempt \
     key)\n{output}"
  );
  assert_eq!(report.status, "Status:conversion:3", "{output}");
  assert!(
    report.log.ends_with("\nStatus:conversion:3\n"),
    "the Fatal status is the last line:\n{}",
    report.log
  );
  assert!(
    report
      .log
      .contains("Warning:cortex_worker:test_fault injecting the test fault"),
    "the child's partial log rides along:\n{}",
    report.log
  );
  report
    .log
    .lines()
    .find(|line| line.starts_with("Fatal:"))
    .unwrap_or_else(|| panic!("no Fatal line:\n{}", report.log))
    .to_string()
}

#[test]
fn a_watchdog_timeout_is_reported_as_fatal_timeout() {
  let (report, leased_to, output, harness) = report_after_exit_sweep("sleep", 3, 0);
  let fatal = fatal_of(&report, &leased_to, &output);
  assert!(
    retry_tagged(&report),
    "retry, then cause: a retryable cause is tagged\n{}",
    report.log
  );
  assert!(
    fatal.starts_with("Fatal:timeout:wallclock ") && fatal.contains("3s"),
    "{fatal}\n{output}"
  );
  // The reporter consumed the dead child's claim: none left names the task.
  thread::sleep(Duration::from_millis(500));
  let naming_the_task: Vec<_> = fs::read_dir(harness.exit_report_dir().expect("the directory"))
    .unwrap()
    .flatten()
    .filter(|e| {
      fs::read_to_string(e.path()).is_ok_and(|t| t.contains(&format!("task {TASK_ID}\n")))
    })
    .map(|e| e.file_name())
    .collect();
  assert!(
    naming_the_task.is_empty(),
    "claims left naming the task: {naming_the_task:?}"
  );
}

#[test]
fn an_allocation_past_rlimit_as_is_reported_as_fatal_oom() {
  let (report, leased_to, output, _harness) = report_after_exit_sweep("alloc", 60, 4096);
  let fatal = fatal_of(&report, &leased_to, &output);
  assert!(
    !retry_tagged(&report),
    "retry, then cause: a final cause is not tagged\n{}",
    report.log
  );
  assert!(
    fatal.starts_with("Fatal:oom:alloc_failed ") && fatal.contains("1099511627776 bytes"),
    "{fatal}\n{output}"
  );
}

/// The child's own end, without a harness: an allocation past `RLIMIT_AS` reaches the allocation-failure hook through
/// the global allocator (`alloc_hook::HookedAlloc`, stable Rust's stand-in for `set_alloc_error_hook`, DG D-34), which
/// prints its one Fatal line and exits 137.
#[test]
fn an_allocation_past_rlimit_as_exits_137_through_the_hook() {
  let dir = tempfile::tempdir().unwrap();
  let input = dir.path().join("paper.zip");
  fs::write(&input, task_archive()).unwrap();
  let run = Command::new("sh")
    .arg("-c")
    .arg("ulimit -v 4194304; exec \"$0\" \"$@\"")
    .arg(env!("CARGO_BIN_EXE_cortex_worker"))
    .args(["--standalone", "--input"])
    .arg(&input)
    .arg("--output")
    .arg(dir.path().join("result.zip"))
    .env("CORTEX_WORKER_TEST_FAULT", "alloc")
    .output()
    .unwrap();
  let stderr = String::from_utf8_lossy(&run.stderr);
  assert_eq!(run.status.code(), Some(137), "{stderr}");
  let fatal: Vec<&str> = stderr
    .lines()
    .filter(|line| line.starts_with("Fatal:"))
    .collect();
  assert_eq!(
    fatal,
    [
      "Fatal:oom:alloc_failed allocation of 1099511627776 bytes (align 1) failed; allocation site unknown for this \
      alignment — break on `latexml_core::watchdog::alloc_failed` in a debugger to find it. Witness: paper \
      2305.16331 + `\\u\\i` under `mathtext + T2A`. Exiting with code 137."
    ],
    "{stderr}"
  );
}

/// An allocation that fails once the address space is spent: the hook's own allocations fail too
/// (the fleet sets `RUST_BACKTRACE=1`, whose value alone is an allocation). Its re-entry must not
/// run it again. Fleet children did: one printed 6,048 nested `Fatal:oom:alloc_failed` lines in a
/// millisecond, and others waited forever on the backtrace lock their first entry held, the
/// watchdog's own exit stuck behind their stderr lock, until the harness killed them as
/// unresponsive and re-leased the paper (2026-10-14, run 351; paper 1804.07640 among them).
#[test]
fn an_allocation_failing_inside_the_hook_still_ends_in_one_fatal_oom() {
  let dispatcher = Dispatcher::start();
  let harness = Harness::start_with_env(&dispatcher, "alloc_exhausted", 60, 4096, &[], &[(
    "RUST_BACKTRACE",
    "1",
  )]);
  let report = dispatcher
    .receive(Duration::from_secs(120))
    .unwrap_or_else(|| panic!("no result reached the sink:\n{}", harness.output()));
  let leased_to = dispatcher.leased_to.lock().unwrap().clone().unwrap();
  let output = harness.output();
  let fatal = fatal_of(&report, &leased_to, &output);
  assert!(
    !retry_tagged(&report),
    "retry, then cause: a final cause is not tagged\n{}",
    report.log
  );
  assert!(
    fatal.starts_with("Fatal:oom:alloc_failed "),
    "{fatal}\n{output}"
  );
  let lines = output
    .lines()
    .filter(|line| line.starts_with("Fatal:oom:alloc_failed allocation of"))
    .count();
  assert_eq!(lines, 1, "one line for the one failure:\n{output}");
}

/// An allocation failure in a child that had grown past a fresh one's address space is the child's
/// history, not the paper's: it is retryable, so the paper gets another child (user ruling
/// 2026-10-15; 53 of run 353's 59 Error→Fatal `oom:alloc_failed` papers convert in a fresh process).
#[test]
fn an_allocation_failing_in_a_grown_worker_is_retryable() {
  let dispatcher = Dispatcher::start();
  let harness = Harness::start_with_env(&dispatcher, "alloc", 60, 8192, &[], &[(
    "CORTEX_WORKER_TEST_GROW_MB",
    "3072",
  )]);
  let report = dispatcher
    .receive(Duration::from_secs(120))
    .unwrap_or_else(|| panic!("no result reached the sink:\n{}", harness.output()));
  let leased_to = dispatcher.leased_to.lock().unwrap().clone().unwrap();
  let output = harness.output();
  let fatal = fatal_of(&report, &leased_to, &output);
  assert!(
    fatal.starts_with("Fatal:oom:alloc_failed "),
    "{fatal}\n{output}"
  );
  assert!(
    retry_tagged(&report),
    "a grown child's allocation failure is retried\n{}",
    report.log
  );
}

#[test]
fn a_segfault_is_reported_with_its_signal() {
  let (report, leased_to, output, _harness) = report_for("segv", 60, 0, None);
  let fatal = fatal_of(&report, &leased_to, &output);
  assert!(
    !retry_tagged(&report),
    "retry, then cause: a final cause is not tagged\n{}",
    report.log
  );
  assert!(
    fatal.starts_with("Fatal:crash:SIGSEGV "),
    "{fatal}\n{output}"
  );
}

#[test]
fn a_governor_shed_is_reported_as_fatal_oom_shed() {
  let (report, leased_to, output, _harness) = report_for("sleep", 120, 0, Some(libc::SIGTERM));
  let fatal = fatal_of(&report, &leased_to, &output);
  assert!(
    retry_tagged(&report),
    "retry, then cause: a retryable cause is tagged\n{}",
    report.log
  );
  assert!(fatal.starts_with("Fatal:oom:shed "), "{fatal}\n{output}");
}

#[test]
fn a_stack_overflow_is_reported_as_a_segfault() {
  let (report, leased_to, output, _harness) = report_for("stack", 120, 0, None);
  let fatal = fatal_of(&report, &leased_to, &output);
  assert!(
    !retry_tagged(&report),
    "retry, then cause: a final cause is not tagged\n{}",
    report.log
  );
  assert!(
    fatal.starts_with("Fatal:crash:SIGSEGV "),
    "{fatal}\n{output}"
  );
}

/// A child that returns its own result (here the worker's Fatal for a conversion that failed
/// cleanly) and then exits cleanly (`--limit 1`) gets no second result from the harness.
#[test]
fn a_returned_result_and_a_clean_exit_report_nothing_more() {
  let dispatcher = Dispatcher::start();
  let harness = Harness::start(&dispatcher, "fail", 60, 0, &["--limit", "1"]);
  let report = dispatcher
    .receive(Duration::from_secs(180))
    .unwrap_or_else(|| panic!("no result reached the sink:\n{}", harness.output()));
  let output = harness.output();
  assert_eq!(report.taskid, TASK_ID, "{output}");
  assert!(
    report.log.contains("Fatal:conversion:caught")
      && !report.log.contains("reported by the harness"),
    "the worker's own result:\n{}",
    report.log
  );
  assert!(
    dispatcher.receive(Duration::from_secs(5)).is_none(),
    "a second result was sent for the task:\n{}",
    harness.output()
  );
  let naming_the_task: Vec<_> = harness
    .exit_report_dir()
    .and_then(|dir| fs::read_dir(dir).ok())
    .into_iter()
    .flatten()
    .flatten()
    .filter(|e| {
      fs::read_to_string(e.path()).is_ok_and(|t| t.contains(&format!("task {TASK_ID}\n")))
    })
    .map(|e| e.file_name())
    .collect();
  assert!(
    naming_the_task.is_empty(),
    "claims left naming the task: {naming_the_task:?}"
  );
}

#[test]
fn a_sigkill_is_reported_as_an_unrecorded_crash() {
  let (report, leased_to, output, _harness) = report_for("sleep", 120, 0, Some(libc::SIGKILL));
  let fatal = fatal_of(&report, &leased_to, &output);
  assert!(
    retry_tagged(&report),
    "retry, then cause: a retryable cause is tagged\n{}",
    report.log
  );
  assert!(
    fatal.starts_with("Fatal:crash:unrecorded "),
    "{fatal}\n{output}"
  );
}

/// A harness shutdown that ends a conversion is no verdict on the paper: nothing is reported (the
/// dispatcher re-leases the task), and the exit-report directory goes with the harness.
#[test]
fn a_shutdown_mid_conversion_reports_nothing() {
  let dispatcher = Dispatcher::start();
  let harness = Harness::start(&dispatcher, "sleep", 120, 0, &[]);
  assert!(
    harness.converting_child(Duration::from_secs(120)).is_some(),
    "{}",
    harness.output()
  );
  let dir = harness.exit_report_dir().expect("the directory");
  let output_path = harness.log.clone();
  drop(harness);
  let output = fs::read_to_string(output_path).unwrap_or_default();
  assert!(
    dispatcher.receive(Duration::from_secs(5)).is_none(),
    "a shutdown was reported as a result:\n{output}"
  );
  assert!(
    !Path::new(&dir).exists(),
    "the directory outlived the harness"
  );
}

/// Each child runs in its slot's own TMPDIR (`slot-NN` in the exit-report directory), emptied before
/// every spawn: what a SIGKILLed child leaves there goes with its respawn. The killed child is the idle
/// one, which the unresponsive-worker watchdog kills (an idle child's CPU time does not move); pericortex
/// 0.2.9 holds a `cortex_task*` directory while it waits for work (worker.rs:216), and ~11k such empty
/// directories a day piled up in the fleet's shared TMPDIR. A conversion runs there, Error-free.
#[test]
fn a_respawned_slot_starts_with_an_empty_tmpdir() {
  let dispatcher = Dispatcher::start();
  let harness = Harness::start(&dispatcher, "", 120, 0, &[]);
  let report = dispatcher
    .receive(Duration::from_secs(180))
    .unwrap_or_else(|| panic!("no result reached the sink:\n{}", harness.output()));
  let output = harness.output();
  assert_eq!(report.taskid, TASK_ID, "{output}");
  assert!(
    matches!(
      report.status.as_str(),
      "Status:conversion:0" | "Status:conversion:1"
    ) && !report
      .log
      .lines()
      .any(|line| line.starts_with("Error:") || line.starts_with("Fatal:")),
    "the conversion is Error-free ({}):\n{}",
    report.status,
    report.log
  );
  let slot = harness
    .exit_report_dir()
    .expect("the exit-report directory")
    .join("slot-01");
  let killed = match harness.claiming_pids().as_slice() {
    [pid] => *pid,
    pids => panic!("one child claims: {pids:?}\n{}", harness.output()),
  };
  // Every temporary file of the child and its subprocesses (ImageMagick reads its own two first) goes to the slot.
  let environ = fs::read(format!("/proc/{killed}/environ")).unwrap();
  for name in ["TMPDIR", "MAGICK_TEMPORARY_PATH", "MAGICK_TMPDIR"] {
    let value = environ
      .split(|byte| *byte == 0)
      .find_map(|entry| entry.strip_prefix(format!("{name}=").as_bytes()))
      .map(|value| PathBuf::from(String::from_utf8_lossy(value).into_owned()));
    assert_eq!(
      value.as_deref(),
      Some(slot.as_path()),
      "the child's {name} is its slot's"
    );
  }
  let leftover = slot.join("magick-leftover");
  fs::write(&leftover, b"a delegate file of a killed convert").unwrap();
  // SAFETY: signalling the harness's child, as the unresponsive-worker watchdog does.
  unsafe {
    libc::kill(killed, libc::SIGKILL);
  }
  wait_for(Duration::from_secs(60), || {
    harness
      .claiming_pids()
      .iter()
      .any(|pid| *pid != killed)
      .then_some(())
  })
  .unwrap_or_else(|| panic!("the slot was not respawned:\n{}", harness.output()));
  assert!(
    slot.is_dir() && !leftover.exists(),
    "the respawned slot's TMPDIR still holds the killed child's files: {:?}",
    fs::read_dir(&slot)
      .map(|entries| entries.flatten().map(|e| e.file_name()).collect::<Vec<_>>())
      .unwrap_or_default()
  );
}
