//! Guard rows: single-conversion guards written as data, `% row:` lines in their repro's header
//! (`tools/perfect_kernel/repros/README.md`, "Guard rows"; DG ruling D-35c). One test per concern directory, or per part
//! of a large one, converts every row's repro as [`convert_bytes_files_within`] does, its concern's `.rhai` bindings and
//! the `.cls`, `.sty`, `.eps` and `.png` files it names (and its `% folder:` side folders) beside it, under the repro's
//! `% preload:`, checks every row, and fails once, naming each failing row with all its failed expectations.
use std::{
  fmt::Write as _,
  panic::{AssertUnwindSafe, catch_unwind},
  path::{Path, PathBuf},
};

use latexml::{
  post::{PostOptions, run_post_processing_logged},
  util::test::{
    GUARD_TIMEOUT_SECS, Requirements, convert_bytes_files_within, markup_text, records,
    warning_count,
  },
};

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
  /// `errors N`, `warnings N`, `fatals N`: the log's lines of that class (an unstated class expects 0), those of the
  /// HTML page's post-processing among them where a `page` row asks for the page.
  Lines(&'static str, usize),
  /// `has \`F\``: the XML holds F.
  Has(String),
  /// `lacks \`F\``: the XML never holds F.
  Lacks(String),
  /// `count N \`F\``: the XML holds F exactly N times.
  Count(usize, String),
  /// `page \`F\``: the text of the HTML page ([`page_text`]) holds F.
  Page(String),
}

/// A repro's row: its `% preload:`, its `% requires:` files, its `% folder:` side folders and its checks.
struct Row {
  preload:  Option<String>,
  requires: Vec<String>,
  folders:  Vec<String>,
  checks:   Vec<Check>,
}

/// The row verbs.
const VERBS: &[&str] = &[
  "errors", "warnings", "fatals", "has", "lacks", "count", "page",
];

/// Whether `line` is a row line, well written or not: a `%` line, indented or not, whose first word, any case, starts
/// with `row` and, past any run of punctuation, digits and whitespace, goes on with a row verb (`% row has`,
/// `% Rows: errors`, `% row1; has`); for the word `row` alone, also with a colon (`% row: hass`) or, past whitespace
/// only, a backtick or a verb misspelt by one letter (``% row `x` ``, `% row hass`). Prose (`% row-head peek`,
/// `% row lines = …`) and the `% rows:` sub-case key some repros carry (`boxes-groups/unskip_horizontal_glue.tex`) are
/// neither.
fn is_row_line(line: &str) -> bool {
  let Some(bare) = line.trim_start().strip_prefix('%') else {
    return false;
  };
  let bare = bare
    .trim_start_matches('%')
    .trim_start()
    .to_ascii_lowercase();
  let Some(tail) = bare.strip_prefix("row") else {
    return false;
  };
  let after_word = tail.trim_start_matches(|c: char| c.is_ascii_alphabetic());
  let word_is_row = after_word.len() == tail.len();
  if word_is_row && after_word.trim_start().starts_with(':') {
    return true;
  }
  let rest = after_word.trim_start_matches(|c: char| {
    c != '`' && (c.is_ascii_punctuation() || c.is_ascii_digit() || c.is_whitespace())
  });
  let next = &rest[..rest
    .find(|c: char| !c.is_ascii_alphabetic())
    .unwrap_or(rest.len())];
  // A backtick or a near-verb counts only past spaces: prose writes ``row) = 6, `\frac`'s`` and ``row, `Ehsan``
  // (`kernel-alignment/eqnarray_cell_braces_balance_across_the_template.tex`,
  // `sectioning-frontmatter/author_mark_operand_labels.tex`).
  let gap = &after_word[..after_word.len() - rest.len()];
  let spaced = word_is_row && !gap.is_empty() && gap.chars().all(char::is_whitespace);
  VERBS.contains(&next)
    || (spaced
      && (rest.starts_with('`')
        || (next.len() >= 4 && VERBS.iter().any(|verb| one_edit(next, verb)))))
}

/// Whether `a` is `b` with one letter inserted, dropped, changed or swapped with its neighbour.
fn one_edit(a: &str, b: &str) -> bool {
  let (a, b) = (a.as_bytes(), b.as_bytes());
  let head = a.iter().zip(b).take_while(|(x, y)| x == y).count();
  let (a, b) = (&a[head..], &b[head..]);
  match a.len().abs_diff(b.len()) {
    0 => {
      a.get(1..) == b.get(1..) || a.len() >= 2 && a[0] == b[1] && a[1] == b[0] && a[2..] == b[2..]
    },
    1 => a.get(1..) == Some(b) || b.get(1..) == Some(a),
    _ => false,
  }
}

