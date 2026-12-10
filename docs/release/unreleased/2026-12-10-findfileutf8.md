  - **A file name with a non-ASCII character no longer stops the conversion**: a class option such as `journal，11pt` (a
    full-width comma), which babel looks up as `babel-journal，11pt.tex`, or `\IfFileExists{amsmaté.sty}` is simply not
    found, as in pdflatex, where the match against the compiled bindings panicked and left an empty document.
