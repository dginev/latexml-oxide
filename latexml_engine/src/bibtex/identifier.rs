//! The identifier and address fields of a bibliography entry (`doi`, `isbn`, …, `url`): the address in them,
//! whatever TeX writes around it.

use super::*;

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
  let Some(markup) = read_markup(&value)? else {
    return Ok(value);
  };
  let identifier = match markup {
    // the identifier itself, an address after it: `10.1007/BFb0075584 (\url{…})`
    (Some(_), text) if text.starts_with(|c: char| c.is_ascii_digit()) => text
      .split_whitespace()
      .next()
      .unwrap_or_default()
      .to_string(),
    (Some(address), _) => identifier_data(&address),
    // a font or box command around the bare identifier (`\texttt{10.1093/…}`, `\mbox{https://doi.org/…}`: 2606.14559)
    (None, text) if opens_with_command(&value) => {
      static DOI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"10\.\d{4,9}/").unwrap());
      let start = DOI
        .find(&value)
        .map(|doi| doi.start())
        .or_else(|| address_start(&value));
      written_from(&value, start)?.unwrap_or(text)
    },
    _ => return Ok(value),
  };
  Ok(without_resolver(&identifier))
}

/// What `value` writes from `start` on, where that is one word: the identifier or address there, read without the commands
/// before it. A class's own `\small` sets lengths too, and what it assigns them is not the value's text (ifacconf.cls:162;
/// 2512.17680).
fn written_from(value: &str, start: Option<usize>) -> Result<Option<String>> {
  let Some(start) = start else {
    return Ok(None);
  };
  Ok(match read_markup(&value[start..])? {
    Some((None, tail)) if !tail.contains(char::is_whitespace) => Some(tail),
    _ => None,
  })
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
/// ([`identifier_in_markup`]), any other value kept to the character (`Verbatim`).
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
    Some((Some(address), _)) => address,
    Some((None, text)) => match address_start(&value) {
      None if is_address(&text) => text,
      start => written_from(&value, start)?.unwrap_or(value),
    },
    None => value,
  })
}

/// The X of a value that is one `\verb<c>X<c>` and nothing more, as GAP's citation has its address (1703.09276,
/// 1502.02314). `\verb http://x.org/h` (0810.0820) has no such delimiter: TeX's would be the `h`.
fn verb_argument(value: &str) -> Option<&str> {
  let rest = value.trim().strip_prefix(r"\verb")?;
  let rest = rest.strip_prefix('*').unwrap_or(rest);
  let delimiter = rest
    .chars()
    .next()
    .filter(|c| !c.is_alphabetic() && !c.is_whitespace() && *c != '*')?;
  let typed = rest.strip_prefix(delimiter)?.strip_suffix(delimiter)?;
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
  address_start(text) == Some(0) && !text.contains(char::is_whitespace)
}

/// Where the first web address of `text` starts.
fn address_start(text: &str) -> Option<usize> {
  static SCHEME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:https?|ftp)://").unwrap());
  SCHEME.find(text).map(|scheme| scheme.start())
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

/// `value` read as TeX, its macros expanded one level at a time up to the first command that reads an address
/// ([`VERBATIM_ARG_COMMANDS`]): that address, and the characters read before it, without groups and commands. `None` at
/// a `\verb`, whose argument is characters TeX prints: the value stays as it is spelled.
fn read_markup(value: &str) -> Result<Option<(Option<String>, String)>> {
  let tokens = tokenize_bib_field(TeXString::assembled(value.to_string()));
  // (an address inside an author's `\ifx…\else…\fi`: the conditional is put back closed)
  let _mark = StomachMark::take();
  // Nothing read here is executed: `\protect` says so, as in LaTeX's `\protected@edef`, and a size command stops at the
  // kernel's guard (latex.ltx:14103 `\@setfontsize`), where its `\@currsize` named it again without end (2512.17680).
  push_frame();
  let_i(&T_CS!("\\protect"), &T_CS!("\\@empty"), None);
  let read = reading_from_mouth(Mouth::default(), || {
    unread(tokens);
    let mut address = None;
    let mut text = String::new();
    let mut verb = false;
    while let Some(token) = read_token()? {
      let name = token.with_cs_name(|cs| cs.strip_prefix('\\').map(str::to_string));
      match (token.get_catcode(), name) {
        (Catcode::BEGIN | Catcode::END, _) => {},
        (Catcode::CS, Some(name)) if VERBATIM_ARG_COMMANDS.contains(&name.as_str()) => {
          address = read_address()?;
          break;
        },
        // an escaped character (`\_`) is the character; `\@setfontsize` is a command
        (Catcode::CS, Some(symbol))
          if symbol.chars().count() == 1 && !symbol.starts_with(char::is_alphabetic) =>
        {
          text.push_str(&symbol)
        },
        (Catcode::CS, _) if token.defined_as(&T_CS!("\\verb")) => {
          verb = true;
          break;
        },
        (Catcode::CS, _) => {
          if !expand_unexecuted(token)? {
            skip_assigned_name(&token)?;
          }
        },
        _ => text.push_str(&token.to_string()),
      }
    }
    while read_token()?.is_some() {}
    Ok((!verb).then(|| (address, text.trim().to_string())))
  });
  pop_frame()?;
  read
}

/// [`expand_once_partial`] of a token [`read_markup`] read. A command with an optional argument waits under its `\protect`
/// (LaTeX's `\@protected@testopt`); an author's own around an address is wanted open, and is expanded as if typeset.
fn expand_unexecuted(token: Token) -> Result<bool> {
  if expand_once_partial(token)? {
    return Ok(true);
  }
  let protect = T_CS!("\\protect");
  let_i(&protect, &T_CS!("\\@typeset@protect"), None);
  let expanded = expand_once_partial(token);
  let_i(&protect, &T_CS!("\\@empty"), None);
  expanded
}

/// Reads the operands of an assignment `token` makes as TeX reads them, unexpanded (tex.web §1215, §1218, §1221): what a
/// `\let` or a `\def` names there is no call of it.
fn skip_assigned_name(token: &Token) -> Result<()> {
  if !token.reads_next_unexpanded() {
    return Ok(());
  }
  read_non_space()?;
  if token.defined_as(&T_CS!("\\let")) {
    if read_non_space()? == Some(T_OTHER!("=")) && read_token()? == Some(T_SPACE!()) {
      read_token()?;
    }
  } else if token.defined_as(&T_CS!("\\futurelet")) {
    read_token()?;
  } else if ["\\def", "\\edef", "\\gdef", "\\xdef"]
    .iter()
    .any(|definer| token.defined_as(&T_CS!(*definer)))
  {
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
