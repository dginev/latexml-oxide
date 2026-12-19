  - **A restatable theorem's optional argument keeps its braces, and a collected cell reads past an `\input` end.**
    `{restatable}`, `{restatable*}` and their restatements pass the theorem's note braced, as thm-restate does, so
    a note holding a `]` (`[{\cite[Theorem 13]{k}}]`) is no longer cut at it with "Argument of \cite has an extra }",
    and an empty `[]` passes no note. A collcell column whose last cell is cut by the end of an `\input` file goes on
    reading in the file that input it, as TeX's `\futurelet` does, instead of erring "expected \endcollectcell".
    Guards in `perfect_kernel_batchrestateopt`.
