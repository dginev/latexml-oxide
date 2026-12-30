//! The CLI's log file, opened and locked up front: the log is mirrored into it as the run writes it, so a run that a
//! timeout, a memory breach or a signal ends leaves its log too.

use std::{
  fs::{File, OpenOptions, TryLockError},
  io::{self, BufWriter, ErrorKind, Seek, SeekFrom, Write},
  path::Path,
  sync::Arc,
};

use latexml::config;

pub(super) struct OpenedLog {
  pub(super) path:           String,
  pub(super) file:           Arc<File>,
  /// An archive run's own file ([`open_archive_mirror`]): it goes at the run's end.
  pub(super) archive_mirror: bool,
}

impl OpenedLog {
  fn emptied(path: &str, file: File) -> Self {
    let _ = file.set_len(0);
    OpenedLog {
      path:           path.to_string(),
      file:           Arc::new(file),
      archive_mirror: false,
    }
  }

  /// Removes an archive run's mirror: on Unix before its lock goes, so that no other run opens it in between; Windows
  /// removes no open file.
  pub(super) fn remove(self) {
    #[cfg(not(unix))]
    drop(self.file);
    let _ = std::fs::remove_file(&self.path);
  }
}

/// Opens the log the user is to have, `path`: the one `--log` names, or the default one (`is_default`), in whose place
/// a run takes a name with its process id while another live run holds it. `None`: no file to mirror into (a pipe,
/// `/dev/null`, a folder that is not writable); the log is then written once, at the end.
pub(super) fn open(path: &str, is_default: bool, dbfile: Option<&str>) -> Option<OpenedLog> {
  let _ = latexml_post::writer::ensure_parent_dir(path);
  let file = open_regular(path)?;
  if is_free(&file) || !is_default {
    return Some(OpenedLog::emptied(path, file));
  }
  let pid = std::process::id();
  (0..1024)
    .map(|attempt| alternate_name(path, pid, attempt))
    .filter(|name| keeps_database(dbfile, name))
    .find_map(|name| {
      let file = open_regular(&name)?;
      is_free(&file).then(|| OpenedLog::emptied(&name, file))
    })
}

/// Opens the mirror of a run that writes `archive`: `<archive>.latexml.log` beside it. It is removed at the run's end
/// (the log is then in the archive, or in the user's file, OXIDIZED_DESIGN_DIVERGENCES #1037), and with it one a
/// stopped run left. `None`, and the run has no mirror, where the file of that name is the user's ([`is_users`]) or
/// another live run writes the same archive.
pub(super) fn open_archive_mirror(
  archive: &str,
  user_log: &str,
  dbfile: Option<&str>,
) -> Option<OpenedLog> {
  let path = format!("{archive}.latexml.log");
  if is_users(&path, user_log) || !keeps_database(dbfile, &path) {
    return None;
  }
  let _ = latexml_post::writer::ensure_parent_dir(&path);
  let file = open_regular(&path)?;
  is_free(&file).then(|| OpenedLog {
    archive_mirror: true,
    ..OpenedLog::emptied(&path, file)
  })
}

/// Whether the mirror's name `path` is the user's to keep, so neither emptied nor removed: the file `user_log` names
/// (`--log` or the default log, however spelled and through links, there or not yet), a link (none is followed), or
/// on Unix a file that has a second name (emptied under one, it is empty under the other).
fn is_users(path: &str, user_log: &str) -> bool {
  use latexml_core::util::pathname;
  if let Ok(found) = std::fs::symlink_metadata(path) {
    #[cfg(unix)]
    let shared = std::os::unix::fs::MetadataExt::nlink(&found) > 1;
    #[cfg(not(unix))]
    let shared = false;
    if found.is_symlink() || shared {
      return true;
    }
  }
  // (two spellings of one existing file, as on a file system that ignores letter case)
  pathname::resolved(user_log) == pathname::resolved_directory_of(path)
    || pathname::same_file(path, user_log)
}

/// Writes `segments` as the whole of an opened log.
pub(super) fn rewrite(file: &File, segments: &[&str]) -> io::Result<()> {
  file.set_len(0)?;
  (&*file).seek(SeekFrom::Start(0))?;
  let mut writer = BufWriter::new(file);
  for segment in segments {
    writer.write_all(segment.as_bytes())?;
  }
  writer.flush()
}

/// Writes `segments` as an archive run's log outside the archive: a new file, `false` where one of that name exists,
/// which is kept (upstream #2855).
pub(super) fn write_new(path: &str, segments: &[&str]) -> io::Result<bool> {
  latexml_post::writer::ensure_parent_dir(path)?;
  match OpenOptions::new().write(true).create_new(true).open(path) {
    Ok(file) => rewrite(&file, segments).map(|()| true),
    Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
    Err(e) => Err(e),
  }
}

/// `path` opened for the mirror (`set_log_mirror`), made where it does not exist and not yet emptied, as another run
/// may hold it. `None` for anything but a regular file, whose type is looked up before it is opened: a named pipe's
/// reader takes the first close for the end of the log. (Windows' `set_len(0)` needs plain write access.)
fn open_regular(path: &str) -> Option<File> {
  if std::fs::metadata(Path::new(path)).is_ok_and(|m| !m.is_file()) {
    return None;
  }
  let mut options = OpenOptions::new();
  options.create(true);
  #[cfg(unix)]
  options.append(true);
  #[cfg(not(unix))]
  options.write(true).truncate(false);
  let file = options.open(path).ok()?;
  file.metadata().is_ok_and(|m| m.is_file()).then_some(file)
}

/// Locks `file` for this run; `false` while another live run holds it. A file system without locks says no run does.
fn is_free(file: &File) -> bool { !matches!(file.try_lock(), Err(TryLockError::WouldBlock)) }

fn keeps_database(dbfile: Option<&str>, log: &str) -> bool {
  dbfile.is_none_or(|db| config::keep_database(db, "the log (--log)", log).is_ok())
}

/// The default log's name while another run holds `base`: `<stem>.<pid>.latexml.log` for `<stem>.latexml.log`,
/// `latexml.<pid>.log` for `latexml.log`.
fn alternate_name(base: &str, pid: u32, attempt: u32) -> String {
  let suffix = if attempt == 0 {
    format!("{pid}")
  } else {
    format!("{pid}-{attempt}")
  };
  if let Some(stem) = base.strip_suffix(".latexml.log") {
    format!("{stem}.{suffix}.latexml.log")
  } else if let Some(stem) = base.strip_suffix(".log") {
    format!("{stem}.{suffix}.log")
  } else {
    format!("{base}.{suffix}")
  }
}
