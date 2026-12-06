//! Red/green guard for EMPHEQLEFTTAB round 1: an Error raised while empheq's `left`/`right` box is digested
//! (`\lx@empheq@box`, a token list read from `digest()`'s own mouth) is located in the document, as Perl's
//! `getLocator` walks past a mouth with no source (Gullet.pm:150-162; `gullet.rs` `get_location_opt`). The pinned
//! repro rows of the batch are in `tools/perfect_kernel/repros/package-bindings/empheq_*`.
use super::perfect_kernel_batch46::{convert_with, error_count, warning_count};

/// Each Error of `log`: its first line and the location line after it.
fn errors_at(log: &str) -> Vec<(String, String)> {
  let lines: Vec<&str> = log.lines().collect();
  lines
    .iter()
    .enumerate()
    .filter(|(_, line)| line.starts_with("Error:"))
    .map(|(i, line)| {
      (
        line.to_string(),
        lines.get(i + 1).unwrap_or(&"").trim().to_string(),
      )
    })
    .collect()
}

/// An undefined command in `left` and in `right`: each Error says where in the file the box is set (pdflatex: 4 `!`,
/// "Undefined control sequence", l.6, empheq setting each box twice); was `at Anonymous String.`.
#[test]
fn empheq_box_error_is_located_in_the_file() {
  let tex = r"\documentclass{article}\usepackage{amsmath}\usepackage[overload]{empheq}
\begin{document}
\begin{empheq}[left={\undefinedfoo F=}, right={=\undefinedbar}]{align}
a &= b\\
c &= d
\end{empheq}
\end{document}
";
  let (log, xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (2, 0), "{log}");
  assert_eq!(
    errors_at(&log),
    [
      (
        r"Error:undefined:\undefinedfoo The token T_CS[\undefinedfoo] is not defined.".to_string(),
        "at t.tex; line 4 col 2 - line 4 col 2".to_string()
      ),
      (
        r"Error:undefined:\undefinedbar The token T_CS[\undefinedbar] is not defined.".to_string(),
        "at t.tex; line 6 col 1 - line 6 col 13".to_string()
      ),
    ],
    "{log}"
  );
  assert_eq!(xml.matches("<equation xml:id=").count(), 2, "{xml}");
}

/// The core change behind the guard above, where main said `at Anonymous String.`: an Error raised while a footnote, a
/// heading, an `\AtBeginDocument` hook or `\scantokens` is digested names its line in the file, as Perl does (0.8.8:
/// lines 3, 4, 6 and 7; pdflatex 5 `!`, "Undefined control sequence", l.3, l.4, l.6 twice, l.1 of the scanned text).
#[test]
fn a_digested_argument_error_names_its_file_line() {
  let tex = r"\documentclass{article}
\AtBeginDocument{\undefinedAB}
\begin{document}
Hello.\footnote{in note \undefinedG}

\section{Title \undefinedH}
\scantokens{Scan \undefinedB{} two}
\end{document}
";
  let (log, _xml) = convert_with(tex, Some("ar5iv.sty"));
  assert_eq!((error_count(&log), warning_count(&log)), (4, 0), "{log}");
  let undefined = |cs: &str, at: &str| {
    (
      format!(r"Error:undefined:\{cs} The token T_CS[\{cs}] is not defined."),
      at.to_string(),
    )
  };
  assert_eq!(
    errors_at(&log),
    [
      undefined("undefinedAB", "at t.tex; line 3 col 1 - line 3 col 17"),
      undefined("undefinedG", "at t.tex; line 4 col 1 - line 4 col 37"),
      undefined("undefinedH", "at t.tex; line 6 col 1 - line 6 col 28"),
      undefined("undefinedB", "at t.tex; line 7 col 1 - line 7 col 36"),
    ],
    "{log}"
  );
}
