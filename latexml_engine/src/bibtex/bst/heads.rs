//! The entries' heads in what a style wrote, as TeX to digest: the `.bbl` with every entry's text left out.

use std::ops::Range;

use latexml_core::mouth::decode_input_bytes;
use rustc_hash::{FxHashMap as HashMap, FxHashSet as HashSet};

use super::{
  Listing,
  database::Database,
  limits::{Budget, Limit},
  run::Output,
  string::{BstStr, KEY},
};
use crate::biber::calls::{argument_end, without_comments};

pub(super) fn listing(
  output: &Output,
  sources: &[Vec<u8>],
  budget: &mut Budget,
) -> Result<Option<Listing>, Limit> {
  let latin1 = sources.iter().any(|s| std::str::from_utf8(s).is_err());
  let text = to_tex(&output.text, &output.database, latin1);
  let heads: Vec<Head> = find_heads(&text, budget)?;
  let (Some(first), Some(last)) = (heads.first(), heads.last()) else {
    return Ok(None);
  };
  // (each is typeset, so a style that writes more than one an entry is stopped)
  if heads.len() > output.database.entries.len() {
    return Err(Limit::Entries);
  }
  let prelude = &text[..first.whole.start];
  let mut tex = prelude.to_string();
  let mut keys: Vec<String> = Vec::new();
  for head in &heads {
    let labels = without_comments(&text[head.whole.start..head.key.start]);
    tex.push_str(&crate::bibtex::escape_bib_data_specials(&labels));
    // (apacite.bst breaks the line inside the key's braces)
    let key = without_comments(&text[head.key.start + 1..head.key.end - 1]);
    let key = key.trim();
    keys.push(key.replace(r"\%", "%"));
    tex.push('{');
    tex.push_str(key);
    tex.push_str("}\n\n");
    budget.limits.check_heads(tex.len())?;
  }
  // the list ends as the style ends it (achemso's `mcitethebibliography`)
  let rest = &text[last.whole.end..];
  let ends: HashMap<&str, usize> = environments(rest, r"\end{").collect();
  if let Some(at) = environments(prelude, r"\begin{").find_map(|(name, _)| ends.get(name)) {
    tex.push_str(&rest[*at..]);
  }
  budget.limits.check_heads(tex.len())?;
  let listed: HashSet<String> = keys.iter().map(|key| key.to_ascii_lowercase()).collect();
  let silent = output
    .database
    .entries
    .iter()
    .map(|e| String::from_utf8_lossy(e.key.bytes()).into_owned())
    .filter(|key| !listed.contains(&key.to_ascii_lowercase()))
    .collect();
  Ok(Some(Listing {
    tex,
    keys,
    silent,
    titles: Vec::new(),
    keyed: Vec::new(),
  }))
}

/// The works whose text starts with their field `field`, `key`: a style heads a work without an author so (plainnat.bst:702,
/// apalike.bst:485), or sorts by it alone (plain.bst). The text follows the head's whole `cite$`, which a style may
/// write again there (apacite's `\APACinsertmetastar{..}`); the first letters of the field (agsm.bst) are no print of it.
pub(super) fn keyed(output: &Output, field: u32) -> Vec<String> {
  let (spans, entries) = (output.text.spans(), &output.database.entries);
  let mut headed = vec![false; entries.len()];
  let mut keyed = Vec::new();
  for (i, span) in spans.iter().enumerate() {
    let at = span.tag.entry as usize;
    let (Some(entry), Some(seen)) = (entries.get(at), headed.get_mut(at)) else {
      continue;
    };
    if span.tag.field != KEY || ((span.end - span.start) as usize) < entry.key.len() || *seen {
      continue;
    }
    *seen = true;
    let printed: u32 = spans[i + 1..]
      .iter()
      .skip_while(|next| next.tag == span.tag)
      .take_while(|next| next.tag.entry == span.tag.entry && next.tag.field == field)
      .map(|next| next.end - next.start)
      .sum();
    let entered = entry.fields.get(field as usize).and_then(Option::as_ref);
    if entered.is_some_and(|value| !value.is_empty() && printed as usize >= value.len()) {
      keyed.push(decode_input_bytes(entry.key.bytes()));
    }
  }
  keyed
}

