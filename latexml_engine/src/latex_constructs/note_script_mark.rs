//! A note's mark that holds a bare script, `\def\thempfootnote{^\alph{mpfootnote}}`: the class sets it in math
//! (nle.cls:704-705 `\def\@makefnmark{\hbox{$\@thefnmark$}}`, 2205.12811), ours in text.

use super::*;

/// In the group of a note, where `\@makefnmark` sets the mark in math (in text TeX errs on it, and so does ours): a mark
/// whose expansion, as its counter stands when it is set (`\fnsymbol`), holds a bare script is `\ensuremath{<its body>}`.
pub(super) fn set_bare_script_marks() -> Result<()> {
  // (a mark the title block drops stays the field's own, which `title_mark_unknown` tells by its definition)
  if !mark_is_set_in_math() || title_mark_unknown() {
    return Ok(());
  }
  for mark in ["\\thefootnote", "\\thempfootnote"].map(|name| T_CS!(name)) {
    let Some(body) = macro_body(&mark) else {
      continue;
    };
    let in_math = move |_| {
      let expansion = {
        let _quiet = IgnoreDiagnosticsScope::new();
        Expand!(body.clone())
      };
      Ok(if holds_bare_script(&expansion) {
        Tokens!(T_CS!("\\ensuremath"), T_BEGIN!(), body.clone(), T_END!())
      } else {
        body.clone()
      })
    };
    def_macro(mark, None, ExpansionBody::Closure(Rc::new(in_math)), None)?;
  }
  Ok(())
}

/// The body of a macro without arguments.
pub(super) fn macro_body(cs: &Token) -> Option<Tokens> {
  let defn = lookup_definition(cs).ok().flatten()?;
  match defn.get_expansion() {
    Some(ExpansionBody::Tokens(body)) if defn.get_parameters().is_none() => Some(body.clone()),
    _ => None,
  }
}

/// Does the class's `\@makefnmark` set `\@thefnmark` between `$`s, or by `\ensuremath`?
fn mark_is_set_in_math() -> bool {
  let (mut math, mut ensured, mut depth) = (false, None, 0i32);
  macro_body(&T_CS!("\\@makefnmark")).is_some_and(|body| {
    body.unlist_ref().iter().any(|token| {
      math ^= token.get_catcode() == Catcode::MATH;
      depth += token.group_step();
      if token.defined_as(&T_CS!("\\ensuremath")) {
        ensured = Some(depth);
        return false;
      }
      let found = (math || ensured.is_some()) && *token == T_CS!("\\@thefnmark");
      // (its argument: a group to its end, or the one token after it)
      ensured = ensured.filter(|outer| depth > *outer);
      found
    })
  })
}

/// Does `mark` hold a `^` or `_` outside math and every group?
fn holds_bare_script(mark: &Tokens) -> bool {
  let (mut depth, mut math) = (0i32, false);
  mark.unlist_ref().iter().any(|token| {
    depth += token.group_step();
    math ^= token.get_catcode() == Catcode::MATH;
    depth == 0 && !math && (token.defined_as(&T_SUPER!()) || token.defined_as(&T_SUB!()))
  })
}
