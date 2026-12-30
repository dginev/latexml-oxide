//! CLI log-file locking, breach mirroring, and signal cleanup (`LOGFILE`, `LOGONBREACH`).

use std::{fs::OpenOptions, io::Write, process::Command};

const HELLO_TEX: &str = "\\documentclass{article}\n\\begin{document}\nHello.\n\\end{document}\n";
const LOOP_TEX: &str = "\\documentclass{article}\n\\begin{document}\nHello.\n\\count255=0\n\
                        \\loop\\advance\\count255 by 1 \\ifnum\\count255>0 \\repeat\n\\end{document}\n";

/// Two concurrent runs of inputs with the same stem in one directory must not clobber each other's default log: while a
/// live run holds `main.latexml.log`, a second one writes `main.<pid>.latexml.log`; a later run reuses
/// `main.latexml.log`.
#[test]
fn concurrent_default_log_uses_alternate_name_while_locked() {
  let work = tempfile::tempdir().expect("tempdir");
  let src_dir = work.path().join("a");
  std::fs::create_dir_all(&src_dir).unwrap();
  std::fs::write(src_dir.join("main.tex"), HELLO_TEX).unwrap();

  let primary_log = work.path().join("main.latexml.log");
  let sentinel = "live run log\n";
  let held = OpenOptions::new()
    .create(true)
    .write(true)
    .truncate(true)
    .open(&primary_log)
    .expect("create primary log");
  (&held).write_all(sentinel.as_bytes()).unwrap();
  held.try_lock().expect("lock primary log");

  let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["a/main.tex", "--dest=a/out.xml", "--nocomments"])
    .current_dir(work.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&out.stderr);
  assert!(out.status.success(), "stderr:\n{stderr}");

  // Release the lock before reading `primary_log` (Windows mandatory locks block reads from a
  // second handle while held) and verify the primary log stayed untouched.
  drop(held);
  assert_eq!(
    std::fs::read_to_string(&primary_log).unwrap(),
    sentinel,
    "locked primary log was clobbered:\n{stderr}"
  );

  // A second distinct log must have been written and completed.
  let alt_logs: Vec<_> = std::fs::read_dir(work.path())
    .unwrap()
    .filter_map(Result::ok)
    .map(|e| e.file_name().to_string_lossy().into_owned())
    .filter(|name| {
      name.starts_with("main.") && name.ends_with(".latexml.log") && name != "main.latexml.log"
    })
    .collect();
  assert_eq!(
    alt_logs.len(),
    1,
    "expected one alternate log beside main.latexml.log, found {alt_logs:?}\nstderr:\n{stderr}"
  );
  let alt_text = std::fs::read_to_string(work.path().join(&alt_logs[0])).unwrap();
  assert!(
    alt_text.trim_end().ends_with("Status:conversion:0"),
    "alternate log incomplete:\n{alt_text}"
  );

  // With the lock released, a subsequent sequential run reuses `main.latexml.log`.
  let out2 = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["a/main.tex", "--dest=a/out2.xml", "--nocomments"])
    .current_dir(work.path())
    .output()
    .expect("spawn sequential latexml_oxide");
  assert!(
    out2.status.success(),
    "stderr:\n{}",
    String::from_utf8_lossy(&out2.stderr)
  );
  let replaced = std::fs::read_to_string(&primary_log).unwrap();
  assert!(
    replaced.trim_end().ends_with("Status:conversion:0"),
    "sequential run did not replace unlocked primary log:\n{replaced}"
  );

  // Non-regular log destination (`/dev/null` on Unix, `NUL` on Windows) must not fail `ftruncate`.
  let null_dev = if cfg!(windows) { "NUL" } else { "/dev/null" };
  let out_null = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args([
      "a/main.tex",
      "--dest=a/out_null.xml",
      "--nocomments",
      &format!("--log={null_dev}"),
    ])
    .current_dir(work.path())
    .output()
    .expect("spawn latexml_oxide with null log");
  assert!(
    out_null.status.success(),
    "--log={null_dev} failed:\n{}",
    String::from_utf8_lossy(&out_null.stderr)
  );
}

