## Closes

  - INTERTEXTNUM (rc2 regression, no row of its own: an `{align*}` in an `\intertext` of `{align}` left the outer
    rows unnumbered and the waiting label erred "Multiple \label's" at the next display; KNOWN_PERL_ERRORS 1499;
    guards `perfect_kernel_batchintertextnum`)

## Rows

LONG_TAIL:

  - INTERTEXTMEASURELABEL — [binding] a numbered `{align}` holding a `\label` inside an `\intertext` of `{align}`:
    pdflatex errs "Multiple \label's: label 'in' will be lost" (the outer `\measure@` pass runs the inner label,
    amsmath.sty:1825, :1230-1236) and still numbers both; ours 0 errors, same numbers. Minimal:
    `\begin{align} a &= b \nonumber \intertext{N \begin{align} x = y \label{in} \end{align} T} &= e \label{h}
    \end{align}`. Synthetic; 0
