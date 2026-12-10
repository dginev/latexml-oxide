## Rows

LONG_TAIL (v0.8.2+):

  - AMSLRDISPLAY — [digestion] amsmath's `\[` (`\begin{equation*}`, amsmath.sty:2950), `{displaymath}` (latex.ltx:15734
    `\def\displaymath{\[}`) and `{equation}` (`$$\refstepcounter{equation}`) begin a display in an `l`/`c`/`r` cell or
    an LR box, where TeX's `$$` is an empty formula and pdflatex errs: `\[[O iii] & 2 \\` under amsmath gives 3 `!`
    and keeps "[O iii]" (ours 8 Errors, the label lost); `\mbox{A \begin{displaymath}x\end{displaymath} B}` and
    `\mbox{C \begin{equation}y\end{equation} D}` give 2 `!`, "A xB", "C y(1)D" (ours two displays, 0 Errors). Repros
    `paragraph-mode/lr_display_amsmath_bracket_in_a_cell.tex`, `lr_display_environments_in_an_mbox.tex` (RED, no
    guard). Synthetic-only: of the 4 census papers (35,245 indexed) with the row-label idiom, the one loading amsmath
    (2010.08051) uses real displays; 3
  - CAPTIONLRTRIAL — [digestion] a short `\caption{cap \[ i=j \] tail}`: latex.ltx's `\@makecaption` sets it in an
    `\sbox` first (LR mode), so pdflatex prints "cap i=j tail" inline and errs once at the `\]`; ours a display in the
    caption and its toc copy, 0 Errors (Perl 2 Errors, `<ltx:equation>` in `<ltx:caption>`). Repro
    `paragraph-mode/lr_display_in_a_caption.tex` (RED, no guard); synthetic; 3
  - UNDERLINELRMODE — [digestion] `\underline{ul $$a=b$$ tail}` in text is LR in TeX (latex.ltx `\underline` in text
    sets `\hbox{…}` in math), so its `$$` is an empty formula and "a=b" text; ours opens a display (the `\[` form too,
    where pdflatex also errs once at the `\]`); synthetic; 1
  - MODELESSENVMODE — [digestion] a binding environment with no `mode` digests its body in restricted horizontal mode
    (Package.pm:1902, KNOWN_PERL_ERRORS #576) where TeX's body is in the mode it was begun in: since LRDISPLAY `\[` and
    `$$` read that mode (OD #1284), but `\par` and paragraph structure in the body still do not (141 such bindings, 5
    in the engine; setspace's bodies close their paragraph by hand, `body_closing_its_paragraph`). Fix: give each the
    mode its TeX macro pair has (the 64ra census lists 65); per-environment XML moves. The record copies the
    enclosing mode, so an environment whose TeX body is always a `\vbox` (beamer `{beamercolorbox}`, `{column}`,
    `{overlayarea}`; `{floatingfigure}`, `{floatingtable}`, `{wide}`) begun inside an LR box loses its `$$` display:
    `\mbox{\begin{beamercolorbox}[wd=4cm]{title} A $$ a_1 $$ B \end{beamercolorbox}}` pdflatex 0 `!` and a display,
    ours 1 Error and none (as before LRDISPLAY; beamerbasecolor.sty:149-183); each needs `mode => "internal_vertical"`.
    Unchecked LR candidates: `{psclip}` (pstricks' `\hbox`) and beamer `{columns}`; synthetic; 5
  - BRACKETINMATH — [digestion] `$a \[ b \] c$`: pdflatex 2 `!` (latex.ltx:15708-15730 `\ifmmode\@badmath`, at `\[`
    and at `\]`), no display; ours 1 Error and a display (the math path of `\[` as before LRDISPLAY); synthetic; 1
  - ARRAYCELLBRACKET — [digestion] `$\begin{array}{l}\[[x]\\y\end{array}$`: pdflatex 1 `!`, "[x]" in the cell; ours 0
    Errors, "[x]" in the cell (the helper is expanded before the cell's math begins); Error count only; synthetic; 1

## Notes

- LRDISPLAY (ADV_NEXTBATCH16 §2 pick 1) is closed: `\[` in restricted horizontal mode gives its `$$` back to the
  primitive `$`, an empty formula there as in TeX (tex.web §1138 `mode>0`; OD #1284, KNOWN_PERL_ERRORS #1432). The
  run-423 signature papers (27: the `\[[` row-label idiom after `\\`, `\nl`, `\cr`, `&`, `\startdata`, `\hline`,
  `\tableline`, `\mbox{` or `\colhead{`, in the TooManyErrors, `\lx@begin@alignment` and `expected:$` sets) all
  convert with 0 Errors (20 were `Fatal:TooManyErrors`): 2010.14737, astro-ph9910347, 1510.01342, 2301.07697 101 → 0,
  1608.00694 84 → 0. Guards `perfect_kernel_batchlrdisplay::*`.
- A binding environment with no `mode` records whether the mode it was begun in is vertical, and `\[` and the primitive
  `$$` in its body read that (one predicate, `display_bound_vertical`): setspace's `{onehalfspace}` keeps 2004.04426's
  20 equations at 0 Errors (round 1 of LRDISPLAY 18 and 5), and `$$` there is a display where it was an empty formula
  (KNOWN_PERL_ERRORS #576). The six bindings whose TeX body is an `\hbox` declare restricted horizontal mode.
- The primitive `$$` already followed `mode>0` (Perl's TeX_Math.pool.ltxml:65 `BOUND_MODE` check): `\mbox{A $$x$$ B}`
  and `$$x$$ y` at an `l` cell's start were right before (no-regression guard
  `dollars_in_restricted_horizontal_mode_are_empty_formulas`).
- The mode stack against TeX, `$$` and `\[` at 34 kernel places and 37 package environments (pdflatex `\everydisplay`
  count against ours; two classes not in TL 2025 aside): ours opens a display where TeX does not in a short `\caption`
  and in `\underline`; everywhere else ours and TeX agree, the mode-less binding environments begun in a paragraph
  included (they read the mode they were begun in; `{sideways}`, `{turn}`, `{rotate}`, `{Sbox}`, `{measuredfigure}`,
  `{rotatebox}` are LR, as in TeX). Oracle limits: mn2e.cls, aastex62.cls and widetext.sty are not in TL 2025
  (mnras.cls and the paper's own aastex62.cls stood in; `{widetext}` has no pdflatex oracle).
- `\AtBeginEnvironment{onehalfspace}{\begin{samepage}}`: pdflatex 0 `!`, ours 1 Error and 1 Warning, base the same
  (pre-existing, not this mechanism); the shape of QA47REB (an environment begun in a begin hook), its mechanism
  unchecked; carried there as a second witness.
- A failed `\]` outside math keeps the space after it, where latex.ltx:15730 ends `\]` with `\ignorespaces`
  (`\text{in \[ q \] out}`: ours "in  q  out", TeX "in␣[]␣q␣out"); whitespace only.
- Placement (LONG_TAIL.md rule 2): "a task whose reach is shown under 200 articles, or which is synthetic-only"; and
  SYNC_STATUS row inflow (DG 2026-12-09): "a synthetic-only silent loss goes to the v0.8.2 list; every other residual
  goes to the v0.8.2 list, or to LONG_TAIL when synthetic-only or under ~200 articles". AMSLRDISPLAY is a content loss
  but has no corpus witness, and TeX errs on it too; CAPTIONLRTRIAL and UNDERLINELRMODE are markup only.
