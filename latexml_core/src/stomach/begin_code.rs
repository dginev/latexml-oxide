//! What TeX runs where a binding of ours begins a display environment, as far as `\everydisplay` asks.

use super::*;
use crate::definition::expandable::robust_inner_name;

/// Does the paper's own begin code of a display environment of ours open `$…$`, which runs no `\everydisplay` (tex.web
/// §1138, §1145; cond-mat0309095)? The first of `names` that has such code tells.
pub(super) fn opens_inline_math(names: &[Token]) -> bool {
  names
    .iter()
    .find_map(own_code)
    .is_some_and(|code| ends_in_inline_math(code.unlist_ref()))
    // (amsmath sets `{equation}` anew and the earlier file's record stays: 1112.5446, 2301.02715, 2509.20212,
    // cond-mat0401064, cond-mat0603063, cond-mat0612053)
    && !package_loaded("amsmath")
}

/// The text of the macro `name` is, or of the one a lock refused for it (`\lx@dropped@<name>`, `install_definition`).
fn own_code(name: &Token) -> Option<Tokens> {
  let text = |cs: &Token| match lookup_meaning(cs) {
    Some(Stored::Expandable(code)) => match code.get_expansion() {
      Some(ExpansionBody::Tokens(text)) => Some(text.clone()),
      _ => Some(Tokens!()),
    },
    _ => None,
  };
  let refused =
    || T_CS!(name.with_cs_name(|cs| s!("\\lx@dropped@{}", cs.trim_start_matches('\\'))));
  let code = text(name).or_else(|| text(&refused()))?;
  // (a robust command's is its `\X␣`'s, latex.ltx:1410-1428)
  let inner = robust_inner_name(name);
  if code.unlist_ref().last() == Some(&inner) {
    return text(&inner);
  }
  Some(code)
}

/// Is a single `$` the first math shift in `code` that is not closed again? A `$$` anywhere may be the one that runs, in
/// a branch or past a `\def\x{$}`: no, as for code that hides its `$` in another macro.
fn ends_in_inline_math(code: &[Token]) -> bool {
  let shifts: Vec<bool> = code.iter().map(|t| t.defined_as(&T_MATH!())).collect();
  !shifts.windows(2).any(|pair| pair == [true, true])
    && shifts.iter().filter(|shift| **shift).count() % 2 == 1
}
