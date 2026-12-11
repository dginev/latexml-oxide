  - **No stray "UNKNOWN" after a matrix's closing bracket**: a `blockarray` with a bracketed `block` inside an `align`,
    `align*`, `alignat`, `flalign`, `eqnarray` or `aligned`, and a `\bordermatrix` in a table cell or at the end of a
    paragraph, printed the word "UNKNOWN" after the closing bracket; the bracket now stands alone. Spaces inside a
    formula at the edge of a table cell or of a paragraph, as in `$x\text{ if }$` or `$\ \ 2$`, are kept as TeX keeps
    them. Guards: `perfect_kernel_batchblkfenceunk`.
