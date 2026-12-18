## Closes

  - QA14K3 (two-column part): the line registers are the page (OD #1329): `\columnwidth`/`\hsize`/`\linewidth` as
    latex.ltx:9479-9485 and `\twocolumn`/`\onecolumn` set them, the `\twocolumn[…]` header and title block at
    `\textwidth`; two-column declared pages are the registers; amsart/amsproc/amsbook `twocolumn` 360/175pt; mnras's
    flag; "Dimension too large" witnesses 2112.06692, 2602.19673, 2604.14869 (501 E + F → 0), 1506.02515, 2604.08953,
    2412.03297 → 0 E; guards `perfect_kernel_batchtwocolpage::*`
  - TXWD (two-column part): `class-bindings/{standard_class_twocolumn,elsarticle_twocolumn,ieeetran}_textwidth_red`
    GREEN (guard `perfect_kernel_batchtwocolpage::two_column_class_text_widths_are_the_class_pages`)
  - FLTW (its twocolumn `figure*` part): a two-column `figure*` reads `\textwidth` 469pt, not 345pt

## Rows

v0.8.1:

  - QA14K3 — [kernel] the rest of QA14K3 after TWOCOLPAGE (OD #1329): `{multicols}` sets no column
    (multicol.sty:286-291; pdflatex 109.75pt in a two-column article) and geometry's column inside pictures
    (GEOMTWOCOLPIC) are MULTICOLGEOM; geometry in the flow keeps the class page (`[twocolumn]` + `margin=1in`:
    229.5 vs pdflatex 229.88pt); acmart's two-column formats read the column before `\maketitle` (TeX: one column
    until :2464); book's `{titlepage}` keeps `\columnwidth` the column (pdflatex 469pt); 3
  - TXWD — [binding] the one-column declared pages (DG 2026-12-18, a separate batch in v0.8.1): REVTeX's size options
    (`class-bindings/revtex_size_option_textwidth_red`), IEEEtran `onecolumn` (516pt, ours 345), amsart one column
    (360pt), mnras `onecolumn` (508pt), aastex701 (513.117pt in one column); the undeclared two-column bound classes
    that say `Info:page:twocolumn`: extarticle (469/229.5 at 12pt), quantumarticle; REVTeX `preprint` (468pt, ours
    345) and the AASTeX classic abstract (aastex631.cls:897-902, aastex701.cls:2342-2348: `\hsize = 478pt` outside
    `modern`; `[twocolumn]{aastex631}` pdflatex 478.0/513.117/478.0 for `\linewidth`/`\columnwidth`/`\hsize`, ours
    513.117 since REVTeX's abstract declaration is inherited, 345 before); 3