/// The note about the written log is one line, naming the file and its size.
#[test]
fn the_written_log_is_noted_in_one_line() {
  let work = tempfile::tempdir().expect("tempdir");
  std::fs::write(work.path().join("hello.tex"), HELLO_TEX).unwrap();
  let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
    .args(["hello.tex", "--dest=o.xml", "--log=x.log"])
    .current_dir(work.path())
    .output()
    .expect("spawn latexml_oxide");
  let stderr = String::from_utf8_lossy(&out.stderr);
  let bytes = std::fs::metadata(work.path().join("x.log")).unwrap().len();
  let line = format!("Info:writer:wrote Wrote 'x.log' ({bytes} bytes)");
  assert!(stderr.lines().any(|l| l == line), "{line}\n{stderr}");
}

/// An archive run mirrors its log in `<archive>.latexml.log` unless that name is the user's: the file `--log` names
/// (review of 2026-12-30, S1: `MINE` was emptied and removed, for `.zip` and EPUB alike), under another spelling or
/// through a link too, a link, or a file with a second name (named by `--log` or not). The bytes stay, nothing is left.
#[test]
fn an_archive_run_keeps_the_users_log_of_the_mirrors_name() {
  for (dest, log) in [
    ("p.zip", "p.zip.latexml.log"),
    ("p.epub", "p.epub.latexml.log"),
    ("p.zip", "./sub/../p.zip.latexml.log"),
    #[cfg(unix)]
    ("p.zip", "link.log"),
    #[cfg(unix)]
    ("p.zip", "second-name.log"),
    #[cfg(unix)]
    ("p.zip", "hard-link.log"),
  ] {
    let work = tempfile::tempdir().expect("tempdir");
    let at = |name: &str| work.path().join(name);
    std::fs::write(at("hello.tex"), HELLO_TEX).unwrap();
    std::fs::create_dir(at("sub")).unwrap();
    let mirror = at(&format!("{dest}.latexml.log"));
    std::fs::write(&mirror, "MINE\n").unwrap();
    #[cfg(unix)]
    match log {
      "link.log" => std::os::unix::fs::symlink(&mirror, at(log)).unwrap(),
      "second-name.log" => {
        std::fs::write(at("other.log"), "OTHER\n").unwrap();
        std::fs::hard_link(&mirror, at(log)).unwrap();
      },
      "hard-link.log" => std::fs::hard_link(&mirror, at(log)).unwrap(),
      _ => {},
    }
    // (`second-name.log` is the mirror's file under a name `--log` does not give: the run logs to `other.log`)
    let named = if log == "second-name.log" {
      "other.log"
    } else {
      log
    };
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "hello.tex",
        &format!("--dest={dest}"),
        &format!("--log={named}"),
      ])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{dest} {log}:\n{stderr}");
    assert!(at(dest).is_file(), "{dest} {log}: the archive\n{stderr}");
    assert_eq!(
      std::fs::read_to_string(&mirror).ok().as_deref(),
      Some("MINE\n"),
      "{dest} --log={log}: the user's file of the mirror's name\n{stderr}"
    );
    if log == "second-name.log" {
      assert_eq!(std::fs::read_to_string(at(log)).unwrap(), "MINE\n");
      assert_eq!(std::fs::read_to_string(at("other.log")).unwrap(), "OTHER\n");
    }
    let mut left: Vec<String> = std::fs::read_dir(work.path())
      .unwrap()
      .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
      .filter(|name| {
        !["link.log", "second-name.log", "hard-link.log", "other.log"].contains(&name.as_str())
      })
      .collect();
    left.sort();
    assert_eq!(
      left,
      ["hello.tex", dest, &format!("{dest}.latexml.log"), "sub"],
      "{dest} --log={log}: nothing else is left\n{stderr}"
    );
  }
}

