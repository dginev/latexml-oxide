//! Commands that are native here (constructors, primitives) and macros in TeX: what one expansion of such a command
//! gives, and whether a macro still runs one.

use std::{collections::VecDeque, rc::Rc};

use rustc_hash::FxHashSet;

use super::{Definition, ExpansionBody, expandable::Expandable, origin::DefinitionOrigin};
use crate::{
  common::{arena::SymStr, error::Result, store::Stored},
  gullet,
  mouth::Mouth,
  state::*,
  token::{Catcode, Token},
  tokens::Tokens,
};

/// How many names [`runs`] visits at most: a wrapper calls the command it saved within a step or two.
const RUNS_LIMIT: usize = 256;

/// Does the macro `cs` run a command `native` accepts, itself or through the macros of its body that `through` accepts?
/// `\begin{X}` runs `\X`, `\end{X}` runs `\endX`, but where the environment has a `\begin{X}`, `\end{X}` of its own.
pub fn runs(
  cs: &Token,
  through: impl Fn(&Expandable) -> bool,
  native: impl Fn(&Token) -> bool,
) -> bool {
  meets(cs, through, |t, _| t.is_active_or_cs() && native(t))
}

/// Does `stops` accept a token of the macro `cs`, or of the macros it runs that `through` accepts? It is given a character
/// (a `$`) as it stands or the command that is run, and the tokens after it.
pub fn meets(
  cs: &Token,
  through: impl Fn(&Expandable) -> bool,
  stops: impl Fn(&Token, &[Token]) -> bool,
) -> bool {
  let mut seen: FxHashSet<SymStr> = FxHashSet::default();
  let mut pending = VecDeque::from([*cs]);
  while let Some(current) = pending.pop_front() {
    let Some(Stored::Expandable(defn)) = lookup_meaning(&current) else {
      continue;
    };
    if !through(&defn) {
      continue;
    }
    let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
      continue;
    };
    let body = body.unlist_ref();
    for (i, t) in body.iter().enumerate() {
      let rest = &body[i + 1..];
      if !t.is_active_or_cs() {
        if stops(t, rest) {
          return true;
        }
        continue;
      }
      let t = &named_command(t, rest).unwrap_or(*t);
      if stops(t, rest) {
        return true;
      }
      if seen.len() < RUNS_LIMIT && seen.insert(t.get_cs_name()) {
        pending.push_back(*t);
      }
    }
  }
  false
}

/// The command that `cs`, with what follows it, names by text: `\begin{X}` and `\end{X}`, `\csname X\endcsname` (a saved
/// `\csname oldalign*\endcsname`; environ.sty's `\csname env@X@process\endcsname`), and the `\X` of a
/// `\NewDocumentEnvironment`, whose code is `\environment X code`; its end's is `\environment X end aux `, which the same
/// name without the space runs, a command only `\begin{X}` defines (latex.ltx:1990-1995, :2072-2103).
fn named_command(cs: &Token, rest: &[Token]) -> Option<Token> {
  if cs.defined_as(&T_CS!("\\csname")) {
    let end = rest
      .iter()
      .position(|t| t.defined_as(&T_CS!("\\endcsname")))?;
    return Some(T_CS!(format!("\\{}", text_of(&rest[..end])?)));
  }
  if names_its_argument(cs) {
    return Some(T_CS!(format!("\\{}", text_of(braced(rest)?.0)?)));
  }
  let is_begin = cs.defined_as(&T_CS!("\\begin"));
  let is_document_environment = cs.defined_as(&T_CS!("\\__cmd_start_env:nnnnn"));
  if !is_begin && !is_document_environment && !cs.defined_as(&T_CS!("\\end")) {
    // (`\csname` left it `\relax`)
    if !cs.defined_as(&T_CS!("\\relax")) {
      return None;
    }
    let code = T_CS!(cs.with_cs_name(|name| format!("{name} ")));
    return Some(code).filter(has_meaning);
  }
  let (first, rest) = braced(rest)?;
  if is_document_environment {
    let name = text_of(braced(rest)?.0)?;
    return Some(T_CS!(format!("\\environment {name} code")));
  }
  let name = text_of(first)?;
  let (own, bare) = if is_begin {
    (format!("\\begin{{{name}}}"), format!("\\{name}"))
  } else {
    (format!("\\end{{{name}}}"), format!("\\end{name}"))
  };
  let own = T_CS!(own);
  Some(if has_meaning(&own) { own } else { T_CS!(bare) })
}

