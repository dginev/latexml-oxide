  - **`\qbezier`, `\bezier` and pict2e's `\cbezier` skip what stands between their pairs, as LaTeX does**:
    `\qbezier[20](0,0),(0,30),(0,60)` draws its curve where it drew nothing and printed ",(0,30),(0,60)" as text with two
    errors; a comma, spaces, a comment, a tie or a braced group between the pairs is discarded, the first pair is read as
    before, and a missing pair is still an error. Guards: `perfect_kernel_batchqbeziersep`.