/// An archive that cannot be read, converted to a `.zip` or an EPUB while the user's log exists: the log is kept, and
/// the run's mirror `<archive>.latexml.log` is removed as at every normal end (review of 2026-12-30, N1: it was left,
/// empty). Without the user's log the Fatal is written there, and the mirror goes as well.
#[test]
fn a_bad_archive_leaves_no_mirror_of_an_archive_run() {
  for dest in ["p.zip", "p.epub"] {
    for kept in [true, false] {
      let work = tempfile::tempdir().expect("tempdir");
      let at = |name: &str| work.path().join(name);
      std::fs::write(at("bad.zip"), "x\n").unwrap();
      if kept {
        std::fs::write(at("bad.latexml.log"), "MINE\n").unwrap();
      }
      let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
        .args(["bad.zip", &format!("--dest={dest}")])
        .current_dir(work.path())
        .output()
        .expect("spawn latexml_oxide");
      let stderr = String::from_utf8_lossy(&out.stderr);
      assert_eq!(out.status.code(), Some(1), "{dest}:\n{stderr}");
      assert_eq!(
        stderr.lines().filter(|l| l.starts_with("Fatal:")).count(),
        1,
        "{dest}: one Fatal\n{stderr}"
      );
      let log = std::fs::read_to_string(at("bad.latexml.log")).unwrap();
      if kept {
        assert_eq!(log, "MINE\n", "{dest}: the user's log is kept");
      } else {
        assert_eq!(
          log.trim_end().lines().last(),
          Some("Status:conversion:3"),
          "{dest}: the Fatal's log\n{log}"
        );
      }
      let mut left: Vec<String> = std::fs::read_dir(work.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
      left.sort();
      assert_eq!(
        left,
        ["bad.latexml.log", "bad.zip"],
        "{dest} (kept: {kept}): nothing else is left\n{stderr}"
      );
    }
  }
}

/// On a hard watchdog breach (wall-clock timeout exit 124, or RSS ceiling exit
/// 137 on Linux), `--log` is already mirrored on disk and ends with the breach's
/// `Fatal:` line and `Status:conversion:3`.
#[test]
fn watchdog_breach_writes_complete_log() {
  // Wall-clock timeout (portable across all OSes).
  {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("slow.tex"), LOOP_TEX).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "slow.tex",
        "--dest=slow.xml",
        "--nocomments",
        "--timeout=2",
        "--log=timeout.log",
      ])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let code = out.status.code();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
      matches!(code, Some(124) | Some(1)),
      "unexpected exit {code:?}:\n{stderr}"
    );
    let log_path = work.path().join("timeout.log");
    assert!(
      log_path.is_file(),
      "timeout breach (exit {code:?}) left no log file:\n{stderr}"
    );
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(
      log.lines().any(|l| l.starts_with("Fatal:")),
      "timeout log missing ^Fatal: line:\n{log}"
    );
    assert_eq!(
      log.trim_end().lines().last(),
      Some("Status:conversion:3"),
      "timeout log did not end in Status:conversion:3:\n{log}"
    );
  }

  // Hard watchdog RSS ceiling breach (exit 137 on Linux; ~100 ms with 1 MiB ceiling).
  #[cfg(target_os = "linux")]
  {
    let work = tempfile::tempdir().expect("tempdir");
    std::fs::write(work.path().join("slow.tex"), LOOP_TEX).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "slow.tex",
        "--dest=slow.xml",
        "--nocomments",
        "--max-memory=1",
        "--log=rss.log",
      ])
      .current_dir(work.path())
      .output()
      .expect("spawn latexml_oxide");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(137), "expected exit 137:\n{stderr}");
    let log_path = work.path().join("rss.log");
    assert!(
      log_path.is_file(),
      "RSS breach (exit 137) left no log file:\n{stderr}"
    );
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(
      log.lines().any(|l| l.starts_with("Fatal:oom:rss ")),
      "RSS breach log missing ^Fatal:oom:rss line:\n{log}"
    );
    assert_eq!(
      log.trim_end().lines().last(),
      Some("Status:conversion:3"),
      "RSS breach log did not end in Status:conversion:3:\n{log}"
    );
  }
}

