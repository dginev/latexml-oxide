//! The strings a style works on: bytes, as BibTeX's are, with the field each part came from kept beside them. Every test
//! and measure reads the bytes only, so the record never changes what a style decides.

use std::ops::Range;

/// The part of a name `format.name$` printed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
  First,
  Von,
  Last,
  Jr,
}

/// Where a part of a string came from: the field of an entry, by its place in the list, or a part of its `n`th name
/// (from 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tag {
  pub entry: u32,
  pub field: u32,
  pub name:  Option<(u16, Part)>,
}

/// [`Tag::field`] of an entry's key (`cite$`), which is no field.
pub const KEY: u32 = u32::MAX;

/// `start..end` came from the field `tag` names, whose value holds it from byte `at` on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
  pub start: u32,
  pub end:   u32,
  pub at:    u32,
  pub tag:   Tag,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BstStr {
  bytes: Vec<u8>,
  spans: Vec<Span>,
}

impl From<&[u8]> for BstStr {
  fn from(bytes: &[u8]) -> Self {
    BstStr {
      bytes: bytes.to_vec(),
      spans: Vec::new(),
    }
  }
}

impl BstStr {
  /// A field's value (or a key), whole.
  pub fn tagged(bytes: Vec<u8>, tag: Tag) -> Self {
    let spans = if bytes.is_empty() {
      Vec::new()
    } else {
      vec![Span {
        start: 0,
        end: bytes.len() as u32,
        at: 0,
        tag,
      }]
    };
    BstStr { bytes, spans }
  }

  /// A value handed on is a field of `entry`.
  pub fn set_entry(&mut self, entry: u32) {
    for span in &mut self.spans {
      span.tag.entry = entry;
    }
  }

  pub fn bytes(&self) -> &[u8] { &self.bytes }
  pub fn spans(&self) -> &[Span] { &self.spans }
  pub fn len(&self) -> usize { self.bytes.len() }
  pub fn is_empty(&self) -> bool { self.bytes.is_empty() }
  /// The bytes it takes, with its record.
  pub fn size(&self) -> usize { self.bytes.len() + size_of_val(&self.spans[..]) }

  /// The span byte `at` lies in.
  pub fn span_at(&self, at: usize) -> Option<&Span> {
    let next = self.spans.partition_point(|s| s.end as usize <= at);
    self.spans.get(next).filter(|s| s.start as usize <= at)
  }

  /// Appends text of the style's own.
  pub fn push_plain(&mut self, text: &[u8]) { self.bytes.extend_from_slice(text); }

  /// Appends `source[range]` with its record.
  pub fn push_slice(&mut self, source: &BstStr, range: Range<usize>) {
    self.push_slice_as(source, range, None);
  }

  /// [`Self::push_slice`], the text recorded as `name` of its field where given.
  pub fn push_slice_as(&mut self, source: &BstStr, range: Range<usize>, name: Option<(u16, Part)>) {
    let base = self.bytes.len() as u32;
    let (from, to) = (range.start as u32, range.end as u32);
    self.bytes.extend_from_slice(&source.bytes[range]);
    let first = source.spans.partition_point(|s| s.end <= from);
    for span in source.spans[first..].iter().take_while(|s| s.start < to) {
      let start = span.start.max(from);
      let mut tag = span.tag;
      if name.is_some() {
        tag.name = name;
      }
      self.push_span(Span {
        start: base + start - from,
        end: base + span.end.min(to) - from,
        at: span.at + start - span.start,
        tag,
      });
    }
  }

  /// Text that goes on where the last span ended, in the string and in the field, is that span's.
  fn push_span(&mut self, span: Span) {
    match self.spans.last_mut() {
      Some(last)
        if last.tag == span.tag
          && last.end == span.start
          && last.at + (last.end - last.start) == span.at =>
      {
        last.end = span.end;
      },
      _ => self.spans.push(span),
    }
  }

