## Rows

  - THMMEANING — `\meaning\lem` of a theorem shows a LaTeXML internal, `macro:->\lx@thm {lem}` (pdflatex
    `macro:->\@thm {lem}{Lemma}`), and `\meaning\endlem` `macro:->\lx@env@bare@end@lem` (pdflatex `\@endtheorem`'s
    body); base `\lem`; Perl the constructor's name; 1 — LONG_TAIL
  - THMHOOKORDER — with `\endX` changed inside the theorem, `\AtEndEnvironment{X}{ AEE}` + `\pretocmd{\endX}{ PE}`
    print "PE AEE", pdflatex "AEE PE": the raw `\endX` runs before the `env/X/end` hook (sect01.rs `raw_env_end`;
    floats' `raw_float_end` alike, OD #1210); base the same; 1 — LONG_TAIL
  - NTHMSTAREND — ntheorem's `lem*` shares `\endlem` (ntheorem.sty:762-763), so a later `\apptocmd{\endlem}{ EW}`
    shows in `lem*` too (pdflatex "Star. EW"); ours drops EW, `lem*` having its own end; base the same; 1 — LONG_TAIL

## Notes

- NTHMSEP: ntheorem's default style prints "Lemma 1." in ours, "Lemma 1" in pdflatex (no separator); base the same.
- THMNOCLOSEPAR: `\gdef\endlem{\par GX}` (never closes): GX kept, but in its own paragraph inside the theorem;
  pdflatex "GX Mid." as one.

## Closes

- THMPREWRAP: a theorem's `\X` and `\endX` are macros over its constructors, which `\begin{X}`/`\end{X}` run once
  changed (OD #1251; the class-bindings rows `newtheorem_wrapped_over_a_captured_start` and the thirteen others OD
  #1251 lists).
