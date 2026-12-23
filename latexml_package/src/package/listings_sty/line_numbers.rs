//! The lines a listing shows, selected by `\lst@lineno` (the source's line: `firstline`, `lastline`, `linerange`), and
//! the numbers they print, `\c@lstnumber` (`firstnumber`, stepped by each printed line). Perl keeps one count for both
//! (listings.sty.ltxml:1255-1330; KNOWN_PERL_ERRORS #1542). Repros `listings-algorithms/listings_{line,first}*` (2307.14799).
use super::{invoke, lst_get_boolean, lst_get_literal, lst_get_number};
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

/// The number the listings of this `name` go on with, when `firstnumber=auto` and one came before.
fn continued_number() -> Option<i64> {
  let name = lst_get_literal("name");
  if name.is_empty() {
    None
  } else {
    next_number(&s!("_{name}"))
  }
}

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
  /// `consecutivenumbers` (listings.sty:1549-1552): false, the first line after a skipped one prints its source line.
  consecutive:     bool,
  /// The skipped lines reached the end of the source: the line being read is none.
  ended:           bool,
}

impl Lines {
  pub(super) fn new() -> Self {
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
    Lines {
      line:        Line { source: 1, number: first },
      intervals:   lst_line_intervals(),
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
    let renumbered = skipped && !self.ended && !self.consecutive;
    if renumbered {
      // (`stepnumber` counts the lines printed)
      if !lst_get_boolean("lx@pygments") {
        let printed = state_int(PRINTED_NUMBER).unwrap_or(1) + self.line.source - self.line.number;
        assign_value(PRINTED_NUMBER, Stored::Int(printed), None);
      }
      self.line.number = self.line.source;
    }
    renumbered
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
    let name = lst_get_literal("name");
    let named = (!name.is_empty()).then(|| s!("_{name}"));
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

/// The line intervals a listing shows (listings.sty:1412-1460, `\lst@GLI@`; Perl listings.sty.ltxml:1270-1272):
/// each `linerange` item `a-b`, `a-` (to the end), `-b` (from the first line) or `N` (that line); without one,
/// `firstline`-`lastline`. `\lstinputlisting[linerange=...]` showed the whole file (2601.09829, html_feedback #6950).
/// A marker item (`rangeprefix`, non-numeric) selects lines by their text, which is not modelled: the listing shows
/// whole, as before. Not modelled either: listings walks the intervals in order and only skips forward
/// (listings.sty:1564-1572), so `{5-6,2-3}` shows 5-7 where this shows the union; the `[interrange]` text between
/// intervals is not printed; and listings' PreSet hook (:1403-1408) clears `linerange` for each listing, so a global
/// `\lstset{linerange=...}` does not carry over as it does here.
pub(super) fn lst_line_intervals() -> Vec<(i64, i64)> {
  const LAST: i64 = 9_999_999;
  let range = lst_get_literal("linerange");
  // `\lstKV@OptArg[]{#1}`: an optional `[interrange]` comes first.
  let range = match range.trim().strip_prefix('[') {
    Some(rest) => rest.split_once(']').map_or("", |(_, items)| items),
    None => range.trim(),
  };
  let number = |text: &str| text.trim().parse::<i64>().ok();
  let mut lines = Vec::new();
  for item in range
    .split(',')
    .map(str::trim)
    .filter(|item| !item.is_empty())
  {
    let interval = match item.split_once('-') {
      None => number(item).map(|n| (n, n)),
      Some((first, last)) => {
        let first = if first.trim().is_empty() {
          Some(1)
        } else {
          number(first)
        };
        let last = if last.trim().is_empty() {
          Some(LAST)
        } else {
          number(last)
        };
        first.zip(last)
      },
    };
    match interval {
      Some(interval) => lines.push(interval),
      None => return vec![(1, LAST)],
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

/// The tags opening the line numbered `number` (`\@lst@startline`'s argument): none without `numbers`, else
/// `lst_do_number`'s; `is_empty`: the line is blank.
pub fn lst_line_number_tokens(number: i64, is_empty: bool) -> Vec<Token> {
  let stepnumber = lst_get_number("stepnumber");
  if stepnumber == 0 || lst_get_literal("numbers") == "none" {
    Vec::new()
  } else {
    lst_do_number(number, is_empty).unlist()
  }
}

/// Perl: lstDoNumber — generate line number tokens: every `stepnumber`th line's ([`PRINTED_NUMBER`]). A negative
/// `stepnumber`, which counts down, is not modelled.
fn lst_do_number(number: i64, is_empty: bool) -> Tokens {
  let stepnumber = lst_get_number("stepnumber");
  let needs_number = lookup_value("LISTINGS_NEEDS_NUMBER")
    .map(|v| v.eq_text("true") || v.eq_text("1"))
    .unwrap_or(false);

  let number_blank = lst_get_boolean("numberblanklines");
  let numbered = (number - state_int(PRINTED_NUMBER).unwrap_or(1)) % stepnumber.max(1) == 0;
  if (needs_number || numbered) && (number_blank || !is_empty) {
    assign_value("LISTINGS_NEEDS_NUMBER", Stored::Bool(false), None);
    Tokens::new(invoke(T_CS!("\\lx@make@tags"), vec![Tokens!(T_OTHER!(
      "lstnumber"
    ))]))
  } else {
    Tokens::new(invoke(T_CS!("\\@lst@linenumber"), vec![Tokens!()]))
  }
}
