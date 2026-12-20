  - **Multi-column text, geometry and title pages use LaTeX's column widths.** Inside `{multicols}` the line is
    the multicol column, as multicol sets it, and in a figure its panels, when no more than its columns, sit side by
    side in one row, as in the PDF (with more, one a row in reading order; a single panel gets no row breaks); in a
    two-column document laid out with geometry or fullpage the column is half that package's text width less the
    column separation, in the text and in pictures alike, and `\restoregeometry` and `\loadgeometry` bring back the
    saved page; a `{titlepage}` in a two-column article, book or report is set across the page, while an AMS class's
    keeps its columns. Widths sized from these registers come out at the PDF's size. Guards
    `perfect_kernel_batchmulticolgeom::*`.
