//! `gobble=n` and lstautogobble's `autogobble`: the characters each line shown loses at its start, the first line too, a tab
//! counting `tabsize` wherever it stands (`\lst@BOLGobble`, listings.sty:1855-1885). Perl gobbles
//! no first line and counts a tab as one (KNOWN_PERL_ERRORS 1577). Repros `listings-algorithms/*gobble_*`.
use super::{line_numbers::SOURCE_IS_FILE, lst_get_boolean, lst_get_number, lst_get_tokens};
use crate::prelude::*;

/// The width of a character: Pygments, minted's, counts a tab as one.
fn width(c: char) -> i64 {
  if c == '\t' && !lst_get_boolean("lx@pygments") {
    lst_get_number("tabsize")
  } else {
    1
  }
}

/// The value of a key, a macro's or a counter's where the listing starts, not where its style is defined (1409.4725).
fn number_now(key: &str) -> i64 {
  let value = lst_get_tokens(key);
  if value.is_empty() {
    return 0;
  }
  value.to_string().trim().parse().unwrap_or_else(|_| {
    do_expand(Tokens!(
      T_CS!("\\the"),
      T_CS!("\\numexpr"),
      value,
      T_CS!("\\relax")
    ))
    .ok()
    .and_then(|number| number.to_string().parse().ok())
    .unwrap_or(0)
  })
}

/// The columns this listing's lines lose; none where it is read from a file (`\lst@InputListing`, listings.sty:2119).
pub(super) fn columns(text: &str) -> i64 {
  if lookup_bool(SOURCE_IS_FILE) {
    return 0;
  }
  let gobble = number_now("gobble");
  if gobble > 0 || !lst_get_boolean("autogobble") {
    return gobble;
  }
  // lstautogobble.sty:52-94: the first line's indentation, less `ungobble`.
  let indent = text.chars().take_while(|c| matches!(c, ' ' | '\t'));
  indent.map(width).sum::<i64>() - number_now("ungobble")
}

/// The bytes `gobble` columns take from the start of `line`, up to its end, and the columns left of the tab they end in
/// (characters, not bytes: `本`, texproposal).
pub(super) fn cut(line: &str, gobble: i64) -> (usize, usize) {
  let mut left = gobble;
  for (at, c) in line.char_indices() {
    if left <= 0 || matches!(c, '\n' | '\x0C') {
      return (at, usize::try_from(-left).unwrap_or(0));
    }
    left -= width(c);
  }
  (line.len(), usize::try_from(-left).unwrap_or(0))
}

/// `text` without the start of its first line.
pub(super) fn gobble_line(text: &mut String, gobble: i64) {
  let (bytes, spaces) = cut(text, gobble);
  text.replace_range(..bytes, &" ".repeat(spaces));
}
