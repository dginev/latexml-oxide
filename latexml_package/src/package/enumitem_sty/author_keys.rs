//! The keys and values an author names: `\SetEnumitemKey{r}{label=(\roman*)}` makes `[r]` stand for that list of
//! keys, `\SetEnumitemValue{label}{numeric}{\arabic*.}` makes `label=numeric` stand for that label
//! (enumitem.sty:766-789). A key list is read with them written out. Perl ignores both (enumitem.sty.ltxml:251-253).

use std::borrow::Cow;

use crate::prelude::*;

/// Set once a document names a key or a value: without one a key list stays as written.
const NAMED: &str = "enumitem_author_keys";

fn key_slot(key: &str) -> String { s!("enumitem_author_key_{key}") }
fn value_slot(key: &str, value: &str) -> String { s!("enumitem_author_value_{key}={value}") }

/// `\SetEnumitemKey{<name>}{<keys>}`: `#1` in the keys is the value given with the name. The name is read in a `\csname`.
pub(super) fn define_key(name: Tokens, keys: Tokens) -> Result<()> {
  let name = Expand!(name).to_string();
  if is_known(&name) {
    Error!(
      "latex",
      "(enumitem)",
      s!("Package enumitem Error: Duplicated key '{name}' in \\SetEnumitemKey")
    );
    return Ok(());
  }
  assign_value(NAMED, true, None);
  assign_value(
    &key_slot(&name),
    Stored::Tokens(keys.pack_parameters()?),
    None,
  );
  Ok(())
}

/// `\SetEnumitemValue{<key>}{<name>}{<value>}`.
pub(super) fn define_value(key: Tokens, name: Tokens, value: Tokens) -> Result<()> {
  let slot = value_slot(&Expand!(key).to_string(), &name.to_string());
  assign_value(NAMED, true, None);
  assign_value(&slot, Stored::Tokens(value), None);
  Ok(())
}

/// Whether `key` is one of enumitem's keys or one the author named.
pub(super) fn is_known(key: &str) -> bool {
  has_meaning(&T_CS!(s!("\\KV@enumitem@{key}"))) || has_value(&key_slot(key))
}

/// Whether the document names a key or a value.
pub(super) fn any() -> bool { has_value(NAMED) }

/// `list` with the author's names written out.
pub(super) fn write_out(list: Tokens) -> Tokens {
  if !any() {
    return list;
  }
  let mut out = Vec::new();
  push_written_out(list.unlist_ref(), &mut Vec::new(), &mut out);
  Tokens::new(out)
}

/// `within` names the keys being written out: one that leads back to itself stays as it is (TeX does not end there).
fn push_written_out(list: &[Token], within: &mut Vec<String>, out: &mut Vec<Token>) {
  for (i, entry) in split_outside_braces(list, ",", usize::MAX)
    .into_iter()
    .enumerate()
  {
    if i > 0 {
      out.push(T_OTHER!(","));
    }
    let parts = split_outside_braces(entry, "=", 2);
    let key = Tokens::new(parts[0].to_vec())
      .to_string()
      .trim()
      .to_string();
    let value = parts.get(1).map(|value| trimmed(value)).unwrap_or_default();
    if !within.contains(&key)
      && let Some(Stored::Tokens(keys)) = lookup_value(&key_slot(&key))
    {
      let keys = keys.substitute_parameters(&[Some(Cow::Owned(value.strip_braces()))]);
      within.push(key);
      push_written_out(keys.unlist_ref(), within, out);
      within.pop();
    } else if let Some(Stored::Tokens(named)) = lookup_value(&value_slot(&key, &value.to_string()))
    {
      out.extend_from_slice(parts[0]);
      out.extend([T_OTHER!("="), T_BEGIN!()]);
      out.extend(named.unlist());
      out.push(T_END!());
    } else {
      out.extend_from_slice(entry);
    }
  }
}

fn trimmed(tokens: &[Token]) -> Tokens {
  let ink = |token: &Token| token.get_catcode() != Catcode::SPACE;
  match (tokens.iter().position(ink), tokens.iter().rposition(ink)) {
    (Some(from), Some(to)) => Tokens::new(tokens[from..=to].to_vec()),
    _ => Tokens!(),
  }
}

/// `tokens` cut at the `separator`s outside braces, into at most `most` pieces.
fn split_outside_braces<'a>(tokens: &'a [Token], separator: &str, most: usize) -> Vec<&'a [Token]> {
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
