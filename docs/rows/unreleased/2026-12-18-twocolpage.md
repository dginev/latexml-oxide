## Closes

  - QA14K3 (two-column part): the line registers are the page (OD #1329): `\columnwidth`/`\hsize`/`\linewidth` as
    latex.ltx:9479-9485 and `\twocolumn`/`\onecolumn` set them, the `\twocolumn[…]` header and title block at
    `\textwidth`; two-column declared pages are the registers; amsart/amsproc/amsbook `twocolumn` 360/175pt; mnras's
    flag; "Dimension too large" witnesses 2112.06692, 2602.19673, 2604.14869 (501 E + F → 0), 1506.02515, 2604.08953,
    2412.03297 → 0 E; guards `perfect_kernel_batchtwocolpage::*`
  - TXWD (two-column part): `class-bindings/{standard_class_twocolumn,elsarticle_twocolumn,ieeetran}_textwidth_red`
    GREEN (guard `perfect_kernel_batchtwocolpage::two_column_class_text_widths_are_the_class_pages`)
  - FLTW (its twocolumn `figure*` part): a two-column `figure*` reads `\textwidth` 469pt, not 345pt
