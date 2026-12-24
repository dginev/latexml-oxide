//! The lines a listing shows, selected by `\lst@lineno` (the source's line: `firstline`, `lastline`, `linerange`), and
//! the numbers they print, `\c@lstnumber` (`firstnumber`, stepped by each printed line). Perl keeps one count for both
//! (listings.sty.ltxml:1255-1330; KNOWN_PERL_ERRORS #1542). Repros `listings-algorithms/listings_{line,first}*` (2307.14799).
use super::{
  invoke, lst_get_boolean, lst_get_literal, lst_get_number, lst_get_tokens,
  named_ranges::{FirstNumber, Item, NamedRanges, RangeStart, items},
};
use crate::prelude::*;

/// The number a listing with `firstnumber=last` starts with: the number after the last line's (`\c@lstnumber` as the
/// last listing's `\lst@ExitVars` left it); with a name appended, the same for that `name` (`\lst@SaveFirstNumber`,
/// lstmisc.sty:1216-1219).
const NEXT_NUMBER: &str = "LISTINGS_NEXT_NUMBER";

/// `\lst@lineno` as the last listing left it, 0 before any: the first `stepnumber`th line of a listing without
/// `firstnumber` or `name` is counted from it ([`Lines::new`]).
const LAST_LINE: &str = "LISTINGS_LAST_LINE";

/// A number `stepnumber` prints, the others being its multiples away ([`Lines::new`]); 1 where unset (minted).
const PRINTED_NUMBER: &str = "LISTINGS_PRINTED_NUMBER";

/// Set, in its group, by `\lstinputlisting`: the text's last line end closes its last line ([`source_lines`]).
pub(super) const SOURCE_IS_FILE: &str = "LISTINGS_SOURCE_IS_FILE";

/// The last line of a range without one (listings.sty:1406).
pub(super) const LAST: i64 = 9_999_999;

/// The lines of a listing's `text`: an environment's comes without its last line end, a file's whole.
pub(super) fn source_lines(text: &str) -> i64 {
  let text = if lookup_bool(SOURCE_IS_FILE) {
    text.strip_suffix('\n').unwrap_or(text)
  } else {
    text
  };
  text.split('\n').count() as i64
}

fn state_int(key: &str) -> Option<i64> {
  match lookup_value(key) {
    Some(Stored::Int(number)) => Some(number),
    _ => None,
  }
}

fn next_number(name: &str) -> Option<i64> { state_int(&s!("{NEXT_NUMBER}{name}")) }

/// The `name` an environment's listings are numbered on under (listings.sty:2281-2287 `\lst@SetFirstNumber`,
/// `\lst@SaveFirstNumber`): `\lstinputlisting` runs neither.
fn numbered_name() -> Option<String> {
  Some(lst_get_literal("name")).filter(|name| !name.is_empty() && !lookup_bool(SOURCE_IS_FILE))
}

/// The number the listings of this `name` go on with, when `firstnumber=auto` and one came before.
pub(super) fn continued_number() -> Option<i64> { next_number(&s!("_{}", numbered_name()?)) }

/// Where a listing's reader is ([module docs](self)).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Line {
  /// Its line of the source, from 1.
  source:            i64,
  /// The number it prints.
  pub(super) number: i64,
}

/// The lines a listing shows, and the one being read.
pub(super) struct Lines {
  pub(super) line: Line,
  intervals:       Vec<(i64, i64)>,
  /// The first line of each named range.
  starts:          Vec<RangeStart>,
  /// The last range ends before its end marker's line, which is counted ([`Lines::save_next_number`]).
  marker_line:     bool,
  /// `consecutivenumbers` (listings.sty:1549-1552): false, the first line after a skipped one prints its source line.
  consecutive:     bool,
  /// The skipped lines reached the end of the source: the line being read is none.
  ended:           bool,
}

