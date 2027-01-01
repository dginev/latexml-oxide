//! Autoload the LaTeX format when an *undefined* control sequence turns out to
//! be one the LaTeX kernel defines.
//!
//! # Why this exists
//!
//! In real LaTeX there is no such thing as "before the kernel": `latex.ltx`
//! **is** the format, so every kernel command is live from token one. LaTeXML
//! (Perl and Rust alike) instead loads `LaTeX.pool` lazily, on first sight of a
//! *trigger* control sequence — the list ported from Perl `TeX.pool.ltxml`
//! L33-56 (`\documentclass`, `\newcommand`, `\begin`, …), installed in
//! `latexml_engine::tex`.
//!
//! A curated trigger list is incomplete by construction. Any kernel command
//! that is *not* on it — and a document may legitimately use one before
//! `\documentclass` — is simply undefined, gets an `<ltx:ERROR/>` stub, and the
//! document derails. The canonical case is the "use this class if installed"
//! idiom
//!
//! ```tex
//! \IfFileExists{proc-l.cls}{\documentclass{proc-l}}{\documentclass{amsproc}}
//! ```
//!
//! where the collapsed conditional means *no class is ever selected* and the
//! run cascades into `Fatal:TooManyErrors`. Same-host Perl LaTeXML fails
//! identically (see `docs/parity/KNOWN_PERL_ERRORS.md` — shared defect, upstream
//! candidate), so this is a "at parity, still a bug" fix rather than a
//! divergence repair.
//!
//! # What this module is
//!
//! The single funnel through which the undefined-CS paths ask "should the LaTeX
//! kernel be loaded for this token instead of erroring?". It holds no policy of
//! its own: the answer comes from a hook the engine registers at `TeX.pool`
//! load time ([`set_hook`]), because deciding it needs the kernel dump and the
//! pool loader, neither of which `latexml_core` owns.
//!
//! The eager Perl trigger list is *kept* — it fires on a legitimate use before
//! any error is raised, which this hook cannot do. This is the safety net
//! beneath it, not a replacement.
//!
//! # Call sites: two, deliberately not three
//!
//! `read_x_token`'s `Outcome::Undefined` arm and `undefined_token_definition` are
//! the paths a CS reaches when it is actually being *used*. `read_balanced`'s
//! "cs SHOULD have defn by now; report early!" branch — the third
//! `generate_error_stub` caller, inside token-list scanning — is left alone on
//! purpose: it fires while collecting an `\edef`-style body rather than
//! executing it, and loading a format mid-scan buys a rare case
//! (`\edef\x{\IfFileExists…}` before `\documentclass`) at the price of running
//! the whole pool from inside a partially-read token list. Wire it up only with
//! a reproducer that needs it. A provider named for first use ([`provide_on_first_use`]) is asked there too: it
//! defines a few commands, not a format, so the scan reads the name again.

use std::sync::OnceLock;

use crate::token::Token;

/// Engine-supplied decision procedure for "is `token` a LaTeX kernel control
/// sequence, and if so load the kernel and report whether it is now defined".
///
/// Returning `true` means the caller must **retry** `token` (it now has a real
/// meaning); returning `false` means "carry on and report it undefined exactly
/// as before". Implementations own the once-only guard — see
/// `latexml_engine::latex_kernel::autoload_latex_kernel`.
pub type KernelAutoloadHook = fn(&Token) -> bool;

/// Process-global because the hook is a plain `fn` pointer with no state: the
/// per-session bookkeeping (already-loaded, already-attempted) lives in the
/// State, so re-registering across sessions is a no-op.
static HOOK: OnceLock<KernelAutoloadHook> = OnceLock::new();

/// Register the engine's kernel-autoload decision procedure. Called from
/// `TeX.pool`'s definition load, which precedes every conversion. Repeat calls
/// are ignored (the first registration wins).
pub fn set_hook(hook: KernelAutoloadHook) { let _ = HOOK.set(hook); }

/// Ask the registered hook whether `token` should pull the LaTeX kernel in.
///
/// `true` ⇒ the kernel was loaded *and* `token` now has a meaning, so the
/// caller must push it back and re-resolve. `false` ⇒ nothing happened; take
/// the ordinary bounded `Error:undefined` path.
///
/// Cold path only — every caller is a site that was already about to raise an
/// undefined-CS error. With no hook registered (a bare `latexml_core` embedding)
/// this is an atomic load and a `false`.
pub fn try_autoload(token: &Token) -> bool {
  match HOOK.get() {
    Some(hook) => hook(token),
    None => false,
  }
}

/// Engine-supplied procedure for "does an open environment whose class definition the kernel's lock refused define
/// `token` for its body, and if so define it as the class would have and report it defined" — a class's `\figure`
/// that makes `\csentence` for its captions (bmcart.cls:716), its `\abstract` that makes `\parttitle` (:1508). The
/// same contract as [`KernelAutoloadHook`]: `true` ⇒ retry `token`.
pub type RefusedEnvironmentHook = fn(&Token) -> bool;

static ENV_HOOK: OnceLock<RefusedEnvironmentHook> = OnceLock::new();

/// Register the engine's [`RefusedEnvironmentHook`] (first registration wins).
pub fn set_refused_environment_hook(hook: RefusedEnvironmentHook) { let _ = ENV_HOOK.set(hook); }

