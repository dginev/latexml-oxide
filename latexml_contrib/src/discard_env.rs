//! Shared helper: discard an environment body by reading tokens up to
//! matching `\end{kind}`. Mirrors the Perl `discard_env_body` closures
//! used in ar5iv-bindings/nicematrix / forest / diagrams / pb-diagram
//! stub packages. Here the users are pb-diagram's stub and animate's body
//! reader; Paul Taylor's `diagrams` is a native binding
//! (diagrams_tex.rs, OXIDIZED_DESIGN_DIVERGENCES #589).
//!
//! Perl reference (identical across those stubs):
//! ```perl
//! sub discard_env_body {
//!   my ($stomach, $kind) = @_;
//!   my $gullet = $stomach->getGullet;
//!   $stomach->bgroup;
//!   if (!$reported{$kind}) {
//!     $reported{$kind} = 1;
//!     Error('undefined', "{$kind}", $gullet,
//!       "$kind has no support, this is a stub binding."); }
//!   while (my $_ = $gullet->readUntil(T_CS('\end'))) {
//!     my $_drop_open = $gullet->readToken;
//!     my $env        = $gullet->readBalanced;
//!     last if ToString($env) eq $kind; }
//!   $stomach->egroup;
//!   return; }
//! ```

use latexml_package::prelude::*;
use rustc_hash::FxHashSet as HashSet;

/// One error per kind per conversion run, matching Perl's `our $reported{$kind}` cache inside each stub package. A rollback
/// puts it back with the diagnostic it discards: a rehearsal's report left the document's own unsaid.
static REPORTED: DocumentState<HashSet<String>> = DocumentState::new("discard_env_reported");

/// Read the raw (unexpanded) tokens of the current environment body up to
/// the first `\end{kind}`, which is consumed and not returned; an `\end` of
/// another environment inside the body is kept. The one mechanism behind
/// every binding that captures or discards a body wholesale (animate's frame
/// discard, the stub discard below) — batch 56bc.
/// `read_balanced(…, false, false)`: the `{` after `\end` was just consumed,
/// so the balanced read starts inside it (Perl's argless `readBalanced`).
pub fn read_env_body_tokens(kind: &str) -> Result<Vec<Token>> {
  let end_delim = Tokens!(T_CS!("\\end"));
  let mut body: Vec<Token> = Vec::new();
  loop {
    if let Some(toks) = read_until(&end_delim)? {
      body.extend(toks.unlist());
    }
    let Some(open) = read_token()? else {
      break; // end of input
    };
    let env = read_balanced(ExpansionLevel::Off, false, false)?;
    if env.to_string() == kind {
      break;
    }
    body.push(T_CS!("\\end"));
    body.push(open);
    body.extend(env.unlist());
    body.push(T_END!());
  }
  Ok(body)
}

/// Read and discard the body up to and including the matching `\end{kind}`,
/// with a one-time stub warning per `kind`.
pub fn discard_env_body(kind: &str, source: &str) -> Result<()> {
  bgroup();
  report_stub_once(kind, source)?;
  let _body = read_env_body_tokens(kind)?;
  egroup()?;
  Ok(())
}

/// The one-per-kind stub diagnostic.
fn report_stub_once(kind: &str, source: &str) -> Result<()> {
  let first_time = REPORTED.update(|set| {
    if set.contains(kind) {
      false
    } else {
      set.insert(kind.to_string());
      true
    }
  });
  if first_time {
    let obj = format!("{{{}}}", kind);
    let msg = format!(
      "{} has no support in {}, this is a stub binding.",
      kind, source
    );
    // A Warn, not the Perl stubs' Error: the body is discarded cleanly.
    Warn!("undefined", &obj, msg);
  }
  Ok(())
}
