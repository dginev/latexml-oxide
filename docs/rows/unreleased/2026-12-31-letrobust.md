## Notes

- `\RenewCommandCopy\subsection\S` and `\LetLtxMacro\subsection\S` still open false headings (0.8.0 and pdflatex print
  the sign): both define, and the lock refuses it. No paper known.
- After `\let\subsection\S`, a redefinition without a parameter that reaches no `\@startsection` still puts the heading
  back, a false one (0.8.0 right): `\renewcommand\subsection{\S~}`, `\DeclareRobustCommand\subsection{Sub.~}`, a package's
  `\let\old\paragraph \renewcommand\paragraph{\old\,}`. Fix: the lock takes it when the name is already given away. No paper
  known.
- `\DeclareRobustCommand\S{…}` by the document or a raw package, then `\let\paragraph\S`: a false heading, 0.8.0 too (the
  target is not LaTeXML's own). No paper known.
- `\let` of `\LaTeX`, `\footnote`, `\title` or `\maketitle` to `\S`, `\P` or `\textbf` is refused (0.8.0 took it). No
  paper known; the refusal keeps 1712.07561's `\let\footnote\thanks` notes.

## Closes

- LETROBUST, its `\let` half (the heading without a title argument is batch HEADNOARG) — a `\let` of a locked heading to
  a robust command of LaTeXML's own takes (`state::gives_heading_away`, OD 568), and a redefinition the lock refuses
  later puts the heading back. Witnesses math0103224, math0102183, math0104140, math0201114, 1707.09176, 1811.08199,
  2102.07848. Guards: the rows of `macro-state/heading_let_*`.