/// Is `cs` a macro that runs `\csname #1\endcsname`: `\@nameuse` (latex.ltx), etoolbox's `\csuse` (etoolbox.sty:923-926),
/// which asks `\ifcsname` first?
fn names_its_argument(cs: &Token) -> bool {
  let Some(Stored::Expandable(defn)) = lookup_meaning(cs) else {
    return false;
  };
  let Some(ExpansionBody::Tokens(body)) = defn.get_expansion() else {
    return false;
  };
  let is = |t: &Token, cs: &str| t.defined_as(&T_CS!(cs));
  let body = body.unlist_ref();
  if !matches!(body.first(), Some(t) if is(t, "\\csname") || is(t, "\\ifcsname")) {
    return false;
  }
  let body: Vec<_> = body.iter().filter(|t| !is(t, "\\expandafter")).collect();
  body.windows(3).any(|part| {
    is(part[0], "\\csname") && part[1].get_catcode() == Catcode::ARG && is(part[2], "\\endcsname")
  })
}

/// The braced argument `tokens` begin with, and what follows it.
fn braced(tokens: &[Token]) -> Option<(&[Token], &[Token])> {
  let mut depth = 0;
  let end = tokens.iter().position(|t| {
    depth += t.group_step();
    depth <= 0
  })?;
  (end > 0).then(|| (&tokens[1..end], &tokens[end + 1..]))
}

/// The text of `tokens` where they are characters only.
fn text_of(tokens: &[Token]) -> Option<String> {
  (!tokens.iter().any(|t| t.is_active_or_cs()))
    .then(|| tokens.iter().map(Token::to_string).collect())
}

/// Is `cs` a macro of the document's or of a raw file that adds to a native command, running it still (one of the names
/// `own`, or a copy of one)? Such a macro runs as in TeX; one that writes the command again with TeX's own boxes would
/// lose the native markup. `itself` is what runs `cs` again (`\begin{X}` for `\X`): no copy of what `cs` was.
pub fn adds_to_native(cs: &Token, own: &[Token], itself: Option<Token>) -> bool {
  runs(
    cs,
    |defn| !defn.origin.is_latexml_owned(),
    |t| {
      t != cs
        && Some(*t) != itself
        && (own.contains(t) || own_name(t).is_some_and(|name| own.contains(&name)))
    },
  )
}

/// The name LaTeXML's own command has that `token` means, itself or a copy of it.
pub fn own_name(token: &Token) -> Option<Token> {
  let (name, origin) = command_meant(token)?;
  origin.is_latexml_owned().then_some(name)
}

/// The command that `token` means, itself or a copy of it (`\let`): the name it was defined under, and by whom.
pub fn command_meant(token: &Token) -> Option<(Token, DefinitionOrigin)> {
  with_meaning(token, |meaning| match meaning {
    Some(Stored::Constructor(c)) => Some((c.cs, c.origin)),
    Some(Stored::Primitive(p)) => Some((p.cs, p.origin)),
    Some(Stored::Expandable(e)) => Some((e.cs, e.origin)),
    _ => None,
  })
}

/// The name expl3 keeps TeX's own primitive `name` under, `\tex_<name>:D` (expl3-code.tex:278-1339: `\/`, `\-` and `\ `
/// spelled out, `\ifpdfprimitive` as `\tex_ifprimitive:D`).
pub fn saved_primitive(name: &str) -> Option<Token> {
  let saved = match name {
    "/" => "italiccorrection",
    "-" => "hyphen",
    " " => "space",
    name => name,
  };
  let known = |saved: &str| Token::try_cs(format!("\\tex_{saved}:D")).filter(has_meaning);
  known(saved).or_else(|| known(&saved.replacen("pdf", "", 1)))
}

