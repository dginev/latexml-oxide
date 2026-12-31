## Notes

- `\RenewCommandCopy\subsection\S` and `\LetLtxMacro\subsection\S` still open false headings (0.8.0 and pdflatex print
  the sign): both define, and the lock refuses it. No paper known.
- `\let\subsection\S \renewcommand\subsection{\S~}`: a false heading, the lock's (0.8.0 "§3."). No paper known.
- `\let` of `\LaTeX`, `\footnote`, `\title` or `\maketitle` to `\S`, `\P` or `\textbf` is refused (0.8.0 took it). No
  paper known; the refusal keeps 1712.07561's `\let\footnote\thanks` notes.

## Closes

- LETROBUST, its `\let` half (the heading without a title argument is batch HEADNOARG) — a `\let` of a locked heading to
  a robust command of LaTeXML's own takes (`state::gives_heading_away`, OD 568), and a redefinition the lock refuses
  later puts the heading back. Witnesses math0103224, math0102183, math0104140, math0201114, 1707.09176, 1811.08199,
  2102.07848. Guards: the rows of `macro-state/heading_let_*`.
