  - **A tab in verbatim.sty's `{verbatim}` prints as a space, not `Ψ`.** It follows its catcode as in pdflatex: a space
    per tab (`␣` in `{verbatim*}`, `\verbatiminput*` and copies of them); moreverb writes tabs and expands them to its
    tab stops. Guards in `perfect_kernel_batchverbstytab`.
