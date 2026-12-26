//! BibTeX's names: a field's list cut at its `and`s, each name cut into tokens and those into first, von, last and jr
//! (bibtex.web §382-419).

use std::ops::Range;

use super::{
  limits::{Budget, Limit},
  string::{BstStr, Part, foreign_case, group, group_end, is_alpha, is_sep, is_white},
};

/// The end of the name that starts at `i`, and where the next one starts (bibtex.web §384 `name_scan_for_and`): the white
/// space after an `and` starts the next name, so `and  and` holds an empty one (2604.25195).
fn scan_name(b: &[u8], mut i: usize) -> (usize, usize) {
  let mut after_white = false;
  while i < b.len() {
    match b[i] {
      b'a' | b'A' => {
        i += 1;
        if after_white
          && i + 3 <= b.len()
          && b[i].eq_ignore_ascii_case(&b'n')
          && b[i + 1].eq_ignore_ascii_case(&b'd')
          && is_white(b[i + 2])
        {
          return (i - 2, i + 2);
        }
        after_white = false;
      },
      b'{' => {
        i = group_end(b, i);
        after_white = false;
      },
      c => {
        i += 1;
        after_white = is_white(c);
      },
    }
  }
  (b.len(), b.len())
}

/// The places of the names in `b`.
pub fn items(b: &[u8]) -> impl Iterator<Item = Range<usize>> {
  let mut next = 0;
  std::iter::from_fn(move || {
    let start = next;
    (start < b.len()).then(|| {
      let (end, after) = scan_name(b, start);
      next = after;
      start..end
    })
  })
}

/// `num.names$`.
pub fn count(b: &[u8]) -> i32 { items(b).count() as i32 }

/// A name's text without its separators and commas, and its tokens.
struct Name {
  text:   BstStr,
  /// Where each token starts in `text`, and the end of the last.
  starts: Vec<usize>,
  /// The character before each token (`name_sep_char`); one more for the end.
  seps:   Vec<u8>,
  first:  Range<usize>,
  von:    Range<usize>,
  last:   Range<usize>,
  jr:     Range<usize>,
}

impl Name {
  /// The name at `s[range]` (bibtex.web §387-401).
  fn read(s: &BstStr, range: Range<usize>) -> Self {
    let b = s.bytes();
    let Range { mut start, mut end } = range;
    while start < end && (is_white(b[start]) || is_sep(b[start])) {
      start += 1;
    }
    while start < end && (is_white(b[end - 1]) || is_sep(b[end - 1]) || b[end - 1] == b',') {
      end -= 1;
    }
    let mut text = BstStr::default();
    let mut starts = Vec::new();
    let mut seps = vec![b' '];
    let mut commas: Vec<usize> = Vec::new();
    let mut starting = true;
    let mut i = start;
    while i < end {
      let c = b[i];
      if c == b',' {
        // (a third comma is ignored)
        if commas.len() < 2 {
          commas.push(starts.len());
          seps.truncate(starts.len());
          seps.push(b',');
        }
        starting = true;
        i += 1;
      } else if is_white(c) || is_sep(c) {
        if !starting {
          seps.push(if is_white(c) { b' ' } else { c });
        }
        starting = true;
        i += 1;
      } else {
        if starting {
          starts.push(text.len());
          seps.resize(starts.len(), b' ');
          starting = false;
        }
        let next = match c {
          b'{' => group_end(&b[..end], i),
          _ => i + 1,
        };
        // (a `}` that closes nothing is dropped)
        if c != b'}' {
          text.push_slice(s, i..next);
        }
        i = next;
      }
    }
    let tokens = starts.len();
    starts.push(text.len());
    seps.resize(tokens + 1, b' ');
    let mut name = Name {
      text,
      starts,
      seps,
      first: 0..0,
      von: 0..0,
      last: 0..0,
      jr: 0..0,
    };
    name.divide(&commas, tokens);
    name
  }