impl Lines {
  /// `named`: the ranges of a `linerange` that names one.
  pub(super) fn new(named: Option<NamedRanges>) -> Self {
    // minted's listings (`lx@pygments`) are fancyvrb's, which numbers by the source line unless told otherwise.
    let minted = lst_get_boolean("lx@pygments");
    let auto = lst_get_literal("firstnumber") == "auto";
    let first = lst_first_number();
    let step = lst_get_number("stepnumber").max(1);
    // lstmisc.sty:1245-1255 `\lst@skipnumbers`: `\lst@firstnumber`, which is `\lst@lineno` where nothing gives it
    // (:1203-1206), read before the listing sets that to 1.
    let printed = if minted {
      1
    } else if auto && continued_number().is_none() {
      first + (-state_int(LAST_LINE).unwrap_or(0)).rem_euclid(step)
    } else {
      first + (-first).rem_euclid(step)
    };
    assign_value(PRINTED_NUMBER, Stored::Int(printed), None);
    let named = named.unwrap_or_else(|| NamedRanges {
      intervals: lst_line_intervals(),
      ..NamedRanges::default()
    });
    Lines {
      line:        Line { source: 1, number: first },
      intervals:   named.intervals,
      starts:      named.starts,
      marker_line: named.marker_line,
      consecutive: lst_get_boolean("consecutivenumbers") && !(minted && auto),
      ended:       false,
    }
  }

  /// Perl's `linetest`: whether `source` is in an interval shown.
  fn shows(&self, source: i64) -> bool {
    self
      .intervals
      .iter()
      .any(|&(first, last)| first <= source && source <= last)
  }

  /// The next line, printed or merged into this one by the caller.
  pub(super) fn step(&mut self) {
    self.line.source += 1;
    self.line.number += 1;
  }

  /// An escape read `text`: the lines it ends (after a `%`, or in a long one) are the source's, but take no number (1712.05406).
  pub(super) fn escape(&mut self, text: &str) {
    self.line.source += text.matches('\n').count() as i64;
  }

  /// Drops the lines of `listing` before the next one shown; whether that changed the number to print.
  pub(super) fn skip_hidden(&mut self, listing: &mut String) -> bool {
    let from = self.line.source;
    while !listing.is_empty() && !self.shows(self.line.source) {
      let end = listing.find('\n').map_or(listing.len(), |at| at + 1);
      listing.drain(..end);
      self.line.source += 1;
    }
    let skipped = self.line.source > from;
    self.ended = skipped && listing.is_empty();
    let source = self.line.source;
    let named = (self.starts.iter()).find(|start| start.line == source && !listing.is_empty());
    let number = match named.map(|start| start.number) {
      Some(FirstNumber::Is(number)) => number,
      Some(FirstNumber::Below(lines)) => self.line.number - lines,
      None if skipped && !self.ended && !self.consecutive => source,
      None => return false,
    };
    // (`stepnumber` counts the lines printed)
    if !lst_get_boolean("lx@pygments") {
      let printed = state_int(PRINTED_NUMBER).unwrap_or(1) + number - self.line.number;
      assign_value(PRINTED_NUMBER, Stored::Int(printed), None);
    }
    self.line.number = number;
    true
  }

  /// Whether the line being read starts at its range's marker: the marker's line is read already, so not gobbled.
  pub(super) fn at_marker(&self) -> bool {
    (self.starts.iter()).any(|start| start.line == self.line.source && start.at_marker)
  }

  /// Keeps the number the next listing goes on with, once the listing is read: `total` lines, the blank ones at its
  /// end, which are not printed, counted (pdflatex: "1 L1, 2 L2" and three blank lines go on at 6).
  pub(super) fn save_next_number(&self, inline: bool, total: i64) {
    let Line { source, number } = self.line;
    let next = if inline || self.ended || source > total {
      number
    } else {
      number
        + 1
        + (source + 1..=total)
          .filter(|&line| self.shows(line))
          .count() as i64
    };
    let next = next + i64::from(self.marker_line);
    let last_line = if inline {
      1
    } else {
      self
        .intervals
        .last()
        .map_or(total, |&(_, last)| last.min(total))
        + 1
    };
    assign_value(LAST_LINE, Stored::Int(last_line), Some(Scope::Global));
    let named = numbered_name().map(|name| s!("_{name}"));
    for key in std::iter::once(String::new()).chain(named) {
      assign_value(
        &s!("{NEXT_NUMBER}{key}"),
        Stored::Int(next),
        Some(Scope::Global),
      );
    }
  }
}

