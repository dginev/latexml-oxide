//! `linerange` by name (listings.sty:1433-1548): a range runs from the marker `rangebeginprefix` name `rangebeginsuffix` to
//! the one the `rangeend…` keys make, looked for as characters, before the code is read. Perl prints the whole file. Repros
//! `listings-algorithms/*line*range*named*`, `attack_linerange_*` (2203.00145, 1811.00890, 1910.11924, 2001.02659).
use super::{
  gobble::cut,
  line_numbers::{LAST, continued_number},
  lst_first_number, lst_get_boolean, lst_get_literal, lst_get_tokens,
};
use crate::prelude::*;

/// `rangeprefix` and `rangesuffix` set the begin marker's and the end marker's (listings.sty:1419-1422).
pub(super) fn set_both(part: &str, value: &ArgWrap) {
  let value = value.clone().owned_tokens().unwrap_or_default();
  for side in ["begin", "end"] {
    assign_value(
      &s!("LST@range{side}{part}"),
      Stored::Tokens(value.clone()),
      None,
    );
  }
}

/// The line ranges of a listing that names one.
#[derive(Default)]
pub(super) struct NamedRanges {
  pub(super) intervals:   Vec<(i64, i64)>,
  pub(super) starts:      Vec<RangeStart>,
  /// The last range ends with the line before its end marker's.
  pub(super) marker_line: bool,
}

/// The first line of a named range.
pub(super) struct RangeStart {
  pub(super) line:      i64,
  pub(super) number:    FirstNumber,
  /// It starts at its marker (`includerangemarker`).
  pub(super) at_marker: bool,
}

/// The number a named range starts with (`\lst@InitLstNumber`, listings.sty:1500-1510, run at its marker).
#[derive(Clone, Copy)]
pub(super) enum FirstNumber {
  Is(i64),
  /// So many below the next one: `firstnumber=last` is the counter itself, lowered twice.
  Below(i64),
}

/// An item of `linerange`.
pub(super) enum Item {
  Lines(i64, i64),
  /// The names of its two markers; no second one (`name-`), the range runs to the end.
  Named(String, Option<String>),
}

/// The items of `linerange` (`\lst@GLI@`): `a-b`, `a-` (to the end), `-b` (from the first line), `N` (that line); a name where
/// the first is no digit (`\lst@IfNumber`), `name` being `name-name`.
pub(super) fn items() -> Vec<Item> {
  // (`lst_get_literal` cuts the first and last brace of `{a}-{b}`)
  let range = lst_get_tokens("linerange").to_string();
  let range = split_as_arguments(&range, '\0')[0];
  // `\lstKV@OptArg[]{#1}`: an optional `[interrange]` comes first.
  let range = match range.strip_prefix('[') {
    Some(rest) => rest.split_once(']').map_or("", |(_, items)| items),
    None => range,
  };
  let number = |text: &str, unset: i64| {
    let digits = text.trim_start_matches(|c: char| !c.is_ascii_digit());
    let digits = digits.split(|c: char| !c.is_ascii_digit()).next();
    digits
      .and_then(|digits| digits.parse().ok())
      .unwrap_or(unset)
  };
  (split_as_arguments(range, ',').into_iter())
    .filter(|item| !item.is_empty())
    .map(|item| {
      let parts = split_as_arguments(item, '-');
      let (first, last) = (parts[0], parts.get(1).copied());
      if first.chars().next().is_none_or(|c| c.is_ascii_digit()) {
        let first = number(first, 1);
        Item::Lines(first, last.map_or(first, |last| number(last, LAST)))
      } else {
        let end = Some(last.unwrap_or(first)).filter(|name| !name.is_empty());
        Item::Named(characters(first), end.map(characters))
      }
    })
    .collect()
}

/// `text` cut at each `separator`, as TeX reads delimited arguments: one in braces is no separator, and braces around a
/// whole part go (2203.00145's `linerange={#1}-END`).
fn split_as_arguments(text: &str, separator: char) -> Vec<&str> {
  let (mut parts, mut start, mut depth, mut quoted) = (Vec::new(), 0, 0usize, false);
  // Where the group that opens the part ends.
  let mut group_end = None;
  let ends = text.char_indices().chain([(text.len(), separator)]);
  for (at, c) in ends {
    if std::mem::take(&mut quoted) {
      continue;
    }
    match c {
      '\\' => quoted = true,
      '{' => depth += 1,
      '}' => {
        depth = depth.saturating_sub(1);
        if depth == 0 && group_end.is_none() {
          group_end = Some(at);
        }
      },
      _ if c == separator && (depth == 0 || at == text.len()) => {
        let part = text[start..at].trim();
        let whole = group_end
          .take()
          .is_some_and(|end| text[end + 1..at].trim().is_empty());
        let inner = part
          .strip_prefix('{')
          .and_then(|part| part.strip_suffix('}'));
        parts.push(inner.filter(|_| whole).unwrap_or(part));
        start = at + c.len_utf8();
      },
      _ => {},
    }
  }
  parts
}

