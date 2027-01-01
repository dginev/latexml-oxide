//! What a listing environment reads after its `\begin{…}` (listings.sty:2142-2181, :2204-2257): its options, and, in an
//! argument, its body, whose lines end in `^^J`. Repros `listings-algorithms/{listing_body,lstlisting_,lstnewenvironment_}*`
//! (1805.00923, 2210.08327, 2501.01068, 2505.23820).
use latexml_core::common::error::emit_error;

use super::lst_get_boolean;
use crate::prelude::*;

/// Whether an environment's options come next, the blanks before them read: `\@ifnextchar[` (listings.sty:2252-2257) skips
/// blanks, not the line's end, active there (:2206), so a first line that opens with `[` (MATLAB, JSON) is code; a comment
/// hides the line's end. Perl's `lstlisting` skips no blank, its `\lstnewenvironment`s the line's end too (KPE 1568).
pub fn listing_options_follow() -> Result<bool> {
  let comment = lookup_catcode('%') == Some(Catcode::COMMENT);
  push_frame();
  if comment {
    assign_catcode('%', Catcode::OTHER, Some(Scope::Local));
  }
  let next = peek_upcoming_tokens(0, 256, 64).find(|t| t.get_catcode() != Catcode::SPACE);
  pop_frame()?;
  let Some(next) = next else {
    return Ok(false);
  };
  if (next == T_OTHER!("[") || (comment && next == T_OTHER!("%")))
    && let Some(next) = read_non_space()?
  {
    unread_one(next);
    return Ok(next == T_OTHER!("["));
  }
  Ok(false)
}

/// What follows `lstlisting`'s second argument in `text`: `\begin{lstlisting}{}` drops nothing (listings.sty:2267-2276;
/// 1007.5406, 1603.08785). Only a group is taken for it, not a first character, which is text the reader typed.
pub(super) fn after_name_argument(text: &str) -> &str {
  let mut depth = 0i32;
  for (at, c) in text.char_indices() {
    match c {
      '{' => depth += 1,
      '}' => depth -= 1,
      _ => {},
    }
    if depth <= 0 {
      return if c == '}' && depth == 0 {
        text[at + 1..].trim_start()
      } else {
        text
      };
    }
  }
  text
}

/// What is ahead of a listing read as part of an argument.
#[derive(PartialEq, Eq)]
enum Ahead {
  /// `^^J`: the body follows (`\lstenv@Process`, listings.sty:2147-2157).
  Body,
  /// The end, and no `^^J` before it: TeX looks on for one and errs.
  NoLineEnd,
}

/// The body of a listing read as part of an argument (`\parbox{…}{\begin{lstlisting}^^J…}`), its end read too: tokens, `^^J`
/// ending each line, a special character written `\{` (`\lstenv@ProcessJ`, listings.sty:2158-2181; `\lst@InsideConvert`,
/// :174-208); fancyvrb has no such form (not `line_feeds`). `None`: the listing's lines are the file's.
/// `outer`: the environment `\environment` stands in when it is not its own ([`super::lst_enclosing_environment`]).
pub(super) fn argument_body(
  environment: &str,
  outer: Option<&str>,
  line_feeds: bool,
) -> Result<Option<String>> {
  let end = s!("\\end{{{environment}}}");
  let ahead = with_pushback(|pending| ahead_of(pending, environment, outer)).flatten();
  // A table that reads its body before setting it here reads it as it goes: the `^^J` is still in the file.
  let ahead = match ahead {
    None if !line_feeds || pushback_holds_nonspace() => return Ok(None),
    None => {
      let mut line = peek_upcoming_tokens(0, 256, 64);
      match line.find(|t| t.get_catcode() != Catcode::SPACE) {
        Some(t) if is_line_feed(&t) => Ahead::Body,
        _ => return Ok(None),
      }
    },
    Some(ahead) => ahead,
  };
  if ahead == Ahead::NoLineEnd || !line_feeds {
    emit_error(
      "expected",
      &end,
      &latexml_core::generate_message!(s!(
        "{end} was read ahead with the listing's body as a macro argument, and no ^^J ends its lines there, so the \
         body is lost"
      )),
    );
    read_body(environment, outer)?;
    return Ok(Some(String::new()));
  }
  let mut dropped = false;
  while let Some(t) = read_token()? {
    if is_line_feed(&t) {
      break;
    }
    dropped |= t.get_catcode() != Catcode::SPACE;
  }
  if dropped {
    Warn!(
      "latex",
      "(Listings)",
      "Package Listings Warning: Text dropped after begin of listing"
    );
  }
  let mut body = read_body(environment, outer)?;
  if body.ends_with('\n') {
    body.pop();
  }
  Ok(Some(body))
}

