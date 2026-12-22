//! bm.sty's `\bm` on an argument that opens or closes a formula: `\bm{$x+y}$`, `\bm $x$`, `\bm{$x$}`.
//!
//! `\bm@general` (bm.sty:162-217) scans the argument to the end and only then puts the new list where `\bm` stood, so
//! no group is open around a `$` in it (`\bm@add{#1}`, :304). Here the argument is cut at its math shifts: what stands
//! in a formula is bolded, the shifts stay as they are. Witnesses: `bold_math`.
use latexml_core::{
  definition::ExpansionBody,
  gullet::{read_balanced, reading_from_mouth},
  stomach::{display_bound_vertical, display_bound_vertical_outside_formula},
};

use super::{
  BoldArgument, bold_formula, group_end, parameter_end, skip_blanks, take_argument,
  take_final_script,
};
use crate::prelude::*;

/// Where a piece of the argument stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
  Text,
  Inline,
  Display,
}

/// The argument cut at the shifts outside its braces.
struct Pieces {
  /// Each piece with its place, and the shift tokens after it (none after the last).
  list:     Vec<(Place, Vec<Token>, Vec<Token>)>,
  /// Whether the argument ends where it began.
  balanced: bool,
  /// Whether TeX errs on it: a letter or command outside braces and formulas ("Missing $ inserted"), or a `\(` or `\[`
  /// ("Bad math environment delimiter": `\ifmmode` is true while bm scans, bm.sty:207).
  bare:     bool,
}

/// Where the argument itself stands.
fn start() -> Place {
  match lookup_bool("IN_MATH") {
    false => Place::Text,
    true if lookup_string("MODE") == "display_math" => Place::Display,
    true => Place::Inline,
  }
}

/// Cuts `tokens`, which begin in `start`, at their shifts: `$`, `$$` (a display where `displays`), `\(`, `\)`, `\[`, `\]`.
/// With `expanding`, a macro that holds a lone `$`, or any met in a formula, is expanded (bm.sty's `\bm@expand`); one that
/// holds whole formulas, and every other token (`\ensuremath`, `\xrightarrow`), stays as written.
fn cut(mut tokens: Vec<Token>, start: Place, displays: bool, expanding: bool) -> Result<Pieces> {
  let is_shift = |t: Option<&Token>| t.is_some_and(|t| t.get_catcode() == Catcode::MATH);
  let is_cs = |t: &Token, name: &str| t.get_catcode() == Catcode::CS && t.defined_as(&T_CS!(name));
  let (mut list, mut piece) = (Vec::new(), Vec::new());
  let (mut place, mut bare, mut level, mut i) = (start, false, 0usize, 0);
  // Before it stand a command's arguments and what an expansion gave: no macro there is expanded.
  let mut settled = if expanding { 0 } else { tokens.len() };
  while let Some(&token) = tokens.get(i) {
    if level == 0 && i >= settled && token.get_catcode().is_active_or_cs() {
      if hides_shift(&token)
        && let Some((expansion, end)) = expansion(&tokens, i)?
      {
        if place == Place::Text {
          let whole = cut(expansion.clone(), place, displays, false)?;
          if whole.balanced {
            bare |= whole.bare;
            piece.extend(&tokens[i..end]);
            // bm.sty drops blanks: none stands in the bold text before the next formula (`\bm{\p{x} $y}$`).
            let next = skip_blanks(&tokens, end);
            i = if is_shift(tokens.get(next)) {
              next
            } else {
              end
            };
            continue;
          }
        }
        settled = i + expansion.len();
        tokens.splice(i..end, expansion);
        continue;
      }
      settled = reach(&tokens, i);
    }
    match token.get_catcode() {
      Catcode::BEGIN => level += 1,
      Catcode::END => level = level.saturating_sub(1),
      _ => {},
    }
    let double = is_shift(tokens.get(i + 1));
    let next = match place {
      _ if level > 0 => None,
      Place::Text if is_shift(Some(&token)) && double && displays => Some((Place::Display, 2)),
      Place::Text if is_shift(Some(&token)) => Some((Place::Inline, 1)),
      Place::Text if is_cs(&token, "\\(") => Some((Place::Inline, 1)),
      Place::Text if is_cs(&token, "\\[") => Some((Place::Display, 1)),
      Place::Inline if is_shift(Some(&token)) || is_cs(&token, "\\)") => Some((Place::Text, 1)),
      Place::Display if is_shift(Some(&token)) => Some((Place::Text, 1 + usize::from(double))),
      Place::Display if is_cs(&token, "\\]") => Some((Place::Text, 1)),
      _ => None,
    };
    // `\protect` is empty while bm scans (bm.sty:167).
    bare |= place == Place::Text
      && level == 0
      && !matches!(
        token.get_catcode(),
        Catcode::MATH | Catcode::SPACE | Catcode::END
      )
      && token != T_CS!("\\protect");
    if let Some((after, taken)) = next {
      let shift = tokens[i..i + taken].to_vec();
      list.push((place, std::mem::take(&mut piece), shift));
      place = after;
      i += taken;
    } else {
      piece.push(token);
      i += 1;
    }
  }
  list.push((place, piece, Vec::new()));
  Ok(Pieces {
    list,
    balanced: place == start,
    bare,
  })
}

