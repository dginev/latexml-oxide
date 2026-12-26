## Rows

v0.8.2:

  - FIGTABLESHARES — [figures] images in a table in a figure get their share of the line (`note_stated_widths_in` never enters
    a cell): at most 94 of 208 such figures, 119 if a starred figure takes the page's column where the page is unknown (a
    question); plan in ATTACK_FIGTABLES_2026-12-26. Closes the table half of AR5IVFOIMG (2110.02178 A6.F14, A7.F17); 3
  - FIGXCELL — [figures] `\linewidth` in a `tabularx` X cell is the whole line, in TeX the column's; 1
  - FIGSCALEDTABLEUP — [css] under LaTeXML.css a scaled table of images stands above its figure (7 of 193); see
    FIGTRANSFORMABOVE; 1

## Closes

  - AR5IVPANELMIN (cured by the figure rules of #1622: 2010.00654 A9.F16, 2206.14176)

## Notes

  - A figure that holds a table of images scrolls in LaTeXML.css: of 210 such figures in 60 papers 154 ran out of their box
    at 390 px, now the 33 that hold a kept transform (FIGTRANSFORMABOVE).
