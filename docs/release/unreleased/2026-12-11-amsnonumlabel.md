  - **A label on an unnumbered `align` row names the next numbered row**: in `align`, `flalign` and `alignat`, a
    `\label` on a row with `\nonumber` or `\notag` now names the next numbered row of the display, as amsmath does, so
    `\ref`, `\eqref` and `\autoref` print that row's number (or its `\tag`) and link to it. Before, the reference linked
    the unnumbered row and `\autoref` named the section. As in LaTeX, two labels waiting for the same row give
    amsmath's "Multiple \label's" error and the first is lost, and a label no later row of the display takes (such as
    one in `align*`) is undefined. Guards: `perfect_kernel_batchamsnonumlabel`.
