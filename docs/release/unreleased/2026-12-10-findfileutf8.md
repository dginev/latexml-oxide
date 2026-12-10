  - **A file name with a non-ASCII character no longer stops the conversion**: the case-insensitive match against the
    compiled bindings compares bytes, so a class option such as `journal，11pt` (a full-width comma), which babel looks
    up as `babel-journal，11pt.tex`, or `\IfFileExists{amsmaté.sty}` is simply not found, as in pdflatex, where it was a
    panic and an empty document. A name that only Unicode case folding makes a package's (`amßymb.sty`, `amſsymb.sty`)
    is not taken for it either, as in pdflatex.
