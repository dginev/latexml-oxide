//! A native math command over a macro of the format (fontmath.ltx: `\hbar`, `\models`) stands under a private name and
//! `\X` is a macro over it, so `\edef\old{\models}` keeps no name a document may redefine (2605.05840: it ran without
//! end). No `\protect`, which `\sqrt\hbar` would read as its argument (hep-th9112028).

use latexml_core::state::end_meaning_recorder_at;

use crate::prelude::*;

/// Is `meaning` a macro without parameters that an `\edef` expands?
fn is_plain_macro(meaning: &Stored) -> bool {
  matches!(meaning, Stored::Expandable(defn) if !defn.is_protected() && takes_nothing(defn.get_parameters()))
}

fn takes_nothing(parameters: Option<&Parameters>) -> bool {
  parameters.is_none_or(|parameters| parameters.get_parameters().is_empty())
}

/// A private name for what `cs` means now: `cs` and two or more spaces, which written to a file reads back as `cs`. (One
/// is LaTeX's own second name, `\models␣`, which 2605.05840 defines.) A name another meaning has is passed over.
pub fn private_name(cs: &Token) -> Result<Token> {
  let mut name = cs.with_cs_name(|name| s!("\\{} ", name.trim_start_matches('\\')));
  loop {
    name.push(' ');
    let private = T_CS!(&name);
    let same = match (lookup_definition(&private)?, lookup_definition(cs)?) {
      // (two native commands of one name compare equal: `\ifx` is no answer)
      (Some(there), Some(here)) if !there.is_expandable() => Rc::ptr_eq(&there, &here),
      _ => x_equals(&private, cs),
    };
    if same || x_equals(&private, &T_CS!("\\@undefined")) {
      let_i(&private, cs, Some(Scope::Global));
      return Ok(private);
    }
  }
}

/// Gives each native definition made since the meaning recorder at `depth` opened, over a macro of the format, its
/// private name.
pub(super) fn keep_format_macros(depth: usize) -> Result<()> {
  let mut replaced: Vec<String> = end_meaning_recorder_at(depth)
    .into_iter()
    .filter(|(_, before)| before.as_ref().is_some_and(is_plain_macro))
    .map(|(name, _)| to_string(name))
    .collect();
  replaced.sort();
  for name in replaced {
    let cs = T_CS!(&name);
    if lookup_definition(&cs)?
      .is_some_and(|defn| !defn.is_expandable() && takes_nothing(defn.get_parameters()))
    {
      let private = private_name(&cs)?;
      DefMacro!(cs, None, Tokens!(private), scope => Some(Scope::Global));
    }
  }
  Ok(())
}
