//! A run a signal stops ends by that signal, after its cleanup, and leaves no scratch and no false log.

use std::{
  io::Write,
  os::unix::process::{CommandExt, ExitStatusExt},
  path::Path,
  process::{Child, Command, ExitStatus, Stdio},
  time::{Duration, Instant},
};

use rustix::process::{Pid, Signal, kill_process, kill_process_group};

const BIN: &str = env!("CARGO_BIN_EXE_latexml_oxide");
const HELLO_TEX: &str = "\\documentclass{article}\n\\begin{document}\nHello.\n\\end{document}\n";
const LOOP_TEX: &str = "\\documentclass{article}\n\\begin{document}\nHello.\n\\count255=0\n\
                        \\loop\\advance\\count255 by 1 \\ifnum\\count255>0 \\repeat\n\\end{document}\n";

/// Whether this process, and so every child it starts, ignores one of `signals` (a test run in a shell's background
/// job or under `nohup`): a shell or a run that inherits that is not ended by it, and the test says so and stops.
fn ignored_here(signals: &[Signal]) -> bool {
  let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
  let mask = status
    .lines()
    .find_map(|line| line.strip_prefix("SigIgn:"))
    .and_then(|mask| u64::from_str_radix(mask.trim(), 16).ok())
    .unwrap_or(0);
  let ignored = signals
    .iter()
    .any(|signal| mask >> (signal.as_raw() - 1) & 1 == 1);
  if ignored {
    eprintln!("Skip: this process ignores one of {signals:?}");
  }
  ignored
}

/// Waits up to `limit` for `done`.
fn wait_for(limit: Duration, mut done: impl FnMut() -> bool) -> bool {
  let deadline = Instant::now() + limit;
  while Instant::now() < deadline {
    if done() {
      return true;
    }
    std::thread::sleep(Duration::from_millis(5));
  }
  false
}

/// How `run` ended within `limit`; `None` when it did not.
fn ended(run: &mut Run, limit: Duration) -> Option<ExitStatus> {
  let mut status = None;
  wait_for(limit, || {
    status = run.0.try_wait().expect("wait for the run");
    status.is_some()
  });
  status
}

/// A run that ends with its test: one a failed assertion leaves would go on, a blocked write with no `--timeout` for good.
struct Run(Child);

impl Run {
  fn start(command: &mut Command) -> Self {
    let command = command.stdout(Stdio::null()).stderr(Stdio::null());
    Run(command.spawn().expect("spawn the run"))
  }
}

impl Drop for Run {
  fn drop(&mut self) {
    let _ = self.0.kill();
    let _ = self.0.wait();
  }
}

fn send(run: &Run, signal: Signal) {
  kill_process(Pid::from_raw(run.0.id() as i32).expect("a pid"), signal).expect("send the signal");
}

/// The names in `dir` that `wanted` accepts.
fn names(dir: &Path, wanted: impl Fn(&str) -> bool) -> Vec<String> {
  let mut names: Vec<String> = std::fs::read_dir(dir)
    .expect("read the directory")
    .filter_map(Result::ok)
    .map(|entry| entry.file_name().to_string_lossy().into_owned())
    .filter(|name| wanted(name))
    .collect();
  names.sort();
  names
}

/// The log at `path` ends as a stopped run's does.
fn assert_stopped_log(path: &Path) {
  let log = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
  let last: Vec<&str> = log.lines().rev().take(2).collect();
  assert_eq!(last[0], "Status:conversion:3", "{log}");
  assert!(last[1].starts_with("Fatal:interrupt:signal "), "{log}");
}

/// The parent sees which signal ended the run (`WIFSIGNALED`), as for a program that takes none.
#[test]
fn each_signal_ends_the_run_by_itself() {
  let signals = [Signal::INT, Signal::TERM, Signal::HUP];
  if ignored_here(&signals) {
    return;
  }
  for signal in signals {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("loop.tex"), LOOP_TEX).unwrap();
    let log = work.path().join("loop.latexml.log");
    let mut child = Run::start(
      Command::new(BIN)
        .args(["loop.tex", "--dest=o.xml", "--timeout=60"])
        .current_dir(work.path()),
    );
    assert!(wait_for(Duration::from_secs(30), || log.is_file()));
    send(&child, signal);
    let status = ended(&mut child, Duration::from_secs(20)).expect("the signal ends the run");
    assert_eq!(status.signal(), Some(signal.as_raw()), "{status}");
    assert_stopped_log(&log);
  }
}

