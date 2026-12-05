## Rows

- v0.8.2:
  - SCICITEREF — legacy-TL (2209.13209): TL 2025 nameref.sty:352-359 redeclares `\Ref` at begin-document (hyperref
    ≥ 2022-05-13), so a paper's `\def\Ref{Ref.~}` after hyperref is lost and `\Ref \citenum{a}` takes `\citenum` as
    its label; pdflatex TL 2025 errs too (11 `!` on the repro), the author's PDF predates it. Repro (needs the
    paper's own scicite.sty beside it; TL has none): `\documentclass{article}\usepackage{scicite}
    \usepackage{hyperref}\def\Ref{Ref.~}\begin{document}See \Ref \citenum{a}.\begin{thebibliography}{9}\bibitem{a}
    A.\end{thebibliography}\end{document}`; fix: a year-conditioned nameref, not a scicite patch; 2
  - SCICITEOOM — Rust-only (2209.13209): the paper's full preamble + its body line 189 exhaust 6 GB where pdflatex
    finishes (with errors); the minimal scicite+hyperref repros give errors, no OOM. Bisect: keep line 189 as the
    body and drop the preamble's packages and definitions one at a time until the peak falls; 2
  - VARIONOSPACE — `\usepackage[nospace]{varioref}` is ignored (the binding declares no options): `\ref{a}\@vpageref
    [here]{a}` reads "1 here" where pdflatex reads "1here". Fix: declare `space`/`nospace` (varioref.sty:799-800)
    without warning on its language options; 1
  - THMTORIGLATE — thmtools then amsthm, then a direct `\thmt@original@newtheorem{obs}{Observation}`: pdflatex
    aborts ("File ended while scanning use of \@ynthm", amsthm.sty:93 reshapes the `\@ynthm` the saved kernel
    `\newtheorem` calls, latex.ltx:17172-17184); we define the theorem with 0 errors. Fix: the native kernel
    `\newtheorem` dispatches through `\@ynthm`/`\@xnthm`, or the saved meaning errs. RED repro
    `package-bindings/thmtools_original_newtheorem_after_late_amsthm_errs.tex`; 1
  - CRTHMCREFSPACE — create-theorem + cleveref: the `creftype` tags carry a leading space (`<tag role="creftype">
    theorem</tag>`), so `\cref{x}` reads "See  theorem 1" where pdflatex reads "See theorem 1": `\usepackage{amsthm,
    thmtools}\usepackage{create-theorem}\NameTheorem{theorem}{heading={Theorem}}\CreateTheorem{theorem}{}`, a
    labelled `{theorem}`, `See \cref{x}`; cause not traced (create-theorem's crefname path); 1

## Notes

- NTHMPERIOD: under ntheorem a `\newtheorem{obs}{Observation}` head ends with "." where pdflatex prints "Observation 1"
  (thmtools or not). Pre-existing, ntheorem binding.
- `\vpageref` stays Perl's locked `\ref` stub ("1" where pdflatex prints "on this page"); not rerouted to `\@vpageref`.

## Closes

- T2R: thmtools prelude.sty:664 (2110.06326) — thm-patch's `\let`s (KPE #1392).
- T2R: 1507.00508 — fancyref's `\@vpageref` (KPE #1393); its `\let\OLDsection*\section*` mention is no longer reached.
