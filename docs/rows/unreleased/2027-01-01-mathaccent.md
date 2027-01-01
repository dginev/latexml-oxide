## Rows

v0.8.2:

  - ALPHABETBEFOREAMP — [binding] `\Bbb &` at the start of an array cell in LaTeX 2e (pdflatex 101 `!`) is no Error now, as
    `\mathbb &` and `a\Bbb &` already were: an alphabet with no argument before `&`, `\\` or `$` is silent. The structure is
    right. Minimal: `\usepackage{amssymb}` then `$\begin{array}{cc}\Bbb&b\end{array}$`; no paper seen; 1

## Notes

- Where a math alphabet is a switch (2.09, oldlfont), TeX also sets the letters AFTER a later `\Bbb R` in msbm (`\Bbb R^n T`:
  all three); ours sets the one letter, as 0.8.0. A full switch would follow the PDF against the author's meaning.