/// The number of a listing's first line (listings.sty:1516 `\lst@firstnumber`): `firstnumber`, `last` the one after
/// the previous listing's, `auto` the one after the previous of the same `name`, else 1.
pub fn lst_first_number() -> i64 {
  let firstnumber = lst_get_literal("firstnumber");
  match firstnumber.as_str() {
    "last" => next_number("").unwrap_or(1),
    "auto" => continued_number().unwrap_or(1),
    _ => firstnumber.trim().parse().unwrap_or(1),
  }
}

/// The line intervals a listing shows: `linerange`'s ([`items`]; 2601.09829, html_feedback #6950), or `firstline`-`lastline`.
/// A named one needs the text (`named_ranges`): all lines count as shown. Not modelled: listings only skips forward
/// (listings.sty:1564-1572), so `{5-6,2-3}` shows 5-7 where this shows the union; nor is `[interrange]`'s text printed.
pub(super) fn lst_line_intervals() -> Vec<(i64, i64)> {
  let mut lines = Vec::new();
  for item in items() {
    match item {
      Item::Lines(first, last) => lines.push((first, last)),
      Item::Named(..) => return vec![(1, LAST)],
    }
  }
  if lines.is_empty() {
    lines.push((lst_get_number("firstline"), lst_get_number("lastline")));
  }
  lines
}

/// Whether the listing shows each of its first `lines` source lines (`firstline`, `lastline`, `linerange`).
pub fn lst_shows_lines(lines: i64) -> bool {
  let intervals = lst_line_intervals();
  (1..=lines).all(|line| {
    intervals
      .iter()
      .any(|&(first, last)| first <= line && line <= last)
  })
}

/// What listings' `\lst@PlaceNumber` sets on the line numbered `number` (`\@lst@startline`'s argument): its tags, none
/// without `numbers`, and lstlinebgrd's colour; `is_empty`: the line is blank.
pub fn lst_line_number_tokens(number: i64, is_empty: bool) -> Vec<Token> {
  if lst_get_number("stepnumber") == 0 {
    return Vec::new();
  }
  let placed = lst_places_number(number, is_empty);
  let mut tokens = if lst_get_literal("numbers") == "none" {
    Vec::new()
  } else if placed {
    invoke(T_CS!("\\lx@make@tags"), vec![Tokens!(T_OTHER!(
      "lstnumber"
    ))])
  } else {
    invoke(T_CS!("\\@lst@linenumber"), vec![Tokens!()])
  };
  if placed && !lst_get_tokens("linebackgroundcolor").is_empty() {
    tokens.push(T_CS!("\\lst@linebgrd"));
  }
  tokens
}

/// Whether the line's number is placed (Perl lstDoNumber; lstmisc.sty:1257-1272): every `stepnumber`th line's
/// ([`PRINTED_NUMBER`]). A negative `stepnumber`, which counts down, is not modelled.
fn lst_places_number(number: i64, is_empty: bool) -> bool {
  let stepnumber = lst_get_number("stepnumber");
  let needs_number = lookup_value("LISTINGS_NEEDS_NUMBER")
    .map(|v| v.eq_text("true") || v.eq_text("1"))
    .unwrap_or(false);

  let number_blank = lst_get_boolean("numberblanklines");
  let numbered = (number - state_int(PRINTED_NUMBER).unwrap_or(1)) % stepnumber.max(1) == 0;
  let placed = (needs_number || numbered) && (number_blank || !is_empty);
  if placed {
    assign_value("LISTINGS_NEEDS_NUMBER", Stored::Bool(false), None);
  }
  placed
}
