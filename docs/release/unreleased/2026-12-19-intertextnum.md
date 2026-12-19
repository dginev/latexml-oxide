  - **A display in an `\intertext` no longer unnumbers the rest of its `{align}`.** An `{align*}`, `{equation*}` or `\[`
    inside an `\intertext` numbers in its own group, so the enclosing display numbers its later rows as pdflatex does
    (the row right after it unnumbered), and an `{equation}` there keeps its own `\label`. Guards in
    `perfect_kernel_batchintertextnum`.
