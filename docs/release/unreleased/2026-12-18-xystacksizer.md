  - **`\overset`, `\underset`, `\overunderset` and `\stackrel` are measured stacked**: their width is the widest of
    the base and the scripts, as in TeX, not their sum, and their height and depth take in the stacked scripts. An
    `\xymatrix` with such an entry no longer errs "Dimension too large" where pdflatex is clean, and its diagram is
    as wide as with amsmath's own `\mathop…\limits` form of the entry. Guards in `perfect_kernel_batchxystacksizer`.
