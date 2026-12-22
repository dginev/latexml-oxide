## Closes

  - XYWIDECOL (SYNC_STATUS.md), its `\underset` root: stacking constructors were measured as their arguments side by
    side, so an `\xymatrix` column passed 327.68pt and xy's ×100 cotangent step overflowed (0810.1785, 4 Errors → 0);
    sized as tex.web §750 `make_op` now (OD #1328); guards `perfect_kernel_batchxystacksizer::`
    `underset_cell_is_as_wide_as_its_wider_part` and `stacked_cells_measure_their_widest_part`. Its other witnesses go
    through other mechanisms, re-filed below (RC_XYWIDECOL_2026-12-18); 1007.4105 converts with 0 Errors on main;
    1503.05496 cannot be judged (pdflatex TL 2025 fatal at l.86, siunitx's `\unit` already defined). The 72-paper count
    was the whole cluster's and is not re-measured.

## Rows

v0.8.1:

  - XYCSMLBIGFOOT — [binding] CSML.cls with bigfoot.sty makes every `\xymatrix` cell 16383.99998pt wide (TeX 61.55pt):
    1507.03634, Fatal (101 "Dimension too large"); without bigfoot, or with article for CSML, 0 Errors (bisect in
    scratch_rcXYWIDECOL/bis1507); pdflatex 1 `!` (the LMCS logo font, unrelated); not rooted past the bisect; 2
  - XYROWHEIGHT — [alignment] our `\Hrow@N` omits the cell's depth and under-measures its height: an `abcdefghij` cell
    gives 7.44444pt, TeX 14.88889pt (repro `package-bindings/xymatrix_stacked_cell_widths`, whose `\overset` rise of
    8.33331pt does match TeX's); 1312.7155 Fatal (101 "Dimension too large"; rows 1.75/1.75/0pt, TeX 6.5pt each; the
    snippet needs amsart 11pt + graphicx to stay TeX-clean); 2
  - XYDIMENREST — [alignment] two xy papers with "Dimension too large", not rooted: 1104.3607 (Fatal, 101; `\save +<…>`
    corollas, not the ×100 step), 1307.0064 (Fatal, 70 plus 31 "Number too big"; sseq on xy); pdflatex 0 `!` on both; 2

v0.8.2:

  - MATHRMSCRIPTW — [math] an upright (`\mathrm`) run in script style measures 0.95× TeX's width:
    `\setbox0\hbox{$\scriptstyle\mathrm{def}$}` is 10.45145pt, TeX 11.01048pt (math-italic `$\scriptstyle def$` is
    exact, 12.64107pt); seen as `\stackrel{\mathrm{def}}{=}` 10.45 vs 11.01pt after XYSTACKSIZER (its sizer takes the
    wider part correctly); a font-metrics question, not the sizer (XYSTACKSIZER review r2); 1
  - XARROWPAD — [binding] the x-arrows (`\lx@long@arrow`) measure as arrow and labels side by side; TeX's `\ext@arrow`
    (amsmath.sty:1012-1025) is as wide as the larger of the arrow and each label plus its `\mkern` pad, whose digits
    differ (amsmath `\xrightarrow` 0359: 14mu; mathtools `\xRightarrow` 0055; extarrows 0099) and do not reach
    `\lx@long@arrow` (mathtools' `\xRightarrow` family, `mathtools_sty.rs` ~:417-497, are separate constructors that sum
    too): one label is 1.40pt too wide (`\xrightarrow{abcdefghij}` 53.22389pt, TeX 51.81961pt; an `\xrightarrow{f}` cell
    18.46pt, TeX 17.06pt), two labels sum (92.67006pt), the bare arrow's cell is 13.78pt, TeX 16.0pt (cell widths
    include xy's 6pt object margin). A stacked sizer without the pad measures up to 6.37pt under TeX (dropped in
    XYSTACKSIZER review). Repro `package-bindings/xymatrix_stacked_cell_widths`; 1
  - SUBARRAYHEIGHT — [alignment] an amsmath `{subarray}` measures taller than TeX's: under `\underset` in
    `\scalebox{1.0}{$\underset{\begin{subarray}{l}91\\ 78\\ 13\end{subarray}}{676767}=…$}` the box is 31.2pt deep,
    pdflatex 18.59pt (the subarray about 28.5pt total, TeX's 15.93pt; `\setbox` it
    to see, as a scaled box in a formula states no size since OXIDIZED_DESIGN_DIVERGENCES #1543); 1
  - AMSTEXSTACKSIZE — [binding] amstex's `\overset … \to {}` and `\underset … \to {}` (amstex.tex:977-984, the same
    `\mathop{\kern\z@#2}\limits`) still measure as their parts side by side (amstex.rs:458-467); the sizer of OD #1328
    applies, with the script digested at text size; 1

## Notes

  - DTLX: its "nicefrac in xymatrix" mention (1103.1294) is rooted wider: `\nicefrac` in an `\xymatrix` cell errs 16
    times (`\fi`, `\else`, `}`) even with no arrow, and the "Dimension too large" Errors are fallout. Perl errs the same
    way (SHARED). 0704.0778 (36 E), 1103.1294 (47 E), 2111.02490 (Fatal TooManyErrors; `\prodsum =
    \nicefrac{\prod}{\bigoplus}`, :476); pdflatex 0 `!` on all three. Fold into DTLX, no new row.