  fn divide(&mut self, commas: &[usize], tokens: usize) {
    let last_end = commas.first().copied().unwrap_or(tokens);
    let jr_end = commas.get(1).copied().unwrap_or(last_end);
    let mut von_start = 0;
    let von_end;
    if commas.is_empty() {
      while von_start + 1 < last_end && !self.is_von(von_start) {
        von_start += 1;
      }
      if von_start + 1 < last_end {
        von_end = self.von_end(von_start, last_end);
      } else {
        // no von part: the last name takes the tokens hyphens join to it
        while von_start > 0 && self.seps[von_start] == b'-' {
          von_start -= 1;
        }
        von_end = von_start;
      }
      self.first = 0..von_start;
    } else {
      von_end = self.von_end(0, last_end);
      self.first = jr_end..tokens;
    }
    self.von = von_start..von_end;
    self.last = von_end..last_end;
    self.jr = last_end..jr_end;
  }

  fn von_end(&self, von_start: usize, last_end: usize) -> usize {
    let mut end = last_end.saturating_sub(1);
    while end > von_start && !self.is_von(end - 1) {
      end -= 1;
    }
    end.max(von_start)
  }

  fn token(&self, i: usize) -> Range<usize> { self.starts[i]..self.starts[i + 1] }

  /// Does the token start with a lowercase letter (bibtex.web §397-399 `von_token_found`)? A raw accented letter is
  /// neither case.
  fn is_von(&self, i: usize) -> bool {
    let b = &self.text.bytes()[self.token(i)];
    let mut i = 0;
    while i < b.len() {
      match b[i] {
        c if c.is_ascii_alphabetic() => return c.is_ascii_lowercase(),
        b'{' if i + 3 < b.len() && b[i + 1] == b'\\' => {
          let end = group_end(b, i);
          let mut j = i + 2;
          while j < end && is_alpha(b[j]) {
            j += 1;
          }
          return foreign_case(&b[i + 2..j]).unwrap_or_else(|| {
            b[j..end]
              .iter()
              .find(|c| c.is_ascii_alphabetic())
              .is_some_and(u8::is_ascii_lowercase)
          });
        },
        b'{' => i = group_end(b, i),
        _ => i += 1,
      }
    }
    false
  }

  /// A token's first letter, or its special character (bibtex.web §415-416).
  fn initial(&self, i: usize) -> Range<usize> {
    let Range { start, end } = self.token(i);
    let b = &self.text.bytes()[..end];
    let mut i = start;
    while i < end {
      if is_alpha(b[i]) {
        return i..i + 1;
      }
      if b[i] == b'{' && b.get(i + 1) == Some(&b'\\') {
        return i..group_end(b, i);
      }
      i += 1;
    }
    end..end
  }
}

/// Whether `text` holds at least three text characters (bibtex.web §418 `enough_text_chars`): here a brace counts too.
fn is_long(b: &[u8]) -> bool {
  let (mut i, mut count, mut level) = (0, 0, 0usize);
  while i < b.len() && count < 3 {
    match b[i] {
      b'{' if level == 0 && b.get(i + 1) == Some(&b'\\') => i = group_end(b, i),
      b'{' => {
        level += 1;
        i += 1;
      },
      b'}' => {
        level = level.saturating_sub(1);
        i += 1;
      },
      _ => i += 1,
    }
    count += 1;
  }
  count >= 3
}

/// Whether every brace of `b` has its partner.
pub fn is_balanced(b: &[u8]) -> bool {
  let mut level = 0usize;
  for c in b {
    match c {
      b'{' => level += 1,
      b'}' if level == 0 => return false,
      b'}' => level -= 1,
      _ => {},
    }
  }
  level == 0
}

