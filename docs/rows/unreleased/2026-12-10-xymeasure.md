## Rows

Residuals found by XYMEASURE's probes; each is the same on main (MAIN1210).

v0.8.2:

  - XYWIDECELL — [binding] a plain `\xymatrix` whose cells are `\shortstack{\hfill\txt{…}\\ … \begin{tabular}…}`
    errs 8 × `Dimension too large.` (1402.7117, MonowallsPhases.tex:527-599, inside `\resizebox`), pdflatex 0 such
    errors. Not root-caused; first probe: the measured `\Wcol@<j>` of a `\shortstack` holding `\hfill`; 1
  - XYROWHEIGHT — [binding] the row heights `\xymatrix@measureit` reads off our alignment under-measure multi-line
    entries and ignore `@H=<dim>` as well as the object margin: `A` 7.33pt where pdflatex's `\Hrow@1` is 12.83pt
    (6.83 + 2 × 3pt margin); a 3-line `array` 17.15pt against 42.0pt; with `@H=2pc`, 15.92pt against 30pt. Two
    stacked 8-line arrays joined by `\ar[d]` overlap by about 17pt: ours 71.16pt apart with 88.3pt-tall entries,
    pdflatex 125.5bp apart. Column widths match pdflatex. Wrong visible layout, no words lost. Reach unmeasured: no
    overlap in 12 papers whose `\xymatrix` stacks a multi-line entry (`\txt`, `\parbox`, `\substack`, `array`)
    over another. RED repro `package-bindings/xymatrix_tall_rows_overlap_red`; 2
