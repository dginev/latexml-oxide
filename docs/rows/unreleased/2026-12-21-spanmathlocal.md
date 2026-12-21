## Rows

Residuals found by SPANMATHLOCAL's review probes; each is the same on main (MAIN1424). Synthetic-only.

v0.8.2:

  - SPANKWPEEK — [alignment] a `\span` read by a keyword scan or a `\futurelet` peek in an `\omit`ted math-`array`
    cell closes the cell's text box: `\def\x{A}$\begin{array}{ccc} \omit a\def\x{B}\hskip 1pt\span\omit plus 2pt
    [\x] & y\end{array}$` (or `\newcommand\foo[1][x]{#1}` then `\foo\span\omit [\x]`) prints "[A]", pdflatex "[B]"
    (tex.web §791 keeps the cell's group); `tex=` shows `}\hbox{`. 3
  - MATRIXOMITTEXT — [alignment] amsmath's `matrix` is `\array{*\c@MaxMatrixCols c}` (amsmath.sty:1073), so an
    `\omit`ted cell is text in pdflatex, but stays math in ours: `$\begin{matrix} \omit ab & c\end{matrix}$` reads
    `a * b`. 1
  - INTERCOLTEX — [alignment] a `\span` out of an `\omit`ted math-`array` cell shows the internal `\lx@intercol` in
    `tex=`: `$\begin{array}{ccc} \omit a\span b & c\end{array}$` gives `\hbox{a}\lx@intercol\hfil b&c`. 1
  - SPANNOEXPANDOMIT — [alignment] `\def\fo{\omit}` then `\omit a\def\x{B}\span\noexpand\fo [\x]` in a math `array`:
    pdflatex "Misplaced \omit" (the `\omit` comes after §791's look) and "[B]"; ours 0 errors and "[A]". 1

## Notes

  - SPANMATHCOLGROUP: a `\def` in a template (non-`\omit`) math `array` column survives a `\span`: `x & \def\x{B}a\span [\x]`, pdflatex "[A]" (the `$` group), ours "[B]" (base, Perl alike).
  - SPANOMITTOMATH: in an `array`, `\omit a\def\x{B}\span b [\x]` (the span into a template math column) prints "[A]", pdflatex and Perl "[B]": the text box closes at the `\span` (base alike).
  - SPANPASTROW: `x & y & \omit a\def\x{B}\span\omit b[\x]` past the last column of a `{ccc}` `array`: TeX changes the `\span` to `\cr` ("b[A]" starts a row, tex.web §792); ours keeps "a" and "b[A]" in a fallback column, 1 Error (base alike; guard `kernel-alignment/span_omit_past_the_preamble_end_takes_the_base_path.tex`).

## Closes

  - SPANMATHLOCAL
