//! The identifier and address fields of a bibliography entry (`doi`, `isbn`, …, `url`): the address in them,
//! whatever TeX writes around it.

use super::*;
use crate::frontmatter_stores::layout;

/// An identifier field's value (`doi`, `isbn`, `issn`, `lccn`, `pii`, `crossref`: the `Semiverbatim` handlers) as
/// the identifier itself: TeX's escapes and grouping braces are not part of it. BibTeX counts every brace, escaped or
/// not, so MathSciNet's DOI `10.1007/978-3-642-29849-3\{_}10` (its `url` reads `…3_10`) is balanced for BibTeX — but
/// the `Semiverbatim` reader takes `\{` for a control symbol, and the `}` after `_` ended the argument, a stray `}`
/// in the entry (2601.01900, 2511.01040, 2601.01772; 74 papers, all 2511+). An escape's backslash (`\_`, `\{`, `\&`)
/// and every brace are dropped, so `\{_}`, `{\_}` and `\_` all read `_`. A value holding a control word is markup
/// around the identifier (`\href{https://doi.org/…}{…}`, `\url{…}`) and is passed as it is: [`identifier_in_markup`].
/// `url` (`Verbatim`) keeps its characters. Guard: `06_cluster_bibliography::bib_doi_with_escaped_brace`.
pub(super) fn identifier_data(value: &str) -> String {
  let mut rest = value.chars().peekable();
  while let Some(c) = rest.next() {
    if c == '\\' && rest.peek().is_some_and(|next| next.is_ascii_alphabetic()) {
      return value.to_string();
    }
  }
  let mut out = String::with_capacity(value.len());
  let mut chars = value.chars().peekable();
  while let Some(c) = chars.next() {
    match c {
      '\\' if chars.peek().is_none_or(|next| !next.is_ascii_alphabetic()) => {},
      '{' | '}' => {},
      _ => out.push(c),
    }
  }
  out
}

/// [`identifier_data`]'s value with the markup an author puts around an identifier read off it: `\doi{X}`, `\url{X}`,
/// `\href{X}{Y}` hold it in their first argument, also behind the author's own macro (`\DOI`, 79 fields of 1504.03674;
/// 1605.09748), and a DOI's address is the DOI. doi.sty's `\doi` run by our identifier reader looped (1608.05394,
/// 1711.09878, 1805.12540).
pub(super) fn identifier_in_markup(value: String) -> Result<String> {
  if holds_no_word(&value) {
    return Ok(without_resolver(&value));
  }
  let Some(read) = read_markup(&value)? else {
    return Ok(value);
  };
  let identifier = match read.address {
    // the identifier itself, an address after it: `10.1007/BFb0075584 (\url{…})`
    Some(_) if read.text.starts_with(|c: char| c.is_ascii_digit()) => read
      .text
      .split_whitespace()
      .next()
      .unwrap_or_default()
      .to_string(),
    Some(address) => identifier_data(&address),
    // a font or box command around the bare identifier (`\texttt{10.1093/…}`, `\mbox{https://doi.org/…}`: 2606.14559)
    None if opens_with_command(&value) && !read.lossy => read.text,
    None => return Ok(value),
  };
  Ok(without_resolver(&identifier))
}

/// The DOI behind the resolver's address or the label an author writes before it (`https://doi.org/10.…`,
/// `http://doi.acm.org/10.…`, `doi:10.…`): the link adds the resolver itself. Any other identifier as it is.
fn without_resolver(identifier: &str) -> String {
  static RESOLVER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
      r"(?i)^\s*(?:doi:?\s*)?(?:(?:https?://|(?:dx\.|www\.)?doi\.org/)\S*?)?(10\.\d{4,9}/)",
    )
    .unwrap()
  });
  RESOLVER.replace(identifier, "$1").into_owned()
}

/// A `url` field's address: `\url{X}`, `\href{X}{Y}`, `\verb+X+` or a font command around it taken off
/// ([`identifier_in_markup`]). The address is taken only where the reading loses nothing (no word beside it, no
/// command of unknown print in it); any other value is kept to the character (`Verbatim`), as TeX prints it.
pub(super) fn url_in_markup(value: String) -> Result<String> {
  if let Some(typed) = verb_argument(&value) {
    let address = without_parentheses(typed.trim());
    return Ok(if is_address(address) {
      address.to_string()
    } else {
      value
    });
  }
  if holds_no_word(&value) || !opens_with_command(&value) {
    return Ok(value);
  }
  Ok(match read_markup(&value)? {
    Some(Reading { address: Some(address), .. }) => address,
    Some(read) if !read.lossy && !read.beside && is_address(&read.text) => read.text,
    _ => value,
  })
}

