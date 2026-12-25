//! A file name judged by its spelling alone, before anything asks the file system for it: a name on another host
//! would be looked for over the network, and one whose way leads through an outside folder would follow its links.
//! `windows` is an argument, so that the rules for Windows names are tested on every platform.

/// Whether `name` names a network share or a device by its first characters: `//host/share/x`, and on Windows, where
/// either separator counts, `\\host\share\x`, `/\host\share\x`, `\\?\…`, `\\.\…` and `\??\…`.
pub(super) fn is_network_name(name: &str, windows: bool) -> bool {
  let name = slashed(name, windows);
  name.starts_with("//") || windows && name.starts_with("/??/")
}

/// Whether the last part of `name` is a Windows device whatever its folder (`NUL`, `figs/con`). With an extension
/// (`aux.tex`) it is a file's name to Windows 11.
pub(super) fn is_device_name(name: &str, windows: bool) -> bool {
  const DEVICES: [&str; 6] = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"];
  if !windows {
    return false;
  }
  let last = name.rsplit(['/', '\\']).next().unwrap_or(name);
  let last = last.trim_end_matches([' ', ':']).to_ascii_uppercase();
  let numbered = |port: &str| {
    last
      .strip_prefix(port)
      .is_some_and(|n| n.chars().count() == 1 && n != "0" && n.chars().all(char::is_numeric))
  };
  DEVICES.contains(&last.as_str()) || numbered("COM") || numbered("LPT")
}

/// Whether `name` starts at `root` as written (a search directory joined with a relative name, whatever `..` parts
/// follow), or lies in it with each `..` taken lexically (`//server/share/drafts/../paper/x` in its `paper`); a `..`
/// never leaves a Windows share.
pub(super) fn starts_at(name: &str, root: &str, windows: bool) -> bool {
  let mut at: Vec<String> = Vec::new();
  for part in parts(name, windows) {
    step(&mut at, part, windows);
  }
  below(name, root, windows).is_some() || at.starts_with(&parts(root, windows))
}

/// `at` after `part`: its parent for `..`, but never above a drive or a share.
fn step(at: &mut Vec<String>, part: String, windows: bool) {
  if part != ".." {
    at.push(part);
  } else if !at.last().is_some_and(|last| windows && is_volume(last)) {
    at.pop();
  }
}

/// The rest of `name`, as written, after `root` as written.
pub(super) fn below(name: &str, root: &str, windows: bool) -> Option<String> {
  parts(name, windows)
    .strip_prefix(parts(root, windows).as_slice())
    .map(|rest| rest.join("/"))
}

/// Whether the absolute `name` lies in `root` and its way there, part by part, passes only through `root` and the
/// folders above it, so that opening it asks nothing of any other folder.
pub(super) fn stays_inside(name: &str, root: &str, windows: bool) -> bool {
  let root = parts(root, windows);
  let mut at: Vec<String> = Vec::new();
  for part in parts(name, windows) {
    step(&mut at, part, windows);
    if !at.iter().zip(&root).all(|(a, b)| a == b) {
      return false;
    }
  }
  at.len() >= root.len()
}

/// `name`'s parts, without `.` and empty ones: on Windows the drive (`C:`), or the host with its share
/// (`//host/share`), is the first, a verbatim prefix (`\\?\C:\…`, `\\?\UNC\host\…`) dropped.
fn parts(name: &str, windows: bool) -> Vec<String> {
  let name = slashed(name, windows);
  let mut rest = name.as_str();
  let mut parts: Vec<String> = Vec::new();
  if windows {
    let unc = match rest.strip_prefix("//?/") {
      Some(verbatim) => match verbatim.strip_prefix("UNC/") {
        Some(host) => Some(host),
        None if verbatim.as_bytes().get(1) == Some(&b':') => {
          rest = verbatim;
          None
        },
        None => Some(rest),
      },
      None if is_network_name(rest, true) => Some(rest),
      None => None,
    };
    if let Some(unc) = unc {
      let unc = unc.trim_start_matches('/');
      let (host, tail) = unc.split_once('/').unwrap_or((unc, ""));
      let (share, tail) = tail.split_once('/').unwrap_or((tail, ""));
      parts.push(format!("//{host}/{share}"));
      rest = tail;
    }
  }
  for part in rest
    .split('/')
    .filter(|part| !part.is_empty() && *part != ".")
  {
    parts.push(if windows && parts.is_empty() && part.ends_with(':') {
      part.to_ascii_uppercase()
    } else {
      part.to_string()
    });
  }
  parts
}

/// Whether `part` is a drive or a share: no `..` climbs above it.
fn is_volume(part: &str) -> bool { part.starts_with("//") || part.ends_with(':') }

