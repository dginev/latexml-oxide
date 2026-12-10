  - **`\qbezier`, `\bezier` and pict2e's `\cbezier` skip what stands between their pairs, as LaTeX does**:
    `\qbezier[20](0,0),(0,30),(0,60)` draws its curve where it drew nothing and printed ",(0,30),(0,60)" as text with two
    errors; a comma, spaces, a comment, a tie or a braced group between the pairs is discarded, and the first pair is read
    as before. When no whole pair follows, the pair is reported missing, an error as before, and nothing is discarded:
    this happens when the scan for the next `(` meets a paragraph end, an extra `}`, the end of the input, a table's
    column end or an `\end`, or when what follows is no `(x,y)` of numbers. Guards: `perfect_kernel_batchqbeziersep`.
