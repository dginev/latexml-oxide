## Rows

- v0.8.2:
  - PATCHCMDCATCODE — `\patchcmd` rescans and rebuilds a body under the style-file catcode table (`tokenize_internal`,
    etoolbox_sty.rs `\patchcmd` closure); TeX's `\etb@ifscanable`/`\etb@patchcmd@scantoks` (etoolbox.sty:1219-1234,
    :1373-1379) use the current catcodes with `@` a letter. So a patch TeX makes is refused where a character's catcode
    differs (`\catcode`\_=12`, ngerman `"`, babel french `:` inside the document); base applied it but rebuilt the body
    wrongly. Our `\ifpatchable` (raw `\etb@ifscanable`) says yes there. Probes `scratch_revMEANINGPROTECT3/t/q10.tex`; 1
  - APPTOTEXTBF — `\appto\textbf{[A]}`: 5 Errors and the rest of the document lost (base the same); our `\textbf` is a
    macro taking arguments, TeX's the robust `\protect \textbf␣`. Probe `scratch_revMEANINGPROTECT3/t/q7.tex`; 1
  - APPTOCITEHYPERREF — `\appto\cite{[C]}` under hyperref prints "[]" (the citation lost); pdflatex "[1, C]" (base the
    same). Probe `scratch_revMEANINGPROTECT3/t/q9.tex`; 1
  - PRETOLOCKEDINFO — `\preto\section{[S]}`, `\preto\footnote{[F]}` are dropped under "Info:ignore … Ignoring
    redefinition" with no Warning, so the loss is not counted (base the same); pdflatex prints the hook. Probe
    `scratch_revMEANINGPROTECT3/t/q9.tex`; 1
  - PRETOLABELFATAL — `\preto\label{[L]}` ends in `Fatal:Stomach:Recursion` (base the same; pdflatex 2 errors):
    `\appto`/`\preto` have no `\ifdefmacro` test, so a non-robust binding is wrapped into a self-call. Probe
    `scratch_MEANINGPROTECT/r3/lk.tex`; 1
  - XAPPTOCMDARGS — `\xapptocmd` with a nonempty hook on a robust binding that takes arguments (`\mbox`, or `\frac`
    after `\xpretocmd`): TeX appends to `\N␣`'s body; ours warns and takes the failure branch. RED
    `package-bindings/xpatch_appends_to_a_robust_inner_red`; 1

## Notes

- XPATCHROBUST: `\xpatchcmd` on a robust binding (unhooked: an Info; after `\xpretocmd`: refused as unscanable) where
  TeX patches `\N␣`; `\pretocmd\label` fails where TeX succeeds (both pre-existing).
- MEANINGLETCOPY: after a hook, `\meaning` of an earlier `\let` copy and of `\csname N \endcsname` is the bare name.
- PATCHNATIVE: 18 of 34 kernel/package `\patchcmd` targets differ from pdflatex on base and head alike (native
  closures `\@maketitle`, `\thebibliography`, `\@footnotetext`, `\@startsection`; amsthm `\@begintheorem` the other way;
  `\newcommand[opt]` bodies). Probe `scratch_revMEANINGPROTECT3/t/q1.tex`.
- MEANINGPKGROBUST: a robust name a package redefines (amsmath's `\int`/`\qopname` operators, ulem's `\emph`) shows the
  kernel wrapper; `\expandafter\meaning\noexpand\hat` prints the wrapper (TeX `\relax`); macro-backed bindings
  (`\textbf`, `\underline`, `\pmod`) print our bodies (F3/QA53).
- AMSCOPYROUTE (DG ruling): route renamed amsmath copies (`amsmathred.sty`, `amsmath-modif.sty`) by content identity.
