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
