//! TeX to text as biber reads a `.bib` field (Biber::LaTeX::Recode), and its reduced forms for a label and a sort key.

use std::sync::LazyLock;

use regex::Regex;
use rustc_hash::FxHashMap as HashMap;
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Regular expressions of biber's own.
pub(super) struct Patterns {
  /// A group round one accented letter: decoded away with it.
  letter:             Regex,
  macros:             Regex,
  tie:                Regex,
  /// `nolabel`, `nosort` where no file declares them (Biber/Constants.pm:252, :263).
  pub(super) nolabel: Regex,
  pub(super) nosort:  [Regex; 2],
}

pub(super) static PATTERNS: LazyLock<Patterns> = LazyLock::new(|| {
  let regex = |pattern: &str| Regex::new(pattern).expect("a pattern of biber's");
  Patterns {
    letter:  regex(r"\{(\p{L}\p{M}+)\}"),
    macros:  regex(r"\\[A-Za-z]+"),
    tie:     regex(r"([^\\])~"),
    nolabel: regex(r"[\p{Pc}\p{Ps}\p{Pe}\p{Pi}\p{Pf}\p{Po}\p{S}\p{C}]+"),
    // (the crate has no look-ahead: the character looked at is put back)
    nosort:  [
      regex(r"\A\p{L}{2}\p{Pd}(?P<kept>\S)"),
      regex(r"[\x{2bf}\x{2018}]"),
    ],
  }
});

/// The combining mark of an accent command.
fn accent(name: &str) -> Option<char> {
  Some(match name {
    "\"" => '\u{308}',
    "'" => '\u{301}',
    "`" => '\u{300}',
    "^" => '\u{302}',
    "~" => '\u{303}',
    "=" => '\u{304}',
    "." => '\u{307}',
    "v" => '\u{30c}',
    "H" => '\u{30b}',
    "c" => '\u{327}',
    "u" => '\u{306}',
    "r" => '\u{30a}',
    "k" => '\u{328}',
    "d" => '\u{323}',
    "b" => '\u{331}',
    "t" => '\u{361}',
    _ => return None,
  })
}