/// A `^^J`; the source's own line end is a blank.
fn is_line_feed(token: &Token) -> bool {
  token.get_catcode() == Catcode::OTHER && token.text == pin!("\n")
}

/// What `pending` (next-read last) holds of an argument's listing, `None` when none of its ends ([`read_body`]) is there.
fn ahead_of(pending: &[Token], environment: &str, outer: Option<&str>) -> Option<Ahead> {
  let line_feed = pending.iter().rposition(is_line_feed);
  let end_cs = T_CS!("\\end");
  let command_end = outer.map(|_| T_CS!(s!("\\end{environment}")));
  // (at most a name and its two braces are looked at)
  let named = |at: usize, name: &str| {
    let end = s!("\\end{{{name}}}");
    let from = at.saturating_sub(end.len());
    Tokens::new(pending[from..=at].iter().rev().copied().collect())
      .to_string()
      .starts_with(&end)
  };
  let ends = |at: usize| {
    Some(pending[at]) == command_end
      || (pending[at] == end_cs
        && (named(at, environment) || outer.is_some_and(|outer| named(at, outer))))
  };
  let end_at = (0..pending.len()).rev().find(|&at| ends(at))?;
  Some(match line_feed {
    Some(at) if at > end_at => Ahead::Body,
    _ => Ahead::NoLineEnd,
  })
}

/// The text of the tokens up to `\end{environment}`, or where `\environment` stands in `outer`, up to `\endenvironment` or
/// the `\end{outer}` it leaves to be read. A `^^J` is a line's end; the blank
/// after it, the source's own line end, is dropped (TeX sets it before every line); a formula of `mathescape` keeps its TeX.
fn read_body(environment: &str, outer: Option<&str>) -> Result<String> {
  let mathescape = lst_get_boolean("mathescape");
  let end_cs = T_CS!("\\end");
  let bare_end = T_CS!(s!("\\end{environment}"));
  let mut text = String::new();
  let (mut in_math, mut line_start, mut after_name) = (false, true, false);
  while let Some(t) = read_token()? {
    let cc = t.get_catcode();
    if outer.is_some() && t == bare_end {
      break;
    }
    if t == end_cs {
      let next = read_token()?;
      if let Some(next) = next {
        if next.get_catcode() == Catcode::BEGIN {
          let name = read_balanced(ExpansionLevel::Off, false, false)?;
          if outer.is_some_and(|outer| name.to_string() == outer) {
            unread(Tokens!(end_cs, T_BEGIN!(), name, T_END!()));
            break;
          }
          let name = name.to_string();
          if name == environment {
            break;
          }
          text.push_str(&s!("\\end{{{name}}}"));
          continue;
        }
        unread_one(next);
      }
    }
    let was_line_start = std::mem::take(&mut line_start);
    let was_name = std::mem::take(&mut after_name);
    match cc {
      _ if is_line_feed(&t) => {
        text.push('\n');
        line_start = true;
      },
      Catcode::SPACE if was_line_start => {},
      Catcode::SPACE => text.push(' '),
      Catcode::MATH if mathescape => {
        in_math = !in_math;
        text.push('$');
      },
      Catcode::BEGIN | Catcode::END if !in_math => {},
      Catcode::CS if t == T_CS!("\\par") => {
        text.push('\n');
        line_start = true;
      },
      Catcode::CS => {
        let name = t.to_string();
        let one_character = name.chars().count() == 2;
        if one_character && !in_math {
          text.extend(name.chars().nth(1));
        } else {
          text.push_str(&name);
          after_name = !one_character;
        }
      },
      _ => {
        let c = t.to_string();
        if was_name && c.starts_with(|c: char| c.is_alphabetic()) {
          text.push(' ');
        }
        text.push_str(&c);
      },
    }
  }
  Ok(text)
}