  pub fn truncate(&mut self, len: usize) {
    self.bytes.truncate(len);
    let len = len as u32;
    while self.spans.last().is_some_and(|s| s.start >= len) {
      self.spans.pop();
    }
    if let Some(last) = self.spans.last_mut() {
      last.end = last.end.min(len);
    }
  }

  fn slice(&self, range: Range<usize>) -> BstStr {
    let mut out = BstStr::default();
    out.push_slice(self, range);
    out
  }
}

// ---- character classes (bibtex.web §32, `lex_class`, and TeX Live's bibtex.ch: a byte above 127 is a letter)

pub fn is_white(c: u8) -> bool { matches!(c, b' ' | b'\t' | b'\n' | b'\r') }
/// `sep_char`: what separates name tokens beside white space.
pub fn is_sep(c: u8) -> bool { matches!(c, b'~' | b'-') }
pub fn is_alpha(c: u8) -> bool { c.is_ascii_alphabetic() || c >= 128 }

/// The end of the run of letters at `i`: a control sequence's name.
fn letters_end(s: &[u8], mut i: usize) -> usize {
  while i < s.len() && is_alpha(s[i]) {
    i += 1;
  }
  i
}

/// Does a "special character" open at `i`: a `{` with a control sequence right in it (the caller knows it is on level 0)?
fn special_at(s: &[u8], i: usize) -> bool { s[i] == b'{' && s.get(i + 1) == Some(&b'\\') }

/// What the brace group that opens at `i` holds, and the index after it; `None` when it is not closed.
pub fn group(s: &[u8], i: usize) -> Option<(&[u8], usize)> {
  let mut level = 0usize;
  for (at, c) in s.iter().enumerate().skip(i) {
    match c {
      b'{' => level += 1,
      b'}' if level <= 1 => return Some((s.get(i + 1..at)?, at + 1)),
      b'}' => level -= 1,
      _ => {},
    }
  }
  None
}

/// The index after the brace group that opens at `i`, or the end of `s`.
pub fn group_end(s: &[u8], i: usize) -> usize { group(s, i).map_or(s.len(), |(_, end)| end) }

/// The text characters of `s`, as `text.length$` counts them: a special character is one, a brace none.
pub fn text_chars(s: &[u8]) -> TextChars<'_> { TextChars { s, i: 0, level: 0 } }

pub struct TextChars<'a> {
  s:     &'a [u8],
  i:     usize,
  level: usize,
}

impl Iterator for TextChars<'_> {
  type Item = Range<usize>;
  fn next(&mut self) -> Option<Range<usize>> {
    while self.i < self.s.len() {
      let start = self.i;
      match self.s[start] {
        b'{' if self.level == 0 && special_at(self.s, start) => {
          self.i = group_end(self.s, start);
          return Some(start..self.i);
        },
        b'{' => self.level += 1,
        b'}' => self.level = self.level.saturating_sub(1),
        _ => {
          self.i += 1;
          return Some(start..self.i);
        },
      }
      self.i += 1;
    }
    None
  }
}

/// `text.prefix$`: the first `count` text characters, the braces they leave open closed.
pub fn text_prefix(s: &BstStr, count: i32) -> BstStr {
  if count <= 0 {
    return BstStr::default();
  }
  let bytes = s.bytes();
  let end = text_chars(bytes)
    .nth(count as usize - 1)
    .map_or(bytes.len(), |c| c.end);
  let mut out = s.slice(0..end);
  let mut level = 0usize;
  for c in &bytes[..end] {
    match c {
      b'{' => level += 1,
      b'}' => level = level.saturating_sub(1),
      _ => {},
    }
  }
  out.push_plain(&b"}".repeat(level));
  out
}

/// `substring$` (bibtex.web §437-438): `len` characters from the `start`th on, counted from the end when negative.
pub fn substring(s: &BstStr, start: i32, len: i32) -> BstStr {
  let total = s.len() as i64;
  let (start, len) = (i64::from(start), i64::from(len));
  if len <= 0 || start == 0 || start.abs() > total {
    return BstStr::default();
  }
  let range = if start > 0 {
    start - 1..(start - 1 + len).min(total)
  } else {
    let end = total + start + 1;
    (end - len).max(0)..end
  };
  s.slice(range.start as usize..range.end as usize)
}

