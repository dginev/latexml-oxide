//! How a text stands in the log and on stderr: control characters as TeX writes them, a record's further lines
//! indented as Perl's `generateMessage` indents them, a note's lines told apart from the records.
use std::borrow::Cow;

/// `text` with its control characters written as TeX writes them to its log (tex.web §48-49, §59): `^^M`, `^^L`,
/// `^^[`, `^^?`; a C1 character in two hexadecimal digits (`^^85`), U+2028 and U+2029 in four (`^^^^2028`). A line end
/// and a TAB stay.
fn visible_controls(text: &str) -> Cow<'_, str> {
  let hidden =
    |c: char| (c.is_control() && !matches!(c, '\n' | '\t')) || matches!(c, '\u{2028}' | '\u{2029}');
  if !text.contains(hidden) {
    return Cow::Borrowed(text);
  }
  let mut shown = String::with_capacity(text.len() + 8);
  for c in text.chars() {
    match u32::from(c) {
      _ if !hidden(c) => shown.push(c),
      code @ 0..0x80 => {
        shown.push_str("^^");
        shown.extend(char::from_u32(code ^ 0x40));
      },
      code @ 0x80..0x100 => shown.push_str(&format!("^^{code:02x}")),
      code => shown.push_str(&format!("^^^^{code:04x}")),
    }
  }
  Cow::Owned(shown)
}

/// A name in a line of ours (a record's object, the closing line's undefined macros): a line end in it is `^^J`.
pub fn name_text(name: &str) -> Cow<'_, str> {
  let shown = visible_controls(name);
  if shown.contains('\n') {
    Cow::Owned(shown.replace('\n', "^^J"))
  } else {
    shown
  }
}

/// A record's message as Perl's `generateMessage` joins it (Common/Error.pm:614, :665): its lines, the empty ones left
/// out, each after the first behind a TAB (a log reader takes the TAB lines after a record as its details; witness
/// 1102.1556, whose location followed a message's second line). No line end at the end.
pub fn record_text(message: &str) -> String {
  let mut laid_out = String::with_capacity(message.len() + 8);
  for line in visible_controls(&message.replace("\r\n", "\n")).split('\n') {
    if line.is_empty() || line == "\t" {
      continue;
    }
    // (a message without a first line of its own starts with its location, `\tat …`)
    if line.starts_with('\t') {
      laid_out.push('\n');
    } else if !laid_out.is_empty() {
      laid_out.push_str("\n\t");
    }
    laid_out.push_str(line);
  }
  laid_out
}

/// A whole record: `target` (`Fatal:<category>:<object>`) and its message, for a log written without the logger.
pub fn record_line(target: &str, message: &str) -> String {
  format!("{} {}", name_text(target), record_text(message))
}

/// A note's text (`\typeout`, `\message`, `\write16`, `\show`): a line that reads as one of the log's own
/// (`Error:…`, `Status:…`, `(Loading …`) starts with a space (witness math0611925: `\typeout{Warning: command name …}`).
pub fn note_text(note: &str) -> Cow<'_, str> {
  let shown = visible_controls(note);
  if !shown.split('\n').any(reads_as_a_record) {
    return shown;
  }
  let mut told_apart = String::with_capacity(shown.len() + 8);
  for (n, line) in shown.split('\n').enumerate() {
    if n > 0 {
      told_apart.push('\n');
    }
    if reads_as_a_record(line) {
      told_apart.push(' ');
    }
    told_apart.push_str(line);
  }
  Cow::Owned(told_apart)
}

/// Whether a log reader takes `line` for one of ours: a severity or `Status:`, with a category or none, any
/// `word:word:word` (CorTeX's message line), a loading note, or a TAB line (a detail of the record before it).
fn reads_as_a_record(line: &str) -> bool {
  const WORDS: &[&str] = &[
    "Fatal", "Error", "Warning", "Warn", "Info", "Debug", "Status",
  ];
  if line.starts_with(['\t', '(']) {
    return line.starts_with('\t')
      || line.starts_with("(Loading")
      || line.starts_with("(Processing");
  }
  let Some((word, rest)) = line.split_once(':') else {
    return false;
  };
  let is_word = |field: &str| !field.is_empty() && !field.contains(' ');
  WORDS.contains(&word)
    || (is_word(word)
      && rest.split_once(':').is_some_and(|(category, object)| {
        is_word(category) && !object.is_empty() && !object.starts_with(' ')
      }))
}

/// A progress stage (`Loading <path>`), a name in a line of ours; a line end that ends it is the stage's own (`Loading
/// compiled schema <name>\n`, model.rs).
pub fn stage_text(stage: &str) -> String {
  let name = stage.trim_end_matches('\n');
  format!("{}{}", name_text(name), &stage[name.len()..])
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn control_characters_are_written_as_tex_writes_them() {
    assert_eq!(
      visible_controls("a\rb\u{c}c\u{1b}[31md\u{7f}e\u{85}f\u{2028}g\0h\ti\nj"),
      "a^^Mb^^Lc^^[[31md^^?e^^85f^^^^2028g^^@h\ti\nj"
    );
    assert!(matches!(visible_controls("ordinary é\n"), Cow::Borrowed(_)));
    assert_eq!(name_text("nox\nx"), "nox^^Jx");
  }

  /// Error.pm `generateMessage`: `grep { $_ ne '' } map { split("\n", $_) }`, joined with `"\n\t"`.
  #[test]
  fn a_records_further_lines_are_tab_lines() {
    assert_eq!(record_text("one"), "one");
    assert_eq!(record_text(""), "");
    assert_eq!(record_text("one\n\ntwo\r\nthree\n"), "one\n\ttwo\n\tthree");
    assert_eq!(
      record_text("\none\n\tat t.tex\n\t\n\tIn x.rs\n"),
      "one\n\tat t.tex\n\tIn x.rs"
    );
    assert_eq!(record_text("\n\tat t.tex"), "\n\tat t.tex");
    assert_eq!(record_line("Fatal:a:b\nc", "d\ne"), "Fatal:a:b^^Jc d\n\te");
  }

  #[test]
  fn a_notes_lines_are_told_apart_from_records() {
    for ours in [
      "Fatal:a:b c",
      "Fatal: a",
      "Error:",
      "Warning: x",
      "Info:a",
      "Debug: x",
      "Status:discard:1",
      "FATAL:a:b",
      "http://a.b:80/c",
      "(Loading x.sty... )",
      "(Processing definitions x",
      "\tFatal:a:b",
    ] {
      assert_eq!(note_text(ours), format!(" {ours}"));
      assert_eq!(note_text(&format!("a\n{ours}\n")), format!("a\n {ours}\n"));
    }
    for own in [
      "",
      "Fatal",
      "Fatality: x",
      " Error:a:b",
      "A&A Warning: Title too long",
      "Package x Warning: y",
      "12:30",
      "a: b:c",
      "a:b: c",
      "::",
      "(a) Warning:x:y",
      "> \\x=macro:\n->a.",
      "Conversion complete: 1 undefined macro[\\a:b:c]",
    ] {
      assert!(matches!(note_text(own), Cow::Borrowed(_)), "{own:?}");
    }
  }

  #[test]
  fn a_stages_name_stays_on_its_line() {
    assert_eq!(stage_text("Loading a\nb"), "Loading a^^Jb");
    assert_eq!(
      stage_text("Loading compiled schema a\n"),
      "Loading compiled schema a\n"
    );
  }
}