/// The X of a value that is one `\verb<c>X<c>` and nothing more, as GAP's citation has its address (1703.09276,
/// 1502.02314). `\verb http://x.org/h` (0810.0820) has no such delimiter: TeX's would be the `h`.
fn verb_argument(value: &str) -> Option<&str> {
  static VERB: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?s)^\\verb\*?([^\pL\s*])(.*)$").unwrap());
  let parts = VERB.captures(value.trim())?;
  let delimiter = parts.get(1)?.as_str();
  let typed = parts.get(2)?.as_str().strip_suffix(delimiter)?;
  (!typed.contains(delimiter)).then_some(typed)
}

/// `text` without the one pair of parentheses around the whole of it, where it has one.
fn without_parentheses(text: &str) -> &str {
  let Some(inner) = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')) else {
    return text;
  };
  let mut depth = 0i32;
  let closes_within = inner.chars().any(|c| {
    depth += i32::from(c == '(') - i32::from(c == ')');
    depth < 0
  });
  if closes_within { text } else { inner.trim() }
}

/// Whether `text` is an address and nothing beside it.
fn is_address(text: &str) -> bool {
  static ADDRESS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(?:https?|ftp)://\S+$").unwrap());
  ADDRESS.is_match(text)
}

/// (`{\tt X}` too: BibTeX counts the braces, the command is the value's first all the same)
fn opens_with_command(value: &str) -> bool {
  value
    .trim_start_matches(|c: char| c == '{' || c.is_whitespace())
    .starts_with('\\')
}

fn holds_no_word(value: &str) -> bool {
  let mut pairs = value.split('\\').skip(1);
  pairs.all(|rest| !rest.starts_with(|c: char| c.is_ascii_alphabetic()))
}

/// What [`read_markup`] finds in a field's value.
#[derive(Default)]
struct Reading {
  /// the argument of the first command that reads an address ([`VERBATIM_ARG_COMMANDS`])
  address: Option<String>,
  /// the characters before it, as they would be typeset
  text:    String,
  /// a command stood in the text whose print is not known here
  lossy:   bool,
  /// something stands beside the text: a command's own print before it, or what follows the group it began in
  /// (`\texttt{http://a.org}.`)
  beside:  bool,
}

/// `value` read as TeX, its macros expanded one level at a time up to the first command that reads an address. `None` at
/// a `\verb`, whose argument is characters TeX prints: the value stays as it is spelled.
fn read_markup(value: &str) -> Result<Option<Reading>> {
  let tokens = tokenize_bib_field(TeXString::assembled(value.to_string()));
  // (an address inside an author's `\ifx…\else…\fi`: the conditional is put back closed)
  let _mark = StomachMark::take();
  // Nothing read here is executed: `\protect` says so, as in LaTeX's `\protected@edef`, and a size command stops at the
  // kernel's guard (latex.ltx:14103 `\@setfontsize`), where its `\@currsize` named it again without end (2512.17680).
  push_frame();
  let_i(&T_CS!("\\protect"), &T_CS!("\\@empty"), None);
  let read = reading_from_mouth(Mouth::default(), || {
    unread(tokens);
    let mut read = Reading::default();
    let mut opened = HashMap::default();
    let (mut verb, mut closed) = (false, false);
    // the open groups, and those the text began in
    let (mut depth, mut start) = (0i32, 0i32);
    while let Some(token) = read_token()? {
      let begun = !read.text.trim().is_empty();
      let step = group_step(&token);
      if step != 0 {
        depth += step;
        closed |= begun && depth < start;
        continue;
      }
      let printed = match (token.get_catcode(), command_name(&token)) {
        (Catcode::CS, Some(name)) if reads_an_address(&name) => {
          read.address = read_address()?;
          break;
        },
        (Catcode::CS, Some(name)) => {
          if token.defined_as(&T_CS!("\\verb")) {
            verb = true;
            break;
          }
          if name.chars().all(|c| !c.is_alphabetic() && c != '@') {
            printed_by_symbol(&name)?
          } else if let Some(printed) = printed_by(&token)? {
            Some(printed)
          } else if prints_nothing(&token)? {
            continue;
          } else if opens_without_end(&token, &mut opened) {
            None
          } else if expand_unexecuted(token)? {
            continue;
          } else if token.reads_next_unexpanded() {
            skip_assigned_name(&token)?;
            read.lossy |= begun;
            continue;
          } else if begun {
            None
          } else {
            // (`\mbox{X}`: the argument is read on as text; `\LaTeX` has none)
            read.beside |= lookup_definition(&token)?
              .and_then(|command| command.get_parameters().map(Parameters::get_num_args))
              .unwrap_or(0)
              == 0;
            continue;
          }
        },
        (Catcode::MATH, _) => raised_tilde()?,
        _ => Some(token.to_string()),
      };
      let Some(printed) = printed else {
        read.lossy = true;
        continue;
      };
      if !begun {
        start = depth;
      }
      read.beside |= closed && !printed.trim().is_empty();
      read.text.push_str(&printed);
    }
    while read_token()?.is_some() {}
    read.text = read.text.trim().to_string();
    Ok((!verb).then_some(read))
  });
  pop_frame()?;
  read
}

