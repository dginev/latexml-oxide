//! A binding is loaded once, under its own file's name (Perl `loadLTXML`, Package.pm:2323-2333), however the request
//! spells it: `PGF.sty` (2212.12466, 2402.05454, 2504.01741, 2609.39281), a directory (1610.07922). Run twice, a binding
//! that saves a command before redefining it saves its own (`\pgfsetcolor@orig`).
use std::{borrow::Cow, cell::RefCell};

use crate::{
  binding::content::version_stripped_name,
  common::error::*,
  state::{Scope, assign_value, load_recorded, lookup_bool, lookup_string},
  util::pathname,
};

thread_local! {
  /// The requests the bindings now loading answer, innermost last, and whether each may load again (`reloadable`).
  static REQUESTS: RefCell<Vec<(String, bool)>> = const { RefCell::new(Vec::new()) };
  /// The file whose earlier load answered the latest request, its binding not run again ([`take_answered`]).
  static ANSWERED: RefCell<Option<String>> = const { RefCell::new(None) };
  static REPEAT: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// One request handed to the binding dispatchers, popped however it ends.
pub(super) struct Request;
impl Request {
  pub(super) fn enter(request: &str, reloadable: bool) -> Self {
    REQUESTS.with(|r| r.borrow_mut().push((request.to_string(), reloadable)));
    ANSWERED.take();
    Request
  }
}
impl Drop for Request {
  fn drop(&mut self) { let _ = REQUESTS.try_with(|r| r.borrow_mut().pop()); }
}

/// The file whose earlier load answered the latest dispatch, given once.
pub(super) fn take_answered() -> Option<String> { ANSWERED.take() }

/// Keep [`take_answered`]'s file for the loader, which applies the request's options to it as a repeat load's.
pub(super) fn note_repeat(earlier: String) { REPEAT.replace(Some(earlier)); }

/// [`note_repeat`]'s file, given once.
pub(super) fn take_repeat() -> Option<String> { REPEAT.take() }

/// Run the binding registered as `name`.`ext`, which answers the current request, unless it is loaded or loading under
/// that name or as another version the same code serves (`siblings`: aistats.sty, aistats2026.sty; met in 2510.26560). A
/// reloadable request (`\input{epsf.sty}`) and a file that marks itself unloaded (fontenc) always run.
pub fn load_once<'a>(
  name: &'a str,
  ext: &str,
  siblings: impl Iterator<Item = &'a str>,
  run: impl FnOnce() -> Result<()>,
) -> Result<()> {
  let file = s!("{name}.{ext}");
  let current = REQUESTS.with(|r| r.borrow().last().cloned());
  let Some((request, reloadable)) = current else {
    return run();
  };
  if !reloadable && !lookup_bool(&s!("{file}_unmarks_itself")) {
    let loading = |other: &str| {
      REQUESTS.with(|r| {
        let requests = r.borrow();
        requests[..requests.len() - 1]
          .iter()
          .any(|(earlier, _)| earlier == other)
      })
    };
    // (another version answers a name stripped of its version only: `aistats2026_fixed` after `aistats2026`; a paper's own
    // neurips.sty after neurips_2024.sty is a file of its own, 2504.12908)
    let stripped = lookup_string("fallback_target") == name;
    let family = |name: &str| version_stripped_name(name).unwrap_or_else(|| name.to_string());
    let answered = std::iter::once(name)
      .chain(siblings.filter(|other| stripped && *other != name && family(other) == family(name)))
      .map(|other| s!("{other}.{ext}"))
      .find(|other| *other != request && (load_recorded(other) || loading(other)));
    if let Some(earlier) = answered {
      ANSWERED.replace(Some(earlier));
      return Ok(());
    }
  }
  let ran = run();
  ANSWERED.take();
  ran?;
  if file != request {
    assign_value(&s!("{file}_loaded"), true, Some(Scope::Global));
    assign_value(&s!("{file}.ltxml_loaded"), true, Some(Scope::Global));
  }
  Ok(())
}

/// `name` with its empty and `.` path parts dropped (`macros//gm`, 2503.24141), a leading `./` kept. LaTeX keys a file by
/// its name alone (`\@currname`, latex.ltx:18736-18750): two raw files of one name in two directories stay two here, a
/// bound one is loaded once (1610.07922's hepparticles, [`load_once`]).
pub(super) fn plain_path(name: &str) -> Cow<'_, str> {
  if !(name.contains("//") || name.contains("/./")) || pathname::is_url(name) {
    return Cow::Borrowed(name);
  }
  // (a leading `//` kept: `//host/share/x` is another file than `/host/share/x` on Windows, and a confined conversion
  // refuses it by its spelling)
  let head = if name.starts_with("//") {
    "//"
  } else if name.starts_with('/') {
    "/"
  } else if name.starts_with("./") {
    "./"
  } else {
    ""
  };
  let parts: Vec<&str> = name
    .split('/')
    .filter(|part| !matches!(*part, "" | "."))
    .collect();
  Cow::Owned(s!("{head}{}", parts.join("/")))
}

/// The other spelling a relative `file` is loaded under: `./macros/gm.sty` for `macros/gm.sty` and back.
pub(super) fn other_spelling(file: &str) -> Option<String> {
  match file.strip_prefix("./") {
    Some(plain) => Some(plain.to_string()),
    None => (!file.starts_with(['/', '.'])).then(|| s!("./{file}")),
  }
}
