## Notes

  - `\caption[A \savebox{\bx}[2cm]{b}]{L}`: 2 Errors, pdflatex 0, 0.8.0 0: our `\@savebox#1[#2]` reads its option only after the box. Synthetic.
  - `\section{Cap (\cite[p.~3}`: a `<toctitle>` the same as the title, as the title's call is abandoned and the copy's is cut; pdflatex errs. Synthetic.
  - `\section{Cap \hskip}`, no length: 2 Warnings, one for each reading (1 before), as in 0.8.0's two readings; pdflatex errs. Synthetic.