/// SIGINT and SIGTERM during an archive conversion remove the unpacked archive
/// temp directory and leave a completed log ending in `Status:conversion:3`.
#[cfg(unix)]
#[test]
fn signal_removes_unpacked_archive_and_leaves_log() {
  use std::time::{Duration, Instant};

  use rustix::process::{Pid, Signal, kill_process};

  let work = tempfile::tempdir().expect("tempdir");
  let zip_path = work.path().join("loop.zip");
  {
    let file = std::fs::File::create(&zip_path).unwrap();
    let mut zw = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default();
    zw.start_file("main.tex", opts).unwrap();
    zw.write_all(LOOP_TEX.as_bytes()).unwrap();
    zw.finish().unwrap();
  }

  for (sig_name, sig) in [("SIGINT", Signal::INT), ("SIGTERM", Signal::TERM)] {
    let tmp = work.path().join(format!("tmp_{sig_name}"));
    std::fs::create_dir_all(&tmp).unwrap();
    let log_path = work.path().join(format!("{sig_name}.log"));
    let mut child = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        zip_path.to_str().unwrap(),
        "--whatsin=archive",
        "--dest=out.xml",
        "--nocomments",
        "--timeout=60",
        &format!("--log={}", log_path.display()),
      ])
      .env("TMPDIR", &tmp)
      .current_dir(work.path())
      .stdout(std::process::Stdio::null())
      .stderr(std::process::Stdio::piped())
      .spawn()
      .expect("spawn latexml_oxide");

    // Wait until the archive is unpacked into `tmp` (`main.tex` extracted).
    let deadline = Instant::now() + Duration::from_secs(15);
    let mut unpacked = false;
    while Instant::now() < deadline {
      let has_main = std::fs::read_dir(&tmp)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .any(|entry| entry.path().join("main.tex").is_file());
      if has_main {
        unpacked = true;
        break;
      }
      if child.try_wait().unwrap().is_some() {
        break;
      }
      std::thread::sleep(Duration::from_millis(25));
    }
    assert!(
      unpacked,
      "{sig_name}: archive was not unpacked before deadline"
    );

    let pid = Pid::from_raw(child.id() as i32).expect("valid child pid");
    kill_process(pid, sig).expect("send signal");
    let out = child.wait_with_output().expect("wait for child");
    let stderr = String::from_utf8_lossy(&out.stderr);

    let leftovers: Vec<_> = std::fs::read_dir(&tmp)
      .unwrap()
      .filter_map(Result::ok)
      .map(|e| e.file_name().to_string_lossy().into_owned())
      .collect();
    assert!(
      leftovers.is_empty(),
      "{sig_name}: unpacked archive survived signal: {leftovers:?}\nstatus: {:?}\nstderr:\n{stderr}",
      out.status
    );
    assert!(
      log_path.is_file(),
      "{sig_name}: log file missing after signal\nstatus: {:?}\nstderr:\n{stderr}",
      out.status
    );
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(
      log.lines().any(|l| l.starts_with("Fatal:")),
      "{sig_name}: log missing ^Fatal: line:\n{log}"
    );
    assert_eq!(
      log.trim_end().lines().last(),
      Some("Status:conversion:3"),
      "{sig_name}: log did not end in Status:conversion:3:\n{log}"
    );
  }
}

/// A signal ends a run whose own exit is stuck: a time breach's line to a stderr nobody reads never returns, and
/// SIGTERM waited a minute for that exit and left with its code 124 (review of 2026-12-30, F1); it now waits the
/// sweep's bound. (A loaded host breaches before the pipe is full and leaves by itself: the limit is then raised.)
#[cfg(unix)]
#[test]
fn a_signal_ends_a_run_whose_breach_is_stuck() {
  use std::{
    os::unix::process::ExitStatusExt,
    time::{Duration, Instant},
  };

  use rustix::process::{Pid, Signal, kill_process};

  const TYPEOUT_TEX: &str = "\\documentclass{article}\n\\begin{document}\nHello.\n\\count255=0\n\
                             \\loop\\advance\\count255 by 1 \\typeout{line \\the\\count255}\\ifnum\\count255>0 \
                             \\repeat\n\\end{document}\n";
  let work = tempfile::tempdir().expect("tempdir");
  std::fs::write(work.path().join("typeout.tex"), TYPEOUT_TEX).unwrap();
  // (its stderr is a pipe this test holds and never reads: it fills, and every later write blocks)
  let stuck = [1u64, 5, 20].into_iter().find_map(|limit| {
    let mut child = Command::new(env!("CARGO_BIN_EXE_latexml_oxide"))
      .args([
        "typeout.tex",
        "--dest=out.xml",
        &format!("--timeout={limit}"),
      ])
      .current_dir(work.path())
      .stdout(std::process::Stdio::null())
      .stderr(std::process::Stdio::piped())
      .spawn()
      .expect("spawn latexml_oxide");
    std::thread::sleep(Duration::from_secs(limit + 3));
    child.try_wait().unwrap().is_none().then_some(child)
  });
  let mut child = stuck.expect("the run is stuck on its stderr under one of the limits");
  let pid = Pid::from_raw(child.id() as i32).expect("valid child pid");
  kill_process(pid, Signal::TERM).expect("send signal");
  let sent = Instant::now();
  let status = loop {
    if let Some(status) = child.try_wait().unwrap() {
      break status;
    }
    if sent.elapsed() > Duration::from_secs(30) {
      child.kill().expect("kill");
      let _ = child.wait();
      panic!("SIGTERM did not end the run within 30 s");
    }
    std::thread::sleep(Duration::from_millis(50));
  };
  assert_eq!(status.signal(), Some(15), "ended by the signal: {status:?}");
}
