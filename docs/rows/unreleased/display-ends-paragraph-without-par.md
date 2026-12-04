## Rows

- v0.8.2:
  - PJABEGIN — (RUN423EQSTAR5 residual, `agent_reports/RC_RUN423EQSTAR5_2026-12-04.md`) 1109.1381's raw `pja00.cls`:260-268
    redefines `\begin` as the kernel's `\csname #1\endcsname`, so an environment opened by its `\name` form sets no
    `current_environment` and `\end{name}` errs (5 Errors; Perl the same on an inline copy; prior art KPE #1148); HARD; 2

## Notes

- ENVENDPAR: an environment's end (`\endtrivlist`: `{quote}`, `{verse}`, `{center}`, lists, minipage, footnote) does not run the document's own `\par`; a group-closing or counting `\par` is skipped (pdflatex runs it; base the same).
- ALGO2EPARBOX: inside algorithm2e's `\parbox`, a display no longer runs its `\par`, so the `<break/>` before it is gone, as in TeX.
- RUN423-VV: 1901.10094's `\[`/`\]` errors follow a refused `\newcommand{\vv}` (newtxmath defines it); pdflatex fails harder (67 errors); only RENEWUNDEF differs.

## Closes

- RUN423EQSTAR5 (part a in `amsmath-brackets-in-equation-intertext`; part c here; 1109.1381 → PJABEGIN; 1901.10094 → note)
