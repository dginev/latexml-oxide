  - **A TikZ picture inside a formula sits on the text line**: an inline `\tikz` or `tikzcd` diagram written between
    other symbols of a formula, such as `$f:\tikz{…}$`, no longer drops below the line it belongs to, and the formulas
    in its node labels render as math (italic letters, real subscripts) instead of plain upright text. The same holds
    for a formula labelling a LaTeX `picture` inside a formula. A displayed equation inside a `\parbox` inside a
    formula is no longer lost. Guards: `perfect_kernel_batchinlinetikzbase`.
