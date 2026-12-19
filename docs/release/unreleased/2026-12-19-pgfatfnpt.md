  - **pgf's math functions read an operand as pgf does.** An operand of `\pgfmathsqrt@` and its siblings that is not a
    plain number is scanned as `#1pt\relax`, so yquant's swap and other gates no longer err "Argument of \@gobbletwo
    has an extra }" and draw with pdflatex's geometry. Guards in `perfect_kernel_batchpgfatfnpt`.
