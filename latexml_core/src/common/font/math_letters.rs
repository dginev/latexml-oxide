//! The letters of a symbol font in a formula: Perl's `FontDecode` keeps a capital of OMS or AMSb as the letter and merges
//! the caligraphic or blackboard font (Package.pm:2883-2891), so the bold of `{\boldmath${\cal E}$}` has an alphabet.
use std::rc::Rc;

use super::{Font, Fontmap, decoding_map};
use crate::{
  common::{arena::SymStr, store::Stored},
  state::with_value_sym,
};

/// [`decoding_map`]'s answer.
pub(super) struct DecodingMap {
  pub(super) map:       Option<Fontmap>,
  /// The key of its multichar table.
  pub(super) multichar: SymStr,
  /// The keys of the fonts its capitals, small letters and digits take in math.
  pub(super) mathstyle: [SymStr; 3],
}

impl DecodingMap {
  /// The font the letter or digit at `code` takes in math, where the map draws an alphabet: caligraphic for a capital of
  /// OMS, blackboard for one of AMSb (Perl Package.pm:2883-2891).
  fn letter_style(&self, code: u8) -> Option<Rc<Font>> {
    let category = match code {
      b'A'..=b'Z' => 0,
      b'a'..=b'z' => 1,
      b'0'..=b'9' => 2,
      _ => return None,
    };
    with_value_sym(self.mathstyle[category], |style| match style {
      Some(Stored::Font(style)) => Some(Rc::clone(style)),
      _ => None,
    })
  }
}

/// The font the letter at `code` of `encoding` takes in math: caligraphic for a capital of OMS.
pub fn math_letter_style(code: u8, encoding: &str, font: Option<&Font>) -> Option<Rc<Font>> {
  decoding_map(encoding, font).letter_style(code)
}

/// `decode_in_font` for a character of a formula, with the font its letter takes there.
pub fn decode_math_slot(code: u8, encoding: &str, font: &Font) -> (Option<char>, Option<Rc<Font>>) {
  if encoding.is_empty() {
    return (None, None);
  }
  let layout = decoding_map(encoding, Some(font));
  let glyph = layout
    .map
    .as_ref()
    .and_then(|map| map.get(usize::from(code)).copied().flatten());
  (glyph, layout.letter_style(code))
}
