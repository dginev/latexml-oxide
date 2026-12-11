## Rows

v0.8.2:

  - MPRSOFTWRAP — [binding] one `\inferrule`'s pieces stay on one row: mathpartir's `\mpr@hovbox` (mathpartir.sty:204-222)
    starts a new premise row when the next piece would pass `\hsize`, so a rule with many `\\`-separated premises wraps
    in the PDF, while the stub keeps them in one `\frac` numerator joined by `\quad`. Repro:
    `\begin{mathpar}\inferrule{AAAA…(20 letters) \\ BBBB…(20) \\ CCCC…(20)}{D}\end{mathpar}` (pdflatex: A alone
    on the top row, B and C below it, a premise row filling from the rule up; ours one row); 1

## Closes

  - WIDEDISPLAYPDF (2210.05420 S4.Ex3, S4.Ex5; ar5iv issue 370) and MATHPARWRAP (2210.00758 Fig. 1; ar5iv issue 372):
    `{mathpar}`/`{mathparpagebreakable}` are a centred paragraph of one display-style formula per rule
    (mathpartir.sty:70-100 `\MathparBindings`), `\\\\` stacks a rule's premise rows (:196-199), `\inferrule` lets `\and`
    be `\qquad` (:291); guards `perfect_kernel_batchmprbreaks`.
  - MPRSTUB, narrowed: its "`\\\\` as two `\quad`s" residual is fixed here; the `[…]`-after-`\\` and the empty
    premise/conclusion residuals stay.
  - MPRAND (ar5iv issue 374): same mechanism; `\documentclass{llncs}` + `\begin{mathpar}\inferrule{a}{b} \and
    \inferrule{c}{d}\end{mathpar}` was one formula `\frac{a}{b}\and\frac{c}{d}` (MAIN1317), now two formulas two em
    spaces apart (pdflatex "a c / b d" apart); the witness 2202.07329 is not re-converted here.
  - PAGEOVERFLOW's mathpar clause (2210.00758 Fig. 1): `doc_overflow_px` 602 → 0; the row's other papers are untouched.