/// The characters biber reads commands as (Biber/LaTeX/recode_data.xml, the set `base`: letters, punctuation, symbols),
/// without the braces, `~`, `$` and `^`, which stay TeX's.
static LETTERS: LazyLock<HashMap<&str, char>> = LazyLock::new(|| {
  let table = "\
    AA Å AE Æ DH Ð O Ø Thorn Þ TH Þ ss ß aa å ae æ dh ð o ø th þ DJ Đ dj đ i ı j ȷ IJ Ĳ ij ĳ L Ł l ł NG Ŋ ng ŋ \
    OE Œ oe œ hv ƕ OHORN Ơ ohorn ơ ESH Ʃ UHORN Ư uhorn ư hamza ʾ ain ʿ ayn ʿ textendash – textemdash — \
    textquoteleft ‘ textquoteright ’ quotesinglbase ‚ textquotedblleft “ textquotedblright ” quotedblbase „ dag \
    † ddag ‡ textbullet • dots … textperthousand ‰ textpertenthousand ‱ guilsinglleft ‹ guilsinglright › \
    textreferencemark ※ textinterrobang ‽ textoverline ‾ langle ⟨ rangle ⟩ textquotedbl \" textpercent % \
    textampersand & textquotesingle ' textasteriskcentered * textless < textequals = textgreater > \
    textasciigrave ` textbar | textexclamdown ¡ textcent ¢ textsterling £ pounds £ textcurrency ¤ textyen ¥ \
    textbrokenbar ¦ textsection § S § textasciidieresis ¨ textcopyright © copyright © textordfeminine ª \
    guillemotleft « textminus − textregistered ® textasciimacron ¯ textdegree ° texttwosuperior ² \
    textthreesuperior ³ textasciiacute ´ textparagraph ¶ P ¶ textcentereddot · textperiodcentered · \
    textasciicedilla ¸ textonesuperior ¹ textordmasculine º guillemotright » textonequarter ¼ textonehalf ½ \
    textthreequarters ¾ textquestiondown ¿";
  let words: Vec<&str> = table.split_whitespace().collect();
  let (pairs, _) = words.as_chunks();
  let letter = |[name, letter]: &[&'static str; 2]| Some((*name, letter.chars().next()?));
  pairs.iter().filter_map(letter).collect()
});

/// The letter or symbol of a command.
fn letter(name: &str) -> Option<char> { LETTERS.get(name).copied() }

/// The accents and letters of `tex` as characters, decomposed; every other command stays.
pub(super) fn decode(tex: &str) -> String {
  let mut text = String::with_capacity(tex.len());
  let mut rest = tex;
  while let Some(at) = rest.find('\\') {
    text.push_str(&rest[..at]);
    let after = &rest[at + 1..];
    let letters = after.bytes().take_while(u8::is_ascii_alphabetic).count();
    let end = if letters > 0 {
      letters
    } else {
      after.chars().next().map_or(0, char::len_utf8)
    };
    let (name, tail) = after.split_at(end);
    rest = if let Some(c) = letter(name) {
      text.push(c);
      tail.strip_prefix("{}").unwrap_or_else(|| tail.trim_start())
    } else if let Some((base, tail)) = accent(name).and_then(|_| accented(tail, letters > 0)) {
      let mut base = base.chars();
      text.extend(base.next());
      text.extend(accent(name));
      text.extend(base);
      tail
    } else {
      text.push('\\');
      text.push_str(name);
      tail
    };
  }
  text.push_str(rest);
  PATTERNS
    .letter
    .replace_all(&text.nfd().collect::<String>(), "$1")
    .into_owned()
}

/// The letters an accent command takes, and what comes after them; `None` where it stands before none.
fn accented(tail: &str, word: bool) -> Option<(String, &str)> {
  let start = tail.trim_start();
  let (base, rest) = if let Some(group) = start.strip_prefix('{') {
    let end = group.find('}')?;
    (decode(&group[..end]), &group[end + 1..])
  } else if let Some(command) = start.strip_prefix('\\') {
    let end = command.bytes().take_while(u8::is_ascii_alphabetic).count();
    (
      letter(&command[..end])?.to_string(),
      command[end..].trim_start(),
    )
  } else {
    if word && start.len() == tail.len() {
      return None;
    }
    let first = start.chars().next()?;
    (first.to_string(), &start[first.len_utf8()..])
  };
  let base = base.trim().replace('ı', "i").replace('ȷ', "j");
  let letters = base
    .chars()
    .all(|c| c.is_alphabetic() || is_combining_mark(c));
  letters.then_some((base, rest))
}

/// `normalise_string_label` (Biber/Utils.pm:634): without commands, marks and symbols.
pub(super) fn for_label(text: &str, nolabel: &[Regex]) -> String {
  let text = PATTERNS.macros.replace_all(text, "");
  let mut text = PATTERNS.tie.replace_all(&text, "$1 ").into_owned();
  for rule in nolabel {
    text = rule.replace_all(&text, "").into_owned();
  }
  spaced(&text)
}

/// `normalise_string_sort` (Biber/Utils.pm:658): without commands, braces and what `nosort` names.
pub(super) fn for_sorting<'a>(text: &str, nosort: impl Iterator<Item = &'a Regex>) -> String {
  let mut text = text.to_string();
  for rule in nosort {
    text = rule.replace_all(&text, "$kept").into_owned();
  }
  let text = PATTERNS.tie.replace_all(&text, "$1 ");
  let text = PATTERNS.macros.replace_all(&text, "");
  spaced(&text.replace(['{', '}'], ""))
}

fn spaced(text: &str) -> String { text.split_whitespace().collect::<Vec<_>>().join(" ") }

/// The first (or last) `width` characters, each with its marks.
pub(super) fn part(text: &str, right: bool, width: usize) -> &str {
  let starts: Vec<usize> = text
    .char_indices()
    .filter(|(at, c)| *at == 0 || !is_combining_mark(*c))
    .map(|(at, _)| at)
    .collect();
  if width >= starts.len() {
    text
  } else if right {
    &text[starts[starts.len() - width]..]
  } else {
    &text[..starts[width]]
  }
}

/// How many characters `text` has, one with its marks being one.
pub(super) fn length(text: &str) -> usize {
  text.chars().filter(|c| !is_combining_mark(*c)).count()
}

/// `text` cut at `divider`s outside its groups; `divider` gives the length of the one the rest begins with.
pub(super) fn divided(text: &str, divider: impl Fn(&str) -> Option<usize>) -> Vec<&str> {
  let (mut depth, mut start, mut at) = (0i32, 0, 0);
  let mut pieces = Vec::new();
  while let Some(c) = text[at..].chars().next() {
    depth += i32::from(c == '{') - i32::from(c == '}');
    if depth == 0
      && let Some(length) = divider(&text[at..])
    {
      pieces.push(&text[start..at]);
      at += length;
      start = at;
    } else {
      at += c.len_utf8();
    }
  }
  pieces.push(&text[start..]);
  pieces
}

/// The words of a text; a tie is none of its dividers (`A.~Laurain` is one word).
pub(super) fn words(text: &str) -> Vec<&str> {
  let mut words = divided(text, |rest| {
    let spaces = rest.len() - rest.trim_start().len();
    (spaces > 0).then_some(spaces)
  });
  words.retain(|word| !word.is_empty());
  words
}

/// `text` as a list of items with ` and ` between them, which BibTeX and biber cut alike.
pub(super) fn and_list(text: &str) -> Vec<&str> {
  let items = crate::bibtex::bst::items(text.as_bytes());
  items.map(|item| text[item].trim()).collect()
}