/// The tokens outside braces; a brace is none of them.
fn outside_braces(tokens: &[Token]) -> impl Iterator<Item = &Token> {
  let mut level = 0usize;
  tokens.iter().filter(move |t| match t.get_catcode() {
    Catcode::BEGIN => {
      level += 1;
      false
    },
    Catcode::END => {
      level = level.saturating_sub(1);
      false
    },
    _ => level == 0,
  })
}

/// Whether the argument may end the formula it stands in: a `$`, `\)` or `\]` outside its braces.
pub(super) fn holds_shift(tokens: &[Token]) -> bool {
  outside_braces(tokens).any(|t| match t.get_catcode() {
    Catcode::MATH => true,
    Catcode::CS => t.defined_as(&T_CS!("\\)")) || t.defined_as(&T_CS!("\\]")),
    _ => false,
  })
}

/// How many macros one question looks at, or one [`expansion`] expands: a macro that calls itself has no end.
const REACH: usize = 100;

/// How long a list [`expansion`] lets grow (`\def\p#1{\p{#1#1}$}`).
const LENGTH: usize = 10_000;

/// Whether `token` is a macro whose text holds a `$` outside braces and boxes (`\def\m{$x$}`), itself or through a
/// macro of its text. One with a conditional is none: `\ifmmode` is true while bm.sty scans (`\ensuremath`, bm.sty:207).
fn hides_shift(token: &Token) -> bool {
  let (mut macros, mut next) = (vec![*token], 0);
  while let Some(name) = macros.get(next).copied()
    && next < REACH
  {
    next += 1;
    let Some(definition) = lookup_definition(&name).ok().flatten() else {
      continue;
    };
    let Some(ExpansionBody::Tokens(body)) = definition.get_expansion() else {
      continue;
    };
    let body = body.unlist_ref();
    if body.iter().any(|t| lookup_conditional(t).is_some()) {
      continue;
    }
    let mut i = 0;
    while let Some(t) = body.get(i) {
      match t.get_catcode() {
        Catcode::MATH => return true,
        Catcode::CS | Catcode::ACTIVE if t.defined_as(&T_CS!("\\bgroup")) => break,
        Catcode::CS | Catcode::ACTIVE if !macros.contains(t) => macros.push(*t),
        _ => {},
      }
      i = reach(body, i);
    }
  }
  false
}

/// The index after the group, or the command with its arguments, at `tokens[i]`; `None` where the arguments cannot be
/// told (one is missing, holds a `\par` or is of a kind [`parameter_end`] does not know).
fn call_end(tokens: &[Token], i: usize) -> Option<usize> {
  let token = tokens.get(i)?;
  match token.get_catcode() {
    Catcode::BEGIN => return group_end(tokens, i).map(|end| end + 1),
    Catcode::CS | Catcode::ACTIVE => {},
    _ => return Some(i + 1),
  }
  let mut end = i + 1;
  let reader = robust_inner(token).unwrap_or(*token);
  let definition = lookup_definition(&reader).ok().flatten();
  if let Some(parameters) = definition.as_ref().and_then(|d| d.get_parameters()) {
    for parameter in parameters.get_parameters() {
      let name = to_string(parameter.name);
      end = match (name.as_str(), parameter.extra.first()) {
        // the text before a `\def`'s first parameter, and a parameter's delimiter
        ("Match", Some(text)) => tokens[end..]
          .starts_with(text.unlist_ref())
          .then(|| end + text.len())?,
        ("Until", Some(delimiter)) => delimited_end(tokens, end, delimiter.unlist_ref())?,
        _ => parameter_end(tokens, end, parameter)?,
      };
    }
  }
  (!tokens[i..end].contains(&T_CS!("\\par"))).then_some(end)
}

/// [`call_end`], or one argument where that cannot tell (`\mbox\m`): a macro read as an argument is not expanded. The
/// `\bgroup` of `\hbox\bgroup` is none.
fn reach(tokens: &[Token], i: usize) -> usize {
  let opens_box = |t: &Token| t.defined_as(&T_CS!("\\bgroup"));
  let next = skip_blanks(tokens, i + 1);
  call_end(tokens, i)
    .or_else(|| take_argument(tokens, next).filter(|_| !opens_box(&tokens[next])))
    .unwrap_or(i + 1)
}

/// The index after `delimiter`, met outside braces from `tokens[i]` on (tex.web §392).
fn delimited_end(tokens: &[Token], mut i: usize, delimiter: &[Token]) -> Option<usize> {
  let brace = |t: &Token| matches!(t.get_catcode(), Catcode::BEGIN | Catcode::END);
  if delimiter.iter().any(brace) {
    return None;
  }
  while !tokens.get(i..)?.starts_with(delimiter) {
    i = match tokens.get(i)?.get_catcode() {
      Catcode::BEGIN => group_end(tokens, i)? + 1,
      Catcode::END => return None,
      _ => i + 1,
    };
  }
  Some(i + delimiter.len())
}

