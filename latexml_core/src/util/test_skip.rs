//! The skip log: a test that cannot run here says so, on stderr and as one `<test>\t<reason>` line in a file that CI
//! prints. In the core crate so that the tests of every crate write the same one.

use std::{cell::RefCell, io::Write, path::PathBuf};

thread_local! {
  /// This thread's own log, for the tests of the skip log itself.
  static LOG_OVERRIDE: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

/// Skip the running test: [`skip`] under its own name.
pub fn skip_this(reason: &str) { skip(&current_test_name(), reason); }

/// Record a skipped test: Perl's `diag("Skip: …")` on stderr and one line in [`skip_log_path`]. The only writer of
/// the skip log.
pub fn skip(test: &str, reason: &str) {
  eprintln!("Skip: {reason}");
  // (a reason may show a run's output below its first line)
  let line = format!("{test}\t{}\n", reason.lines().next().unwrap_or_default());
  let path = skip_log_path();
  // One `write_all` of one line on an O_APPEND file: nextest's concurrent test processes do not interleave.
  let written = std::fs::OpenOptions::new()
    .create(true)
    .append(true)
    .open(&path)
    .and_then(|mut log| log.write_all(line.as_bytes()));
  if let Err(err) = written {
    eprintln!("Skip log {}: {err}", path.display());
  }
}

/// `LATEXML_TEST_SKIP_LOG`, else `test-skips.log` in the cargo target directory of the running test binary (the one
/// cargo tags with `CACHEDIR.TAG`, however deep the binary lies in it), else in the temporary directory.
pub fn skip_log_path() -> PathBuf {
  if let Some(path) = LOG_OVERRIDE.with(|cell| cell.borrow().clone()) {
    return path;
  }
  if let Some(path) = std::env::var_os("LATEXML_TEST_SKIP_LOG") {
    return PathBuf::from(path);
  }
  std::env::current_exe()
    .ok()
    .and_then(|exe| {
      exe
        .ancestors()
        .find(|dir| dir.join("CACHEDIR.TAG").is_file())
        .map(|target| target.join("test-skips.log"))
    })
    .unwrap_or_else(|| std::env::temp_dir().join("latexml-test-skips.log"))
}

/// Run `body` with this thread's skips written to `path`.
pub fn with_skip_log<R>(path: PathBuf, body: impl FnOnce() -> R) -> R {
  LOG_OVERRIDE.with(|cell| *cell.borrow_mut() = Some(path));
  let result = body();
  LOG_OVERRIDE.with(|cell| *cell.borrow_mut() = None);
  result
}

/// The running `#[test]`'s path (`module::test`): libtest names each test's thread after it.
pub fn current_test_name() -> String {
  std::thread::current()
    .name()
    .unwrap_or("<unnamed test>")
    .to_string()
}
