  - **`\include` in the preamble reads the file as named.** As LaTeX does there, it warns and inputs the name as given
    (`\include{defs.lhs}` reads `defs.lhs`), so such a paper no longer loses its whole document. Guard
    `perfect_kernel_batchnorooteasy::include_in_the_preamble_warns_as_latex`.
