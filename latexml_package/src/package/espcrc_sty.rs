use std::collections::HashSet;

use crate::prelude::*;

/// The last author list gave its addresses to the queue.
const LIFTED: &str = "lx_espcrc_lifted";

/// The mark of the `n`th address of a list (espcrc1.sty:162 `\def\theaddress{\alph{address}}`; `aa` past its 26).
fn address_letter(n: usize) -> String {
  let letter = |n: usize| char::from(b'a' + (n % 26) as u8);
  if n < 26 {
    letter(n).to_string()
  } else {
    s!("{}{}", letter(n / 26 - 1), letter(n))
  }
}

/// The `[key]` at `at`, spaces before it skipped as `\@ifnextchar` skips them, and where it ends.
fn read_key(tokens: &[Token], mut at: usize) -> Option<(String, usize)> {
  while tokens
    .get(at)
    .is_some_and(|t| t.get_catcode() == Catcode::SPACE)
  {
    at += 1;
  }
  if tokens.get(at) != Some(&T_OTHER!("[")) {
    return None;
  }
  let mut end = at + 1;
  while end < tokens.len() && tokens[end] != T_OTHER!("]") {
    end = tokens_unit_end(tokens, end);
  }
  let key = Tokens::new(tokens[at + 1..end.min(tokens.len())].to_vec()).to_string();
  Some((key, (end + 1).min(tokens.len())))
}

/// Whether a macro that `list` names holds a control sequence `is_address`, in its body or in those of the macros named
/// there (`\newcommand\ad[1]{\address{#1}}`).
fn hides_address(list: &[Token], is_address: impl Fn(&Token) -> bool) -> bool {
  let mut seen: HashSet<Token> = HashSet::new();
  let mut todo: Vec<Token> = list.iter().copied().filter(|t| !is_address(t)).collect();
  while let Some(t) = todo.pop() {
    if !t.get_catcode().is_active_or_cs() || !seen.insert(t) {
      continue;
    }
    if is_address(&t) {
      return true;
    }
    if let Some(Stored::Expandable(defn)) = lookup_meaning(&t)
      && !defn.get_origin().is_latexml_owned()
      && let Some(ExpansionBody::Tokens(body)) = defn.get_expansion()
    {
      todo.extend_from_slice(body.unlist_ref());
    }
  }
  false
}

/// An author list with a keyed address or mark, each `\address` replaced by the mark it prints beside the name
/// (espcrc1.sty:165-177: `\address` steps the counter and calls `\addressmark`), and the addresses, each labelled by its
/// mark, to queue after the list. `None` for a list without a key: its addresses stand under the names where typed.
fn lift_addresses(tokens: &[Token]) -> Option<(Vec<Token>, Vec<Token>)> {
  let is_address = |t: &Token| x_equals(t, &T_CS!("\\lx@espcrc@address"));
  let is_mark = |t: &Token| x_equals(t, &T_CS!("\\lx@espcrc@addressmark"));
  let mut keyed = false;
  // (each address's key, in order: the `n`th's mark is `address_letter(n)`)
  let mut keys: Vec<Option<String>> = Vec::new();
  for (at, t) in tokens.iter().enumerate() {
    if is_address(t) || is_mark(t) {
      let key = read_key(tokens, at + 1).map(|(key, _)| key);
      keyed |= key.is_some();
      if is_address(t) {
        keys.push(key);
      }
    }
  }
  if !keyed {
    return None;
  }
  // (the last address may be one a macro prints, which has no letter here: a bare mark names none)
  let hidden = hides_address(tokens, is_address);
  let mut list = Vec::with_capacity(tokens.len());
  let mut contacts = Vec::new();
  let mut typed = 0;
  let mut at = 0;
  while let Some(t) = tokens.get(at) {
    let address = is_address(t);
    if !address && !is_mark(t) {
      list.push(*t);
      at += 1;
      continue;
    }
    let key = read_key(tokens, at + 1);
    at = key.as_ref().map_or(at + 1, |(_, end)| *end);
    // (a mark is its key's last address so far, else the one typed after it; without a key the last address,
    // `\theaddress`; a key no address has marks nothing, :178 `\csname mkad@#1\endcsname`: hep-ex0111075)
    let n = match key {
      _ if address => Some(typed),
      Some((key, _)) => {
        let named = |k: &Option<String>| k.as_ref() == Some(&key);
        let earlier = keys[..typed].iter().rposition(named);
        earlier.or_else(|| keys.iter().position(named))
      },
      None if hidden => None,
      None => typed.checked_sub(1),
    };
    let Some(letter) = n.map(address_letter) else {
      continue;
    };
    // (:163 `\@makeadmark`: `\hbox{$^{\rm #1}$}`)
    list.extend(mouth::tokenize_internal(TeXString::assembled(s!("$^{{{letter}}}$"))).unlist());
    if address {
      let (text, end) = tokens_read_argument(tokens, at);
      at = end;
      typed += 1;
      contacts.extend(labelled_address(&letter, text));
    }
  }
  Some((list, contacts))
}

