//! Guard rows: single-conversion guards written as data, `% row:` lines in their repro's header
//! (`tools/perfect_kernel/repros/README.md`, "Guard rows"; DG ruling D-35c). One test per concern directory converts
//! every row's repro as [`convert_with`] does under the repro's `% preload:`, checks every row, and fails once,
//! naming each failing row with all its failed expectations.
use std::{
  fmt::Write as _,
  panic::{AssertUnwindSafe, catch_unwind},
  path::{Path, PathBuf},
};

use latexml::util::test::{convert_with, warning_count};

/// The repro corpus, read at run time: CI's test shards run from a checkout of the tree.
const REPROS: &str = concat!(
  env!("CARGO_MANIFEST_DIR"),
  "/../tools/perfect_kernel/repros"
);

/// `repros.sh`'s preload for a repro without a `% preload:` line.
const RAW_PRELOAD: &str = "[rawstyles,rawclasses]latexml.sty";

/// One `% row:` line.
#[derive(Debug)]
enum Check {
  /// `errors N`, `warnings N`, `fatals N`: the log's lines of that class (an unstated class expects 0).
  Lines(&'static str, usize),
  /// `has \`F\``: the XML holds F.
  Has(String),
  /// `lacks \`F\``: the XML never holds F.
  Lacks(String),
  /// `count N \`F\``: the XML holds F exactly N times.
  Count(usize, String),
}

/// A repro's row: its `% preload:` and its checks.
struct Row {
  preload: Option<String>,
  checks:  Vec<Check>,
}

/// The fragment between the first and the last backtick of `rest`, which must open and close it.
fn fragment(rest: &str) -> Result<String, String> {
  let rest = rest.trim_end();
  match rest.strip_prefix('`').and_then(|r| r.strip_suffix('`')) {
    Some(f) if !f.is_empty() => Ok(f.to_string()),
    _ => Err(format!("a fragment is written in backticks: {rest:?}")),
  }
}

/// The row of a repro, `None` when it has no `% row:` line. A row line out of the leading `%` block, a line that
/// reads like one but is not written `% row:`, or one that does not parse makes the row fail.
fn parse_row(text: &str) -> Option<Result<Row, String>> {
  let mut preload = None;
  let mut checks = Vec::new();
  let mut errors = Vec::new();
  let mut in_header = true;
  for line in text.lines() {
    in_header &= line.starts_with('%');
    let bare = line.trim_start_matches('%').trim_start();
    let row_like = line.starts_with('%')
      && bare
        .strip_prefix("row")
        .is_some_and(|r| r.trim_start().starts_with(':'));
    if !row_like {
      if preload.is_none()
        && let Some(value) = line.strip_prefix("% preload:")
      {
        preload = value.split_whitespace().next().map(str::to_string);
      }
      continue;
    }
    let Some(spec) = line.strip_prefix("% row:").filter(|_| in_header) else {
      errors.push(format!(
        "a row line outside the header or misspelt: {line:?}"
      ));
      continue;
    };
    let spec = spec.trim_start();
    let (verb, rest) = spec.split_once(' ').unwrap_or((spec, ""));
    let check = match verb {
      "errors" | "warnings" | "fatals" => {
        let class = match verb {
          "errors" => "Error",
          "warnings" => "Warning",
          _ => "Fatal",
        };
        rest
          .trim()
          .parse()
          .map(|n| Check::Lines(class, n))
          .map_err(|_| format!("{verb} takes a count: {line:?}"))
      },
      "has" => fragment(rest).map(Check::Has),
      "lacks" => fragment(rest).map(Check::Lacks),
      "count" => match rest.split_once(' ') {
        Some((n, f)) => match n.parse() {
          Ok(n) => fragment(f).map(|f| Check::Count(n, f)),
          Err(_) => Err(format!("count takes a number, then a fragment: {line:?}")),
        },
        None => Err(format!("count takes a number, then a fragment: {line:?}")),
      },
      _ => Err(format!("unknown row verb {verb:?}: {line:?}")),
    };
    match check {
      Ok(Check::Lines(class, _))
        if checks
          .iter()
          .any(|c| matches!(c, Check::Lines(seen, _) if *seen == class)) =>
      {
        errors.push(format!("a second {class} count: {line:?}"));
      },
      Ok(check) => checks.push(check),
      Err(e) => errors.push(e),
    }
  }
  if checks.is_empty() && errors.is_empty() {
    return None;
  }
  Some(if errors.is_empty() {
    Ok(Row { preload, checks })
  } else {
    Err(errors.join("\n  "))
  })
}

/// Lines of `log` carrying a `<class>:<category>:` diagnostic (as `warning_count` reads warnings), for Error and
/// Fatal; the warnings are `warning_count`'s, which leaves out the TeX Live notices a document does not cause.
fn class_lines(log: &str, class: &str) -> usize {
  if class == "Warning" {
    return warning_count(log);
  }
  let tag = format!("{class}:");
  log
    .lines()
    .filter(|line| {
      line.match_indices(&tag).any(|(i, _)| {
        let tail = &line.as_bytes()[i + tag.len()..];
        let n = tail
          .iter()
          .take_while(|b| **b != b':' && !b.is_ascii_whitespace())
          .count();
        n > 0 && tail.get(n) == Some(&b':')
      })
    })
    .count()
}

/// Converts the row's repro and returns its failed expectations; the XML is read with every whitespace run collapsed
/// to one space, as the fragments are written.
fn failures(text: &str, row: &Row) -> Vec<String> {
  let preload = match row.preload.as_deref() {
    Some("none") => None,
    Some(p) => Some(p),
    None => Some(RAW_PRELOAD),
  };
  let (log, xml) = match catch_unwind(AssertUnwindSafe(|| convert_with(text, preload))) {
    Ok(run) => run,
    Err(_) => return vec!["the conversion panicked".to_string()],
  };
  let xml = xml.split_whitespace().collect::<Vec<_>>().join(" ");
  let mut failed = Vec::new();
  if xml.is_empty() {
    failed.push("no XML".to_string());
  }
  for class in ["Error", "Warning", "Fatal"] {
    let expected = row
      .checks
      .iter()
      .find_map(|c| match c {
        Check::Lines(seen, n) if *seen == class => Some(*n),
        _ => None,
      })
      .unwrap_or(0);
    let found = class_lines(&log, class);
    if found != expected {
      failed.push(format!("{class} lines: expected {expected}, found {found}"));
    }
  }
  let mut fragment_failed = false;
  for check in &row.checks {
    let miss = match check {
      Check::Lines(..) => None,
      Check::Has(f) => (!xml.contains(f.as_str())).then(|| format!("has `{f}`: missing")),
      Check::Lacks(f) => xml
        .contains(f.as_str())
        .then(|| format!("lacks `{f}`: present")),
      Check::Count(n, f) => {
        let found = xml.matches(f.as_str()).count();
        (found != *n).then(|| format!("count {n} `{f}`: found {found}"))
      },
    };
    if let Some(miss) = miss {
      fragment_failed = true;
      failed.push(miss);
    }
  }
  if !failed.is_empty() {
    let diagnostics: Vec<&str> = log
      .lines()
      .filter(|l| {
        ["Error:", "Warning:", "Fatal:"]
          .iter()
          .any(|c| l.contains(c))
      })
      .take(20)
      .collect();
    failed.push(format!("diagnostics: {diagnostics:#?}"));
    if fragment_failed {
      failed.push(format!("XML: {xml}"));
    }
  }
  failed
}

/// The repros of `concern` (its top-level `.tex` files), sorted.
fn repros(concern: &str) -> Vec<PathBuf> {
  let dir = Path::new(REPROS).join(concern);
  let mut found: Vec<PathBuf> = std::fs::read_dir(&dir)
    .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
    .filter_map(|entry| entry.ok().map(|e| e.path()))
    .filter(|p| p.extension().is_some_and(|x| x == "tex"))
    .collect();
  found.sort();
  found
}

/// Checks every row of `concern`, then fails once with each failing row and its failed expectations.
fn check_concern(concern: &str) {
  let mut rows = 0;
  let mut report = String::new();
  for path in repros(concern) {
    let name = format!("{concern}/{}", path.file_name().unwrap().to_string_lossy());
    let text =
      std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let failed = match parse_row(&text) {
      None => continue,
      Some(Err(e)) => vec![e],
      Some(Ok(row)) => failures(&text, &row),
    };
    rows += 1;
    if !failed.is_empty() {
      let _ = writeln!(report, "{name}:\n  {}", failed.join("\n  "));
    }
  }
  assert!(rows > 0, "no guard rows under {concern}");
  assert!(
    report.is_empty(),
    "failing guard rows of {concern}:\n{report}"
  );
}

/// One test per concern directory holding rows; [`every_row_has_a_runner`] keeps the list whole.
macro_rules! concerns {
  ($($test:ident => $dir:literal),* $(,)?) => {
    const CONCERNS: &[&str] = &[$($dir),*];
    $(#[test] fn $test() { check_concern($dir); })*
  };
}

concerns! {
  class_bindings => "class-bindings",
}

/// Every `.tex` under the corpus holding a `% row:` line is a row a runner above reads: a top-level repro of a
/// listed concern. Without this a row added elsewhere would never run.
#[test]
fn every_row_has_a_runner() {
  fn walk(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
      let path = entry.expect("directory entry").path();
      if path.is_dir() {
        walk(&path, found);
      } else if path.extension().is_some_and(|x| x == "tex")
        && std::fs::read_to_string(&path).is_ok_and(|t| t.lines().any(|l| l.starts_with("% row:")))
      {
        found.push(path);
      }
    }
  }
  let mut found = Vec::new();
  walk(Path::new(REPROS), &mut found);
  let orphans: Vec<String> = found
    .iter()
    .filter_map(|p| {
      let relative = p.strip_prefix(REPROS).ok()?;
      let concern = relative.parent()?.to_str()?;
      (!CONCERNS.contains(&concern)).then(|| relative.display().to_string())
    })
    .collect();
  assert!(
    orphans.is_empty(),
    "guard rows no runner reads (add their concern to `concerns!`): {orphans:#?}"
  );
}
