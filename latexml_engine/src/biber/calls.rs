//! The calls of a TeX source, read without running it: how biblatex's files and the declarations in them are written.

/// `\name*[options]{group}{group}…`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Call {
  pub name:    String,
  pub options: Option<String>,
  pub groups:  Vec<String>,
}

impl Call {
  /// The `i`-th group, empty where there is none.
  pub fn group(&self, i: usize) -> &str { self.groups.get(i).map_or("", String::as_str) }

  /// The value of the option `key`, `true` for a bare key.
  pub fn setting(&self, key: &str) -> Option<&str> {
    settings(self.options.as_deref()?).find_map(|(name, value)| (name == key).then_some(value))
  }

  /// Whether the option `key` is set.
  pub fn is(&self, key: &str) -> bool { self.setting(key) == Some("true") }

  /// The option `key` as a number.
  pub fn number(&self, key: &str) -> Option<usize> { self.setting(key)?.parse().ok() }
}

/// The `key=value`s of an option list; a bare key is `true`, and a value's own braces go.
pub fn settings(list: &str) -> impl Iterator<Item = (&str, &str)> {
  items(list).map(|item| {
    let (key, value) = item.split_once('=').unwrap_or((item, "true"));
    let value = value.trim();
    let bare = value.strip_prefix('{').and_then(|v| v.strip_suffix('}'));
    (key.trim(), bare.unwrap_or(value).trim())
  })
}

/// The items of a comma list, without the blank ones; a comma in a group divides nothing.
pub fn items(list: &str) -> impl Iterator<Item = &str> {
  let mut depth = 0i32;
  list
    .split(move |c| {
      depth += i32::from(c == '{') - i32::from(c == '}');
      c == ',' && depth <= 0
    })
    .map(str::trim)
    .filter(|item| !item.is_empty())
}

/// The calls of the commands `wanted` names, in order, outside every group. A group is not looked into: its code runs
/// with what holds it.
pub fn calls(code: &str, wanted: impl Fn(&str) -> bool) -> Vec<Call> {
  let bytes = code.as_bytes();
  let mut found = Vec::new();
  let mut i = 0;
  while i < bytes.len() {
    match bytes[i] {
      b'{' => i = group(code, i).1,
      b'\\' => {
        let start = i + 1;
        let letters = bytes[start..]
          .iter()
          .take_while(|b| b.is_ascii_alphabetic() || **b == b'@');
        let end = start + letters.count();
        i = end.max(start + 1);
        if end == start || !wanted(&code[start..end]) {
          continue;
        }
        let mut call = Call {
          name: code[start..end].to_string(),
          ..Call::default()
        };
        let mut at = skip_space(bytes, end);
        if bytes.get(at) == Some(&b'*') {
          at = skip_space(bytes, at + 1);
        }
        if bytes.get(at) == Some(&b'[') {
          let Some(close) = argument_end(bytes, at, b']') else {
            break;
          };
          call.options = Some(code[at + 1..close - 1].to_string());
          i = close;
          at = skip_space(bytes, i);
        }
        while bytes.get(at) == Some(&b'{') {
          let (inner, next) = group(code, at);
          call.groups.push(inner.to_string());
          i = next;
          at = skip_space(bytes, i);
        }
        found.push(call);
      },
      _ => i += 1,
    }
  }
  found
}

/// All the calls of a declaration's body.
pub fn body(code: &str) -> Vec<Call> { calls(code, |_| true) }

fn skip_space(bytes: &[u8], at: usize) -> usize {
  let rest = bytes.get(at..).unwrap_or_default();
  at + rest.iter().take_while(|b| b.is_ascii_whitespace()).count()
}

/// What the group opening at `at` holds, and the place after it (the end, for a group that does not close).
fn group(code: &str, at: usize) -> (&str, usize) {
  match argument_end(code.as_bytes(), at, b'}') {
    Some(end) => (&code[at + 1..end - 1], end),
    None => (&code[at + 1..], code.len()),
  }
}

/// The index after the `close` of the argument that opens at `i`.
pub(crate) fn argument_end(b: &[u8], mut i: usize, close: u8) -> Option<usize> {
  let mut level = 0usize;
  i += 1;
  while let Some(c) = b.get(i) {
    match c {
      b'\\' => i += 1,
      c if *c == close && level == 0 => return Some(i + 1),
      b'{' => level += 1,
      b'}' => level = level.checked_sub(1)?,
      _ => {},
    }
    i += 1;
  }
  None
}

/// `text` without its comments, each with its line's end and the next line's indent, as TeX reads it.
pub fn without_comments(text: &str) -> String {
  let mut out = String::with_capacity(text.len());
  let mut chars = text.chars().peekable();
  while let Some(c) = chars.next() {
    match c {
      '\\' => {
        out.push(c);
        out.extend(chars.next());
      },
      '%' => {
        chars.by_ref().find(|c| *c == '\n');
        while chars.next_if(|c| matches!(c, ' ' | '\t')).is_some() {}
      },
      _ => out.push(c),
    }
  }
  out
}
