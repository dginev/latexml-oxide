## Rows

- v0.8.1:
  - SELFGUARDRELOAD — a bound file that guards its own reload still re-runs its binding on a second `\input`, and the
    re-run replaces the document's later definitions: `\usepackage{verbatim}\renewenvironment{comment}{[}{]}\input
    verbatim.sty` then `A\begin{comment}x\end{comment}B.` gives "A" (pdflatex and Perl "A[x]B."); wrapfig the same.
    Also oberdiek (ltxcmds, kvoptions, refcount, pdfcol, epstopdf), pstricks.tex. Fix as INPUTGUARD did for amsppt:
    each binding mirrors its file's guard, verbatim and wrapfig first (probes `scratch_revINPUTGUARD/p/` c1, c3); a
    loader-level declared guard only once three or more bindings repeat it; 2

## Notes

- AMSPPTFORGEDMARK: a document that writes amsppt's version mark itself gets 1 Error where TeX gives 2 (TeX's second comes from amsppt.sty:63-66 expanding the forged string).
- AMSPPTVERSION: the binding's mark carries Perl's version 2.1h, TeX Live's file says 2.2; visible only in the mark's `\meaning`.
- AMSPPTMISMATCHMSG: the version-mismatch message keeps the source line break ("versions:⏎version 1.0") where TeX prints a space.
- RENAMEDCOPYWARN: a renamed copy of amsppt.sty first raises a `missing_file` Warning for its own name, then falls back to the amsppt binding (base the same).

## Closes

- INPUTRELOAD