/// One step of the call `call`, a macro with its arguments.
fn expand_call(call: &[Token]) -> Result<Vec<Token>> {
  let Some(definition) = lookup_expandable(&call[0], None)? else {
    return Ok(call.to_vec());
  };
  reading_from_mouth(Mouth::default(), || {
    // In braces, as `do_expand` reads: a `&` among the arguments ends no cell.
    let mut arguments = vec![T_BEGIN!()];
    arguments.extend(&call[1..]);
    arguments.push(T_END!());
    unread(Tokens::new(arguments));
    read_token()?;
    let mut expansion = definition.invoke(true)?.unlist();
    expansion.extend(read_balanced(ExpansionLevel::Off, false, false)?.unlist());
    Ok(expansion)
  })
}

/// What the macro at `tokens[i]` gives when it and every macro in its text that holds a shift are expanded, and the
/// index after what it takes from `tokens`; `None` where its arguments cannot be told.
fn expansion(tokens: &[Token], i: usize) -> Result<Option<(Vec<Token>, usize)>> {
  let mut list = tokens[i..].to_vec();
  // How many tokens at the end of `list` are still behind the macro.
  let mut behind = list.len() - 1;
  let (mut at, mut steps) = (0, 0);
  while list.len() - at > behind {
    let end = call_end(&list, at);
    behind = behind.min(list.len() - reach(&list, at));
    match end {
      Some(end) if steps < REACH && list.len() < LENGTH && hides_shift(&list[at]) => {
        let expansion = expand_call(&list[at..end])?;
        list.splice(at..end, expansion);
        steps += 1;
      },
      None if steps == 0 => return Ok(None),
      _ => at = reach(&list, at),
    }
  }
  list.truncate(at);
  Ok(Some((list, tokens.len() - behind)))
}

/// The `{…}` groups of a piece that holds nothing else but blanks.
fn only_groups(piece: &[Token]) -> Option<Vec<Vec<Token>>> {
  let (mut groups, mut i) = (Vec::new(), skip_blanks(piece, 0));
  while let Some(token) = piece.get(i) {
    if token.get_catcode() != Catcode::BEGIN {
      return None;
    }
    let end = group_end(piece, i)?;
    groups.push(piece[i..=end].to_vec());
    i = skip_blanks(piece, end + 1);
  }
  Some(groups)
}

/// `{\bfseries\boldmath{…}}`, what bm.sty makes of a group outside math (`\bm@gr@@p`, bm.sty:254-259).
fn bold_group(group: Vec<Token>) -> Vec<Token> {
  let mut out = vec![T_BEGIN!(), T_CS!("\\bfseries"), T_CS!("\\lx@bm@boldmath")];
  out.extend(group);
  out.push(T_END!());
  out
}

/// `\lx@bm@bold{\boldmath …}`: words, symbols and commands outside math, with any formula among them.
fn bold_words(bold: Token, mut tokens: Vec<Token>) -> Vec<Token> {
  let script = take_final_script(&mut tokens);
  let mut out = Vec::new();
  if skip_blanks(&tokens, 0) < tokens.len() {
    out.extend([bold, T_BEGIN!(), T_CS!("\\lx@bm@boldmath")]);
    out.extend(tokens);
    out.push(T_END!());
  }
  out.extend(script);
  out
}

/// What `cs` (bm.sty's `\bm`) puts in its place for an argument used in text, or used in a formula it ends.
pub(super) fn bold_pieces(cs: &str, bold: Token, tokens: Vec<Token>) -> Result<Vec<Token>> {
  let start = start();
  // `$$` in text opens a display only where the mode allows one (tex.web §1138), and that is the mode around the
  // formula the argument ends (`$\bm{x$ $$y$$ $z}$`).
  let displays = match start {
    Place::Text => display_bound_vertical(),
    _ => display_bound_vertical_outside_formula(),
  };
  let pieces = cut(tokens.clone(), start, displays, true)?;
  // Perl's `requireMath` on `cs` (Package.pm:1069-1073).
  if pieces.bare {
    Warn!("unexpected", cs, s!("{cs} should only appear in math mode"));
  }
  // Words or commands around whole formulas: one group, so that a `\color` or `\cite` keeps its reach.
  let is_words = |(place, piece, _): &(Place, Vec<Token>, Vec<Token>)| {
    *place == Place::Text && only_groups(piece).is_none()
  };
  if start == Place::Text && pieces.balanced && pieces.list.iter().any(is_words) {
    return Ok(bold_words(bold, tokens));
  }
  let mut out = Vec::new();
  for (place, piece, shift) in pieces.list {
    if place != Place::Text {
      if skip_blanks(&piece, 0) < piece.len() {
        out.extend(bold_formula(cs, bold, piece, BoldArgument::Scanned, true));
      }
    } else if let Some(groups) = only_groups(&piece) {
      out.extend(groups.into_iter().flat_map(bold_group));
    } else {
      out.extend(bold_words(bold, piece));
    }
    out.extend(shift);
  }
  Ok(out)
}
