//! Red/green guards for batch LOOP423C1 (OXIDIZED_DESIGN_DIVERGENCES #1319): under `\documentstyle` a declarator's
//! redefinition of a defined command, which Perl's 2.09 compatibility bypass admits (Base_Utility.pool.ltxml:38-39),
//! is dropped when its body would make the command expand into itself; LaTeX keeps the defined command. Repros
//! `tools/perfect_kernel/repros/macro-state/compat_*`. Each guard is one code path: the witnesses' binding chain
//! (`\mathbb`→`\Bbb`), the chain's own links (a macro's head, a `\let` copy, `\protect`), the sibling declarators
//! (`\providecommand`; `\newenvironment`, refused with no bypass since NEWENVCOMPAT), the package declarators (xargs,
//! etoolbox).
use latexml::util::test::convert_with;

use super::perfect_kernel_batch46::{error_count, warning_count};

macro_rules! repro {
  ($name:literal) => {
    include_str!(concat!(
      "../../../tools/perfect_kernel/repros/macro-state/",
      $name,
      ".tex"
    ))
  };
}

/// The counts `(errors, warnings)` of `log`, which must hold no Fatal.
fn counts(log: &str) -> (usize, usize) {
  assert!(!log.contains("Fatal:"), "{log}");
  (error_count(log), warning_count(log))
}

/// The `Warning:` lines of `log`, in order.
fn warnings(log: &str) -> Vec<&str> { log.lines().filter(|l| l.starts_with("Warning:")).collect() }

const BLACKBOARD_R: &str = "<XMTok font=\"blackboard\" role=\"UNKNOWN\">R</XMTok>";

/// The AMS-LaTeX 1.1 header `\newcommand{\mathbb}[1]{\Bbb{#1}}` under `\documentstyle{amsart}`: amsfonts' `\Bbb{}` is
/// `\mathbb{#1}`, so the redefinition is dropped with one Warning and the R stays blackboard (math0403365,
/// physics0403131, math0403213: Recursion Fatals, run 423). Red on MAIN1368: `Fatal:Timeout:Recursion`. The
/// `\documentclass` control (no-regression, asked by the brief): Perl's `Info:ignore` refusal, untouched.
#[test]
fn compat_newcommand_looping_through_bbb_keeps_mathbb() {
  let (log, xml) = convert_with(
    repro!("compat_newcommand_looping_through_amsfonts_bbb_is_dropped"),
    None,
  );
  assert_eq!(counts(&log), (0, 1), "{log}");
  assert_eq!(warnings(&log), [
    "Warning:ignore:\\mathbb Ignoring redefinition (\\newcommand) of \\mathbb: through \\Bbb it would expand into itself"
  ]);
  assert!(xml.contains(BLACKBOARD_R), "{xml}");

  let (log, xml) = convert_with(repro!("class_newcommand_over_mathbb_is_refused"), None);
  assert_eq!(counts(&log), (0, 0), "{log}");
  assert!(xml.contains(BLACKBOARD_R), "{xml}");
}

/// The loop test's links: the body naming the command itself (`\foa`), a `\let` copy of a macro that names it
/// (`\fob`), `\protect` passed over (`\foc`) — each dropped with a Warning. A redefinition that does not loop
/// (`\fod`) and one through a `\let` copy of the old command, which keeps the old meaning (`\foe`), still redefine:
/// Perl's bypass stands. Red on MAIN1368: `Fatal:Timeout:Recursion`, an empty document.
#[test]
fn compat_loop_test_follows_heads_and_let_copies() {
  let (log, xml) = convert_with(
    repro!("compat_newcommand_loop_test_follows_macro_heads"),
    None,
  );
  assert_eq!(counts(&log), (0, 3), "{log}");
  assert_eq!(warnings(&log), [
    "Warning:ignore:\\foa Ignoring redefinition (\\newcommand) of \\foa: through \\foa it would expand into itself",
    "Warning:ignore:\\fob Ignoring redefinition (\\newcommand) of \\fob: through \\letb it would expand into itself",
    "Warning:ignore:\\foc Ignoring redefinition (\\newcommand) of \\foc: through \\viac it would expand into itself",
  ]);
  assert!(xml.contains("<p>a1 b2 c3 dy e5z</p>"), "{xml}");
}

/// The sibling declarators: `\providecommand{\mathbb}[1]{\Bbb{#1}}` on the bypass drops its loop silently (LaTeX
/// keeps a defined command silently); `\newenvironment{foo}` through `\viafoo`→`\foo` is refused before any loop test,
/// with Perl's `Info:ignore` (no bypass, latex_constructs.pool.ltxml:2793; NEWENVCOMPAT, where LOOP423C1 dropped it
/// with a Warning). Red on MAIN1368: `Fatal:Timeout:Recursion`.
#[test]
fn compat_provide_drops_its_loop_and_newenvironment_is_refused() {
  let (log, xml) = convert_with(
    repro!("compat_provide_loop_dropped_newenvironment_refused"),
    None,
  );
  assert_eq!(counts(&log), (0, 0), "{log}");
  let infos: Vec<&str> = log
    .lines()
    .filter(|l| l.starts_with("Info:ignore:"))
    .collect();
  assert_eq!(
    infos,
    ["Info:ignore:foo Ignoring redefinition (\\newenvironment) of Environment \"foo\""],
    "{log}"
  );
  let p = concat!(
    "<p><Math mode=\"inline\" tex=\"\\mathbb{R}\" text=\"R\" xml:id=\"p1.m1\">\n        <XMath>\n",
    "          <XMTok font=\"blackboard\" role=\"UNKNOWN\">R</XMTok>\n        </XMath>\n      </Math> A[x]B</p>"
  );
  assert!(xml.contains(p), "{xml}");
}

/// The package declarators on the bypass (their bindings call `is_definable` directly): xargs' `\newcommandx` and
/// etoolbox's `\newrobustcmd` drop their loops with the Warning, `\providecommandx` and `\providerobustcmd` silently —
/// pdflatex's two "already defined" errors, "a1 b2 c3 d4". Red on MAIN1368: `Fatal:Timeout:PushbackLimit`.
#[test]
fn compat_package_declarators_drop_their_loops() {
  let (log, xml) = convert_with(repro!("compat_package_declarators_drop_their_loops"), None);
  assert_eq!(counts(&log), (0, 2), "{log}");
  assert_eq!(warnings(&log), [
    "Warning:ignore:\\foa Ignoring redefinition (\\newcommandx) of \\foa: through \\viaa it would expand into itself",
    "Warning:ignore:\\foc Ignoring redefinition (\\newrobustcmd) of \\foc: through \\viac it would expand into itself",
  ]);
  assert!(xml.contains("<p>a1 b2 c3 d4</p>"), "{xml}");
}