/// The prefix of the private names [`expand_native_once`] gives.
const PRIVATE: &str = "\\lx@native@";

/// A control sequence's name as a text of tokens spells it, to be read again (`\scantokens`, `\write`, a `tex=`): the
/// command a private name of [`expand_native_once`] stands for; TeX writes `\protect \emph  ` there.
pub fn written_name(name: &str) -> &str {
  name
    .strip_prefix(PRIVATE)
    .filter(|own| own.len() > 1)
    .unwrap_or(name)
}

/// [`written_name`] for a file: a robust control symbol's inner `\-␣`, which a plain `\write` leaves where TeX writes what
/// it expands to, is the symbol, whose space would be read back (hep-th9306154's `p.\,376`).
pub fn filed_name(name: &str) -> &str {
  match name.strip_suffix(' ') {
    Some(symbol) if symbol.chars().count() == 2 && !symbol.ends_with(is_letter_now) => symbol,
    _ => written_name(name),
  }
}

/// One expansion of `token`, a native command that is a macro in TeX (`\label`, `\proof`): a private name of it, where
/// TeX has the macro's body, so that a macro made from it runs the command, not itself (1912.08286, 2206.04806,
/// 2310.13157, 1910.11719). `None` for TeX's own primitives and a math symbol (a `\mathchardef` in TeX).
pub fn expand_native_once(token: &Token) -> Option<Token> {
  let (own, origin) = with_meaning(token, |meaning| match meaning {
    Some(Stored::Constructor(c)) => Some((c.cs, c.origin)),
    Some(Stored::Primitive(p)) => Some((p.cs, p.origin)),
    _ => None,
  })?;
  let in_tex = |name: &str| saved_primitive(name.strip_prefix('\\').unwrap_or(name)).is_some();
  if !origin.is_latexml_owned()
    || token.with_cs_name(|name| name.starts_with("\\lx@"))
    || own.with_cs_name(in_tex)
    || !in_tex("relax")
  {
    return None;
  }
  Some(private_copy(token, &own))
}

/// A copy of what `token` runs, under the private name of `own`.
fn private_copy(token: &Token, own: &Token) -> Token {
  let private = own.with_cs_name(|name| T_CS!(format!("{PRIVATE}{name}")));
  if !x_equals(&private, token) {
    let_i(&private, token, Some(Scope::Global));
  }
  private
}

/// `\toks@\expandafter{\cs<addition>}` (latex.ltx:1832 `\g@addto@macro`) for a macro `cs` that is no plain token list: the
/// addition follows one expansion of `cs`, `\@protected@testopt\cs\\cs{D}` for `\newcommand{\cs}[1][D]`; a macro of
/// LaTeXML's own stands for one that reads its arguments later (IEEEtran's `\appendix`: 1505.05842, 1702.01666).
pub fn expand_once_before(
  cs: &Token,
  defn: &Rc<dyn Definition>,
  addition: Tokens,
) -> Result<Tokens> {
  let own_reading = defn.get_origin().is_latexml_owned()
    || matches!(defn.get_expansion(), Some(ExpansionBody::Closure(_)))
    || defn
      .get_parameters()
      .and_then(|params| params.get_parameters().first())
      .is_some_and(|first| first.optional);
  let mut expansion = if let Some(call) = defn.one_step_in_a_scan() {
    call.unlist()
  } else if own_reading {
    vec![private_copy(cs, cs)]
  } else {
    return gullet::reading_from_mouth(Mouth::default(), || {
      gullet::unread(addition);
      let mut expansion = defn.invoke(true)?.unlist();
      expansion.extend(gullet::take_rest_of_mouth());
      Ok(Tokens::new(expansion))
    });
  };
  expansion.extend(addition.unlist());
  Ok(Tokens::new(expansion))
}
