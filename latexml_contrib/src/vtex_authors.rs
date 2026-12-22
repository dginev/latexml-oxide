//! VTeX's keyed author block: `\author[addressref={aff1},corref,email={…}]{\inits{A.}\fnm{Ann}~\lnm{Able}}` and
//! `\address[id=aff1]{…}`, as bmcart.cls (:1137-1296) and Solar Physics' spr-sola-addons.sty (:186-342) read it.
use latexml_package::prelude::*;

/// The `key=value` pairs of a keyval list at its top level, each value without the spaces and the one pair of braces
/// around it (`addressref={cmu1,eth}`: `cmu1,eth`); a key given no value (`corref`, :1153 its default) an empty one.
pub(crate) fn keyval_pairs(list: &Tokens) -> Vec<(String, Vec<Token>)> {
  let mut items: Vec<Vec<Token>> = vec![Vec::new()];
  let mut depth = 0usize;
  for t in list.unlist_ref() {
    match t.get_catcode() {
      Catcode::BEGIN => depth += 1,
      Catcode::END => depth = depth.saturating_sub(1),
      _ if depth == 0 && *t == T_OTHER!(",") => {
        items.push(Vec::new());
        continue;
      },
      _ => {},
    }
    if let Some(item) = items.last_mut() {
      item.push(*t);
    }
  }
  items
    .into_iter()
    .filter_map(|item| {
      let eq = item
        .iter()
        .position(|t| *t == T_OTHER!("="))
        .unwrap_or(item.len());
      let key = Tokens::new(item[..eq].to_vec())
        .to_string()
        .trim()
        .to_string();
      if key.is_empty() {
        return None;
      }
      let mut value: &[Token] = item.get(eq + 1..).unwrap_or_default();
      while let [first, rest @ ..] = value
        && first.get_catcode() == Catcode::SPACE
      {
        value = rest;
      }
      while let [rest @ .., last] = value
        && last.get_catcode() == Catcode::SPACE
      {
        value = rest;
      }
      if let [open, inner @ .., close] = value
        && open.get_catcode() == Catcode::BEGIN
        && close.get_catcode() == Catcode::END
      {
        value = inner;
      }
      Some((key, value.to_vec()))
    })
    .collect()
}

/// The value of `key`, if given.
pub(crate) fn key_value(pairs: &[(String, Vec<Token>)], key: &str) -> Option<Vec<Token>> {
  pairs
    .iter()
    .find(|(name, _)| name == key)
    .map(|(_, value)| value.clone())
}

/// The ids of the addresses an author's keys name, comma-separated (`addressref={aff1,aff2}`).
pub(crate) fn requested_ids(pairs: &[(String, Vec<Token>)]) -> Vec<Token> {
  let mut labels: Vec<Token> = Vec::new();
  for (key, value) in pairs {
    if (key == "addressref" || key == "presentaddressref") && !value.is_empty() {
      if !labels.is_empty() {
        labels.push(T_OTHER!(","));
      }
      labels.extend(id_chars(value));
    }
  }
  labels
}

/// The addresses of an author's `email` keys (`email={a@x, b@y}`, 1711.01177), without their spaces.
pub(crate) fn listed_emails(pairs: &[(String, Vec<Token>)]) -> Vec<Vec<Token>> {
  let mut emails = Vec::new();
  for (key, value) in pairs {
    if key != "email" {
      continue;
    }
    for address in value.split(|t| *t == T_OTHER!(",") || *t == T_OTHER!(";")) {
      let address: Vec<Token> = address
        .iter()
        .copied()
        .filter(|t| t.get_catcode() != Catcode::SPACE)
        .collect();
      if !address.is_empty() {
        emails.push(address);
      }
    }
  }
  emails
}

/// The creator `name`, requesting `labels`; `parts` defines the name parts as the class's printed name reads them.
pub(crate) fn keyed_creator(labels: Vec<Token>, parts: &'static str, name: Tokens) -> Vec<Token> {
  let mut out = TokenizeInternal!("\\lx@add@creator[role=author,annotations=").unlist();
  out.extend(braced(&labels));
  out.push(T_OTHER!("]"));
  let mut shown = TokenizeInternal!(parts).unlist();
  shown.extend(name.unlist());
  out.extend(braced(&braced(&shown)));
  out
}

/// The affiliation `text` labelled `id`; `parts` defines the address parts as the class prints them.
pub(crate) fn keyed_address(id: &[Token], parts: &'static str, text: Tokens) -> Vec<Token> {
  let mut out = TokenizeInternal!("\\lx@add@contact[role=affiliation,label=").unlist();
  out.extend(braced(&id_chars(id)));
  out.push(T_OTHER!("]"));
  let mut shown = TokenizeInternal!(parts).unlist();
  shown.extend(text.unlist());
  out.extend(braced(&braced(&shown)));
  out
}

/// An `id` key's value as the characters it is spelled with: bmcart.cls reads ids only inside `\csname` (:1137-1154
/// `\csname addressref@\addressref@id\endcsname`, :1284-1289 `\csname address@\address@id\endcsname`), while the
/// frontmatter's `annotations` and `label` keys digest theirs (Perl Base_Utility.pool.ltxml:250-251), where `aalto_cs`
/// was a math subscript (2009.00252, 1403.3568).
pub(crate) fn id_chars(tokens: &[Token]) -> Vec<Token> {
  Explode!(Tokens::new(tokens.to_vec()).to_string())
}

/// `tokens` in braces.
pub(crate) fn braced(tokens: &[Token]) -> Vec<Token> {
  let mut out = Vec::with_capacity(tokens.len() + 2);
  out.push(T_BEGIN!());
  out.extend_from_slice(tokens);
  out.push(T_END!());
  out
}
