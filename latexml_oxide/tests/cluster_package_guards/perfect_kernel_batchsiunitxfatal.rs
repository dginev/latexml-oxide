//! Red/green guards for SIUNITXFATAL: the siunitx binding lets the Fatal of a unit's expansion propagate, as Perl's
//! does (siunitx.sty.ltxml:1132 `ExpandPartially`, no `eval`), so a loop in a declared unit stops the reading and the
//! document keeps nothing (R35.A, OD #251) instead of reading on with its Errors muted.
use latexml::util::test::{convert_with_setup_then, convert_with_status};

/// The converted log's lines that begin with `prefix` (`Error:`, `Fatal:`).
fn lines_with<'a>(log: &'a str, prefix: &str) -> Vec<&'a str> {
  log
    .lines()
    .filter(|line| line.starts_with(prefix))
    .collect()
}

/// The XML of a conversion that kept nothing.
const NO_DOCUMENT: &str = r#"<?xml version="1.0" encoding="UTF-8"?>"#;

/// A unit declared to loop, `\DeclareSIUnit{\lps}{\loopy}`, read by `\SI{400}{\lps}` (`six_process_units`), under the
/// CLI's pushback limit: the loop's `Timeout:PushbackLimit` reaches the digestion loop, which does not recover, as for
/// the same loop without siunitx. The binding discarded the Fatal and the document kept "After the loop" and a
/// `\ERROR` in the math. The loop is a genuine TeX loop (pdflatex: "TeX capacity exceeded", no PDF). 2507.15382's
/// `\DeclareSIUnit{\gbps}{G\acl{bit}/s}`, 2606.10708 and 2003.10405 looped only in our emulation, which expanded acro's
/// protected `\acl` in full (fixed by SIUNITROBUST; pdflatex prints them); 2211.02491 (hepunits' `\eVc`) loops in ours
/// too, 1503.05496 fails in pdflatex as well; 2207.05816.
/// Repro package-bindings/siunitx_unit_loop_stops_reading.
#[test]
fn siunitx_unit_loop_stops_reading() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_unit_loop_stops_reading.tex"
  );
  let (log, xml, status_code) = convert_with_setup_then(
    tex,
    None,
    || latexml_core::gullet::set_pushback_limit(Some(latexml_core::gullet::TOKEN_LIST_LIMIT)),
    |_| latexml_core::common::error::get_status_code(),
  );
  assert_eq!(lines_with(&log, "Error:"), Vec::<&str>::new(), "{log}");
  assert_eq!(
    lines_with(&log, "Fatal:"),
    vec!["Fatal:Timeout:PushbackLimit Pushback limit of 5000000 exceeded, infinite loop?"],
    "{log}"
  );
  assert!(
    log.contains("resource failure (Timeout/PushbackLimit) — not recovering"),
    "{log}"
  );
  assert_eq!(status_code, 3, "{log}");
  assert_eq!(xml.trim(), NO_DOCUMENT, "{log}");
}

/// The same loop through `\si{\lps}` with no pushback limit, so the gullet's cycle guard ends it: its
/// `Timeout:Recursion`, which keeps nothing (OD #251), reaches the digestion loop too (2611.34113's class).
/// Repro package-bindings/siunitx_si_unit_loop_stops_reading.
#[test]
fn siunitx_si_unit_loop_stops_reading() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/package-bindings/siunitx_si_unit_loop_stops_reading.tex"
  );
  let (log, xml, _status, status_code) = convert_with_status(tex, None);
  assert_eq!(lines_with(&log, "Error:"), Vec::<&str>::new(), "{log}");
  assert_eq!(
    lines_with(&log, "Fatal:"),
    vec![
      "Fatal:Timeout:Recursion Infinite expansion loop: a window of 2 token(s) repeated 100+ times"
    ],
    "{log}"
  );
  assert_eq!(status_code, 3, "{log}");
  assert_eq!(xml.trim(), NO_DOCUMENT, "{log}");
}
