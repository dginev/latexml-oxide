## Rows

v0.8.2:

  - GEOMTWOCOLPIC — [binding] a picture in a column of a two-column document under geometry gets the full text width
    as its `\linewidth`/`\columnwidth`: `[twocolumn]` + `[a4paper,margin=2cm]{geometry}` gives 483.69687pt where
    pdflatex gives 236.84843pt (a `figure*` is right at 483.69687pt in both). geometry's shared picture page
    (`install_svg_page`, OXIDIZED_DESIGN #99) reaches all four widths; fullpage reaches only
    `\textwidth`/`\textheight` in two columns and keeps the kernel's 345pt column. Fix: mirror `\Gm@changelayout`
    (half the page less `\columnsep`, which needs a real kernel `\columnsep`), or give pictures the page width only
    inside a double float; guard `fullpage_in_two_columns_keeps_the_column_widths` (its geometry row pins today's
    behaviour); 1
  - GEOMRESTORE — [binding] `\restoregeometry`, `\savegeometry` and `\loadgeometry` do nothing:
    `[margin=2cm]{geometry}` + fullpage + `\newgeometry{margin=3cm}` … `\restoregeometry` leaves a later picture at
    443.57848pt where pdflatex restores the page as of `\begin{document}`, 469.75502pt (geometry.sty:1007-1010,
    :1141-1144). The same on main and with geometry alone; a title-page `\newgeometry`…`\restoregeometry` is a
    common pattern. Fixing it changes geometry-only output; 1
  - GEOMNOOPTS — [binding] geometry loaded without options after fullpage leaves pictures at 345pt where pdflatex
    gives geometry's default layout, 430.00462pt; the same on main; 1

## Closes

  - FULLPAGEWIDTH (2211.09760 Fig. 1, ar5iv issue 293; agent_reports/2026-12-11_rootcause_TIKZNOTEROWS.md A1):
    fullpage's text width (469.75502pt in an 11pt article) inside SVG pictures, through geometry's shared picture
    page; the last page assignment sets the page; guards `perfect_kernel_batchfullpagewidth`.
