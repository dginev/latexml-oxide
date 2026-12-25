//! A bibliography a heading interrupts: pdflatex prints a `\section*` between two `\bibitem`s inside the list; here the
//! unit closes `ltx:bibliography`, and the next `\bibitem` opens it again in that unit, its entries counting on
//! (sect11.rs `\lx@bibliography@sectioned`, `\lx@mung@bibliography`; OXIDIZED_DESIGN_DIVERGENCES #653).

use super::*;

/// The serial of the bibliography begun in this group or one around it (local: it ends with its group).
const OPEN: &str = "lx_bibliography_serial";
/// The serial of the bibliography a heading interrupted (global).
const INTERRUPTED: &str = "lx_bibliography_interrupted";
/// The number of groups open where the bibliography began (local).
const BEGUN_AT: &str = "lx_bibliography_group_depth";
/// Whether the bibliography about to begin is the interrupted one's continuation, not a list of its own.
const RESUMES: &str = "lx_bibliography_resumes";

/// Is the open bibliography interrupted by a heading no `\bibitem` has followed yet? One whose group has ended is not.
pub fn bibliography_is_interrupted() -> bool {
  let interrupted = lookup_int(INTERRUPTED);
  interrupted > 0 && interrupted == lookup_int(OPEN)
}

/// A heading interrupts the open bibliography: past the end of its group, but only inside the box or the laid-out
/// environment that holds it, which stays in the list (`\vbox{\subsection{Websites}}`, 1607.01354; a `{center}`).
pub(super) fn interrupt() {
  let groups = undo_depth().saturating_sub(lookup_int(BEGUN_AT).max(0) as usize);
  // (`begin_mode` binds it in the frame of each such list; a `{small}` or a brace group has none)
  let boxed = (0..groups).any(|frame| is_value_bound("BOUND_MODE", Some(frame)));
  let scope = if boxed { Scope::Local } else { Scope::Global };
  assign_value(INTERRUPTED, lookup_int(OPEN), Some(scope));
}

/// The open bibliography ends: nothing of it is left to continue.
pub(super) fn end() { assign_value(INTERRUPTED, 0i64, Some(Scope::Global)); }

/// The bibliography a `\bibitem` is about to open goes on with the interrupted one.
pub(super) fn resume() { assign_value(RESUMES, true, Some(Scope::Global)); }

/// A bibliography begins, in this group; whether it is the interrupted one going on. A `\begin{thebibliography}` of the
/// author's never is: TeX begins a new list, numbered from 1.
pub(super) fn begin() -> bool {
  let continues = lookup_bool(RESUMES) && bibliography_is_interrupted();
  assign_value(RESUMES, false, Some(Scope::Global));
  end();
  if !continues {
    let serial = lookup_int("lx_bibliography_serials") + 1;
    assign_value("lx_bibliography_serials", serial, Some(Scope::Global));
    assign_value(OPEN, serial, None);
    assign_value(BEGUN_AT, undo_depth() as i64, None);
  }
  continues
}
