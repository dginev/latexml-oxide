  - **A boxed label in a picture inside a formula sits in its shape**: a TikZ node whose label is scaled, resized,
    rotated, a `\parbox` or a tabular, drawn inside a formula (an operator such as a circled plus), shows its label
    inside the circle or frame instead of a line above it with the shape empty; a tabular label is no longer pushed
    out beside its frame. A `minipage` boxed in a formula no longer gains blank space around its paragraphs. Guards:
    `perfect_kernel_batchinlinetikzbase`.