/// Whether `s`, which starts with `&`, starts with an entity the XML serializer writes: `&amp;`, `&lt;`, `&gt;`,
/// `&quot;`, `&apos;` or a character reference (`&#10;`, `&#x2014;`).
fn starts_entity(s: &str) -> bool {
  let Some((name, _)) = s[1..].split_once(';') else {
    return false;
  };
  let digits = |n: &str, radix| !n.is_empty() && n.chars().all(|c: char| c.is_digit(radix));
  ["amp", "lt", "gt", "quot", "apos"].contains(&name)
    || name.strip_prefix("#x").map_or_else(
      || name.strip_prefix('#').is_some_and(|n| digits(n, 10)),
      |n| digits(n, 16),
    )
}

/// The fragment between the first and the last backtick of `rest`, which must open and close it. The XML is read
/// without comments and collapsed, so a fragment could never match, and is refused, when it holds only whitespace,
/// what the collapse removes (a whitespace character other than a space, two spaces in a row), `<!--`, or an `&` that
/// begins no entity the serializer writes ([`starts_entity`]; it writes a bare `&` as `&amp;`); one edge space is
/// legal (`<bibliography `).
fn fragment(rest: &str) -> Result<String, &'static str> {
  let rest = rest.trim_end();
  let Some(f) = rest.strip_prefix('`').and_then(|r| r.strip_suffix('`')) else {
    return Err("a fragment is written in backticks");
  };
  if f.trim().is_empty() {
    Err("an empty or all-whitespace fragment")
  } else if f.contains("  ") || f.chars().any(|c| c.is_whitespace() && c != ' ') {
    Err(
      "a fragment holding two spaces, or a whitespace other than a space, never matches the collapsed XML",
    )
  } else if f.contains("<!--") {
    Err("a fragment holding `<!--` never matches: comments are removed before matching")
  } else if f.match_indices('&').any(|(i, _)| !starts_entity(&f[i..])) {
    Err(
      "a fragment holding an `&` that begins no `&amp;`, `&lt;`, `&gt;`, `&quot;`, `&apos;` or `&#…;` never matches the escaped XML",
    )
  } else {
    Ok(f.to_string())
  }
}

/// The row of a repro, `None` when it has no row line ([`is_row_line`]). A row line out of the leading `%` block, one
/// not written `% row:` (`% row has`, `% Row:`, `% rows: errors`), or one that does not parse makes the row fail; a
/// line indented before its `%` reads as one without.
fn parse_row(text: &str) -> Option<Result<Row, String>> {
  let mut preload = None;
  let mut requires = Vec::new();
  let mut folders = Vec::new();
  let mut checks = Vec::new();
  let mut errors = Vec::new();
  let mut in_header = true;
  for raw in text.lines() {
    let line = raw.trim_start();
    in_header &= line.starts_with('%');
    if !is_row_line(line) {
      if preload.is_none()
        && let Some(value) = line.strip_prefix("% preload:")
      {
        preload = value.split_whitespace().next().map(str::to_string);
      }
      if let Some(value) = line.strip_prefix("% requires:").filter(|_| in_header) {
        requires.extend(value.split_whitespace().map(str::to_string));
      }
      if let Some(value) = line.strip_prefix("% folder:").filter(|_| in_header) {
        folders.extend(value.split_whitespace().map(str::to_string));
      }
      continue;
    }
    let Some(spec) = line.strip_prefix("% row:").filter(|_| in_header) else {
      errors.push(format!(
        "a row line outside the header or not written `% row:`: {raw:?}"
      ));
      continue;
    };
    let spec = spec.trim_start();
    let quoted = |rest| fragment(rest).map_err(|why| format!("{why}: {raw:?}"));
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
          .map_err(|_| format!("{verb} takes a count: {raw:?}"))
      },
      "has" => quoted(rest).map(Check::Has),
      "lacks" => quoted(rest).map(Check::Lacks),
      "page" => quoted(rest).map(Check::Page),
      "count" => match rest.split_once(' ') {
        Some((n, f)) => match n.parse() {
          Ok(n) => quoted(f).map(|f| Check::Count(n, f)),
          Err(_) => Err(format!("count takes a number, then a fragment: {raw:?}")),
        },
        None => Err(format!("count takes a number, then a fragment: {raw:?}")),
      },
      _ => Err(format!("unknown row verb {verb:?}: {raw:?}")),
    };
    match check {
      Ok(Check::Lines(class, _))
        if checks
          .iter()
          .any(|c| matches!(c, Check::Lines(seen, _) if *seen == class)) =>
      {
        errors.push(format!("a second {class} count: {raw:?}"));
      },
      Ok(check) => checks.push(check),
      Err(e) => errors.push(e),
    }
  }
  if checks.is_empty() && errors.is_empty() {
    return None;
  }
  Some(if errors.is_empty() {
    Ok(Row {
      preload,
      requires,
      folders,
      checks,
    })
  } else {
    Err(errors.join("\n  "))
  })
}

