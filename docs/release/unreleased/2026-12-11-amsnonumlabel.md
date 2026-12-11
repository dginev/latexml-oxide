  - **A label on an unnumbered `align` row names the next numbered row**: in `align`, `flalign` and `alignat`, a
    `\label` on a row with `\nonumber` or `\notag` now names the next numbered row of the display, as amsmath does, so
    `\ref`, `\eqref` and `\autoref` print that row's number (or its `\tag`) and link to it. Before, the reference linked
    the unnumbered row and `\autoref` named the section. A label no row of its display takes (such as one in `align*`)
    goes, as in LaTeX, to the next display's first numbered row (`align`, `gather`, `multline`), unless an `equation`,
    `equation*` or `\[` comes first: then it is undefined. Two labels waiting for the same row give amsmath's
    "Multiple \label's" error and the first is lost. A `\tag` followed by `\notag` or `\nonumber` on the same row now keeps
    the tag, as in LaTeX; before, the tag was dropped. Guards: `perfect_kernel_batchamsnonumlabel`.
