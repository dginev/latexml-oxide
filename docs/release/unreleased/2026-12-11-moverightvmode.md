  - **`\moveleft` and `\moveright` inside a vertical box stay in vertical mode, as in TeX**: a `\vbox` that moves
    its lines with them is as wide as its widest moved line, where it used to take the whole text width. Young tableaux
    drawn with youngtab's `enableskew` option now have their real width, so xy-pic diagrams built from them no longer
    fail with "Dimension too large" errors, and their columns are spaced as LaTeX spaces them. Inside a box such as
    `\mbox` and in math, where TeX does not allow these commands, each use is now reported as an error, as LaTeX
    reports it, and the box is set where it stands. In running text they are still accepted silently.
    Guards: `perfect_kernel_batchmoverightvmode`.
