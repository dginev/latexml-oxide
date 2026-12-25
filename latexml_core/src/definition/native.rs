//! Commands that are native here (constructors, primitives) and macros in TeX: what one expansion of such a command
//! gives, and whether a macro still runs one.

use std::{collections::VecDeque, rc::Rc};

use rustc_hash::FxHashSet;

use super::{Definition, ExpansionBody, expandable::Expandable};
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
/// `\begin{X}` runs `\X`, `\end{X}` runs `\endX`.
pub fn runs(
  cs: &Token,
  through: impl Fn(&Expandable) -> bool,
  native: impl Fn(&Token) -> bool,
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
      if !t.get_catcode().is_active_or_cs() {
        continue;
      }
      let t = &environment_command(t, &body[i + 1..]).unwrap_or(*t);
      if native(t) {
        return true;
      }
      if seen.len() < RUNS_LIMIT && seen.insert(t.get_cs_name()) {
        pending.push_back(*t);
      }
    }
  }
  false
}

/// The command `\begin{X}` or `\end{X}` runs, `cs` the first token and `rest` what follows it.
fn environment_command(cs: &Token, rest: &[Token]) -> Option<Token> {
  let prefix = if cs.defined_as(&T_CS!("\\begin")) {
    "\\"
  } else if cs.defined_as(&T_CS!("\\end")) {
    "\\end"
  } else {
    return None;
  };
  let (open, rest) = rest.split_first()?;
  let close = rest.iter().position(|t| t.get_catcode() == Catcode::END)?;
  let name = &rest[..close];
  if open.get_catcode() != Catcode::BEGIN || name.iter().any(|t| t.get_catcode().is_active_or_cs())
  {
    return None;
  }
  let name: String = name.iter().map(Token::to_string).collect();
  Some(T_CS!(format!("{prefix}{name}")))
}

/// Is `cs` a macro of the document's or of a raw file that adds to a native command, running it still (one of the names
/// `own`, or a copy of one)? Such a macro runs as in TeX; one that writes the command again with TeX's own boxes would
/// lose the native markup.
pub fn adds_to_native(cs: &Token, own: &[&Token]) -> bool {
  runs(
    cs,
    |defn| !defn.origin.is_latexml_owned(),
    |t| {
      own.contains(&t) && t != cs
        || with_meaning(t, |meaning| match meaning {
          Some(Stored::Constructor(c)) => c.origin.is_latexml_owned() && own.contains(&&c.cs),
          Some(Stored::Primitive(p)) => p.origin.is_latexml_owned() && own.contains(&&p.cs),
          Some(Stored::Expandable(e)) => e.origin.is_latexml_owned() && own.contains(&&e.cs),
          _ => false,
        })
    },
  )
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
