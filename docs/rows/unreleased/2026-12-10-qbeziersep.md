## Rows

LONG_TAIL:

  - MULTIPUTSEP — [binding] `\multiput(0,0),(10,0){3}{x}` (junk between `\multiput`'s pairs): latex.ltx:16793
    `\def\multiput(#1,#2)#3{…\@multiput(}` takes the comma as its undelimited `#3`, so pdflatex errs 3 times but still
    sets three "x"; ours errs once and prints "(" and "10,0)3x" as text (base and head alike: not QBEZIERSEP's
    delimited-parameter mechanism). Synthetic, no corpus witness; 1
  - PAIRNAN — [diagnostics] a `Pair` item that is no number reads 0 without a diagnostic: `\put(see 1,2){x}` gives 0
    errors where pdflatex errs twice ("Missing number"); likewise an adjacent `\qbezier(0,0)(see,1)(2,2)` (pdflatex 6
    `!`, ours 0, base and head alike). Pre-existing, synthetic; 1

## Notes

- Placement (SYNC_STATUS.md:103-105 and LONG_TAIL.md rule 2, "a task whose reach is shown under 200 articles, or which
  is synthetic-only"): both residuals are pre-existing and synthetic, so LONG_TAIL. The two shapes the round-0 review
  found (QBEZALIGN: the scan crossed a column end; PAIRNAN-SKIP: a later `(` taken past `\end{picture}` with 0 errors)
  are fixed here, not filed.
- pict2e redefines only `\@bezier` (pict2e.sty:581), so `\qbezier`/`\bezier` keep the kernel's reading under it; its
  `\cbezier` (pict2e.sty:791-794, `\pIIe@@cbezier#1)#2(#3)#4(#5)#6(`) discards between its pairs the same way and is
  covered (`perfect_kernel_batchqbeziersep::pict2e_cbezier_commas_between_pairs`).

## Closes

- QBEZIERSEP — `\qbezier[20](0,0),(20,10),(40,0)` and `\bezier{30}(0,5),(20,15),(40,5)` drew nothing and printed the
  pairs as text: a `SkipToPair` parameter before the second and third pairs discards the balanced, unexpanded tokens
  before the next `(` as latex.ltx:17102's delimited `#2`/`#4` do. Where no whole pair follows (the scan meets a `\par`,
  an extra `}`, the input's end, a column end at brace count 0 or an `\end`, or the pair's `,`/`)` scan fails or an
  item starts no number) it discards nothing and the pair is missing, an `expected:Pair` Error as before, the text kept.
  Witnesses math0210428 (E 8 → 0), math0502385 (20 → 0), quant-ph0509019 (8 → 0); KNOWN_PERL_ERRORS #1433; guards
  `perfect_kernel_batchqbeziersep::*`.