/// Ask the registered [`RefusedEnvironmentHook`] about an undefined `token`, at the same two call sites as
/// [`try_autoload`] (after it): `true` ⇒ `token` now has a meaning, retry it.
pub fn try_refused_environment_definition(token: &Token) -> bool {
  let Some(hook) = ENV_HOOK.get() else {
    return false;
  };
  REFUSED_LET_READ.with(|read| read.set(None));
  let made = hook(token);
  // (law.sty:314's `\edef\labelprimes@{\labelprimes@'}` continues the value the refused body's `\let` gives, and runs
  // only at an `\item'`: that value stands, 1106.2325)
  if made && REFUSED_LET_READ.with(std::cell::Cell::get) == Some(*token) {
    crate::state::take_refused_let(token);
  }
  made
}

/// A use of the undefined `token` was given what a refused body's `\let` would (`state::generate_error_stub`).
pub(crate) fn note_refused_let_read(token: Token) {
  REFUSED_LET_READ.with(|read| read.set(Some(token)));
}

thread_local! {
  /// The last token [`note_refused_let_read`] noted since [`try_refused_environment_definition`] asked its hook,
  /// which clears it first.
  // tl: guard
  static REFUSED_LET_READ: std::cell::Cell<Option<Token>> = const { std::cell::Cell::new(None) };
  /// Has a stand-in been named on this thread ([`name_undefined_fallback`])? Until one is, [`undefined_fallback`]
  /// answers at once, without spelling a key for every undefined control sequence (expl3-code.tex's load meets
  /// thousands).
  static FALLBACK_NAMED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Name `stand_in` as what a use of the undefined `token` reads (`"{cs}:undefined@fallback"`, global), for
/// [`undefined_fallback`].
pub fn name_undefined_fallback(token: &Token, stand_in: Token) {
  FALLBACK_NAMED.with(|named| named.set(true));
  let key = token.with_cs_name(|cs| format!("{cs}:undefined@fallback"));
  crate::state::assign_value(
    &key,
    crate::state::Stored::Token(stand_in),
    Some(crate::state::Scope::Global),
  );
}

/// Forget that a stand-in was named (`reset_thread_engine`).
pub fn reset_undefined_fallback() { FALLBACK_NAMED.with(|named| named.set(false)); }

/// The stand-in LaTeXML reads for an undefined `token`, if one is named ([`name_undefined_fallback`]): the name stays
/// undefined — `\ifdefined`, `\@ifundefined` and `\meaning` see what TeX sees — and a use of it reads the stand-in,
/// which is responsible for saying that TeX errs there. The class-less `\chapter` is the one named (OXIDIZED_DESIGN
/// #734, latexml_engine `supply_chapter_fallback`). Asked at the two undefined-CS sites, after [`try_autoload`] and
/// [`try_refused_environment_definition`]: `Some` ⇒ read the stand-in in place of `token`.
pub fn undefined_fallback(token: &Token) -> Option<Token> {
  if !FALLBACK_NAMED.with(std::cell::Cell::get) {
    return None;
  }
  let key = token.with_cs_name(|cs| format!("{cs}:undefined@fallback"));
  // probe-only: a name never given a stand-in has no interned key
  crate::common::arena::get(&key)?;
  match crate::state::lookup_value(&key) {
    Some(crate::state::Stored::Token(stand_in)) => Some(stand_in),
    _ => None,
  }
}

thread_local! {
  /// Has a first-use provider been named on this thread ([`name_first_use_provider`])? As `FALLBACK_NAMED`.
  static PROVIDER_NAMED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Name `provider`, an expandable command that defines a family of commands where still undefined, as what an
/// undefined `token` of that family runs on its first use (`"{cs}:first@use@provider"`, global). Nothing is defined
/// until then, so `\ifdefined`, `\@ifundefined` and a document's own `\newcommand` see what TeX sees. Beyond Perl, which
/// has no such seam: the ar5iv preload names hyperref's and atbegshi's user commands (OXIDIZED_DESIGN #588).
pub fn name_first_use_provider(token: &Token, provider: Token) {
  PROVIDER_NAMED.with(|named| named.set(true));
  let key = token.with_cs_name(|cs| format!("{cs}:first@use@provider"));
  crate::state::assign_value(
    &key,
    crate::state::Stored::Token(provider),
    Some(crate::state::Scope::Global),
  );
}

/// Forget that a provider was named (`reset_thread_engine`).
pub fn reset_first_use_providers() { PROVIDER_NAMED.with(|named| named.set(false)); }

/// Run the provider named for the undefined `token` ([`name_first_use_provider`]), until it has provided once; `true`
/// ⇒ `token` now has a meaning, retry it. Asked at every undefined-CS site, after [`try_autoload`] and
/// [`try_refused_environment_definition`].
pub fn provide_on_first_use(token: &Token) -> crate::common::error::Result<bool> {
  if !PROVIDER_NAMED.with(std::cell::Cell::get) {
    return Ok(false);
  }
  let key = token.with_cs_name(|cs| format!("{cs}:first@use@provider"));
  // probe-only: a name never given a provider has no interned key
  if crate::common::arena::get(&key).is_none() {
    return Ok(false);
  }
  let Some(crate::state::Stored::Token(provider)) = crate::state::lookup_value(&key) else {
    return Ok(false);
  };
  let done = provider.with_cs_name(|cs| format!("{cs}:first@use@done"));
  if crate::state::lookup_bool(&done) {
    return Ok(false);
  }
  if let Some(defn) = crate::state::lookup_expandable(&provider, None)? {
    defn.invoke(false)?;
  }
  // a provider may decline (a plain TeX document): it is asked again at the next use
  let provided = crate::state::lookup_definition(token)?.is_some();
  if provided {
    crate::state::assign_value(
      &done,
      crate::state::Stored::Bool(true),
      Some(crate::state::Scope::Global),
    );
  }
  Ok(provided)
}
