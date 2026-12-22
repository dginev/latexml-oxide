//! Red/green guards for LOOPFUSE: the diagnostic a token list ends with at its 5,000,000 tokens (OD #1517). The words
//! are guarded by the `% row:` lines of the repros; these pin which Fatal and which command the log names.
use latexml::util::test::convert_with;

/// The log's `Error:` and `Fatal:` lines.
fn diagnostics(log: &str) -> Vec<&str> {
  log
    .lines()
    .filter(|line| line.starts_with("Error:") || line.starts_with("Fatal:"))
    .collect()
}

/// An `\edef` body that expands without end stops at the limit, not at the end of memory (`Fatal:oom:alloc_failed`, which
/// the repro's own rows cannot tell apart). pdflatex: "TeX capacity exceeded". 2610.19616's class.
/// Repro expansion-primitives/edef_body_expanding_without_end_is_a_fatal.
#[test]
fn endless_edef_is_the_token_list_limit() {
  let tex = include_str!(
    "../../../tools/perfect_kernel/repros/expansion-primitives/edef_body_expanding_without_end_is_a_fatal.tex"
  );
  let (log, _xml) = convert_with(tex, None);
  assert_eq!(
    diagnostics(&log),
    vec!["Fatal:Timeout:Recursion Token list limit of 5000000 exceeded, infinite loop?"],
    "{log}"
  );
}

/// The Error of a runaway argument names the command as the document does: `\label`, not its constructor `\lx@label`.
#[test]
fn endless_label_names_label() {
  let tex = r"\documentclass{article}
\def\n{0}
\def\fill{\relax\relax\relax\relax\relax\relax\relax\relax\relax\relax}
\def\again{\fill\fill\fill\fill\fill\def\n{1}\if\n1\else\expandafter\again\fi}
\begin{document}
\section{A}\label{\again} text
\end{document}
";
  let (log, xml) = convert_with(tex, None);
  assert_eq!(
    diagnostics(&log),
    vec![
      r"Error:recursion:\label The argument of \label expands without end; it is read unexpanded"
    ],
    "{log}"
  );
  assert!(xml.contains("<p>text</p>"), "{xml}");
}
