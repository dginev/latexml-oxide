## Rows

- v0.8.1:
  - EMPHEQLEFTTAB — `left`'s tab scan reads tokens unexpanded (`empheq_sty.rs` `has_bare_column_end`). A tab a macro
    supplies is missed: `\newcommand\TT{A & B}`, `left={\TT}` before a leading `\multicolumn` gives 15 Errors and every
    formula as text (base 1 Error, all math kept; pdflatex 2 `!`), a regression on input TeX rejects; repro
    package-bindings/empheq_left_macro_tab_before_multicolumn_red. A tab a macro's own alignment takes
    (`\newcommand\mat[1]{\begin{pmatrix}#1\end{pmatrix}}`, `left={\mat{A&B\\C&D}=}`; `\bordermatrix`) falls back:
    1 Error where pdflatex has 0 (base 1). A bare tab (`left={A & B}`) keeps base's one Error (pdflatex 2). Fix:
    digest `left` in a box outside the alignment, as empheq.sty:147-149 does; 2

- v0.8.2:
  - EMPHEQITX — empheq.sty:221-231 makes `\intertext`/`\shortintertext` inside an `{empheq}` (and an overloaded AMS
    environment) a PackageError that gobbles the text; ours keeps the text without a diagnostic:
    `\usepackage{empheq}`, `\begin{empheq}[left={L=}]{align}\intertext{X} a&=b\end{empheq}` (pdflatex 2 `!`, ours
    0). Fix: an Error that keeps the text (TeX errs; the standing error policy); 1
  - EMPHEQNOALBR — a body opening with `\noalign\bgroup`, or `\noalign` then a macro that expands to `{`: TeX's
    `scan_left_brace` (§785) expands, ours reads `\noalign`'s brace unexpanded, so `left` stays in front and the
    `\omit`-class error stays (`\begin{empheq}[left={L=}]{align}\noalign\bgroup X\egroup a&=b\end{empheq}`); 1
  - MULTLINEMC — `\begin{multline}\multicolumn{1}{l}{X}\\ a=b\end{multline}`: pdflatex 8 `!`, ours 0 (amsmath's
    leniency, with or without empheq); record or rule it out; 1
  - EMPHEQFORMS — empheq's `left` with arydshln's `\hdashline` leading the body, and `overload2`'s `\[…\]` with
    `left`: not probed; 1
  - EMPHEQLEFTNL — with an ordinary first row, a `\\` in `left` ends a row: `left={A \\ B}`, `x&=y\nonumber\\ a&=b`
    gives three equations, `A` alone tagged (1); pdflatex sets "AB" beside the rows and numbers only `a=b`; same on
    base; 1

## Closes

- REGTAIL's `\omit` entry (2601.10115): `left` now follows a leading `\multicolumn`/`\noalign` (EMPHEQSPAN).
