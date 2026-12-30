//! Perl-style local assignments (dynamic scope)
//!
//! This module provides stack-based dynamic scoping for global state,
//! matching Perl's `local` mechanism. Each "localized" field uses a `Vec<T>`
//! as a stack: push to shadow, pop to restore.
//!
//! ## RAII Guards
//!
//! Each localized variable has a corresponding `Guard` type that pushes on
//! creation and pops on `Drop`. This prevents leaked state on early returns
//! or panics:
//!
//! ```rust,no_run
//! # use latexml_core::common::local_assignments::*;
//! # use latexml_core::token::Token;
//! # fn example(token: Token) {
//! let _guard = local_current_token_guard(token);
//! // ... do work ...
//! // guard auto-pops when _guard goes out of scope
//! # }
//! ```
//!
//! The explicit `set_*/expire_*` pairs still exist for cases where
//! RAII doesn't fit (e.g., cross-function push/pop with different lifetimes).

use std::{cell::RefCell, rc::Rc, sync::LazyLock};

use crate::{
  Digested, alignment::template::Template, definition::conditional::IfFrame, token::Token,
};

/// These are fields realized via Perl's "local" mechanism in LaTeXML,
/// but (for now) require explicit "expire" calls in Rust.
/// Ideally their ergonomics gets improved, or we gradually phase them out.
#[derive(Debug, Default)]
pub struct Localized {
  dual_branch:       Vec<&'static str>,
  if_frames:         Vec<Option<Rc<RefCell<IfFrame>>>>,
  current_token:     Vec<Invocation>,
  align_group_count: Vec<i32>, // was $LaTeXML::ALIGN_STATE
  reading_alignment: Vec<Digested>,
  build_template:    Vec<Template>,
  unlocked:          Vec<bool>,
}

/// One token being expanded or digested ([`local_current_token`]).
#[derive(Debug)]
struct Invocation {
  token:     Token,
  /// see [`abandon_current_call`]
  abandoned: bool,
}

macro_rules! locals {
  () => {
    (*LOCALIZED_VARS).borrow()
  };
}
macro_rules! locals_mut {
  () => {
    (*LOCALIZED_VARS).borrow_mut()
  };
}

thread_static! {
  static LOCALIZED_VARS: RefCell<Localized> = RefCell::new(Localized::default());
}

/// Reset all localized variables to their default state.
/// Must be called between conversion runs to prevent state pollution.
pub fn initialize_localized() { *locals_mut!() = Localized::default(); }

/// sets a (originally Perl-local) `IfFrame` that needs to be manually expired.
pub fn set_ifframe(if_frame: Option<Rc<RefCell<IfFrame>>>) {
  locals_mut!().if_frames.push(if_frame);
}

/// retrieves the most recent (originally Perl-local) `IfFrame`
pub fn get_ifframe() -> Option<Rc<RefCell<IfFrame>>> {
  match locals!().if_frames.last() {
    Some(Some(frame)) => Some(Rc::clone(frame)),
    _ => None,
  }
}
/// expires the most recent (originally Perl-local) `IfFrame`
pub fn expire_ifframe() { locals_mut!().if_frames.pop(); }
/// Number of currently open conditional frames (`\if…` whose `\fi` has not
/// been digested yet). Zero at any clean point between top-level constructs —
/// the fragment-yield seam predicate requires exactly that.
pub fn open_conditional_count() -> usize { locals!().if_frames.len() }
/// localizes a new current token. see `Stomach::invoke_token`
pub fn local_current_token(token: Token) {
  locals_mut!()
    .current_token
    .push(Invocation { token, abandoned: false });
}
/// expires the most recent (localized) current token.
pub fn expire_current_token() { locals_mut!().current_token.pop(); }
/// gets the (localized) current token
pub fn get_current_token() -> Option<Token> {
  locals!().current_token.last().map(|call| call.token)
}
/// The call of the current token is abandoned (tex.web §392 "Report a runaway argument and abort"): the mark is on its
/// own invocation and goes with it ([`expire_current_token`]).
pub fn abandon_current_call() {
  if let Some(call) = locals_mut!().current_token.last_mut() {
    call.abandoned = true;
  }
}
/// Whether [`abandon_current_call`] marked the innermost open invocation.
pub fn current_call_abandoned() -> bool {
  locals!()
    .current_token
    .last()
    .is_some_and(|call| call.abandoned)
}

