//! The heading of an acknowledgement block (`ltx:acknowledgements`, its `name`): the word the class prints. A class sets
//! it with a macro of its own (`\acksname`, `\ackname`), which papers and languages renew, or as a literal, which
//! differs between the copies papers ship.
use crate::{
  prelude::*,
  shipped_class::{class_code_argument, shipped_class_text},
};

/// The properties of a block headed by `word`, digested where the block opens, as the class does: a paper renews the
/// class's macro (1304.5202, 1309.2768).
pub fn headed_by(word: impl Into<Tokens>) -> Result<SymHashMap<Stored>> {
  let word = word.into();
  Ok(match word.unlist_ref().as_slice() {
    // (a name that is undefined, or reads an argument, prints nothing)
    [name] if name.get_catcode() == Catcode::CS => match digest_in_group_if(*name)? {
      Some(printed) => heading(&printed),
      None => stored_map!(),
    },
    _ => {
      let mut group = vec![T_BEGIN!()];
      group.extend(word.unlist());
      group.push(T_END!());
      heading(&digest(Tokens::new(group))?)
    },
  })
}

/// [`headed_by`] the block's first argument (imsart's `\begin{acks}[Acknowledgments]`), digested already.
pub fn headed_by_argument(args: &[Option<Digested>]) -> Result<SymHashMap<Stored>> {
  Ok(
    args
      .first()
      .and_then(Option::as_ref)
      .map_or_else(SymHashMap::default, heading),
  )
}

/// The text `word` prints, no skip (2602.02667), [`unpunctuated`]. A word that prints nothing gives no `name`.
fn heading(word: &Digested) -> SymHashMap<Stored> {
  let mut printed = String::new();
  ink_text(word, &mut printed);
  match unpunctuated(&printed) {
    "" => stored_map!(),
    name => stored_map!("name" => name.to_string()),
  }
}

/// A heading without the "." or ":" the class ends it with: the stylesheet sets one.
fn unpunctuated(word: &str) -> &str { word.trim().trim_end_matches(['.', ':']).trim_end() }

/// The word in `copy`, the text of the class file a paper ships: the argument the calls of `path` lead to, each looked
/// for in the one before it (`\newenvironment{ack}`, then `\section*`); `constant`, the word of the class as TeX Live
/// or the publisher has it, without a copy or where the copy has no such call.
pub fn word_in_copy(copy: Option<String>, path: &[&str], constant: &'static str) -> Tokens {
  let word = copy.and_then(|text| {
    path
      .iter()
      .try_fold(text, |code, call| class_code_argument(&code, call))
  });
  mouth::tokenize_internal(word.map_or_else(
    || constant.into(),
    |word| TeXString::assembled(unpunctuated(&word).to_string()),
  ))
}

/// [`word_in_copy`] of the paper's copy of the class `binding`.
pub fn word_of_class(binding: &str, path: &[&str], constant: &'static str) -> Result<Tokens> {
  Ok(word_in_copy(shipped_class_text(binding)?, path, constant))
}
