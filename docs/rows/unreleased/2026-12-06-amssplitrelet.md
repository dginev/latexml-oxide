## Rows

v0.8.1:

  - AMSSPLITRELET — a document's `\split` reached `{split}` in align/gather (amsmath.sty:1565, :1749 re-let it):
    2605.03921 Fatal, 2207.02118 43 Errors (pdflatex 0 `!`); 2
  - ASLINANY — asl.cls's own amsmath copy (asl.cls:2430) tests `\ifinany@`, which our `{equation*}` never sets:
    `\begin{split}` there errs "won't work here" (0705.0395, 4 Errors; pdflatex no split error); 2
  - AMSSPLITOPENRECOVER — a `{split}` begin/end mismatch inside align/gather (a `\split` symbol in a cell, or
    `\renewenvironment{split}`) leaves `\insplit@`'s alignment open to the end of input: later words dropped (counted
    by a Warning), later displays swallowed; pdflatex errs (101 `!`; 26 `!` with a PDF for the renew case) but keeps
    the damage to the align; base kept the text (review probes sym, renv); 1 — LONG_TAIL
  - SPLITINALIGNEDREV — `{split}` inside `{aligned}` reverts with `\hfil\displaystyle` in its `tex=` (base the same);
    1 — LONG_TAIL

## Closes

- AMSSPLITRELET: `\@ams@gather@bindings` and `\@ams@align@bindings` `\let\split\insplit@` (OD #1255); guards
  `perfect_kernel_batchamssplitrelet::align_and_gather_split_is_amsmath_s`,
  `perfect_kernel_batchamssplitrelet::equation_split_keeps_the_documents_split`.