/// One Ctrl+C (SIGINT to the terminal's process group) stops a batch script: bash goes on with its loop unless the
/// program it waited for died of SIGINT (bash manual, "Signals").
#[test]
fn one_interrupt_stops_a_shell_loop() {
  if ignored_here(&[Signal::INT]) {
    return;
  }
  let work = tempfile::tempdir().expect("tempdir");
  std::fs::write(work.path().join("loop.tex"), LOOP_TEX).unwrap();
  let script = "for i in 1 2 3; do echo run >> started; \
                \"$0\" loop.tex --dest=o.xml --timeout=4 --log=$i.log; done";
  let mut shell = Run::start(
    Command::new("bash")
      .args(["-c", script, BIN])
      .current_dir(work.path())
      .process_group(0),
  );
  assert!(wait_for(Duration::from_secs(30), || work
    .path()
    .join("1.log")
    .is_file()));
  let group = Pid::from_raw(shell.0.id() as i32).expect("a pid");
  kill_process_group(group, Signal::INT).expect("interrupt the group");
  let status = ended(&mut shell, Duration::from_secs(40)).expect("the loop ends");
  let started = std::fs::read_to_string(work.path().join("started")).unwrap();
  assert_eq!(started, "run\n", "conversions started ({status})");
  assert_eq!(status.signal(), Some(Signal::INT.as_raw()), "{status}");
}

/// A signal the process was started ignoring (`nohup`, a script's background job) stays ignored; the others still end
/// the run with its cleanup.
#[cfg(target_os = "linux")]
#[test]
fn a_signal_ignored_at_the_start_stays_ignored() {
  let work = tempfile::tempdir().expect("tempdir");
  std::fs::write(work.path().join("loop.tex"), LOOP_TEX).unwrap();
  let log = work.path().join("loop.latexml.log");
  let mut child = Run::start(
    Command::new("sh")
      .args(["-c", "trap '' INT HUP; exec \"$0\" \"$@\"", BIN])
      .args(["loop.tex", "--dest=o.xml", "--timeout=60"])
      .current_dir(work.path()),
  );
  assert!(wait_for(Duration::from_secs(30), || log.is_file()));
  send(&child, Signal::INT);
  send(&child, Signal::HUP);
  std::thread::sleep(Duration::from_millis(500));
  assert!(
    child.0.try_wait().unwrap().is_none(),
    "an ignored signal ended the run"
  );
  send(&child, Signal::TERM);
  let status = ended(&mut child, Duration::from_secs(20)).expect("SIGTERM ends the run");
  assert_eq!(status.signal(), Some(Signal::TERM.as_raw()), "{status}");
  assert_stopped_log(&log);
}

fn make_pipe(path: &Path) {
  let made = Command::new("mkfifo")
    .arg(path)
    .status()
    .expect("run mkfifo");
  assert!(made.success());
}

/// `--log=<named pipe>` is opened once, for the write: its reader gets the whole log.
#[test]
fn a_named_pipe_takes_the_log_whole() {
  let work = tempfile::tempdir().expect("tempdir");
  std::fs::write(work.path().join("hello.tex"), HELLO_TEX).unwrap();
  let pipe = work.path().join("pipe");
  make_pipe(&pipe);
  let reader = {
    let pipe = pipe.clone();
    std::thread::spawn(move || std::fs::read_to_string(pipe).expect("read the pipe"))
  };
  let mut child = Run::start(
    Command::new(BIN)
      .args(["hello.tex", "--dest=o.xml", "--timeout=60", "--log=pipe"])
      .current_dir(work.path()),
  );
  let status = ended(&mut child, Duration::from_secs(60)).expect("the run ends");
  assert!(status.success(), "{status}");
  let log = reader.join().expect("the reader");
  assert_eq!(log.lines().last(), Some("Status:conversion:0"), "{log}");
}

/// A last write that blocks (a pipe nobody reads) is still ended by a signal, the output already written.
#[test]
fn a_signal_ends_a_blocked_last_write() {
  if ignored_here(&[Signal::TERM]) {
    return;
  }
  let work = tempfile::tempdir().expect("tempdir");
  std::fs::write(work.path().join("hello.tex"), HELLO_TEX).unwrap();
  make_pipe(&work.path().join("pipe"));
  let mut child = Run::start(
    Command::new(BIN)
      .args(["hello.tex", "--dest=o.xml", "--timeout=0", "--log=pipe"])
      .current_dir(work.path()),
  );
  let output = work.path().join("o.xml");
  assert!(wait_for(Duration::from_secs(60), || output.is_file()));
  std::thread::sleep(Duration::from_millis(300));
  send(&child, Signal::TERM);
  let status = ended(&mut child, Duration::from_secs(10)).expect("the signal ends the write");
  assert_eq!(status.signal(), Some(Signal::TERM.as_raw()), "{status}");
}