/// The characters a value stands for: `\ ` and `\{` are what they quote.
fn characters(value: &str) -> String {
  let mut out = String::new();
  let mut chars = value.chars().peekable();
  while let Some(c) = chars.next() {
    if c == '\\' && chars.peek().is_some_and(|next| !next.is_ascii_alphabetic()) {
      out.extend(chars.next());
    } else {
      out.push(c);
    }
  }
  out
}

/// The ranges of a listing that names one, else `None`; what the markers leave out of their lines is cut from `text`, the
/// markers too without `includerangemarker`. Only forward: a name not found ahead shows nothing, nor any range after it.
/// The end marker is looked for in what `gobble` leaves of a line ([`super::gobble`]).
pub(super) fn named_ranges(text: &mut String, gobble: i64) -> Option<NamedRanges> {
  let items = items();
  if !items.iter().any(|item| matches!(item, Item::Named(..))) {
    return None;
  }
  let marker = |side: &str, name: &str| {
    let key = |part: &str| characters(&lst_get_literal(&s!("range{side}{part}")));
    s!("{}{name}{}", key("prefix"), key("suffix"))
  };
  let shown = lst_get_boolean("includerangemarker");
  let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
  // The first line at or after `from` that holds `marker`, and where, past its `gobble`d start.
  let find = |lines: &[String], from: usize, marker: &str, gobble: i64| {
    (lines.iter().enumerate().skip(from)).find_map(|(at, line)| {
      let start = cut(line, gobble).0;
      Some((at, start + line[start..].find(marker)?))
    })
  };
  let mut ranges = NamedRanges::default();
  let mut next = 0usize;
  for item in items {
    let (name, end) = match item {
      Item::Lines(first, last) => {
        ranges.intervals.push((first, last));
        ranges.marker_line = false;
        next = next.max(usize::try_from(last).unwrap_or(0));
        continue;
      },
      Item::Named(name, end) => (name, end),
    };
    let begin = marker("begin", &name);
    let Some((line, column)) = find(&lines, next, &begin, 0) else {
      break;
    };
    let first = if shown { line } else { line + 1 };
    // Without its marker the first line is no place for the end marker (`\lst@OnceAtEOL` defines it; pdflatex).
    let from = first + 1;
    let end = end.map(|name| marker("end", &name));
    let mut found = None;
    if shown {
      lines[line].drain(..column);
      if let Some(end) = &end {
        found = (lines[line][begin.len()..].find(end)).map(|at| (line, begin.len() + at));
      }
    }
    if let Some(end) = &end {
      found = found.or_else(|| find(&lines, from, end, gobble));
    }
    ranges.marker_line = false;
    let last = found.map_or(LAST, |(line, column)| {
      let length = end.as_ref().map_or(0, String::len);
      lines[line].truncate(if shown { column + length } else { column });
      let rest = &lines[line][cut(&lines[line], gobble).0..];
      ranges.marker_line = !shown && rest.trim().is_empty();
      // (the line of the end marker, from 1, or the one before it when nothing of it is left)
      (line + usize::from(!ranges.marker_line)) as i64
    });
    let first = first as i64 + 1;
    if first <= last {
      ranges.intervals.push((first, last));
      let number = match lst_get_literal("firstnumber").trim() {
        "last" => FirstNumber::Below(if shown { 2 } else { 1 }),
        // The source's, where nothing gives it (`\lst@firstnumber` is `\lst@lineno`).
        "auto" if continued_number().is_none() => FirstNumber::Is(first),
        // (each range starts again at `firstnumber`, one later where the marker is not shown)
        _ => FirstNumber::Is(lst_first_number() + i64::from(!shown)),
      };
      ranges.starts.push(RangeStart {
        line: first,
        number,
        at_marker: shown,
      });
    }
    match found {
      Some((line, _)) => next = line + 1,
      None => break,
    }
  }
  *text = lines.join("\n");
  Some(ranges)
}
