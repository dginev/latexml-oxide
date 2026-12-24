//! A `.bib` entry handed to TeX field by field, each in bounds of its own: a broken field costs no other
//! (OXIDIZED_DESIGN_DIVERGENCES #1335).

use super::*;

/// The entry as `{bib@entry}` around one `\lx@bib@field{<field>}{<line>}` per handler line, each read from a mouth of
/// its own by `digest_bib_field`. A line travels as one token, its characters read only there, under the handler's
/// catcodes; the type and the key are tokens too, so a type ending in `\` (`@MISC\{key,`, 2607.15223) escapes no brace.
pub(super) fn entry_in_bounds(entry_type: &str, key: &str, fields: Vec<(&str, String)>) -> Tokens {
  let mut tokens = Vec::new();
  let mut call = |cs: &str, args: Vec<Vec<Token>>| {
    tokens.push(T_CS!(cs));
    for arg in args {
      tokens.push(T_BEGIN!());
      tokens.extend(arg);
      tokens.push(T_END!());
    }
  };
  let environment = || Explode!("bib@entry");
  call("\\begin", vec![
    environment(),
    Explode!(entry_type),
    Explode!(key),
  ]);
  for (field, line) in fields {
    call("\\lx@bib@field", vec![vec![T_OTHER!(field)], vec![
      T_OTHER!(line),
    ]]);
  }
  call("\\end", vec![environment()]);
  Tokens::new(tokens)
}

/// The one Warning for a value whose braces do not balance for TeX, `value` as the `.bib` holds it. A child that
/// inherits the field from its crossref parent (`copy_crossref_fields`) names the parent, whose field it is.
pub(super) fn warn_unbalanced(key: &str, field: &str, value: &str) {
  let inherited = lookup_entry(key)
    .and_then(|entry| entry.borrow().get_raw_field("crossref").map(str::to_string))
    .filter(|parent| {
      lookup_entry(parent).is_some_and(|parent| {
        let parent = parent.borrow();
        let mut raws = parent.raw_fields.iter();
        raws.any(|(_, raw)| undouble_escaped_ampersand(raw) == value)
      })
    });
  let owner = inherited.as_deref().unwrap_or(key);
  let seen = s!("lx@bib@unbalanced {owner} {value}");
  if lookup_value(&seen).is_some() {
    return;
  }
  assign_value(&seen, true, Scope::Global);
  Warn!(
    "malformed",
    "}",
    s!(
      "The braces of the {field} field of bibliography entry '{owner}' do not balance for TeX, which counts none behind a \\"
    )
  );
}

/// `value` with each escaped brace that BibTeX pairs with a bare one written as its character beside a bare brace:
/// BibTeX counts every brace, TeX none behind a `\`, so `{\\\}` opened a group no `}` closed (2601.12181, 2608.15503)
/// and `S\{o}ren` closed one too many (2605.02316). The group ends where BibTeX ended it, `{\\\textbraceright }`.
/// What a [`VERBATIM_ARG_COMMANDS`] argument holds is no escape (`\url{http://a/b\}`, url.sty).
pub(super) fn mend_escaped_braces(value: &str) -> String {
  let mut out = String::with_capacity(value.len() + 32);
  // The braces open (place in `out`, escaped, in math) and the escaped ones paired with a bare one (place, in math).
  let mut open: Vec<(usize, bool, bool)> = Vec::new();
  let mut mixed: Vec<(usize, bool)> = Vec::new();
  let mut in_math = false;
  let mut chars = value.chars().peekable();
  while let Some(c) = chars.next() {
    let at = out.len();
    out.push(c);
    let brace = if c != '\\' {
      in_math ^= c == '$';
      c
    } else if chars.peek().is_some_and(|c| c.is_alphabetic()) {
      while let Some(letter) = chars.next_if(|c| c.is_alphabetic()) {
        out.push(letter);
      }
      if VERBATIM_ARG_COMMANDS.contains(&&out[at + 1..]) {
        copy_balanced_group(&mut chars, &mut out);
      }
      continue;
    } else {
      let symbol = chars.next();
      out.extend(symbol);
      symbol.unwrap_or(c)
    };
    let escaped = c == '\\';
    match brace {
      '{' => open.push((at, escaped, in_math)),
      '}' => match open.pop() {
        Some((opener, true, math)) if !escaped => mixed.push((opener, math)),
        Some((_, false, _)) if escaped => mixed.push((at, in_math)),
        _ => {},
      },
      _ => {},
    }
  }
  mixed.sort_unstable();
  for (at, math) in mixed.into_iter().rev() {
    let character = match (&out[at..at + 2], math) {
      ("\\{", false) => "{\\textbraceleft ",
      ("\\{", true) => "{\\lbrace ",
      (_, false) => "\\textbraceright }",
      (_, true) => "\\rbrace }",
    };
    out.replace_range(at..at + 2, character);
  }
  out
}
