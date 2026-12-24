//! `\declare@file@substitution{A}{B}` at a package or class load (latex.ltx:18740-18790 `\@onefilewithoptions`): B is
//! read with the options of the request, one load under both names (2610.38972; `revtex4-1.cls` by `revtex4-2.cls`,
//! 2405.03767, 2406.18920).

use super::content::{pass_options_with_raw, substitute_file_request};
use crate::{
  common::error::Result,
  state::{Scope, assign_value, file_loaded, let_i, lookup_value},
  tokens::Tokens,
};

/// The name and extension of the file LaTeX reads for a request of `name`.`ext` that has a substitute.
fn target(name: &str, ext: &str) -> Result<Option<(String, String)>> {
  Ok(
    substitute_file_request(&s!("{name}.{ext}"))?.and_then(|target| {
      let (stem, target_ext) = target.rsplit_once('.')?;
      Some((stem.to_string(), target_ext.to_string()))
    }),
  )
}

/// The substitute of a request not loaded yet.
pub(super) fn substitute(name: &str, ext: &str) -> Result<Option<(String, String)>> {
  if file_loaded(&s!("{name}.{ext}")) {
    return Ok(None);
  }
  target(name, ext)
}

/// The name the load of `name` answers to: a substitute of the same file name in a directory is read as the request
/// itself (latex.ltx:18779 `\ifx\CurrentFile\CurrentFileUsed`).
pub(super) fn requested_name(name: String, ext: &str) -> String {
  match name.rsplit_once('/') {
    Some((_, base)) if matches!(target(base, ext), Ok(Some((stem, _))) if stem == name) => {
      base.to_string()
    },
    _ => name,
  }
}

/// `\PassOptionsToPackage` and `\PassOptionsToClass`: the options of a name that has a substitute are the substitute's,
/// and the old name's list is that one (latex.ltx:18509-18519 `\@pass@ptions`).
pub fn pass_options_to_request(
  name: &str,
  ext: &str,
  options: Vec<String>,
  raw: Tokens,
) -> Result<()> {
  let Some((stem, target_ext)) = target(name, ext)? else {
    return pass_options_with_raw(name, ext, options, raw);
  };
  pass_options_with_raw(&stem, &target_ext, options, raw)?;
  share_options(&s!("{name}.{ext}"), &s!("{stem}.{target_ext}"));
  Ok(())
}

/// The load of `target` is `file`'s too: its record, `\ver@` and its options (latex.ltx:18485, :18832-18837).
pub(super) fn share_load(file: &str, target: &str) {
  assign_value(&s!("{file}_loaded"), true, Some(Scope::Global));
  for mark in ["ver", "opt", "@raw@opt"] {
    let_i(
      &T_CS!(s!("\\{mark}@{file}")),
      &T_CS!(s!("\\{mark}@{target}")),
      Some(Scope::Global),
    );
  }
  share_options(file, target);
}

/// The option list of `target` is `file`'s: the State value `opt@…`, which `\@if@ptions` and the loader read.
fn share_options(file: &str, target: &str) {
  if let Some(options) = lookup_value(&s!("opt@{target}")) {
    assign_value(&s!("opt@{file}"), options, Some(Scope::Global));
  }
}
