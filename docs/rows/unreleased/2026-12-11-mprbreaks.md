## Rows

v0.8.2:

  - MPRSOFTWRAP — [binding] one `\inferrule`'s pieces stay on one row: mathpartir's `\mpr@hovbox` (mathpartir.sty:204-222)
    starts a new premise row when the next piece would pass `\hsize`, so a rule with many `\\`-separated premises wraps
    in the PDF, while the stub keeps them in one `\frac` numerator joined by `\quad`. Repro:
    `\begin{mathpar}\inferrule{AAAA…(20 letters) \\ BBBB…(20) \\ CCCC…(20)}{D}\end{mathpar}` (pdflatex: A alone
    on the top row, B and C below it, a premise row filling from the rule up; ours one row); 1

v0.8.1:

  - KERNELPARBOXRESTORE — [kernel] the kernel's `\parbox` and `{minipage}` lack `\@parboxrestore`'s `\let\par\@@par`
    (latex.ltx:16272-16288), and its tabular and array lack `\@array`'s `\def\par{\ifnum\currentgrouptype=6 \else
    \@@par\fi}` (:16577), so a `\par` rebound outside (mathpartir's `\MathparBindings`) keeps its meaning inside
    them; the mathpartir binding stands in (`\lx@mpr@par` is `\@@par` in a paragraph of a box in a rule, and in
    restricted horizontal mode under any vertical box or alignment, where it is nothing — wider than TeX: rows
    MPRPARVBOX, MPRSTACKARRAY; 2604.09165 `\dbox`; repro
    `mathpartir_mathpar_par_restored`). Fix: port the `\let`s into the kernel's boxes and alignments (pool code, dump
    rebuild + A/B); then `\lx@mpr@par` becomes `\mpr@andcr` everywhere, and `\par` in an `{array}` cell of a rule errs
    "Missing $ inserted" as in TeX (ours space). Repro: `{\let\par\relax \parbox{3cm}{a\par b}}` (pdflatex: a and b
    on two lines; ours one paragraph "ab"; `{minipage}` the same); 2

  - MPRPARVBOX — [binding] `\begin{mathpar}\inferrule{a}{b} \and \vbox{\hbox{cc\par dd}}\end{mathpar}` (also `\vtop`,
    `\vcenter`): pdflatex "cc dd" 2 em apart; ours two paragraphs (base too). `par_restored()` counts any vertical
    frame, where TeX restores `\par` only under `\@parboxrestore` (`\parbox`, `{minipage}`, p cells, footnotes). Closes
    with KERNELPARBOXRESTORE; 1
  - MPRSTACKARRAY — [binding] `\newcommand\twoline{aa\par bb}` then `\inferrule{p \\\\ \mbox{\twoline}}{r}`: pdflatex
    "aa bb" 2 em apart; ours "aabb" (the stub's own stacked-rows `{array}` counts as a tabular; mathpartir.sty:179-199
    stacks with `\vbox`/`\hbox`). Fix: mark the stub's array so the frame walk skips it; 1

## Closes

  - WIDEDISPLAYPDF (2210.05420 S4.Ex3, S4.Ex5; ar5iv issue 370) and MATHPARWRAP (2210.00758 Fig. 1; ar5iv issue 372):
    `{mathpar}`/`{mathparpagebreakable}` are a centred paragraph of one display-style formula per rule
    (mathpartir.sty:70-100 `\MathparBindings`), `\\\\` stacks a rule's premise rows (:196-199), `\inferrule` lets `\and`
    be `\qquad` (:291); guards `perfect_kernel_batchmprbreaks`.
  - MPRSTUB, narrowed: its "`\\\\` as two `\quad`s" residual is fixed here; the `[…]`-after-`\\` and the empty
    premise/conclusion residuals stay.
  - MPRAND (ar5iv issue 374): same mechanism; `\documentclass{llncs}` + `\begin{mathpar}\inferrule{a}{b} \and
    \inferrule{c}{d}\end{mathpar}` was one formula `\frac{a}{b}\and\frac{c}{d}` (MAIN1317), now two formulas two em
    spaces apart (pdflatex "a c / b d" apart); 2202.07329 re-converted: base (1d8869e900e) one `{equation*}`, its two
    rules abutting, head two formulas two em apart. Its four biblatex cite labels (Mar84, Nip98, AAG05, FPS21) are
    filled by the base itself (MAIN1317 left them `[]`), not by this change.
  - MPRSOFTWRAP's neighbours, fixed here and outside the row: rules in an environment of the `{mathpar}` body wrap
    (the body is one formula split at its own level, an environment's `\begingroup` no level); rules in a brace group
    stay one formula, as TeX sets a brace group as one atom; a tabular, `\parbox` or `{minipage}` in a rule restores
    `\par` (`mathpartir_mathpar_par_restored`).
  - PAGEOVERFLOW's mathpar clause (2210.00758 Fig. 1): `doc_overflow_px` 602 → 0; the row's other papers are untouched.
