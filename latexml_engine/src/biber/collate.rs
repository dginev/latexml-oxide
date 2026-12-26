//! The order of two strings, the Unicode collation algorithm in little: the letters without accent and case first, then
//! the accents, then the case. It gives the full algorithm's order in the 369 lists the two were compared on.

use std::cmp::Ordering;

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Compared level by level.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Key {
  letters: Runs,
  accents: Runs,
  case:    Runs,
}

/// The weights of a level, each with how often it follows itself: a name padded for the sort is mostly spaces.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Runs(Vec<(u32, u32)>);

impl Runs {
  fn push(&mut self, weight: u32) {
    match self.0.last_mut() {
      Some((last, count)) if *last == weight => *count += 1,
      _ => self.0.push((weight, 1)),
    }
  }
}

impl Ord for Runs {
  fn cmp(&self, other: &Self) -> Ordering {
    let mut pairs = self.0.iter().zip(&other.0).enumerate();
    let Some((i, (a, b))) = pairs.find(|(_, (a, b))| a != b) else {
      return self.0.len().cmp(&other.0.len());
    };
    // What follows the shorter of two runs of one weight, against that weight; the end comes first.
    let after = |runs: &Runs| runs.0.get(i + 1).map(|(weight, _)| *weight);
    match (a.0.cmp(&b.0), a.1.cmp(&b.1)) {
      (Ordering::Equal, Ordering::Less) => after(self).cmp(&Some(b.0)),
      (Ordering::Equal, _) => Some(a.0).cmp(&after(other)),
      (order, _) => order,
    }
  }
}

impl PartialOrd for Runs {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> { Some(self.cmp(other)) }
}

/// biblatex's `sortcase` (is the case compared?) and `sortupper` (does upper case come first?).
#[derive(Debug, Clone, Copy)]
pub(super) struct Case {
  pub compared:    bool,
  pub upper_first: bool,
}

/// What cuts a list of names short in a sort key: after every letter (Internals.pm, `_namestring`).
pub(super) const OTHERS: char = '\u{10FFFD}';

/// The marks before the digits, in the order of Unicode's table (DUCET).
const MARKS: &str = "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$";

pub(super) fn key(text: &str, case: Case) -> Key {
  let mut key = Key {
    letters: Runs::default(),
    accents: Runs::default(),
    case:    Runs::default(),
  };
  for c in text.nfd() {
    if is_combining_mark(c) {
      if !key.letters.0.is_empty() {
        key.accents.push(c as u32);
      }
      continue;
    }
    let lower = c.to_lowercase().next().unwrap_or(c);
    let (first, second) = plain(lower);
    for base in [Some(first), second].into_iter().flatten() {
      key.letters.push(weight(base));
      key.accents.push(0);
      if base != lower {
        key.accents.push(0x338);
      }
      if case.compared {
        key.case.push(u32::from((c == lower) == case.upper_first));
      }
    }
  }
  key
}

/// Spaces, marks, digits, letters.
fn weight(c: char) -> u32 {
  let (class, place) = if c.is_whitespace() {
    (0, 0)
  } else if let Some(digit) = c.to_digit(10) {
    (2, digit)
  } else if c.is_alphanumeric() || c == OTHERS {
    (3, c as u32)
  } else {
    (1, MARKS.find(c).map_or(50 + c as u32, |place| place as u32))
  };
  class << 24 | place
}

/// The letters of a ligature, and the letter under a stroke.
fn plain(c: char) -> (char, Option<char>) {
  match c {
    'ß' => ('s', Some('s')),
    'æ' => ('a', Some('e')),
    'œ' => ('o', Some('e')),
    'þ' => ('t', Some('h')),
    'ı' => ('i', None),
    'ø' => ('o', None),
    'ł' => ('l', None),
    'đ' | 'ð' => ('d', None),
    'ħ' => ('h', None),
    _ => (c, None),
  }
}