fn slashed(name: &str, windows: bool) -> String {
  if windows {
    name.replace('\\', "/")
  } else {
    name.to_string()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn network_and_device_names_are_known_by_their_spelling() {
    for name in [
      "//host/share/x.tex",
      r"\\host\share\x.tex",
      r"/\host\share\x.tex",
      r"\/host/share/x.tex",
      r"\\?\C:\paper\x.tex",
      r"\\?\UNC\host\share\x.tex",
      r"\\.\pipe\x",
      r"\??\UNC\host\share\x.tex",
    ] {
      assert!(is_network_name(name, true), "{name}");
      // (elsewhere a `\` is a character of the name)
      assert_eq!(
        is_network_name(name, false),
        name.starts_with("//"),
        "{name}"
      );
    }
    for name in [
      "/x.tex",
      "C:/x.tex",
      r"C:\x.tex",
      "figs//a.png",
      r"figs\\a.png",
      "../x",
      "??/x",
      "",
    ] {
      assert!(
        !is_network_name(name, true) && !is_network_name(name, false),
        "{name}"
      );
    }
    for name in [
      "CON",
      "nul",
      "NUL:",
      "aux ",
      "figs/con",
      r"C:\p\NUL",
      "COM1",
      "lpt9",
      "CONOUT$",
    ] {
      assert!(is_device_name(name, true), "{name}");
      assert!(!is_device_name(name, false), "{name}");
    }
    for name in [
      "con.tex",
      "aux.tex",
      "nul/x.tex",
      "COM",
      "COM0",
      "COM10",
      "icon",
      "",
    ] {
      assert!(!is_device_name(name, true), "{name}");
    }
  }

  #[test]
  fn a_network_name_starts_at_a_root_or_at_none() {
    let share = "//server/share/paper";
    for (name, root, windows, starts) in [
      ("//server/share/paper/x.tex", share, true, true),
      (r"\\server\share\paper\x.tex", share, true, true),
      (r"/\server\share\paper\x.tex", share, true, true),
      (r"\\?\UNC\server\share\paper\x.tex", share, true, true),
      ("//server/share/paper", share, true, true),
      // (a relative name with a `..` part, joined to the folder)
      ("//server/share/paper/../x.cfg", share, true, true),
      ("//server/share/paper2/x.tex", share, true, false),
      ("//server/other/paper/x.tex", share, true, false),
      ("//host/share/paper/x.tex", share, true, false),
      (
        "//host/a/../../server/share/paper/x.tex",
        share,
        true,
        false,
      ),
      (r"\??\UNC\server\share\paper\x.tex", share, true, false),
      (r"\\?\C:\long\paper\x.tex", r"\\?\C:\long\paper", true, true),
      (r"\\?\c:\long\paper\x.tex", "C:/long/paper", true, true),
      (r"\\?\C:\other\x.tex", r"\\?\C:\long\paper", true, false),
      (r"\\.\C:\long\paper\x.tex", "C:/long/paper", true, false),
      ("//home/me/paper/x.tex", "/home/me/paper", false, true),
      ("//home/me/paper/x.tex", "//home/me/paper", false, true),
      ("//home/me/x.tex", "/home/me/paper", false, false),
      ("//server/share/drafts/../paper/x.tex", share, true, true),
      (
        "//home/me/drafts/../paper/x.tex",
        "/home/me/paper",
        false,
        true,
      ),
      ("//far/d/../x.tex", "/home/me/paper", false, false),
    ] {
      assert_eq!(starts_at(name, root, windows), starts, "{name} at {root}");
    }
  }

  #[test]
  fn a_way_through_an_outside_folder_is_no_way_inside() {
    for (name, root, windows, inside) in [
      ("/home/me/paper/x.tex", "/home/me/paper", false, true),
      (
        "/home/me/paper/figs/../x.tex",
        "/home/me/paper",
        false,
        true,
      ),
      // (through the folders above it only)
      (
        "/home/me/paper/../paper/x.tex",
        "/home/me/paper",
        false,
        true,
      ),
      ("/home/me/paper/../x.tex", "/home/me/paper", false, false),
      (
        "/home/me/far/../paper/x.tex",
        "/home/me/paper",
        false,
        false,
      ),
      ("//far/x.tex", "/home/me/paper", false, false),
      ("/home/me/paper", "/home/me/paper", false, true),
      ("/home/me", "/home/me/paper", false, false),
      (r"C:\paper\x.tex", "c:/paper", true, true),
      ("C:/../../paper/x.tex", "C:/paper", true, true),
      (r"D:\paper\x.tex", "C:/paper", true, false),
      (r"\\host\share\x.tex", "C:/paper", true, false),
      (
        "//server/share/../../other/share/x",
        "//server/share",
        true,
        true,
      ),
      ("/paper/x.tex", "C:/paper", true, false),
    ] {
      assert_eq!(
        stays_inside(name, root, windows),
        inside,
        "{name} in {root}"
      );
    }
  }
}
