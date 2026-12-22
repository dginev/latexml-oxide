//! What a Fatal that stops math parsing leaves. The budget is `stomach::check_math_budget`'s, checked before each formula
//! is parsed, nested ones too: at the ceiling libmarpa's out-of-memory handler aborts the process, or the watchdog ends
//! it, both with no document (1805.03107).

use latexml_core::common::error::{Error, ErrorCategory, ErrorTarget};

/// Whether `e` is the deadline's Fatal, raised where no watchdog runs (or latched by the build): the document is given
/// back at once, as it stands.
pub(super) fn is_deadline(e: &Error) -> bool {
  matches!(
    (&e.target, &e.category),
    (ErrorTarget::Timeout, ErrorCategory::Convert)
  )
}

/// Whether the formulas parsed before `e` stopped the parse are finished: after a resource Fatal, but the deadline's,
/// which leaves no time, and a restart, which keeps nothing.
pub(super) fn finishes_the_parsed(e: &Error) -> bool {
  matches!(e.target, ErrorTarget::Timeout)
    && !is_deadline(e)
    && !matches!(e.category, ErrorCategory::StreamingRestart)
}
