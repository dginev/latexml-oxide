## Rows

- v0.8.1:
  - NOFILESCITEAFTER — under `\nofiles`, a label cited after its `\bibitem` is expanded at the `\cite` (OD #1212), so a
    macro that died with the `.bbl`'s group errs there (`\etalchar` defined in a `{\small …}` group; `\def\etal` inside
    `thebibliography`, cited again in an appendix) and a macro redefined in between prints the new text with no message
    (`\yr` changed after the `\bibitem`: "Ding(1999)" where the entry says "Ding(2002)"); pdflatex prints "?" and 0
    errors. Fix: still expand at the `\bibitem`, leaving unexpanded any command undefined there. No corpus reach (6 of
    the 8 census `\nofiles` papers with macro labels byte-identical). Probes `scratch_revRUN423C/p/` r08, q02, q04; 1

## Notes

- NOFILESK2PIN: the guard does not pin the uncited entry's own `<bibblock>`; a `has` row for it would catch an emptied entry.
- NOFILESAUXINPUT: `\input\jobname.aux` under `\nofiles` gives 0 errors in ours and Perl, 3 in pdflatex (unchanged).

## Closes

- RUN423SINGLES-C (part C; the row keeps (E) 2303.14209 and the unrooted papers)
