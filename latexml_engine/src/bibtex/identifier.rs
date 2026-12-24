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
  let identifier = match read_markup(&value)? {
    // the identifier itself, an address after it: `10.1007/BFb0075584 (\url{…})`
    (Some(_), text) if text.starts_with(|c: char| c.is_ascii_digit()) => text
      .split_whitespace()
      .next()
      .unwrap_or_default()
      .to_string(),
    (Some(address), _) => identifier_data(&address),
    // a font or box command around the bare identifier (`\texttt{10.1093/…}`, `\mbox{https://doi.org/…}`: 2606.14559)
    (None, text) if opens_with_command(&value) => text,
    _ => return Ok(value),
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

/// A `url` field's address: `\url{X}` or `\href{X}{Y}` around it taken off ([`identifier_in_markup`]), any other value
/// kept to the character (`Verbatim`).
pub(super) fn url_in_markup(value: String) -> Result<String> {
  if holds_no_word(&value) || !opens_with_command(&value) {
    return Ok(value);
  }
  Ok(read_markup(&value)?.0.unwrap_or(value))
}

fn opens_with_command(value: &str) -> bool { value.trim_start().starts_with('\\') }

fn holds_no_word(value: &str) -> bool {
  let mut pairs = value.split('\\').skip(1);
  pairs.all(|rest| !rest.starts_with(|c: char| c.is_ascii_alphabetic()))
}

/// `value` read as TeX, its macros expanded one level at a time up to the first command that reads an address
/// ([`VERBATIM_ARG_COMMANDS`]): that address, and the characters read before it, without groups and commands.
fn read_markup(value: &str) -> Result<(Option<String>, String)> {
  let tokens = tokenize_bib_field(TeXString::assembled(value.to_string()));
  // (an address inside an author's `\ifx…\else…\fi`: the conditional is put back closed)
  let _mark = StomachMark::take();
  reading_from_mouth(Mouth::default(), || {
    unread(tokens);
    let mut address = None;
    let mut text = String::new();
    while let Some(token) = read_token()? {
      let name = token.with_cs_name(|cs| cs.strip_prefix('\\').map(str::to_string));
      match (token.get_catcode(), name) {
        (Catcode::BEGIN | Catcode::END, _) => {},
        (Catcode::CS, Some(name)) if VERBATIM_ARG_COMMANDS.contains(&name.as_str()) => {
          address = read_address()?;
          break;
        },
        // an escaped character (`\_`) is the character
        (Catcode::CS, Some(symbol)) if !symbol.starts_with(char::is_alphabetic) => {
          text.push_str(&symbol)
        },
        (Catcode::CS, _) => {
          expand_once_partial(token)?;
        },
        _ => text.push_str(&token.to_string()),
      }
    }
    while read_token()?.is_some() {}
    Ok((address, text.trim().to_string()))
  })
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
