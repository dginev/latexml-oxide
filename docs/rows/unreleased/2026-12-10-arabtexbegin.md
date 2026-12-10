## Rows

v0.8.2:

  - BEGINONLYENV — [binding] an environment a binding defines only as `\begin{name}` (about 50: `lstlisting`,
    `minted`, `forest`, `dmath`, `NoHyper` …), or whose `\name` form does not open the frame `\end{name}` closes,
    is invisible to a copy of latex.ltx's `\begin` (`\@ifundefined{#1}…\csname #1\endcsname`): a preamble's own copy,
    `\protected\def\begin#1{\@ifundefined{#1}{…}{…\csname #1\endcsname}…\begingroup\let\end\a@l@end…}`, then
    `\begin{figure}\caption{A caption.}\end{figure}` gives 1 Error "Can't close environment figure" and 1 Warning
    (pdflatex 0 `!`; the same with `\let\a@l@end\end` and no arabtex). arabtex's own copy (alatex.sty:113-120) is
    answered by its binding since ARABTEXBEGIN. Witness 2510.12845 (295 errors, its preamble patches `\begin` for
    arabtex; unchanged by ARABTEXBEGIN); reach not measured; 3