/// sets the (localized) flag for "dual branch"
pub fn set_dual_branch(mode: &'static str) { locals_mut!().dual_branch.push(mode); }
/// expire (localized) flag for "dual branch"
pub fn expire_dual_branch() { locals_mut!().dual_branch.pop(); }
/// get the current value for "dual branch"
pub fn get_dual_branch() -> Option<&'static str> { locals!().dual_branch.last().cloned() }

/// Cached snapshot of `LXML_TRACE_ALIGN_STATE`: print every change of the
/// alignment ledger (tex.web `align_state`) with the current token and a
/// short backtrace, to bisect a ledger drift (a cell-ending `&`/`\\` is only
/// recognized at `align_group_count()==0`). Debug aid, off by default.
static TRACE_ALIGN_STATE: LazyLock<bool> =
  LazyLock::new(|| std::env::var("LXML_TRACE_ALIGN_STATE").is_ok());

fn trace_align_state(what: &str, before: i32, after: i32) {
  if *TRACE_ALIGN_STATE && !locals!().reading_alignment.is_empty() {
    let tok = get_current_token()
      .map(|t| t.to_string())
      .unwrap_or_default();
    let bt = std::backtrace::Backtrace::force_capture().to_string();
    let frames: Vec<&str> = bt
      .lines()
      .filter(|l| l.contains("latexml_") && !l.contains("local_assignments"))
      .take(4)
      .map(str::trim)
      .collect();
    eprintln!(
      "ALIGN_STATE {what}: {before} -> {after} at {tok} | {}",
      frames.join(" < ")
    );
  }
}

/// Bump the current `align_state` by `delta` (tex.web §358: `left_brace:
/// incr(align_state)`, `right_brace: decr(align_state)`), returning the new
/// value. Every scanned `{`/`}` lands here, so it is one thread-local
/// borrow; the trace's before/after read is behind the off-by-default switch.
fn shift_align_group_count(delta: i32) -> i32 {
  let mut locals = locals_mut!();
  match locals.align_group_count.last_mut() {
    Some(v) => {
      *v += delta;
      *v
    },
    None => {
      locals.align_group_count.push(delta);
      delta
    },
  }
}
pub fn increment_align_group_count() {
  let after = shift_align_group_count(1);
  if *TRACE_ALIGN_STATE {
    trace_align_state("+1", after - 1, after);
  }
}
pub fn decrement_align_group_count() {
  let after = shift_align_group_count(-1);
  if *TRACE_ALIGN_STATE {
    trace_align_state("-1", after + 1, after);
  }
}

pub fn state_is_unlocked() -> bool { locals!().unlocked.last().copied().unwrap_or(false) }
pub fn local_state_unlocked(v: bool) { locals_mut!().unlocked.push(v); }
/// Whether a reader re-locked the state explicitly: code that is not the document's own text, a raw file's or a hook's
/// (`\AtBeginDocument`'s, run by `\begin{document}`), as Perl runs them under `$UNLOCKED=0`.
pub fn state_is_relocked() -> bool { locals!().unlocked.last() == Some(&false) }
pub fn expire_state_unlocked() { locals_mut!().unlocked.pop(); }

pub fn align_group_count() -> i32 {
  locals!()
    .align_group_count
    .last()
    .copied()
    .unwrap_or_default()
}
pub fn set_align_group_count(v: i32) {
  trace_align_state("set", align_group_count(), v);
  match locals_mut!().align_group_count.last_mut() {
    Some(gc) => {
      *gc = v;
    },
    _ => {
      locals_mut!().align_group_count.push(v);
    },
  }
}
pub fn local_align_group_count(v: i32) { locals_mut!().align_group_count.push(v); }
/// The alignment brace count as it stands (tex.web's `align_state`, with its stack of saved values), to be put back by
/// [`restore_align_group_count`] after a digestion whose tokens are not the document's input.
pub fn mark_align_group_count() -> (usize, Option<i32>) {
  let locals = locals!();
  (
    locals.align_group_count.len(),
    locals.align_group_count.last().copied(),
  )
}
/// Puts back the alignment brace count [`mark_align_group_count`] read: the stack at its depth then, the current value
/// as it was. A `{` the abandoned digestion scanned and never closed is no longer counted against the document's `&`s.
pub fn restore_align_group_count(mark: (usize, Option<i32>)) {
  let (depth, value) = mark;
  trace_align_state("restore", align_group_count(), value.unwrap_or_default());
  let mut locals = locals_mut!();
  let stack = &mut locals.align_group_count;
  stack.truncate(depth);
  if let Some(value) = value {
    if stack.len() < depth {
      stack.resize(depth, value);
    }
    if let Some(top) = stack.last_mut() {
      *top = value;
    }
  }
}
pub fn expire_align_group_count() -> Option<i32> { locals_mut!().align_group_count.pop() }

/// Disables tab marks for the lifetime of the guard, restoring the previous
/// count on drop — what ltcmd does around every argument it reads: latex.ltx:2103-2110
/// (`\__cmd_start:nNNnnn`) opens `\group_align_safe_begin:` (closed at :2128), which raises `align_state`
/// by the backquote-constant rule (tex.web §442), and physics.sty does it by hand around its fenced reads
/// (`{\ifnum\z@=`}\fi`, physics.sty:35/74/141). TeX's own `macro_call` (§389-399) does NOT disable tab
/// marks — the `{disable tab marks, etc.}` of `align_state:=1000000` is `read_toks`, behind `\read`
/// (tex.web §482) — so a plain macro's delimited argument holding an `&` inside an alignment errs in TeX
/// too ("Argument of \… has an extra }"); arming this in `Parameters::read_arguments` would be unfaithful.
/// For an ltcmd/physics reader, without it a `&` in a **delimiter-fenced** argument reaches the alignment as a
/// cell break: for
/// `\mqty( b_0 &0 \\ 0 &b_1 )` (physics.sty, witness 2605.05903) the row splits
/// mid-argument and the alignment then cannot close its own group —
/// `Error:unexpected:\lx@begin@alignment Attempt to close a group that switched
/// to mode restricted_horizontal` — truncating the rest of the document. The
/// brace form `\mqty{…}` was always safe because cell scanning skips balanced
/// groups; `(…)` is not a group. Perl raises the identical error (11 of them on
/// the 14-line repro), so this is beyond-Perl and `pdflatex`, which renders the
/// repro silently, is the ground truth.
///
/// Only armed inside an alignment: outside one there are no tab marks to
/// suppress, which keeps this off the hot path for every ordinary macro call.
/// 28 papers of the 2026-07-29 bibliography-absence residual truncate here.
pub struct SuppressedTabMarks(Option<i32>);

impl SuppressedTabMarks {
  pub fn for_argument_scan() -> Self {
    if has_reading_alignment() {
      let saved = align_group_count();
      set_align_group_count(1_000_000);
      Self(Some(saved))
    } else {
      Self(None)
    }
  }
}

impl Drop for SuppressedTabMarks {
  fn drop(&mut self) {
    if let Some(saved) = self.0 {
      set_align_group_count(saved);
    }
  }
}

pub fn get_reading_alignment() -> Option<Digested> { locals!().reading_alignment.last().cloned() }
pub fn has_reading_alignment() -> bool { !locals!().reading_alignment.is_empty() }
pub fn local_reading_alignment(alignment: &Digested) {
  locals_mut!().reading_alignment.push(alignment.clone());
}
pub fn expire_reading_alignment() -> Option<Digested> { locals_mut!().reading_alignment.pop() }

pub fn local_build_template(template: Template) { locals_mut!().build_template.push(template); }
pub fn set_build_template(template: Template) {
  *locals_mut!()
    .build_template
    .last_mut()
    .expect("set_build_template should not be called before the first local_build_template") =
    template;
}
pub fn take_build_template() -> Option<Template> { locals_mut!().build_template.pop() }

pub fn with_current_build_template<R, FnR>(caller: FnR) -> R
where FnR: FnOnce(Option<&mut Template>) -> R {
  caller(locals_mut!().build_template.last_mut())
}

/// Runs `caller` on the alignment template being built, if one is. A column type's `\NC@rewrite@<c>` expanded outside
/// a preamble (an `\edef` that meets it) builds nothing: in TeX it only yields tokens there (`\NC@find p{…}`), and
/// unwrapping the missing template panicked (2605.18869: tabularx's `X`, current inside a tabularx since 61s, met by an
/// `\edef` while an algorithm's unclosed group was open).
pub fn with_building_template(caller: impl FnOnce(&mut Template)) {
  if let Some(template) = locals_mut!().build_template.last_mut() {
    caller(template);
  }
}

// ============================================================
// RAII Guards — auto-restore on Drop
// ============================================================

/// Generic RAII guard that calls an expire function on drop.
/// Zero-cost when the expire function is a simple fn pointer.
pub struct LocalGuard {
  expire: fn(),
}
impl Drop for LocalGuard {
  fn drop(&mut self) { (self.expire)(); }
}

/// Push a localized current token; returns guard that pops on drop.
pub fn local_current_token_guard(token: Token) -> LocalGuard {
  local_current_token(token);
  LocalGuard { expire: expire_current_token }
}

/// Push a localized if-frame; returns guard that pops on drop.
pub fn local_ifframe_guard(frame: Option<Rc<RefCell<IfFrame>>>) -> LocalGuard {
  set_ifframe(frame);
  LocalGuard { expire: expire_ifframe }
}

/// Push a localized dual branch; returns guard that pops on drop.
pub fn local_dual_branch_guard(mode: &'static str) -> LocalGuard {
  set_dual_branch(mode);
  LocalGuard { expire: expire_dual_branch }
}

/// Push a localized align group count; returns guard that pops on drop.
pub fn local_align_group_count_guard(v: i32) -> LocalGuard {
  local_align_group_count(v);
  LocalGuard {
    expire: || {
      expire_align_group_count();
    },
  }
}

/// Push a localized state unlocked flag; returns guard that pops on drop.
pub fn local_state_unlocked_guard(v: bool) -> LocalGuard {
  local_state_unlocked(v);
  LocalGuard { expire: expire_state_unlocked }
}

/// Push a localized reading alignment; returns guard that pops on drop.
pub fn local_reading_alignment_guard(alignment: &Digested) -> LocalGuard {
  local_reading_alignment(alignment);
  LocalGuard {
    expire: || {
      expire_reading_alignment();
    },
  }
}

// ============================================================
// Unit tests
// ============================================================

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_dual_branch_push_pop() {
    initialize_localized();
    assert_eq!(get_dual_branch(), None);
    set_dual_branch("true");
    assert_eq!(get_dual_branch(), Some("true"));
    set_dual_branch("false");
    assert_eq!(get_dual_branch(), Some("false"));
    expire_dual_branch();
    assert_eq!(get_dual_branch(), Some("true"));
    expire_dual_branch();
    assert_eq!(get_dual_branch(), None);
  }

  #[test]
  fn test_dual_branch_guard_auto_restore() {
    initialize_localized();
    assert_eq!(get_dual_branch(), None);
    {
      let _guard = local_dual_branch_guard("guarded");
      assert_eq!(get_dual_branch(), Some("guarded"));
    }
    // Guard dropped — value restored
    assert_eq!(get_dual_branch(), None);
  }

  #[test]
  fn test_align_group_count() {
    initialize_localized();
    assert_eq!(align_group_count(), 0);
    local_align_group_count(10);
    assert_eq!(align_group_count(), 10);
    increment_align_group_count();
    assert_eq!(align_group_count(), 11);
    decrement_align_group_count();
    assert_eq!(align_group_count(), 10);
    expire_align_group_count();
    assert_eq!(align_group_count(), 0);
  }

  #[test]
  fn test_align_group_count_guard() {
    initialize_localized();
    assert_eq!(align_group_count(), 0);
    {
      let _guard = local_align_group_count_guard(42);
      assert_eq!(align_group_count(), 42);
      increment_align_group_count();
      assert_eq!(align_group_count(), 43);
    }
    // Guard dropped — outer value restored
    assert_eq!(align_group_count(), 0);
  }

  #[test]
  fn test_state_unlocked() {
    initialize_localized();
    assert!(!state_is_unlocked());
    local_state_unlocked(true);
    assert!(state_is_unlocked());
    {
      let _guard = local_state_unlocked_guard(false);
      assert!(!state_is_unlocked());
    }
    assert!(state_is_unlocked());
    expire_state_unlocked();
    assert!(!state_is_unlocked());
  }
}
