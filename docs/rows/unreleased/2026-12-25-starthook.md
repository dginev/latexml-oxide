## Rows

v0.8.2:

  - LABELSHORT — [bibliography] a style whose own `\@citex` completes each citation label (`\csname
    b@\@citeb\endcsname{1}`, asa1.sty:475-494): the label alone is too short for its `\citeauthoryear`, 101 Errors and
    a Fatal (1709.09321); no other of 5,893 papers with `\@citex`. Cured by CITESEAM, which lets the style's `\@citex`
    run; 1

LONG_TAIL:

  - HOOKTITLELOOP — [frontmatter] a class whose `\@startsection@hook` runs `\maketitle` and whose own `\@maketitle`
    holds a `\section*` still ends in a Fatal (Stomach:Recursion): the refused `\maketitle` never disarms the hook
    (synthetic, no paper; pdflatex 0 `!`); 1
  - BIBINITEM — [bibliography] `\bibitem`s in an `{enumerate}` inside another list's `\item`, a heading between them:
    3 Errors, the bibliography stays in the item (synthetic; pdflatex 0 `!`); and a heading before the first
    `\bibitem` of an `{enumerate}`: 1 Error, the section in the list; 2

## Notes

- Synthetic: a heading before the first entry of a `{minipage}` inside `{thebibliography}`: 4 Errors for 2, though the
  text after the list is no longer in its last entry (pdflatex 0 `!`).
- Synthetic, older: text after a `{quote}` of `\bibitem`s goes into the last entry: `\end{quote}` ends no bibliography.

## Closes

- STARTHOOK
- LABELSHORT (v0.8.1) — moves to v0.8.2: one paper, cured by CITESEAM