/// The name of a control sequence, without its backslash.
fn command_name(token: &Token) -> Option<String> {
  token.with_cs_name(|cs| cs.strip_prefix('\\').map(str::to_string))
}

/// Whether the command `name` reads an address as its argument.
fn reads_an_address(name: &str) -> bool { VERBATIM_ARG_COMMANDS.contains(&name) }

/// Whether [`printed_by_symbol`] knows the print of the control symbol `name`, which reads nothing after it.
fn is_printed_symbol(name: &str) -> bool {
  matches!(name, "_" | "#" | "%" | "&" | "$" | "{" | "}" | "-" | "/")
}

/// The text of a control symbol: an escaped character, a tilde or circumflex on nothing, a permission to break the line.
/// None of them is expanded: the kernel's robust `\-` calls itself where `\protect` is not LaTeX's own.
fn printed_by_symbol(symbol: &str) -> Result<Option<String>> {
  Ok(match symbol {
    "-" | "/" => Some(String::new()),
    _ if is_printed_symbol(symbol) => Some(symbol.to_string()),
    "~" | "^" => {
      let under = read_arg(ExpansionLevel::Off)?.to_string();
      under.trim().is_empty().then(|| symbol.to_string())
    },
    _ => None,
  })
}

/// The rest of the formula a `$` opened, where it is the `\sim` written for a tilde.
fn raised_tilde() -> Result<Option<String>> {
  let formula = read_until(&Tokens!(T_MATH!()))?.unwrap_or_default();
  Ok(match formula.unlist_ref().as_slice() {
    [symbol] if symbol.defined_as(&T_CS!("\\sim")) => Some("~".to_string()),
    _ => None,
  })
}

/// The text a command prints by itself, where that is known: a `\char`, a text symbol (`\textunderscore`).
fn printed_by(token: &Token) -> Result<Option<String>> {
  if token.defined_as(&T_CS!("\\char")) {
    let code = u8::try_from(read_number()?.value_of()).ok();
    return Ok(
      code
        .filter(u8::is_ascii_graphic)
        .map(|code| char::from(code).to_string()),
    );
  }
  Ok(text_symbol(token))
}

/// The text of a text symbol (`\textunderscore`).
fn text_symbol(token: &Token) -> Option<String> {
  with_meaning(token, |meaning| match meaning {
    Some(Stored::Primitive(symbol)) => match symbol.replacement {
      Some(PrimitiveBody::String(text)) => Some(with(text, str::to_string)),
      _ => None,
    },
    _ => None,
  })
}

/// The number of operands of a `token` that prints nothing and may have an optional one first, `None` for any other.
fn operands_without_print(token: &Token) -> Option<usize> {
  let is = |name: &str| token.defined_as(&T_CS!(name));
  Some(if is("\\usefont") {
    4
  } else if is("\\fontsize") {
    2
  } else if is("\\color")
    || is("\\fcolorbox")
    || is("\\pagecolor")
    || is("\\fontfamily")
    || is("\\fontseries")
    || is("\\fontshape")
    || is("\\fontencoding")
  {
    1
  } else if is("\\allowbreak") || is("\\linebreak") || is("\\nolinebreak") {
    0
  } else {
    return None;
  })
}

/// Whether `token` prints nothing, its operands read: a permission to break the line, a colour, a font or a size.
fn prints_nothing(token: &Token) -> Result<bool> {
  let Some(operands) = operands_without_print(token) else {
    return Ok(layout(token));
  };
  read_optional(None)?;
  if token.defined_as(&T_CS!("\\fcolorbox")) {
    // (the frame's colour, then the ground's with a model of its own: xcolor.sty:822)
    read_arg(ExpansionLevel::Off)?;
    read_optional(None)?;
  }
  for _ in 0..operands {
    read_arg(ExpansionLevel::Off)?;
  }
  Ok(true)
}

