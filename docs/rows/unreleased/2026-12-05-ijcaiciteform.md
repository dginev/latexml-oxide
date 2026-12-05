## Rows

- v0.8.2:
  - IJCAIRAWCLASS — a paper's own class that `\RequirePackage{ijcai21}` with the paper's ijcai21.sty beside it reads
    the raw style: every citation prints "?" with "Citation undefined" Warnings, where pdflatex prints "Linke et al.
    [2019]" (base the same). Probe `scratch_revIJCAICITEFORM/p/r4c_class.tex` with `p/myijcai.cls`; 1
  - IJCAIBIBLABEL — the bibliography labels read "Linke et al. (2019)" (or "Linke and Ady [2020]" under `named`) where
    IJCAI's `\@biblabel` prints "[Linke and Ady, 2020]" (ijcai21.sty:317); 2505.14566. Fix in natbib's `\NAT@wrout`.
    Probes `scratch_revIJCAICITEFORM/p/r1_forms.tex`, `p3/r3_named.tex`; 1
  - NATBIBRENEWCITET — a document's `\renewcommand{\citet}` under natbib is dropped with only an Info where pdflatex
    prints the document's definition (natbib's lock; the analogue of BLXOWNCITET). Probe
    `scratch_revIJCAICITEFORM/p/r4a_nonijcai.tex`; 1

## Notes

- IJCAILEFTCITE: `\leftcite x\rightcite` prints "[x]]" (TeX "[x]"): ijcai21.sty:284 defines `\leftcite` as a raised
  "[", the binding's `\let` to `\cite` is Perl's (`Let('\leftcite','\cite')`).
- IJCAINUMSEP: under IJCAI, numeric bibitems' `\cite{a,b}` prints "[1, 2]" where TeX prints "[1; 2]"; an empty note
  `\cite[]{a}` loses IJCAI's trailing ", ".

## Closes

- IJCAICITEFORM (OD #1224)
