//! Reading a `key=value` list as tokens.

use crate::prelude::*;

/// `tokens` cut at the `separator`s outside braces, into at most `most` pieces.
pub(crate) fn split_outside_braces<'a>(
  tokens: &'a [Token],
  separator: &str,
  most: usize,
) -> Vec<&'a [Token]> {
  let separator = T_OTHER!(separator);
  let (mut pieces, mut start, mut depth) = (Vec::new(), 0, 0i32);
  for (i, token) in tokens.iter().enumerate() {
    match token.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth -= 1,
      _ if depth == 0 && *token == separator && pieces.len() + 1 < most => {
        pieces.push(&tokens[start..i]);
        start = i + 1;
      },
      _ => {},
    }
  }
  pieces.push(&tokens[start..]);
  pieces
}
