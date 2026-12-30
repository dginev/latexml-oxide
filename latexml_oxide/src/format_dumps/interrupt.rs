//! A signal that stops the run: what the run has begun is undone, then the process ends by that signal, as one that
//! takes no signals would. A shell loop goes on after a program that exits (130 included) and stops after one SIGINT
//! killed (bash manual, "Signals"; signal(7)); Perl LaTeXML dies with a Fatal instead (Core.pm:299-303, SIGINT, SIGTERM).

use std::sync::{Once, PoisonError};

use latexml_core::watchdog;

/// SIGINT's number; Windows' console events, which carry none, end the run with its status (128 + 2).
const SIGINT: i32 = 2;

/// Installs, once per process, the handler of the signals that stop a run: SIGINT, SIGTERM and SIGHUP, or on Windows
/// Ctrl+C, Ctrl+Break and closing the console. It undoes a format build (issue 988), ends the log mirror with its
/// Fatal and status, kills the run's child processes, removes its scratch files and ends the process.
pub fn install_interrupt_handler() {
  static INSTALLED: Once = Once::new();
  INSTALLED.call_once(|| {
    if let Err(e) = take_signals() {
      super::note(log::Level::Warn, format_args!(
        "[format_dumps] cannot take the interrupt ({e}): a build interrupted now counts as one that failed"
      ));
    }
  });
}

/// The cleanup of a run `signal` stops, and its end.
fn stop(signal: i32) -> ! {
  // (a shell's status for a program that signal killed)
  let code = 128 + signal;
  // The record stays locked until the process ends, so the build cannot record an outcome after its undo
  // (`set_in_flight` waits).
  let mut record = None;
  if watchdog::try_claim_exit(code) {
    let build = record
      .insert(
        super::IN_FLIGHT
          .lock()
          .unwrap_or_else(PoisonError::into_inner),
      )
      .take();
    if let Some(build) = build {
      super::undo(build);
      if latexml_core::util::logger::stderr_admits(log::Level::Info) {
        watchdog::write_stderr_unlocked(format_args!(
          "[format_dumps] interrupted: the format build was cancelled; the next conversion builds it again\n"
        ));
      }
    }
    latexml_core::util::logger::write_log_mirror_unlocked(format_args!(
      "Fatal:interrupt:signal latexml-oxide: interrupted by signal — exiting process\n\
       Status:conversion:3\n"
    ));
  } else if !watchdog::take_over_normal_end(code) {
    // Another exit is under way and ends the process; one that is stuck (its line to a stderr nobody reads) does not
    // outlast the signal.
    watchdog::await_claimed_exit();
  }
  watchdog::kill_registered_children();
  watchdog::remove_registered_paths();
  // Restores the default action and raises the signal. It does not return for these three, and like `exit_now` it runs
  // no exit handler: the converting thread still runs, and libxml2's destructor would free what it reads (#973).
  #[cfg(unix)]
  let _ = signal_hook::low_level::emulate_default_handler(signal);
  watchdog::exit_now(code)
}

/// The signals this process ignores, a bit each from SIGHUP's (1) up: `SigIgn` of a `/proc/<pid>/status` (proc(5)).
#[cfg(unix)]
fn ignored_signals(status: &str) -> Option<u64> {
  let mask = status
    .lines()
    .find_map(|line| line.strip_prefix("SigIgn:"))?;
  u64::from_str_radix(mask.trim(), 16).ok()
}

#[cfg(unix)]
fn take_signals() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
  let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
  take_signals_but(ignored_signals(&status))
}

/// Takes each of the three signals but those in `ignored`: one the process was started ignoring (`nohup`, a shell
/// script's background job) stays ignored. Where the system does not say which those are (`None`: macOS), all three
/// or, when one of them is ignored, none, as `ctrlc` decides; std and rustix have no safe `sigaction` to ask.
#[cfg(unix)]
fn take_signals_but(ignored: Option<u64>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
  use signal_hook::{
    consts::{SIGHUP, SIGTERM},
    iterator::Signals,
  };
  let mut signals = vec![SIGINT, SIGTERM, SIGHUP];
  match ignored {
    Some(ignored) => signals.retain(|signal| ignored >> (signal - 1) & 1 == 0),
    // (its own handler does nothing: signal-hook's, installed over it, ends the run)
    None => match ctrlc::try_set_handler(|| ()) {
      Ok(()) => {},
      Err(e @ ctrlc::Error::System(_)) => return Err(e.into()),
      Err(_) => return Ok(()),
    },
  }
  // The thread first: signals taken with no thread to act on them would be lost.
  let (ready, taken) = std::sync::mpsc::channel();
  std::thread::Builder::new()
    .name("latexml-signals".to_string())
    .spawn(move || match Signals::new(signals) {
      Ok(mut signals) => {
        let _ = ready.send(Ok(()));
        if let Some(signal) = signals.forever().next() {
          stop(signal);
        }
      },
      Err(e) => {
        let _ = ready.send(Err(e));
      },
    })?;
  Ok(taken.recv()??)
}

#[cfg(not(unix))]
fn take_signals() -> Result<(), ctrlc::Error> { ctrlc::try_set_handler(|| stop(SIGINT)) }

#[cfg(all(test, unix))]
mod tests {
  use std::os::unix::process::ExitStatusExt;

  use super::*;

  /// Where the ignored signals cannot be read, all three are taken, or none when one is ignored; SIGTERM ends the
  /// process either way, and the cleanup shows whether it was taken. The test reruns itself as that process.
  #[test]
  fn signals_are_taken_all_or_none_where_the_ignored_ones_are_unknown() {
    const CHILD: &str = "LATEXML_SIGNALS_UNKNOWN_CHILD";
    if let Some(scratch) = std::env::var_os(CHILD) {
      let _on_exit = watchdog::remove_on_exit(std::path::Path::new(&scratch));
      take_signals_but(None).expect("the signals");
      watchdog::write_stderr_unlocked(format_args!("installed\n"));
      signal_hook::low_level::raise(signal_hook::consts::SIGTERM).expect("raise");
      std::thread::sleep(std::time::Duration::from_secs(20));
      unreachable!("SIGTERM ends the process");
    }
    let name = "format_dumps::interrupt::tests::signals_are_taken_all_or_none_where_the_ignored_ones_are_unknown";
    for (setup, taken) in [("", true), ("trap '' HUP; ", false)] {
      let dir = tempfile::tempdir().expect("tempdir");
      let scratch = dir.path().join("scratch");
      std::fs::write(&scratch, "x").expect("write");
      let out = std::process::Command::new("sh")
        .args(["-c", &format!("{setup}exec \"$0\" \"$@\"")])
        .arg(std::env::current_exe().expect("the test binary"))
        .args([name, "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD, &scratch)
        .output()
        .expect("spawn the test binary");
      let stderr = String::from_utf8_lossy(&out.stderr);
      assert!(stderr.contains("installed"), "{stderr}");
      assert_eq!(out.status.signal(), Some(15), "{:?}\n{stderr}", out.status);
      assert_eq!(scratch.exists(), !taken, "{setup}: {stderr}");
    }
  }

  #[test]
  fn the_ignored_signals_are_read_from_the_status() {
    let status =
      "Name:\tlatexml_oxide\nSigBlk:\t0000000000000000\nSigIgn:\t0000000000001003\nSigCgt:\t0\n";
    assert_eq!(ignored_signals(status), Some(0x1003));
    assert_eq!(ignored_signals("Name:\tlatexml_oxide\n"), None);
  }
}
