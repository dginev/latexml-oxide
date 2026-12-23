//! What the native pgfmath parser leaves to pgf's own macros: a function whose macro the document changed, a
//! function pgf's files compute (`random`, `hex`), and the expressions only pgf's parser reads.
use super::{NATIVE_CONSTANTS, NATIVE_FUNCTIONS, Sp};
use crate::prelude::*;

fn function_macro(name: &str) -> Token { T_CS!(&s!("\\pgfmath{name}@")) }

/// The `\let` copy of `\pgfmath<name>@` as pgf and this binding left it.
fn snapshot(name: &str) -> Token { T_CS!(&s!("\\lx@pgfmath@native@{name}")) }

/// Run once pgf's files and the native primitives are loaded.
pub(super) fn take_snapshots() {
  for name in NATIVE_FUNCTIONS.iter().chain(NATIVE_CONSTANTS) {
    let_i(&snapshot(name), &function_macro(name), Some(Scope::Global));
  }
}

/// Whether `\pgfmath<name>@` is as loaded: a document's own (`\pgfmathredeclarefunction{sin}`, a changed
/// `\pgfmathsin@`, `\pgfmathdeclarefunction{angle}`) is in force for the parser too (pgfmathparser.code.tex:888).
pub(super) fn is_unchanged(name: &str) -> bool { x_equals(&function_macro(name), &snapshot(name)) }

/// The arity pgf's table gives a function (pgfmathfunctions.code.tex:47-59: 1 for `...`), `None` for no function.
/// A document's own pgf 2.00 has no such table: the macro's parameters count there.
pub(super) fn arity(name: &str) -> Option<usize> {
  if is_defined_token(&T_CS!(&s!("\\pgfmath@function@{name}"))) {
    let arity = T_CS!(&s!("\\pgfmath@operation@{name}@arity"));
    return Some(
      do_expand(Tokens!(arity))
        .ok()
        .and_then(|text| text.to_string().trim().parse().ok())
        .unwrap_or(0),
    );
  }
  if is_defined("\\pgfmath@function@sin") {
    return None;
  }
  let definition = lookup_definition(&function_macro(name)).ok().flatten()?;
  definition
    .is_expandable()
    .then(|| definition.get_num_args())
}

/// Whether the control word `name`, left by an edef, stands for a command the format made robust (its `\name␣` is
/// defined, and no ltcmd `\name code`): TeX's edef leaves `\protect\name␣` there.
pub(super) fn stands_for_a_robust_command(name: &str) -> bool {
  let defined = |suffix: &str| {
    Token::try_cs(s!("{}{suffix}", name.trim_end())).is_some_and(|cs| is_defined_token(&cs))
  };
  defined(" ") && !defined(" code")
}

/// `\pgfmathscientific{mantissa}{exponent}` (pgfmathfunctions.misc.code.tex:136-215) for a mantissa without a sign: ten
/// decimals of it shifted, below zero by `\divide` of its first five (`1e-3` is 0.00099); 0 for an exponent below -4.
/// `None` past 1e4, which no dimension holds.
pub(super) fn scientific(mantissa: &str, exponent: i64) -> Option<Sp> {
  if exponent < -4 {
    return Some(Sp::ZERO);
  }
  if exponent > 4 {
    return None;
  }
  let factor = 10_i64.pow(exponent.unsigned_abs() as u32);
  let (int, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
  let int = int.parse::<i64>().unwrap_or(0);
  let five = |from: usize| -> i64 {
    (from..from + 5).fold(0, |sum, k| {
      let digit = fraction.as_bytes().get(k).copied().unwrap_or(b'0');
      sum * 10 + i64::from(digit.saturating_sub(b'0'))
    })
  };
  if exponent < 0 {
    return Some(Sp::decimal(false, int, format!("{:05}", five(0)).as_bytes()).over(factor));
  }
  let first = five(0) * factor;
  let rest = first % 100_000 + five(5) * factor / 100_000;
  let int = int.saturating_mul(factor).saturating_add(first / 100_000);
  Some(Sp::decimal(false, int, format!("{rest:05}").as_bytes()))
}

/// An open bracket of [`needs_pgfs_parser`]'s scan.
struct Open {
  brace:    bool,
  /// A function's `(`, or a brace group in a function's argument or an array: the native parser reads its commas.
  readable: bool,
  comma:    bool,
}

/// Whether pgf's own parser must read an expanded expression. It is empty, and so is its result; or it holds a `,`
/// that is no separator of a function's arguments or an array's elements: pgf's weakest operator, which makes a list
/// `{a}{b}` (pgfmathparser.code.tex:903, :957-979; 2502.05373's `\pgfmathmax{12}{7}`).
pub(crate) fn needs_pgfs_parser(expression: &Tokens) -> bool {
  let tokens = expression.unlist_ref();
  let is =
    |t: &Token, c: char| t.get_catcode() == Catcode::OTHER && t.with_str(|s| s.starts_with(c));
  let brace = |t: &Token| matches!(t.get_catcode(), Catcode::BEGIN | Catcode::END);
  let space = |t: &Token| t.get_catcode() == Catcode::SPACE;
  if !tokens.iter().any(|t| is(t, ',')) {
    return tokens.iter().all(|t| space(t) || brace(t));
  }
  let mut open: Vec<Open> = Vec::new();
  let mut quoted = false;
  let mut last: Option<&Token> = None;
  let mut rest = tokens.iter().filter(|t| !space(t)).peekable();
  while let Some(t) = rest.next() {
    if is(t, '"') {
      quoted = !quoted;
    } else if quoted {
      continue;
    } else if is(t, '(') || is(t, '[') {
      // (a function's name is read up to its `(`)
      let readable = is(t, '(')
        && last.is_some_and(|name| {
          name.with_str(|s| s.starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_'))
        });
      open.push(Open {
        brace: false,
        readable,
        comma: false,
      });
    } else if t.get_catcode() == Catcode::BEGIN {
      let readable = last.is_none()
        || open.last().is_some_and(|o| o.brace || o.readable)
          && last.is_some_and(|l| l.get_catcode() == Catcode::BEGIN || is(l, '(') || is(l, ','));
      open.push(Open {
        brace: true,
        readable,
        comma: false,
      });
    } else if is(t, ')') || is(t, ']') || t.get_catcode() == Catcode::END {
      // (the first group is an array where it is the whole expression or is indexed)
      if let Some(group) = open.pop()
        && group.brace
        && group.comma
      {
        let read = match rest.peek() {
          None => group.readable,
          Some(next) => is(next, '[') || group.readable && !open.is_empty(),
        };
        if !read {
          return true;
        }
      }
    } else if is(t, ',') {
      match open.last_mut() {
        Some(group) if group.brace => group.comma = true,
        Some(group) if group.readable => {},
        _ => return true,
      }
    }
    last = Some(t);
  }
  false
}
