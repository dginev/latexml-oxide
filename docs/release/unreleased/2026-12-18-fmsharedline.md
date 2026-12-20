  - **A lead-in line under the authors introduces the next author**: in `\author{A and B \\ in collaboration with \\ C}`
    and `\author{A and B \\ with an appendix by C}`, C is now an author whose `before` prints the lead-in, as the PDF
    prints it between the names. Before, the line and C's name were an affiliation of every author above it, printed
    under each. A "with" is a lead-in only right after "collaboration", "joint work" or "jointly", after an appendix
    word, or alone at the line's start, and a "by" only after an appendix word, so "Currently with Goldman Sachs",
    "Joint appointment with B" or "Communicated by B" stays the authors' affiliation. On classes whose conjunction is
    "and" (amsart), the printed "and" stays before the last name of the row, not before the introduced author
    ("A and B / With an Appendix by C"). A
    lead-in followed by neither names nor an institution or a number stays the authors' affiliation, with one Warning
    for the author block. Guards: `perfect_kernel_batchfmwitness::author_segmentation_witnesses` (the `fmw_leadin_*`
    rows).