/// The contact of the address `text`, for the authors marked `letter`.
fn labelled_address(letter: &str, text: Vec<Token>) -> Vec<Token> {
  let mut call = mouth::tokenize_internal(TeXString::assembled(s!(
    "\\lx@add@contact[role=address,annotate=1,label={{affiliation:{letter}}}]"
  )))
  .unlist();
  call.push(T_BEGIN!());
  call.extend(text);
  call.push(T_END!());
  call
}

#[rustfmt::skip]
LoadDefinitions!({
  DefMacro!("\\address[]{}", "\\lx@add@address{#2}");
  // espcrc1.sty:176-179 `\addressmark[<key>]` prints the mark of the `\address[<key>]` named: in an author list the
  // key links the author to that address (hep-lat0409072, cond-mat0207346, hep-lat0409145, astro-ph0207534,
  // hep-ph0610439; KNOWN_PERL_ERRORS #1122). Elsewhere the binding prints no address marks.
  DefPrimitive!("\\lx@author@before", {
    let author = T_CS!("\\@author");
    let list = lookup_definition(&author)?.and_then(|defn| match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) => Some(body.clone()),
      _ => None,
    });
    let mut contacts = Vec::new();
    // (a second `\author` replaces the first, its addresses with it)
    if lookup_bool(LIFTED) {
      contacts = mouth::tokenize_internal("\\lx@clear@frontmatter{ltx:contact}[role=address]").unlist();
    }
    let lifted = list.and_then(|list| lift_addresses(list.unlist_ref()));
    assign_value(LIFTED, lifted.is_some(), Some(Scope::Global));
    if let Some((list, addresses)) = lifted {
      def_macro(author, None, Tokens::new(list), None)?;
      contacts.extend(addresses);
    }
    def_macro(T_CS!("\\lx@espcrc@addresses"), None, Tokens::new(contacts), None)?;
  });
  RawTeX!(r"\let\lx@espcrc@author@after\lx@author@after
\def\lx@author@after#1{\lx@espcrc@author@after{#1}\lx@espcrc@addresses}
\let\lx@espcrc@addresses\@empty");
  DefMacro!("\\lx@espcrc@nomark", "");
  DefMacro!("\\addressmark[]", "\\lx@espcrc@nomark");
  // (the class's meanings, which `lift_addresses` reads, not a document's own `\address`)
  Let!("\\lx@espcrc@address", "\\address");
  Let!("\\lx@espcrc@addressmark", "\\addressmark");
  DefMacro!("\\addresstext{}{}", "#2");
  DefMacro!("\\filedate",    "24 November 1993");
  DefMacro!("\\fileversion", "v2.6");
  NewCounter!("address");
  DefMacro!("\\theaddress", "\\alph{address}");
  // The 2004 Elsevier CRC styles (espcrc1.sty / espcrc2.sty v1.2, 2004/02/24, spepping; the copy 0906.2868 and
  // hep-ph0610015 ship, espcrc1.sty:27-31) read the version stamp off an RCS `$Id$` keyword: `\readRCS
  // $Id: espcrc2.tex,v 1.2 2004/02/24 11:22:11 spepping Exp $` sets `\filename`, `\fileversion` and `\filedate`, which
  // the template's `\ProvidesFile{espcrc2.tex}[\filedate \space v\fileversion …]` then prints into the log. Delimited
  // by math shifts, so without it the `$Id …$` became preamble math (hep-ex0506002, hep-ph0506127, hep-ex0610011).
  RawTeX!(r"\def\readRCS$#1: #2 #3 #4 #5${\def\filename{#2}\def\fileversion{#3}\def\filedate{#4}}");
  // espcrc1.sty:156-159: `\runtitle` / `\runauthor` store the running heads `\ps@crcheadings` (:232-236, the
  // `headings` option) prints; `\maketitle` falls back to `\@title` / `\@author` (:133-134). Print furniture, so
  // stored and never typeset (astro-ph0610654, cond-mat0610259, hep-ex0506002, hep-ex0610011).
  RawTeX!(r"\def\runtitle#1{\gdef\@runtitle{#1}}
\def\runauthor#1{\gdef\@runauthor{#1}}
\let\@runauthor\relax
\let\@runtitle\relax");
});