/// The names `opening` (`\begin{`, `\end{`) stands before in `text`, and where it stands.
fn environments<'t>(text: &'t str, opening: &'t str) -> impl Iterator<Item = (&'t str, usize)> {
  text.match_indices(opening).filter_map(|(at, _)| {
    let name = &text[at + opening.len()..];
    let end = name.find(['{', '}'])?;
    name[end..].starts_with('}').then(|| (&name[..end], at))
  })
}

/// The bytes a style wrote as characters. A field's `%` is a character, one of the style's own a comment
/// (ACM-Reference-Format ends its lines so). A character a style cut in half (`#3 text.prefix$` of a UTF-8 name) is
/// whole where its first byte stands (OXIDIZED_DESIGN_DIVERGENCES #1578); `latin1`: a `.bib` holds one byte a letter.
fn to_tex(text: &BstStr, database: &Database, latin1: bool) -> String {
  let bytes = text.bytes();
  let mut out = String::with_capacity(bytes.len());
  let mut escaped = false;
  let mut i = 0;
  while i < bytes.len() {
    let b = bytes[i];
    if b.is_ascii() {
      if b == b'%' && !escaped && text.span_at(i).is_some() {
        out.push('\\');
      }
      out.push(char::from(b));
      escaped = b == b'\\' && !escaped;
      i += 1;
      continue;
    }
    escaped = false;
    if let Some(c) = char_at(bytes, i) {
      out.push(c);
      i += c.len_utf8();
      continue;
    }
    let whole = text.span_at(i).and_then(|span| {
      let entry = database.entries.get(span.tag.entry as usize)?;
      let value = entry.fields.get(span.tag.field as usize)?.as_ref()?;
      char_at(value.bytes(), span.at as usize + i - span.start as usize)
    });
    match whole {
      Some(c) => out.push(c),
      None if latin1 => out.push(char::from(b)),
      None => {},
    }
    i += 1;
  }
  out
}

/// The UTF-8 character that starts at `i`.
fn char_at(bytes: &[u8], i: usize) -> Option<char> {
  let rest = bytes.get(i..bytes.len().min(i + 4))?;
  let len = match rest.first()? {
    0xC2..=0xDF => 2,
    0xE0..=0xEF => 3,
    0xF0..=0xF4 => 4,
    _ => return None,
  };
  std::str::from_utf8(rest.get(..len)?).ok()?.chars().next()
}

/// An entry's head and in it the braced key.
struct Head {
  whole: Range<usize>,
  key:   Range<usize>,
}

fn find_heads(text: &str, budget: &mut Budget) -> Result<Vec<Head>, Limit> {
  let b = text.as_bytes();
  let mut heads = Vec::new();
  let mut from = 0;
  while let Some(at) = text[from..].find('\\') {
    let start = from + at;
    from = start + 1;
    // (how many braced arguments a head has, the key last)
    let (name, arguments) = if text[from..].starts_with("bibitem") {
      ("bibitem", 1)
    } else if text[from..].starts_with("harvarditem") {
      ("harvarditem", 3)
    } else {
      // (the character after a backslash starts no command: `\\bibitem`)
      from += text[from..].chars().next().map_or(0, char::len_utf8);
      continue;
    };
    from += name.len();
    if b
      .get(from)
      .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'@')
    {
      continue;
    }
    match read_head(b, start, from, arguments) {
      Some(head) => {
        from = head.whole.end;
        heads.push(head);
      },
      // (what is no head may have been read to the end of the text)
      None => budget.spend_text(b.len() - from)?,
    }
  }
  Ok(heads)
}

fn read_head(b: &[u8], start: usize, after: usize, arguments: usize) -> Option<Head> {
  let mut i = skip_white(b, after);
  if b.get(i) == Some(&b'[') {
    i = skip_white(b, argument_end(b, i, b']')?);
  }
  let mut key = i..i;
  for _ in 0..arguments {
    key = i..i;
    if b.get(i) != Some(&b'{') {
      return None;
    }
    key.end = argument_end(b, i, b'}')?;
    i = skip_white(b, key.end);
  }
  Some(Head { whole: start..key.end, key })
}

/// Past white space and comments.
fn skip_white(b: &[u8], mut i: usize) -> usize {
  while let Some(c) = b.get(i) {
    match c {
      b'%' => {
        i += b[i..]
          .iter()
          .position(|c| *c == b'\n')
          .unwrap_or(b.len() - i)
      },
      c if c.is_ascii_whitespace() => i += 1,
      _ => break,
    }
  }
  i
}