/// `add.period$`: a period, unless the last character that is no `}` ends a sentence.
pub fn add_period(s: &BstStr) -> Option<BstStr> {
  let last = s.bytes().iter().rev().find(|c| **c != b'}');
  if s.is_empty() || matches!(last, Some(b'.' | b'?' | b'!')) {
    return None;
  }
  let mut out = s.clone();
  out.push_plain(b".");
  Some(out)
}

/// The foreign letters a control sequence of a special character stands for (bibtex.web §339, `control_seq_ilk`).
fn foreign_letter(name: &[u8]) -> bool {
  matches!(
    name,
    b"i" | b"j" | b"o" | b"O" | b"l" | b"L" | b"aa" | b"AA" | b"ae" | b"AE" | b"oe" | b"OE" | b"ss"
  )
}

/// Is the special character's control sequence `name` a lowercase letter (`Some`) or one BibTeX does not know?
pub fn foreign_case(name: &[u8]) -> Option<bool> {
  foreign_letter(name).then(|| name[0].is_ascii_lowercase())
}

/// `purify$` (bibtex.web §431): letters and digits, a space for each white space, hyphen or tie; of a special character
/// its letters, a foreign letter by name.
pub fn purify(s: &BstStr) -> BstStr {
  let b = s.bytes();
  let mut out = BstStr::default();
  let mut level = 0usize;
  let mut i = 0;
  while i < b.len() {
    match b[i] {
      c if is_white(c) || is_sep(c) => out.push_plain(b" "),
      c if is_alpha(c) || c.is_ascii_digit() => out.push_slice(s, i..i + 1),
      b'{' if level == 0 && special_at(b, i) => {
        let end = group_end(b, i);
        let mut j = i + 1;
        // (each round starts at a backslash)
        while j < end && b[j] == b'\\' {
          let name = j + 1..letters_end(&b[..end], j + 1);
          if foreign_letter(&b[name.clone()]) {
            let two = matches!(&b[name.clone()], b"ae" | b"AE" | b"oe" | b"OE" | b"ss");
            out.push_slice(s, name.start..name.start + if two { 2 } else { 1 });
          }
          j = name.end;
          while j < end && b[j] != b'\\' {
            if is_alpha(b[j]) || b[j].is_ascii_digit() {
              out.push_slice(s, j..j + 1);
            }
            j += 1;
          }
        }
        i = end;
        continue;
      },
      b'{' => level += 1,
      b'}' => level = level.saturating_sub(1),
      _ => {},
    }
    i += 1;
  }
  out
}

/// `change.case$`'s conversions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
  /// `"t"`: lower case but for the first character and one after a colon and white space.
  Title,
  Lower,
  Upper,
}

impl Case {
  pub fn parse(spec: &[u8]) -> Option<Self> {
    match spec {
      b"t" | b"T" => Some(Case::Title),
      b"l" | b"L" => Some(Case::Lower),
      b"u" | b"U" => Some(Case::Upper),
      _ => None,
    }
  }
  fn convert(self, s: &mut [u8]) {
    match self {
      Case::Upper => s.make_ascii_uppercase(),
      Case::Title | Case::Lower => s.make_ascii_lowercase(),
    }
  }
}