/// A stopped archive run leaves its log under `<archive>.latexml.log`, the mirror's own name, and the next run to that
/// archive takes it away: `paper.latexml.log`, the user's, never holds a Fatal beside a good archive.
#[test]
fn a_stopped_archive_run_leaves_no_false_log() {
  if ignored_here(&[Signal::TERM]) {
    return;
  }
  for archive in ["p.zip", "p.epub"] {
    for own in [None, Some("mine\n")] {
      let work = tempfile::tempdir().expect("tempdir");
      let source = work.path().join("paper.tex");
      let users = work.path().join("paper.latexml.log");
      let mirror = format!("{archive}.latexml.log");
      if let Some(own) = own {
        std::fs::write(&users, own).unwrap();
      }
      let logs = || names(work.path(), |name| name.ends_with(".log"));
      let kept = if own.is_some() {
        vec!["paper.latexml.log".to_string()]
      } else {
        vec![]
      };
      let dest = format!("--dest={archive}");

      std::fs::write(&source, LOOP_TEX).unwrap();
      let mut child = Run::start(
        Command::new(BIN)
          .args(["paper.tex", &dest, "--timeout=60"])
          .current_dir(work.path()),
      );
      // (the log file is made a moment before the run can write a last line to it)
      let _ = wait_for(Duration::from_secs(10), || {
        std::fs::metadata(work.path().join(&mirror)).is_ok_and(|log| log.len() > 0)
      });
      send(&child, Signal::TERM);
      ended(&mut child, Duration::from_secs(20)).expect("the signal ends the run");
      assert_eq!(logs(), [vec![mirror.clone()], kept.clone()].concat());
      assert_stopped_log(&work.path().join(&mirror));

      std::fs::write(&source, HELLO_TEX).unwrap();
      let mut good = Run::start(
        Command::new(BIN)
          .args(["paper.tex", &dest])
          .current_dir(work.path()),
      );
      let done = ended(&mut good, Duration::from_secs(60)).expect("the run ends");
      assert!(done.success(), "{done}");
      // An EPUB writes its log outside the container, never over a file (OXIDIZED_DESIGN_DIVERGENCES #1037).
      let users_log = std::fs::read_to_string(&users).ok();
      match (own, archive) {
        (Some(own), _) => assert_eq!(users_log.as_deref(), Some(own)),
        (None, "p.zip") => assert_eq!(users_log, None),
        (None, _) => assert_eq!(
          users_log.as_deref().and_then(|log| log.lines().last()),
          Some("Status:conversion:0")
        ),
      }
      assert!(!work.path().join(&mirror).exists(), "{mirror} is left");
    }
  }
}

/// Signals at 20 moments while an archive of many files is unpacked: no unpacked tree is left.
#[test]
fn no_moment_of_the_unpacking_leaves_a_tree() {
  if ignored_here(&[Signal::TERM]) {
    return;
  }
  let work = tempfile::tempdir().expect("tempdir");
  let archive = work.path().join("many.zip");
  let mut zip = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
  let options = zip::write::SimpleFileOptions::default();
  for file in 0..4000 {
    zip
      .start_file(format!("d{}/f{file}.txt", file % 50), options)
      .unwrap();
    zip.write_all(b"text\n").unwrap();
  }
  zip.start_file("main.tex", options).unwrap();
  zip.write_all(LOOP_TEX.as_bytes()).unwrap();
  zip.finish().unwrap();

  let mut left = Vec::new();
  for moment in 0..20 {
    let tmp = work.path().join(format!("tmp{moment}"));
    std::fs::create_dir(&tmp).unwrap();
    let mut child = Run::start(
      Command::new(BIN)
        .args(["many.zip", "--dest=o.xml", "--timeout=60"])
        .env("TMPDIR", &tmp)
        .current_dir(work.path()),
    );
    assert!(wait_for(Duration::from_secs(30), || {
      std::fs::read_dir(&tmp).unwrap().next().is_some()
    }));
    std::thread::sleep(Duration::from_millis(moment * 4));
    send(&child, Signal::TERM);
    ended(&mut child, Duration::from_secs(20)).expect("the signal ends the run");
    if std::fs::read_dir(&tmp).unwrap().next().is_some() {
      left.push(moment);
    }
  }
  assert!(left.is_empty(), "a tree is left after the moments {left:?}");
}
