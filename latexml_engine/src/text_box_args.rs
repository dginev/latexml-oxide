//! Arguments TeX sets in a box of their own, met inside a formula: the author's `$…$` in one is a formula of its own.
//!
//! A binding declares such an argument by its type: `HBoxArgContents` (`\mbox`; a macro has `\mbox`/`\nfss@text` in
//! its body) for an `\hbox`'s text, `HBoxMathContents` for an `\hbox{$…$}`'s math. Material typeset elsewhere is
//! digested with [`digest_stored_entry`]. Where the reading depends on the argument, [`holds_formula`] decides it.

use crate::prelude::*;

/// Whether `arg` holds a formula of its own: a `$` (or a name let to it), as written or in the body of a macro in it
/// (`\math{\phi}` with `\def\math#1{$#1$}`, 1103.0995). The bodies are read, nothing is expanded or run.
pub fn holds_formula(arg: &Tokens) -> bool {
  arg.unlist_ref().iter().any(|t| t.defined_as(&T_MATH!()))
    || holds_shift_in_macro(arg, &mut Vec::new())
}

/// [`holds_formula`]'s macros, each looked at once. A robust command (`\verb`, `\footnote`) is not opened.
fn holds_shift_in_macro(tokens: &Tokens, seen: &mut Vec<Token>) -> bool {
  tokens.unlist_ref().iter().any(|token| {
    if seen.contains(token) {
      return false;
    }
    seen.push(*token);
    let Ok(Some(defn)) = lookup_definition(token) else {
      return token.defined_as(&T_MATH!());
    };
    match defn.get_expansion() {
      Some(ExpansionBody::Tokens(body)) if !defn.is_protected() => {
        body.unlist_ref().iter().any(|t| t.defined_as(&T_MATH!()))
          || holds_shift_in_macro(body, seen)
      },
      _ => false,
    }
  })
}

/// Digest `entry`, which LaTeX writes to a list and typesets there (a `\nomenclature`, a glossary entry), where it is
/// made: in a formula as text of its own, in an alignment as no part of the cell (an `&` in its macros ends none;
/// 1111.0266).
pub fn digest_stored_entry(entry: Tokens) -> Result<Digested> {
  increment_align_group_count();
  let digested = if lookup_bool_sym(pin!("IN_MATH")) {
    begin_mode("restricted_horizontal")?;
    // (its `$` is the text's, not the enclosing alignment's)
    reenter_text_mode(false);
    let digested = digest(entry);
    end_mode("restricted_horizontal")?;
    digested
  } else {
    digest(entry)
  };
  decrement_align_group_count();
  digested
}

/// A box opened in a formula by a font command, which TeX expands to its `{` (tex.web §403): `{…}` for a math alphabet
/// (latex.ltx:12641 `\math@bgroup`), `{\textbf{…}}` for a text font, `None` for any other token (`\hbox \mathrm{for}`:
/// hep-ph9907295, physics9808029, 0903.3397).
pub fn font_command_as_box(command: &Token) -> Result<Option<Tokens>> {
  // (the box's own mode has begun: a font to come back to says that a formula encloses it)
  if hbox_font_in_math().is_none() {
    return Ok(None);
  }
  let Some(defn) = lookup_definition(command)? else {
    return Ok(None);
  };
  let one_argument = defn
    .get_parameters()
    .is_some_and(|p| p.get_parameters().len() == 1);
  let Some(mode) = defn
    .declared_mode()
    .filter(|_| one_argument && defn.declared_font().is_some())
  else {
    return Ok(None);
  };
  let alphabet = mode.require_math;
  if !alphabet && mode.mode != Some(pin!("restricted_horizontal")) {
    return Ok(None);
  }
  let argument = read_arg(ExpansionLevel::Off)?;
  let mut boxed = vec![T_BEGIN!()];
  if alphabet {
    boxed.extend(argument.unlist());
  } else {
    boxed.extend([*command, T_BEGIN!()]);
    boxed.extend(argument.unlist());
    boxed.push(T_END!());
  }
  boxed.push(T_END!());
  Ok(Some(Tokens::new(boxed)))
}