/// `format.name$`: the `n`th name of `s` in the pattern `format` (bibtex.web §402-419).
pub fn format(s: &BstStr, n: i32, format: &[u8], budget: &mut Budget) -> Result<BstStr, Limit> {
  let b = s.bytes();
  let mut out = BstStr::default();
  if n <= 0 {
    return Ok(out);
  }
  let (mut range, mut next) = (0..0, 0);
  for _ in 0..n {
    if next >= b.len() {
      break;
    }
    let (end, after) = scan_name(b, next);
    range = next..end;
    next = after;
  }
  let name = Name::read(s, range);
  let n = n.min(i32::from(u16::MAX)) as u16;
  let mut i = 0;
  while i < format.len() {
    match format[i] {
      b'{' => {
        // (§403: a piece that is not closed runs to the pattern's end and prints nothing)
        let Some((piece, end)) = group(format, i) else {
          break;
        };
        format_part(&name, n, piece, &mut out, budget)?;
        i = end;
      },
      b'}' => i += 1,
      c => {
        out.push_plain(&[c]);
        i += 1;
      },
    }
  }
  Ok(out)
}

/// One brace piece of the pattern, printed when the name has the part its letter names.
fn format_part(
  name: &Name,
  n: u16,
  piece: &[u8],
  out: &mut BstStr,
  budget: &mut Budget,
) -> Result<(), Limit> {
  budget.spend_text(piece.len())?;
  let mut letter: Option<(usize, Part, Range<usize>, bool)> = None;
  let mut i = 0;
  while i < piece.len() {
    match piece[i] {
      b'{' => i = group_end(piece, i),
      c if is_alpha(c) => {
        let (part, tokens) = match c.to_ascii_lowercase() {
          b'f' => (Part::First, name.first.clone()),
          b'v' => (Part::Von, name.von.clone()),
          b'l' => (Part::Last, name.last.clone()),
          b'j' => (Part::Jr, name.jr.clone()),
          _ => return Ok(()),
        };
        // (one letter a piece; a part the name lacks prints nothing)
        if letter.is_some() || tokens.is_empty() {
          return Ok(());
        }
        let full = piece.get(i + 1).is_some_and(|d| d.eq_ignore_ascii_case(&c));
        letter = Some((i, part, tokens, full));
        i += if full { 2 } else { 1 };
      },
      _ => i += 1,
    }
  }
  let piece_start = out.len();
  let after = match letter {
    None => 0,
    Some((at, part, tokens, full)) => {
      out.push_plain(&piece[..at]);
      let mut after = at + if full { 2 } else { 1 };
      let mut between = None;
      if piece.get(after) == Some(&b'{')
        && let Some((text, end)) = group(piece, after)
      {
        between = Some(text);
        after = end;
      }
      let mut long = false;
      for i in tokens.clone() {
        budget.spend_text(name.token(i).len())?;
        budget.limits.check_string(out.len())?;
        let text = if full { name.token(i) } else { name.initial(i) };
        out.push_slice_as(&name.text, text, Some((n, part)));
        if i + 1 == tokens.end {
          break;
        }
        if let Some(text) = between {
          out.push_plain(text);
          continue;
        }
        if !full {
          out.push_plain(b".");
        }
        let sep = name.seps[i + 1];
        long = long || is_long(&out.bytes()[piece_start..]);
        out.push_plain(if is_sep(sep) {
          if sep == b'-' { b"-" } else { b"~" }
        } else if i + 2 == tokens.end || !long {
          b"~"
        } else {
          b" "
        });
      }
      after
    },
  };
  out.push_plain(&piece[after..]);
  // a "discretionary tie" at the piece's end (an empty piece's is the text before it): a space after a long name, `~~`
  // always a tie
  if out.bytes().last() == Some(&b'~') {
    let len = out.len() - 1;
    if out.bytes()[..len].last() == Some(&b'~') {
      out.truncate(len);
    } else if is_long(out.bytes().get(piece_start..len).unwrap_or_default()) {
      out.truncate(len);
      out.push_plain(b" ");
    }
  }
  Ok(())
}
