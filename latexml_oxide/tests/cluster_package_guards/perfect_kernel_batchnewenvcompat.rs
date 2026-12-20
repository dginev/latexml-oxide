//! Red/green guards for batch NEWENVCOMPAT: under `\documentstyle`, `\newenvironment` of a defined environment is
//! refused as under `\documentclass`. Perl's `\newenvironment` asks `IsDefined` (latex_constructs.pool.ltxml:2793),
//! which has no 2.09 compatibility bypass (Base_Utility.pool.ltxml:38-39); ours asks
//! `is_definable_latex_without_compatibility`, which keeps the autoload, fallback and stub admits (1907.04260) and
//! the plain-defined-name admit (row NEWENVPLAIN). Under an AMS class's `\documentstyle` there is no `{proof}`
//! (amsart.cls:1917-1921; the flag is set by the AMS class bindings, not by ams_support, which amsaddr loads too);
//! amsthm keeps it under any other (amsthm.sty:431). Repros
//! `tools/perfect_kernel/repros/macro-state/compat_newenvironment_*`, `compat_proof_*`.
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

/// The row's shape: `\documentstyle{article}`, `\newenvironment{foo}{[}{]}` then `\newenvironment{foo}{(}{)}`; the
/// second is ignored with Perl's `Info:ignore`, "A[x]B" (pdflatex "A[x)B" with "Command \foo already defined": row
/// NEWENVREFUSEDEND). Red on MAIN1368: "A(x)B", no Info.
#[test]
fn compat_newenvironment_over_defined_is_refused() {
  let (log, xml) = convert_with(
    repro!("compat_newenvironment_over_defined_is_refused"),
    None,
  );
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  let infos: Vec<&str> = log
    .lines()
    .filter(|l| l.starts_with("Info:ignore:"))
    .collect();
  assert_eq!(
    infos,
    ["Info:ignore:foo Ignoring redefinition (\\newenvironment) of Environment \"foo\""],
    "{log}"
  );
  assert!(xml.contains("<p>A[x]B</p>"), "{xml}");
}

/// 1907.04260's shape under `\documentstyle` (no-regression, asked by the brief): `{align}`'s meaning is only our
/// autoload trigger (amssymb loaded; `def_autoload`'s `\align`→amsmath), which the refusal without the bypass still
/// admits, so the author's eqnarray wrapper is the environment, as in Perl and pdflatex.
#[test]
fn compat_newenvironment_over_autoload_trigger_defines() {
  let (log, xml) = convert_with(
    repro!("compat_newenvironment_over_autoload_trigger_defines"),
    None,
  );
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(!log.contains("Info:ignore:align"), "{log}");
  assert_eq!(xml.matches("class=\"ltx_eqn_eqnarray").count(), 1, "{xml}");
  assert!(!xml.contains("ltx_eqn_align"), "{xml}");
}

/// `\documentstyle{amsart}` with the paper's own `\newenvironment{proof}` (math0001050, math0407426, math0503559,
/// math9409232, math9906198): under an AMS class's `\documentstyle` amsthm defines no proof (amsart.cls:1921
/// `\let\proof\relax`; Perl amsthm.sty.ltxml:177-192), so the paper's is the environment, "A[x]B" as in Perl and pdflatex. Passes on
/// MAIN1368 through the bypass; red on the `\newenvironment` fix without the amsthm port: `Info:ignore:proof`, "x∎".
#[test]
fn compat_newenvironment_proof_under_amsart_defines() {
  let (log, xml) = convert_with(
    repro!("compat_newenvironment_proof_under_amsart_defines"),
    None,
  );
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(!log.contains("Info:ignore:proof"), "{log}");
  assert!(xml.contains("<p>A[x]B</p>"), "{xml}");
}

/// amsthm's own proof, as one whole element (a bare `\begin{proof}Body.\end{proof}`).
const AMSTHM_PROOF: &str = concat!(
  "<proof>\n    <title class=\"ltx_runin\" font=\"italic\">Proof.</title>\n",
  "    <para xml:id=\"p2\">\n      <p>Body.∎</p>\n    </para>\n  </proof>"
);

/// `\documentstyle[amsthm]{article}`: amsthm.sty:431 defines `{proof}` under any `\documentstyle`; only the AMS
/// classes' compatibility tail drops it (amsart.cls:1917-1921), so amsthm's proof stands, as in pdflatex (Perl's
/// broader condition errs: KNOWN_PERL_ERRORS #1482). Green on MAIN1375; red on 0c8fcd1d59e: `Error:undefined:{proof}`.
#[test]
fn compat_proof_under_amsthm_option_is_amsthms() {
  let (log, xml) = convert_with(repro!("compat_proof_under_amsthm_option_is_amsthms"), None);
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(xml.matches("<proof").count(), 1, "{xml}");
  assert!(xml.contains(AMSTHM_PROOF), "{xml}");
}

/// `\documentstyle[theorem]{article}`: theorem.sty's borrow of amsthm's binding keeps its proof under
/// `\documentstyle` as under `\documentclass` (the borrow path, `amsthm.sty:borrowing`, not the option load above).
/// Green on MAIN1375; red on 0c8fcd1d59e: `Error:undefined:{proof}`.
#[test]
fn compat_proof_borrowed_by_theorem_option() {
  let (log, xml) = convert_with(repro!("compat_proof_borrowed_by_theorem_option"), None);
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(xml.matches("<proof").count(), 1, "{xml}");
  assert!(xml.contains(AMSTHM_PROOF), "{xml}");
}

/// `\documentstyle[amsaddr,amsthm]{article}`: amsaddr loads ams_support but is no AMS class, so amsthm after it keeps
/// its proof, as in pdflatex. A third path: the flag is the AMS class bindings', not ams_support's. Green on
/// MAIN1375; red on 14635d3f5f1: `Error:undefined:{proof}`.
#[test]
fn compat_proof_after_amsaddr_is_amsthms() {
  let (log, xml) = convert_with(repro!("compat_proof_after_amsaddr_is_amsthms"), None);
  assert!(!log.contains("Fatal:"), "{log}");
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(xml.matches("<proof").count(), 1, "{xml}");
  assert!(xml.contains(AMSTHM_PROOF), "{xml}");
}