/// The log's records of `class`, read from its text; the warnings are `warning_count`'s, which leaves out the TeX Live
/// notices a document does not cause.
fn class_lines(log: &str, class: &str) -> usize {
  if class == "Warning" {
    warning_count(log)
  } else {
    records(log, class).count()
  }
}

/// Converts the row's repro, `files` beside it, and returns its failed expectations; the XML is read without its
/// comments (no fragment can match the repro's own header echoed into one) and with every whitespace run collapsed to
/// one space, as the fragments are written. A row says what the page holds, never how fast it came: the one clock is the
/// conversion's limit, `secs`.
fn failures(tex: &[u8], row: &Row, files: &[(&str, &[u8])], secs: u64) -> Vec<String> {
  let preload = match row.preload.as_deref() {
    Some("none") => None,
    Some(p) => Some(p),
    None => Some(RAW_PRELOAD),
  };
  let (mut log, xml) = match catch_unwind(AssertUnwindSafe(|| {
    convert_bytes_files_within(tex, files, preload, secs)
  })) {
    Ok(run) => run,
    Err(_) => return vec!["the conversion panicked".to_string()],
  };
  let mut failed = Vec::new();
  let mut page = None;
  if row.checks.iter().any(|c| matches!(c, Check::Page(_))) {
    let post_log = match catch_unwind(AssertUnwindSafe(|| post_page(&xml))) {
      Ok((post_log, html)) => {
        page = Some(page_text(&html));
        post_log
      },
      Err(_) => {
        failed.push("the post-processing panicked".to_string());
        latexml_core::util::logger::flush_log()
      },
    };
    log.push('\n');
    log.push_str(&post_log);
  }
  let xml = strip_comments(&xml);
  // (a fragment naming a no-break space reads the XML with each one named)
  let named = collapsed(&xml.replace('\u{a0}', NO_BREAK_SPACE));
  let xml = collapsed(&xml);
  let read = |f: &str| {
    if f.contains(NO_BREAK_SPACE) {
      &named
    } else {
      &xml
    }
  };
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
  failed.extend(super::perfect_kernel_batchfigrows::row_owner_misses(&xml));
  let mut fragment_failed = false;
  for check in &row.checks {
    let miss = match check {
      Check::Lines(..) => None,
      Check::Has(f) => (!read(f).contains(f.as_str())).then(|| format!("has `{f}`: missing")),
      Check::Lacks(f) => read(f)
        .contains(f.as_str())
        .then(|| format!("lacks `{f}`: present")),
      Check::Count(n, f) => {
        let found = read(f).matches(f.as_str()).count();
        (found != *n).then(|| format!("count {n} `{f}`: found {found}"))
      },
      Check::Page(f) => page
        .as_ref()
        .filter(|page| !page.contains(f.as_str()))
        .map(|page| format!("page `{f}`: missing from {page}")),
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

/// The post-processing's log and its HTML page.
fn post_page(xml: &str) -> (String, String) {
  let post = run_post_processing_logged(xml, &PostOptions {
    pmml: true,
    stylesheet: Some("resources/XSLT/LaTeXML-html5.xsl"),
    default_resources: false,
    graphicimages: false,
    ..PostOptions::default()
  });
  (post.log, post.html)
}

/// The text of an HTML page in the page's order: its body without tags, whitespace collapsed (no-break spaces among
/// it), and without the invisible operators MathML writes (U+2060 to U+2064).
fn page_text(html: &str) -> String {
  let body = html.find("<body").map_or(html, |at| &html[at..]);
  let text = markup_text(body).replace(|c: char| ('\u{2060}'..='\u{2064}').contains(&c), "");
  collapsed(&text)
}

/// A `page` row reads a page as its reader does: no tag, no invisible operator, one space for a run or a no-break space.
#[test]
fn page_text_is_what_a_reader_sees() {
  let html = "<html><head><title>T</title></head><body><p>A&nbsp;<a title=\"no\">2</a>;\n <math><mi>x</mi><mo>\u{2062}</mo>\
    <mi>y</mi></math></p>\n<p>B</p></body></html>";
  assert_eq!(page_text(html), "A 2; xy B");
}

/// A file with a `page` row counts the post-processing's diagnostics with the conversion's: only the post-processing
/// warns of a `\ref` to no label and misses a `\bibliography` file. They hide no failure of the conversion or a row.
#[test]
fn a_page_row_counts_the_post_processings_diagnostics() {
  let failed = |rows: &str, body: &str| -> Vec<String> {
    let text = format!(
      "% preload: none\n{rows}\n\\documentclass{{article}}\n\\begin{{document}}\n{body}\n\\end{{document}}\n"
    );
    let row = parse_row(&text).expect("a row").expect("well formed");
    let printed = |f: &String| f.starts_with("diagnostics: ") || f.starts_with("XML: ");
    let mut failed = failures(text.as_bytes(), &row, &[], GUARD_TIMEOUT_SECS);
    failed.retain(|f| !printed(f));
    failed
  };
  assert_eq!(failed("% row: has `A`", r"A \ref{nolabel}."), [""; 0]);
  assert_eq!(
    failed(
      "% row: page `A`\n% row: has `Wqzz`",
      r"A \ref{nolabel} \nosuchcommand \bibliography{nosuchfile}"
    ),
    [
      "Error lines: expected 0, found 2",
      "Warning lines: expected 0, found 1",
      "has `Wqzz`: missing",
    ]
  );
}

/// A row's formula ends by the conversion's own limit, here a second, and the row fails with its Fatal: the limit ends
/// the sample of the first formula (100 bar pairs without a reading; its 5,000 trees take 5 s), on a busy machine
/// before its first tree, and is past when the second begins.
#[test]
fn a_formula_without_an_end_ends_by_the_conversions_limit() {
  let formula = format!("${}b$\n\n", "|a|+".repeat(100));
  let text = format!(
    "% preload: none\n% row: errors 0\n\\documentclass{{article}}\n\\begin{{document}}\n{}\\end{{document}}\n",
    formula.repeat(2)
  );
  let row = parse_row(&text).expect("a row").expect("well formed");
  let failed = failures(text.as_bytes(), &row, &[], 1);
  assert!(
    failed
      .iter()
      .any(|miss| miss == "Fatal lines: expected 0, found 1"),
    "{failed:#?}"
  );
  let shown = failed.concat();
  assert!(shown.contains("Fatal:Timeout:Convert"), "{shown}");
  assert!(!shown.contains("5000 enumerated"), "{shown}");
}

/// How a fragment names a no-break space, which the collapsed XML otherwise shows as a space.
const NO_BREAK_SPACE: &str = "&#xA0;";

/// `xml` with each run of whitespace, no-break spaces among it, as one space.
fn collapsed(xml: &str) -> String { xml.split_whitespace().collect::<Vec<_>>().join(" ") }

/// `xml` without its `<!--…-->` comments (an unclosed one runs to the end).
fn strip_comments(xml: &str) -> String {
  let mut kept = String::with_capacity(xml.len());
  let mut rest = xml;
  while let Some(open) = rest.find("<!--") {
    kept.push_str(&rest[..open]);
    rest = rest[open..]
      .find("-->")
      .map_or("", |close| &rest[open + close + 3..]);
  }
  kept.push_str(rest);
  kept
}

/// The repros of `concern` (its top-level `.tex` files, or of another extension), sorted.
fn repros(concern: &str, extension: &str) -> Vec<PathBuf> {
  let dir = Path::new(REPROS).join(concern);
  let mut found: Vec<PathBuf> = std::fs::read_dir(&dir)
    .unwrap_or_else(|e| panic!("read {}: {e}", dir.display()))
    .filter_map(|entry| entry.ok().map(|e| e.path()))
    .filter(|p| p.extension().is_some_and(|x| x == extension))
    .collect();
  found.sort();
  found
}

/// The files of the extensions in `extensions` beside `concern`'s repros, as (name, text): a legacy-encoded one is
/// left out.
fn texts(concern: &str, extensions: &[&str]) -> Vec<(String, String)> {
  extensions
    .iter()
    .flat_map(|extension| repros(concern, extension))
    .filter_map(|p| {
      let text = std::fs::read_to_string(&p).ok()?;
      Some((p.file_name()?.to_string_lossy().into(), text))
    })
    .collect()
}

/// Every file of `concern`'s side folder `folder`, as (path from the concern's directory, text).
fn folder_texts(concern: &str, folder: &str) -> Vec<(String, String)> {
  let base = Path::new(REPROS).join(concern);
  let mut waiting = vec![base.join(folder)];
  let mut found = Vec::new();
  while let Some(dir) = waiting.pop() {
    for entry in std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
      let path = entry.expect("directory entry").path();
      if path.is_dir() {
        waiting.push(path);
      } else {
        let text =
          std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
        let name = path.strip_prefix(&base).expect("under the concern");
        found.push((name.to_string_lossy().into(), text));
      }
    }
  }
  found
}

/// The `sources` (`.cls`, `.sty`, `.eps`) the repro `text` names outside its header, and those these name in turn: the ones a
/// document beside them could load. The rest stay away, so that a row reads no file its repro does not show.
fn side_files<'a>(text: &str, sources: &'a [(String, String)]) -> Vec<(&'a str, &'a str)> {
  let code = |text: &str| -> String {
    text
      .lines()
      .filter(|line| !line.starts_with('%'))
      .flat_map(|line| [line, "\n"])
      .collect()
  };
  let names = |text: &str, file: &str| {
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    text
      .split(|c: char| !(c.is_alphanumeric() || "-_.".contains(c)))
      .any(|word| word == stem || word == file)
  };
  let mut waiting = vec![code(text)];
  let mut found: Vec<(&str, &str)> = Vec::new();
  while let Some(text) = waiting.pop() {
    for (file, source) in sources {
      if names(&text, file) && !found.iter().any(|(known, _)| known == file) {
        found.push((file, source));
        waiting.push(code(source));
      }
    }
  }
  found
}

/// Whether a row line of a repro of raw 8-bit bytes is not UTF-8 (a row may hold U+FFFD itself).
fn has_undecodable_row(tex: &[u8]) -> bool {
  tex
    .split(|&b| b == b'\n')
    .any(|line| std::str::from_utf8(line).is_err() && is_row_line(&String::from_utf8_lossy(line)))
}

/// The bytes of a repro's code may be in any encoding, those of its rows are UTF-8.
#[test]
fn a_row_line_is_utf8_in_a_file_of_raw_bytes() {
  assert!(!has_undecodable_row(
    b"% row: has `\xc3\xa9 \xef\xbf\xbd`\n\xe9t\xe9"
  ));
  assert!(has_undecodable_row(b"% row: has `\xe9`\n\xe9t\xe9"));
}

/// Checks every row of `concern`, or of its `part` (of `parts`: every `parts`-th repro), then fails once with each
/// failing row and its failed expectations.
fn check_concern(concern: &str, part: usize, parts: usize) {
  let rhai = texts(concern, &["rhai"]);
  let sources = texts(concern, &["cls", "sty", "eps"]);
  let images: Vec<(String, String)> = repros(concern, "png")
    .iter()
    .filter_map(|p| Some((p.file_name()?.to_string_lossy().into(), String::new())))
    .collect();
  let mut rows = 0;
  let mut report = String::new();
  for path in repros(concern, "tex").iter().skip(part).step_by(parts) {
    let name = format!("{concern}/{}", path.file_name().unwrap().to_string_lossy());
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    // A repro of raw 8-bit bytes (`cjk_gb_environment_bytes_are_letters.tex`) is converted as it is; its header is UTF-8.
    let text = String::from_utf8_lossy(&bytes);
    let failed = match parse_row(&text) {
      None => continue,
      Some(_) if has_undecodable_row(&bytes) => vec!["a row line is not UTF-8".to_string()],
      Some(Err(e)) => vec![e],
      Some(Ok(row)) => {
        // A row whose `% requires:` file the host tree lacks is skipped visibly, as `check_requirements` skips.
        // `texlive>=<year>` asks for that year or later.
        let year = |file: &String| file.strip_prefix("texlive>=").and_then(|y| y.parse().ok());
        let requires: Vec<&str> = row
          .requires
          .iter()
          .filter(|file| year(file).is_none())
          .map(String::as_str)
          .collect();
        let since = row.requires.iter().find_map(year).unwrap_or(0);
        if !Requirements::packages(&requires)
          .texlive_min(since)
          .check(&name)
        {
          continue;
        }
        let beside: Vec<(String, String)> = row
          .folders
          .iter()
          .flat_map(|folder| folder_texts(concern, folder))
          .collect();
        let pictures: Vec<(&str, Vec<u8>)> = side_files(&text, &images)
          .into_iter()
          .map(|(n, _)| {
            let bytes = std::fs::read(Path::new(REPROS).join(concern).join(n));
            (n, bytes.unwrap_or_else(|e| panic!("read {n}: {e}")))
          })
          .collect();
        let mut files: Vec<(&str, &[u8])> = side_files(&text, &sources)
          .into_iter()
          .map(|(n, t)| (n, t.as_bytes()))
          .collect();
        files.extend(pictures.iter().map(|(n, b)| (*n, b.as_slice())));
        files.extend(
          beside
            .iter()
            .chain(&rhai)
            .map(|(n, t)| (n.as_str(), t.as_bytes())),
        );
        failures(&bytes, &row, &files, GUARD_TIMEOUT_SECS)
      },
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

/// One test per concern directory holding rows, or one per named part of a large one (`package_bindings::p1`, …: a
/// test converts its rows one by one, and the longest decides how long a run takes); [`every_row_has_a_runner`] keeps
/// the list whole.
macro_rules! concerns {
  (@tests $test:ident $dir:literal) => {
    #[test]
    fn $test() { check_concern($dir, 0, 1); }
  };
  (@tests $test:ident $dir:literal $($part:ident)+) => {
    mod $test {
      const PARTS: &[&str] = &[$(stringify!($part)),+];
      $(#[test] fn $part() {
        let part = PARTS.iter().position(|name| *name == stringify!($part));
        super::check_concern($dir, part.expect("a part"), PARTS.len());
      })+
    }
  };
  ($($test:ident => $dir:literal $([$($part:ident)+])?),* $(,)?) => {
    const CONCERNS: &[&str] = &[$($dir),*];
    $(concerns!{@tests $test $dir $($($part)+)?})*
  };
}

concerns! {
  alignment => "alignment",
  alignment_bindings => "alignment-bindings" [p1 p2 p3 p4],
  ams_internals => "ams-internals",
  amstex => "amstex",
  babel_lang => "babel-lang",
  backend_persona => "backend-persona",
  boxes_groups => "boxes-groups" [p1 p2 p3 p4],
  captions_floats => "captions-floats" [p1 p2 p3 p4 p5 p6 p7 p8],
  class_bindings => "class-bindings" [p1 p2 p3 p4 p5 p6 p7 p8],
  class_bindings_imsart => "class-bindings/imsart_bfnm",
  class_bindings_neurips => "class-bindings/neurips_ack",
  cross_references => "cross-references" [p1 p2 p3 p4 p5 p6],
  expansion_primitives => "expansion-primitives" [p1 p2 p3 p4 p5 p6],
  fonts_nfss => "fonts-nfss" [p1 p2 p3],
  graphics_post => "graphics-post",
  graphics_tikz => "graphics-tikz" [p1 p2 p3 p4 p5 p6 p7 p8],
  index_bib => "index-bib" [p1 p2 p3 p4 p5 p6],
  kernel_alignment => "kernel-alignment" [p1 p2 p3 p4],
  list_structure => "list-structure",
  loader => "loader" [p1 p2 p3],
  luatex_profile => "luatex-profile",
  listings_algorithms => "listings-algorithms" [p1 p2 p3 p4 p5 p6],
  macro_state => "macro-state" [p1 p2 p3 p4],
  math_parse => "math-parse",
  package_bindings => "package-bindings" [p1 p2 p3 p4 p5 p6 p7 p8 p9 p10 p11 p12],
  paragraph_mode => "paragraph-mode",
  parameter_conditional => "parameter-conditional",
  rhai_bindings => "rhai-bindings",
  sectioning_frontmatter => "sectioning-frontmatter" [p1 p2 p3 p4 p5 p6 p7 p8],
  sizing => "sizing",
  string_mouth => "string-mouth",
  unicode_catcodes => "unicode-catcodes",
}

/// Every `.tex` under the corpus holding a row line ([`is_row_line`], well written or not) is a row a runner above
/// reads: a top-level repro of a listed concern. Without this a row added elsewhere would never run.
#[test]
fn every_row_has_a_runner() {
  fn walk(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
      let path = entry.expect("directory entry").path();
      if path.is_dir() {
        walk(&path, found);
      } else if path.extension().is_some_and(|x| x == "tex")
        && std::fs::read(&path).is_ok_and(|b| String::from_utf8_lossy(&b).lines().any(is_row_line))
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
      // by component: a nested concern is written with `/`, and a path on Windows is not
      let parts: Option<Vec<&str>> = relative
        .parent()?
        .components()
        .map(|c| c.as_os_str().to_str())
        .collect();
      (!CONCERNS.contains(&parts?.join("/").as_str())).then(|| relative.display().to_string())
    })
    .collect();
  assert!(
    orphans.is_empty(),
    "guard rows no runner reads (add their concern to `concerns!`): {orphans:#?}"
  );
}

/// The grammar fails what it cannot check: a row line not written `% row:`, a fragment the collapsed XML can never
/// hold; header prose and the `% rows:` sub-case key are no row lines; comments are out of the matched XML.
#[test]
fn row_grammar_fails_what_it_cannot_check() {
  let header = |rows: &str| format!("% expect:  0 errors\n{rows}\n\\documentclass{{article}}\n");
  let refused = |rows: &str| match parse_row(&header(rows)) {
    Some(Err(e)) => e,
    _ => format!("not refused: {rows:?}"),
  };
  let mut not_refused = Vec::new();
  for rows in [
    "% row has `x`",
    "% Row:     has `x`",
    "% rows:    errors 3",
    "%row :    errors 0",
    "% row:     hass `x`",
    "% row:     has ` `",
    "% row:     lacks ``",
    "% row:     lacks `a  b`",
    "% row:     count 0 `a\tb`",
    "% row:     has `a\u{a0}b`",
    "% row; has `x`",
    "% row1: has `x`",
    "% row - has `x`",
    "% rows -   lacks `x`",
    "% row, errors 0",
    "% row hass `x`",
    "% row `x`",
    "% row:     lacks `<!-- x`",
    "% row:     has `a & b`",
    "% row:     has `&nbsp;`",
    "% row:     has `&#x;`",
    "% row:     page `a  b`",
    "% row page `x`",
  ] {
    let e = refused(rows);
    if e.starts_with("not refused") || !e.contains(&format!("{rows:?}")) {
      not_refused.push(rows);
    }
  }
  assert!(
    not_refused.is_empty(),
    "not refused, or not named: {not_refused:#?}"
  );
  assert!(
    refused("% row:     errors 0\n%\n\\relax\n% row:     warnings 0")
      .contains("outside the header")
  );
  for prose in [
    "% rows:    c1 GREEN 59z (glue marked `isSkip`)",
    "%          row lines = Bob Baker",
    "% row-head peek (tex.web §785)",
    "% rows would have no height",
    "%   row) = 6, `\\frac`'s argument read past the template",
    "%          row, `Ehsan Shareghi`: in the `c`",
  ] {
    assert!(parse_row(&header(prose)).is_none(), "{prose:?}");
  }
  match parse_row(&header("  % row:   has `&lt;a&amp;b&#10;&#x2014;&quot;`")) {
    Some(Ok(Row { checks, .. })) => {
      assert!(
        matches!(checks.as_slice(), [Check::Has(f)] if f == "&lt;a&amp;b&#10;&#x2014;&quot;")
      );
    },
    _ => panic!("a row line indented before `%`, with well-formed entities, is read"),
  }
  match parse_row(&header("% row:     count 2 `<bibliography `")) {
    Some(Ok(Row { checks, .. })) => {
      assert!(matches!(checks.as_slice(), [Check::Count(2, f)] if f == "<bibliography "));
    },
    _ => panic!("an edge space is legal"),
  }
  assert_eq!(
    strip_comments("<p>a<!-- % row: has `b` -->c</p><!-- open"),
    "<p>ac</p>"
  );
}
