## Rows

v0.8.1:

  - MODELESSENVLR — [digestion] (regression of LRDISPLAY, synthetic) a binding environment declared with no `mode`
    digests its body in restricted horizontal mode (Package.pm:1902; KNOWN_PERL_ERRORS #576), where TeX's body is a
    paragraph: since LRDISPLAY a `\[` there is an empty formula and its `\]` errs, as `$$` there already was —
    `{landscape}` (lscape, pdflscape), `{threeparttable}`, `{alltt}`, `{epigraphs}`, `{preview}`, `{titlingpage}`,
    `{floatingfigure}`, `{savequote}` (pdflatex 0 `!`, a display each; MAINDEC10c a display each; LRDISPLAY 1 Error each,
    no display). `{sideways}` is LR in TeX too (pdflatex errs once). Of 35,245 census papers, 7 without amsmath put `\[` in
    an environment of a scanned name (1101.3497, 0906.1361, 1912.02648, 2407.03991, 2601.01113, 2604.14361,
    2605.02648): all byte-identical. Fix: mark the frame a mode-less environment binds and let `\[` and the primitive `$`
    open the display there, or give such bodies the mode TeX's macro pair has (the 64ra census lists 65); repro
    `paragraph-mode/lr_display_in_a_modeless_binding_environment.tex` (RED); 3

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
    `paragraph-mode/lr_display_in_a_caption.tex` (pinned as today's output by
    `perfect_kernel_batchlrdisplay::displays_outside_restricted_horizontal_mode_stay`); synthetic; 3
  - UNDERLINELRMODE — [digestion] `\underline{ul $$a=b$$ tail}` in text is LR in TeX (latex.ltx `\underline` in text
    sets `\hbox{…}` in math), so its `$$` is an empty formula and "a=b" text; ours opens a display (the `\[` form too,
    where pdflatex also errs once at the `\]`); synthetic; 1

## Notes

- LRDISPLAY (ADV_NEXTBATCH16 §2 pick 1) is closed: `\[` in restricted horizontal mode gives its `$$` back to the
  primitive `$`, an empty formula there as in TeX (tex.web §1138 `mode>0`; OD #1284, KNOWN_PERL_ERRORS #1432). The
  run-423 signature papers (27: the `\[[` row-label idiom after `\\`, `\nl`, `\cr`, `&`, `\startdata`, `\hline`,
  `\tableline`, `\mbox{` or `\colhead{`, in the TooManyErrors, `\lx@begin@alignment` and `expected:$` sets) all
  convert with 0 Errors (20 were `Fatal:TooManyErrors`): 2010.14737, astro-ph9910347, 1510.01342, 2301.07697 101 → 0,
  1608.00694 84 → 0. Guards `perfect_kernel_batchlrdisplay::*`.
- The primitive `$$` already followed `mode>0` (Perl's TeX_Math.pool.ltxml:65 `BOUND_MODE` check): `\mbox{A $$x$$ B}`
  and `$$x$$ y` at an `l` cell's start were right before (no-regression guard
  `dollars_in_restricted_horizontal_mode_are_empty_formulas`).
- The mode stack against TeX, `$$` and `\[` at 34 kernel places and 37 package environments (pdflatex `\everydisplay`
  count against ours; two classes not in TL 2025 aside): ours opens a display where TeX does not in a short `\caption` and in `\underline`, and no longer
  opens one where TeX does in the binding environments of row MODELESSENVLR; everywhere else ours and TeX agree.
- Unchanged edges: `\[` in inline math (`$a \[ b \] c$`) — pdflatex 2 `!` (latex.ltx's `\ifmmode\@badmath`, twice), no
  display; ours 1 Error and a display, the math path as before. `\[[x]` first in an `array` cell — pdflatex 1 `!`, "[x]"
  in the cell; ours 0 Errors (MAINDEC10c 6), "[x]" in the cell: the helper is expanded before the cell's math begins.
- A failed `\]` outside math keeps the space after it, where latex.ltx:15730 ends `\]` with `\ignorespaces`
  (`\text{in \[ q \] out}`: ours "in  q  out", TeX "in␣[]␣q␣out"); whitespace only.
- Placement (LONG_TAIL.md rule 2): "a task whose reach is shown under 200 articles, or which is synthetic-only"; and
  SYNC_STATUS row inflow (DG 2026-12-09): "a synthetic-only silent loss goes to the v0.8.2 list; every other residual
  goes to the v0.8.2 list, or to LONG_TAIL when synthetic-only or under ~200 articles". AMSLRDISPLAY is a content loss
  but has no corpus witness, and TeX errs on it too; CAPTIONLRTRIAL and UNDERLINELRMODE are markup only.
