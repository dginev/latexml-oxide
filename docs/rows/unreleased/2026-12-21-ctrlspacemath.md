## Rows

v0.8.2:

  - CTRLSPACESKIP — [kernel] `\ ` ignores a nonzero `\spaceskip` in text and math, where TeX's `append_normal_space`
    uses it (tex.web §1041): `\spaceskip=5pt $a\ b$` 12.91pt, pdflatex 14.58pt; same in text mode. Synthetic; 1
  - XYSIZE4364 — [diagnostics] 2410.23965's `\xymatrix` at l.4343-4364 (entries `\cC\Bigl(\bigl[{\sf sup}\{…\},
    {\sf inf}\{…\}\bigr]^\circ\Bigr)` across lines) gives 2 `Error:expected:<dimen> Dimension too large` at l.4364;
    pdflatex 0 `!`. On main too, no `\ ` in the matrix; not rooted; 2
  - SPACESCALE — [math] the parser's space classes are absolute points read as if every font were 10pt (Perl
    MathParser.pm:415 `$HINT_PUNCT_THRESHOLD = 10.0`, "\quad or bigger becomes punctuation"; MathML.pm:383 divides pt by
    10, "Assuming 10pt font!!!!"), while the widths are font-relative: `$x=1\quad y=2$` is two formulas in body text but
    one chain x = 1·y = 2 in `\small` (9.3pt) or `\footnotesize` (8.5pt). Measure each space in quads of the formula's
    own text font (threshold 1 quad; Perl's ladder in quads, `\ ` half a quad) and convert MathML widths by the formula's
    own size; reach first (a lone `\quad` separator inside \small/\footnotesize/\scriptsize: tables, footnotes,
    captions), then A/B, goldens, and a rendered check in browsers that spacing looks right (DG 2026-12-21: attempt and
    evaluate, v0.8.2 only); 3

  - FONTSPACE — [kernel] `\ ` measures a space the text font lacks or scales otherwise: `{\scshape $a\ b$}` 3.33pt,
    pdflatex 3.78pt (cmcsc10); `{\Huge $a\ b$}` 9.93pt, pdflatex 7.51pt; an OML text font 3.33pt, pdflatex 0pt
    (cmmi has no interword space). Synthetic; 2
  - REVQUAD — [math] `{\small $x=1\quad y=2$}` reverts its `\quad` as `tex="x=1\hskip 9.24994pty=2"` (body text:
    `x=1\quad y=2`): the hint's reversion is its width, not the command. Synthetic; 2

## Notes

  - `\large` inside math rescales our math font (TeX keeps the formula's sizes): `$\large a\ b$` 15.08pt, pdflatex
    13.49pt. Synthetic.
  - An `\hbox` in a script takes the script size (Perl Stomach.pm:531-536), TeX the text size: `$x_{\hbox{$a\ b$}}$`
    16.76pt, pdflatex 19.13pt. Synthetic.
  - `$f(a,\ \ b)$`, `$\{a,\ \ b\}$` stay unparsed, as on main: the comma's Perl-weighed 10pt padding makes a
    WIDE_PUNCT, which no rule takes in a fence. Synthetic.

## Closes

  - CTRLSPACEMATH (`\ ` in math measures the text font's interword space at the formula's text size, tex.web
    §1041-1045, OD 1513; the parse still weighs it at Perl's 0.5em; guard repro
    `boxes-groups/control_space_in_math_is_the_text_font_space`, witness 2410.23965: 4 Errors → 2, the two left are
    XYSIZE4364)
