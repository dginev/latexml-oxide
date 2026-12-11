  - **No stray "UNKNOWN" after a matrix's closing bracket**: a `blockarray` with a bracketed `block` inside an `align`,
    `align*`, `alignat`, `flalign`, `eqnarray` or `aligned`, and a `\bordermatrix` in a table cell or at the end of a
    paragraph, printed the word "UNKNOWN" after the closing bracket. The bracket now stands alone and keeps the height it
    stretches to. Spaces inside a formula at the edge of a table cell, as in `$x\text{ if }$`, are kept as TeX keeps
    them. Guards: `perfect_kernel_batchblkfenceunk`.
