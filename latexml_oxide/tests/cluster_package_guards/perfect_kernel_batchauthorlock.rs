//! AUTHORLOCK (OXIDIZED_DESIGN_DIVERGENCES #1589): what the ruling of 2026-12-25 keeps ours where pdflatex fails, so
//! that no PDF tells the output. The rest are `% row:` lines (repros `*/document_*`, `*/style_*`).
use super::{
  perfect_kernel_batch46::{error_count, warning_count},
  perfect_kernel_batch84b::text,
};

fn convert(tex: &str) -> (String, String) {
  latexml::util::test::convert_with(tex, Some("ar5iv.sty"))
}

/// `\begin{align}` after a bare `\def\align` is our environment, without a Warning (2208.12411, 2208.11786; pdflatex:
/// errors in the display).
#[test]
fn begin_align_stays_ours_after_a_bare_align() {
  let (log, xml) = convert(
    r"\documentclass{article}\usepackage{amsmath}
\def \align {{\mathbf A}}
\begin{document}
First $\align v$ text.
\begin{align} a&=\align b\\ c&=d \end{align}
Second.
\end{document}",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert!(xml.contains(r#"tex="{\mathbf{A}}v""#), "{xml}");
  assert_eq!(xml.matches("<equationgroup").count(), 1, "{xml}");
  assert_eq!(xml.matches("<tag>(2)</tag>").count(), 1, "{xml}");
  assert!(text(&xml).contains("Second."), "{xml}");
}

/// Our `{align}` inside `{equation}` is our `{aligned}`, not the document's `\aligned` (2508.21226; pdflatex:
/// "Erroneous nesting of equation structures").
#[test]
fn align_in_an_equation_runs_our_aligned() {
  let (log, xml) = convert(
    r"\documentclass{article}\usepackage{amsmath}
\renewcommand{\aligned}[1]{&#1}
\begin{document}
\begin{equation}\begin{align} e&=f\\ g&=h \end{align}\end{equation}
Second.
\end{document}",
  );
  assert_eq!((error_count(&log), warning_count(&log)), (0, 0), "{log}");
  assert_eq!(xml.matches("<tag>(1)</tag>").count(), 1, "{xml}");
  assert!(!xml.contains(r"\aligned{"), "{xml}");
  assert!(text(&xml).contains("Second."), "{xml}");
}

/// A list that calls itself is no copy of ours: `\begin{itemize}` stays our list, under IEEEtran too, whose
/// `\begin{itemize}` means its `{IEEEitemize}` (pdflatex: "TeX capacity exceeded [grouping levels=255]").
#[test]
fn list_that_calls_itself_stays_ours() {
  if !latexml::util::test::check_requirements(&["IEEEtran.cls"]) {
    return;
  }
  for class in ["article", "IEEEtran"] {
    let (log, xml) = convert(&format!(
      r"\documentclass{{{class}}}
\renewenvironment{{itemize}}{{\begin{{itemize}}\setlength\itemsep{{0pt}}}}{{\end{{itemize}}}}
\begin{{document}}
First.
\begin{{itemize}}\item a\end{{itemize}}
Last.
\end{{document}}"
    ));
    assert_eq!(
      (error_count(&log), warning_count(&log)),
      (0, 0),
      "{class}: {log}"
    );
    assert_eq!(xml.matches("<itemize").count(), 1, "{class}: {xml}");
    assert_eq!(xml.matches("<item ").count(), 1, "{class}: {xml}");
    assert!(text(&xml).contains("Last."), "{class}: {xml}");
  }
}
