## Notes

  - `\caption[A \savebox\bx[2cm]{b}]{L}`, the box without braces: 1 Warning, pdflatex none: the cut starts at `\bx`, the command next before the `[`. Synthetic.
  - `\section{Cap (\cite[p.~3}`: a `<toctitle>` the same as the title, as the title's call is abandoned and the copy's is cut; pdflatex errs. Synthetic.
  - `\section{Cap \hskip}`, no length: 2 Warnings, one for each reading (1 before), as in 0.8.0's two readings; pdflatex errs. Synthetic.
  - `\def\tilq#1;{<#1>}`, `\caption[A \tilq [0 \xx [1; b \undefa c]{L}`: the list entry is "A": an argument that ends only after a second open `[` counts as a cut option. The Error is kept. Synthetic.
  - `\def\loopa{a\loopa}`, `\caption[A \opt[see \loopa]{k}]{L}`: a Fatal of the conversion's own limits, as in 0.8.0, where TeX stops too ("capacity exceeded"). No guard: it runs to the limit.
