//! hyperref's address reading, `\hyper@normalise` (hyperref.sty:4597-4660), for the commands that take an address:
//! `\url` (`\lx@hyper@url`), `\href` (`HyperVerbatim`), `\nolinkurl` and the like (`HyperSemiverbatim`).

use crate::prelude::*;

/// The value that says an address keeps a `\verb` as its characters: a class's own `\url` and `\href` read it with `\`
/// other, where hyperref expands it and `\verb` is an Error (1004.0115, 1605.00413, 1803.07933, 1803.09977).
pub const ADDRESS_HOLDS_VERB: &str = "address_holds_verb";

/// The address in `raw`, an argument read unexpanded under `begin_semiverbatim(Some(&['%']))`: a `%` with the line end
/// after it dropped (:4647-4660, BibTeX's line wrap in a `.bbl`: 1210.2459, 0704.3271, 1503.04910), the rest expanded with
/// the escapes and active characters as :4604-4627 set them, and ours for `\^` and `\textbackslash` (OD #147). A control sequence left over is its characters, as url.sty's
/// `\meaning` prints it (digested, a `\def` truncated the address, #723); a robust command's `\protect` goes (OD #1112).
pub fn normalise_hyper_url(raw: Tokens) -> Result<Tokens> {
  begin_semiverbatim(Some(&['%']));
  for (escape, c) in [
    ("\\%", "%"),
    ("\\#", "#"),
    ("\\&", "&"),
    ("\\textunderscore", "_"),
    ("\\hyper@tilde", "~"),
    ("\\^", "^"),
    ("\\textbackslash", "\\"),
  ] {
    DefMacro!(T_CS!(escape), None, T_OTHER!(c), scope => Some(Scope::Local));
  }
  for (escape, same) in [
    ("\\_", "\\textunderscore"),
    ("\\~", "\\hyper@tilde"),
    ("\\textasciitilde", "\\hyper@tilde"),
    ("\\textasciicircum", "\\^"),
    ("\\\\", "\\@backslashchar"),
  ] {
    let_i(&T_CS!(escape), &T_CS!(same), None);
  }
  if lookup_bool(ADDRESS_HOLDS_VERB) {
    let_i(&T_CS!("\\verb"), &T_RELAX!(), None);
  }
  url_string_messages()?;
  // An active character read before the reader (an address in a note or a cell) is its character: a babel shorthand
  // (hyperref.sty:4627 `\Hy@safe@activestrue`), `~` (2605.13298; KNOWN_PERL_ERRORS #1306), gb4e's `_`
  // (gb4e.sty:139-147; 2010.14697, 2403.17553, 2504.00977).
  let _shorthands = InertShorthands::begin(true);
  let mut address = vec![T_BEGIN!()];
  address.extend(without_percent_line_ends(raw.unlist()));
  address.push(T_END!());
  let address = reading_from_mouth(Mouth::default(), move || -> Result<Tokens> {
    unread_vec(address);
    read_balanced(ExpansionLevel::Partial, false, true)
  });
  end_semiverbatim()?;
  use latexml_core::token::Catcode::{ACTIVE, CS};
  Ok(Tokens::new(
    address?
      .unlist()
      .into_iter()
      .filter(|t| *t != T_CS!("\\protect"))
      .map(|t| {
        if matches!(t.get_catcode(), CS | ACTIVE) {
          // (without the spaces that end a private name, `private_name`: an address has none)
          let name = t.to_string();
          T_OTHER!(if name.len() > 2 {
            name.trim_end()
          } else {
            &name
          })
        } else {
          t
        }
      })
      .collect(),
  ))
}

/// Each `%` and the line end after it (the mouth's `"\n"` space) go: `\Hy@RemovePercentCr` (hyperref.sty:4653-4660), and
/// url.sty:248 `\Url@percent`.
pub fn without_percent_line_ends(tokens: Vec<Token>) -> Vec<Token> {
  let mut kept: Vec<Token> = Vec::with_capacity(tokens.len());
  for token in tokens {
    // (its text: every space token equals `T_CR`)
    if token.get_catcode() == Catcode::SPACE
      && token.with_str(|s| s == "\n")
      && kept.last() == Some(&T_OTHER!("%"))
    {
      kept.pop();
    } else {
      kept.push(token);
    }
  }
  kept
}