/// `change.case$` (bibtex.web §364-376): what stands in braces keeps its case, but for a special character.
pub fn change_case(s: &BstStr, case: Case) -> BstStr {
  let mut out = s.clone();
  // (the backslash and white space of a foreign letter that becomes plain ones: `{\ss x}` → `{SSx}`)
  let mut dropped: Vec<Range<usize>> = Vec::new();
  let b = &mut out.bytes;
  let mut level = 0usize;
  let mut after_colon = false;
  let mut i = 0;
  while i < b.len() {
    let starts = i == 0 || (after_colon && is_white(b[i - 1]));
    match b[i] {
      b'{' => {
        level += 1;
        after_colon = false;
        if level == 1 && i + 4 <= b.len() && b[i + 1] == b'\\' && !(case == Case::Title && starts) {
          let end = group_end(b, i);
          let mut j = i + 1;
          while j < end && b[j] == b'\\' {
            let name = j + 1..letters_end(&b[..end], j + 1);
            let word = &mut b[name.clone()];
            let mut next = name.end;
            if foreign_letter(word) {
              if case != Case::Upper {
                word.make_ascii_lowercase();
              } else if matches!(&*word, b"i" | b"j" | b"ss") {
                word.make_ascii_uppercase();
                while next < end && is_white(b[next]) {
                  next += 1;
                }
                dropped.push(j..j + 1);
                dropped.push(name.end..next);
              } else {
                word.make_ascii_uppercase();
              }
            }
            j = next;
            while j < end && b[j] != b'\\' {
              j += 1;
            }
            case.convert(&mut b[next..j]);
          }
          i = end;
          level = 0;
          continue;
        }
      },
      b'}' => {
        level = level.saturating_sub(1);
        after_colon = false;
      },
      c if level == 0 => {
        if !(case == Case::Title && starts) {
          case.convert(&mut b[i..i + 1]);
        }
        if c == b':' {
          after_colon = true;
        } else if !is_white(c) {
          after_colon = false;
        }
      },
      _ => {},
    }
    i += 1;
  }
  if dropped.is_empty() {
    return out;
  }
  let mut kept = BstStr::default();
  let mut from = 0;
  for range in dropped {
    kept.push_slice(&out, from..range.start);
    from = range.end;
  }
  kept.push_slice(&out, from..out.len());
  kept
}

/// `width$`'s character widths, in hundredths of a point of cmr10 (bibtex.web §35), from the space on.
#[rustfmt::skip]
const WIDTHS: [i32; 95] = [
  278, 278, 500, 833, 500, 833, 778, 278, 389, 389, 500, 778, 278, 333, 278, 500,
  500, 500, 500, 500, 500, 500, 500, 500, 500, 500, 278, 278, 278, 778, 472, 472,
  778, 750, 708, 722, 764, 681, 653, 785, 750, 361, 514, 778, 625, 917, 750, 778,
  681, 778, 736, 556, 722, 750, 750, 1028, 750, 750, 611, 278, 500, 278, 500, 278,
  278, 500, 556, 444, 556, 444, 306, 500, 556, 278, 306, 528, 278, 833, 556, 500,
  556, 528, 392, 394, 389, 556, 528, 722, 528, 528, 444, 500, 1000, 500, 500,
];

fn char_width(c: u8) -> i32 {
  usize::from(c)
    .checked_sub(32)
    .and_then(|i| WIDTHS.get(i))
    .copied()
    .unwrap_or(0)
}

/// `width$` (bibtex.web §450-452).
pub fn width(b: &[u8]) -> i32 {
  let mut total = 0i32;
  let mut level = 0usize;
  let mut i = 0;
  while i < b.len() {
    if b[i] == b'{' && level == 0 && special_at(b, i) {
      let end = group_end(b, i);
      let mut j = i + 1;
      while j < end && b[j] == b'\\' {
        let name = j + 1..letters_end(&b[..end], j + 1);
        j = name.end;
        if name.is_empty() {
          j = (j + 1).min(end);
        } else {
          total += match &b[name.clone()] {
            b"ss" => 500,
            b"ae" => 722,
            b"oe" => 778,
            b"AE" => 903,
            b"OE" => 1014,
            word if foreign_letter(word) => char_width(word[0]),
            _ => 0,
          };
        }
        while j < end && is_white(b[j]) {
          j += 1;
        }
        while j < end && b[j] != b'\\' {
          if !matches!(b[j], b'{' | b'}') {
            total += char_width(b[j]);
          }
          j += 1;
        }
      }
      i = end;
      continue;
    }
    match b[i] {
      b'{' => level += 1,
      b'}' => level = level.saturating_sub(1),
      _ => {},
    }
    total += char_width(b[i]);
    i += 1;
  }
  total
}