/// 1 where `token` opens a group, -1 where it closes one, by its meaning (`{` is `\bgroup`), 0 for any other.
fn group_step(token: &Token) -> i32 {
  let is = |name: &str| x_equals(token, &T_CS!(name));
  i32::from(is("\\bgroup") || is("\\begingroup")) - i32::from(is("\\egroup") || is("\\endgroup"))
}

/// How often [`read_markup`] opens one name. A command that names itself without end is then one of unknown print (an
/// assignment passed over may be what ends it), before the gullet's own limit on repeats
/// ([`cycle_guard::REPEAT`](latexml_core::cycle_guard::REPEAT)) is a Fatal.
const MAX_OPENINGS: usize = 50;

fn opens_without_end(token: &Token, opened: &mut HashMap<SymStr, usize>) -> bool {
  let times = opened.entry(token.text).or_default();
  *times += 1;
  *times > MAX_OPENINGS
}

/// [`expand_once`] of a token [`read_markup`] read, a protected command only where it does nothing but expand to text
/// ([`only_expands`]). Any other stays closed, and the reading goes on in its arguments: nothing here is executed, and a
/// case changer's assignments, passed over, left neither the DOI nor the bibliography.
fn expand_unexecuted(token: Token) -> Result<bool> {
  let stays_closed = lookup_definition(&token)?
    .is_some_and(|command| command.is_protected() && !only_expands(&token, &mut Vec::new()));
  if stays_closed {
    Ok(false)
  } else {
    expand_once(token)
  }
}

/// Whether all that `token` may expand to, its macros opened each once (`seen`), is text whose print [`read_markup`] knows,
/// in boxes, colours and fonts, with each argument in it: no assignment, no register, no code of ours. Nothing is expanded.
fn only_expands(token: &Token, seen: &mut Vec<Token>) -> bool {
  if token.defined_as(&T_MATH!()) {
    return false;
  }
  if !token.is_active_or_cs() || seen.contains(token) {
    return true;
  }
  seen.push(*token);
  // (`\expandafter\egroup\fi` ends each `\textbf`)
  if command_name(token).is_some_and(|name| reads_an_address(&name) || is_printed_symbol(&name))
    || layout(token)
    || group_step(token) != 0
    || operands_without_print(token).is_some()
    || token.defined_as(&T_CS!("\\expandafter"))
  {
    return true;
  }
  let Ok(Some(command)) = lookup_definition(token) else {
    return false;
  };
  if command.get_conditional_type().is_some() {
    return true;
  }
  if command.is_expandable() {
    return match command.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => {
        let pieces = body.substitution_plan();
        (1..=command.get_num_args()).all(|n| pieces.contains(&BodyPiece::Parameter(n)))
          && body.unlist_ref().iter().all(|t| only_expands(t, seen))
      },
      Some(ExpansionBody::Closure(_)) => false,
      // (an empty body: `\protect` here)
      None => command.get_num_args() == 0,
    };
  }
  // (a font command or a box: what it prints is its argument)
  command.declared_font().is_some()
    || command
      .declared_mode()
      .is_some_and(|declared| declared.mode == Some(pin!("restricted_horizontal")))
    || text_symbol(token).is_some()
}

/// Reads the operands of an assignment `token` makes as TeX reads them, unexpanded (tex.web §1215, §1218, §1221): what a
/// `\let` or a `\def` names there is no call of it.
fn skip_assigned_name(token: &Token) -> Result<()> {
  let is = |name: &str| token.defined_as(&T_CS!(name));
  read_non_space()?;
  if is("\\let") {
    skip_spaces()?;
    if if_next(T_OTHER!("="))? {
      read_token()?;
      skip_one_space(false)?;
    }
    read_token()?;
  } else if is("\\futurelet") {
    read_token()?;
  } else if is("\\def") || is("\\edef") || is("\\gdef") || is("\\xdef") {
    read_until_brace()?;
    read_arg(ExpansionLevel::Off)?;
  }
  Ok(())
}

/// The address after a [`VERBATIM_ARG_COMMANDS`] command: `{X}` after hyperref's `[options]`, or url.sty's `|X|`.
fn read_address() -> Result<Option<String>> {
  read_optional(None)?;
  if if_next(T_BEGIN!())? {
    return Ok(Some(read_arg(ExpansionLevel::Off)?.to_string()));
  }
  let Some(delimiter) = read_token()? else {
    return Ok(None);
  };
  Ok(read_until(&Tokens!(delimiter))?.map(|address| address.to_string()))
}
