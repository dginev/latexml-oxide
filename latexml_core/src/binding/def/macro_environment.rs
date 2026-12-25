//! Environments a binding makes of macros, where Perl writes a pair of `DefMacro`s (`\align`, `\endalign`).

use super::dialect::def_macro;
use crate::{
  common::{def_parser::parse_parameters, error::*},
  definition::ExpansionBody,
  mouth::tokenize_internal,
  state::{LOCK_MARKS, Scope, Stored, assign_value, provide_only_declines},
  token::Token,
  tokens::{TeXString, Tokens},
};

/// Runs `{X}{<start>}` as LaTeX's `\begin` runs `\X`, in the group and after the hooks it opens the environment with.
pub const BEGIN_ENVIRONMENT: &str = "\\lx@begin@environment";
/// Runs `{X}{<end>}` as LaTeX's `\end` runs `\endX`, before the group closes.
pub const END_ENVIRONMENT: &str = "\\lx@end@environment";

/// The command of ours that begins `{X}`, whatever a document makes of `\X`: every environment's, a constructor's
/// (`def_environment`), a macro's ([`def_macro_environment`]) or a theorem's. A binding that needs our list calls it.
pub fn environment_start(name: &str) -> Token { T_CS!(format!("\\lx@env@bare@begin@{name}")) }

/// The command of ours that ends `{X}` ([`environment_start`]).
pub fn environment_end(name: &str) -> Token { T_CS!(format!("\\lx@env@bare@end@{name}")) }

/// Perl's `DefEnvironmentI` (Package.pm:1899-1998) for an environment made of macros: `\begin{X}` is a command beside
/// `\X`, whose document's meaning does not reach it (OXIDIZED_DESIGN_DIVERGENCES #1589). Both run [`environment_start`],
/// which holds the code. `locked` locks them as `DefEnvironment` does ([`lock_environment`]).
pub fn def_macro_environment(
  name: &str,
  parameters: &str,
  start: &str,
  end: &str,
  locked: bool,
) -> Result<()> {
  let own_begin = T_CS!(format!("\\begin{{{name}}}"));
  if provide_only_declines(&own_begin) {
    return Ok(());
  }
  let text = |text: &str| tokenize_internal(TeXString::assembled(text.to_string()));
  let in_group = |runner: &str, command: Token| {
    let mut body = vec![T_CS!(runner), T_BEGIN!()];
    body.extend(text(name).unlist());
    body.extend([T_END!(), T_BEGIN!(), command, T_END!()]);
    Tokens::new(body)
  };
  let (own_start, own_end) = (environment_start(name), environment_end(name));
  for (cs, parameters, body) in [
    (own_start, parameters, text(start)),
    (own_end, "", text(end)),
    (own_begin, "", in_group(BEGIN_ENVIRONMENT, own_start)),
    (
      T_CS!(format!("\\end{{{name}}}")),
      "",
      in_group(END_ENVIRONMENT, own_end),
    ),
    (T_CS!(format!("\\{name}")), "", Tokens!(own_start)),
    (T_CS!(format!("\\end{name}")), "", Tokens!(own_end)),
  ] {
    let parameters = parse_parameters(parameters, &cs, true)?;
    def_macro(cs, parameters, ExpansionBody::Tokens(body), None)?;
  }
  if locked {
    lock_environment(name);
  }
  Ok(())
}

/// Locks an environment's four names, as Package.pm:1993-1997 does; `\X` and `\endX` yield to the document
/// ([`lock_against_files`]), whose `\begin{X}` has its own name.
pub fn lock_environment(name: &str) {
  for cs in [format!("\\begin{{{name}}}"), format!("\\end{{{name}}}")] {
    assign_value(
      &format!("{cs}:locked"),
      Stored::Bool(true),
      Some(Scope::Global),
    );
  }
  for cs in [format!("\\{name}"), format!("\\end{name}")] {
    lock_against_files(&cs);
  }
}

/// Locks `cs` against class and package files as `locked => true` does, and yields it to the document's own definition
/// (OXIDIZED_DESIGN_DIVERGENCES #1589).
pub fn lock_against_files(cs: &str) { set_locks(cs, Stored::Bool(true)); }

/// Takes every lock off `cs`.
pub fn unlock(cs: &str) { set_locks(cs, Stored::None); }

fn set_locks(cs: &str, value: Stored) {
  for mark in LOCK_MARKS {
    assign_value(&format!("{cs}{mark}"), value.clone(), Some(Scope::Global));
  }
}
