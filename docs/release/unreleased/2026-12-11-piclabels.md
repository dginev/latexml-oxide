  - **Picture lines and labels drawn as in the PDF**: a `picture`'s lines, arrows, circles, ovals, curves and frames
    are drawn in the colour in force (`\put(…){\color{white}\line(1,0){20}}` is white, not black). A label mixing
    font changes (`\put(…){\small \textbf{(1)} Hashing}`, `\textbf{A}\textit{B}`) is one line of text with its bold,
    italic, typewriter or sans-serif and colour parts, no longer drawn over itself, its size kept under the ar5iv
    stylesheet; a framed, coloured-background or underlined label keeps its frame, background and underline. A `\makebox[0pt]{label}` is centred on its point (and
    `\makebox[W][r]` ends at W), as LaTeX sets it. A TikZ `draw opacity=0.` frame is invisible again instead of
    drawn grey. Guards: `perfect_kernel_batchpiclabels`.
