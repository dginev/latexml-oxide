## Rows

v0.8.1:

  - QBEZENDEXP — [diagnostics] regression from QBEZIERSEP (OD #1285): a `\qbezier` missing its third pair whose
    environment ends by expansion is crossed by the unexpanded gap scan, as TeX's is, and the text before the next `(`
    goes with it, as in TeX; but the picture left open is then only ENDDOCOPENENV's Warning, so the Error count drops
    where TeX errs. `\newcommand\ep{\end{picture}}`, `A \begin{picture}(40,20) \qbezier(0,0)(20,10) \ep\ B. (3,4)
    C.`: pdflatex 3 `!`, prints "A"; base 1 Error, text kept; head 0 Errors and 1 Warning, "B." lost, "C." inside the
    picture (REV_QBEZIERSEP r1 c04). `\newenvironment{mypic}{\picture(40,20)}{\endpicture}`, `\mypic …
    \qbezier(0,0)(20,10) \endmypic\ B. (3,4) C.`: pdflatex 2 `!`, base 3 Errors, head 0 Errors (r2 e05). Fix route:
    ENDDOCOPENENV's Error (an unexpanded scan cannot see the end). Synthetic; 2

v0.8.2:

  - ENDDOCOPENENV (moved from LONG_TAIL.md:1627, with a repro) — [diagnostics] an environment open at
    `\end{document}` is a Warning ("Attempt to end document with open groups, environments or conditionals",
    latex_constructs/sect02.rs:780, as Perl's latex_constructs.pool.ltxml:385) where LaTeX's `\@checkend` errs
    "\begin{picture} on input line 4 ended by \end{document}". With it a silent loss passes clean: a `\qbezier` missing
    its third pair whose picture ends by a macro, `\newcommand\ep{\end{picture}}` then `\ep\ B. (3,4) C.`, has TeX's
    unexpanded gap scan cross `\ep` (so does ours: OD #1285) and swallow "\ep\ B. "; pdflatex 3 `!`, ours 0 Errors
    and 1 Warning, "B." lost and "C." inside the picture (REV_QBEZIERSEP r1 c04). Any environment left open; through
    the gap scan it is QBEZENDEXP's regression (v0.8.1). Synthetic here; 2

LONG_TAIL:

  - MULTIPUTSEP — [binding] `\multiput(0,0),(10,0){3}{x}` (junk between `\multiput`'s pairs): latex.ltx:16793
    `\def\multiput(#1,#2)#3{…\@multiput(}` takes the comma as its undelimited `#3`, so pdflatex errs 3 times but still
    sets three "x"; ours errs once and prints "(" and "10,0)3x" as text (base and head alike: not QBEZIERSEP's
    delimited-parameter mechanism). Synthetic, no corpus witness; 1
  - PAIRNAN — [diagnostics] a `Pair` item that is no number reads 0 without a diagnostic: `\put(see 1,2){x}` gives 0
    errors where pdflatex errs twice ("Missing number"); likewise an adjacent `\qbezier(0,0)(see,1)(2,2)` (pdflatex 6
    `!`, ours 0, base and head alike). `read_pair` also reads 0 for coordinates TeX evaluates in `\dimexpr`
    (latex.ltx:16766-16767): `\dimexpr 2pt\relax` (TeX 2pt), `\unitlength` (TeX 1 unitlength), `-,5` (TeX -0.5);
    pdflatex draws them, ours draws the curve with wrong coordinates, 0 errors on both (REV_QBEZIERSEP r1 c12, c13).
    Pre-existing, synthetic; 1
  - PAIREMPTY — [binding] an empty pair item is valid under `\dimexpr` (`\dimexpr\unitlength` = 1 unitlength):
    `\qbezier(0,0),(,10),(40,0)` in `{picture}` gives pdflatex 0 errors and a curve; ours 2 Errors with the pairs as
    text (base alike). Taking it needs `read_pair` to read an empty item as 1, not only the gap scan to accept it
    (REV_QBEZIERSEP r1 c01). Synthetic; 1
  - ENDBALANCED — [binding] the `\qbezier` gap scan pairs environment commands within one gap at brace depth 0 (OD
    #1285), where TeX discards each gap whole: a start and its end in different gaps,
    `\qbezier(0,0)\begin{small}(20,10)\end{small}(40,0)`, gives pdflatex 0 errors, ours 2 with the text kept (base
    alike; round 1 gave 5), and so does `\qbezier(0,0)\picture(1,1)\endpicture(20,10)(40,0)` in `{picture}` (round 1
    gave 0, as pdflatex, by crossing the `\endpicture`); at different depths, `\qbezier(0,0)(20,10){\begin{small}}x\end{small} (3,4) C.`, pdflatex 0, ours 3 (base
    alike); an end followed by its start in one gap, `\qbezier(0,0)(20,10)\end{picture}\begin{picture}(40,20)(40,0)`
    in `{picture}`, pdflatex 0, ours 1 Error (base alike; REV_QBEZIERSEP r2 e09). Absurd input; pairing them across
    one call's gaps needs state shared by its `SkipToPair` parameters. Synthetic; 1

## Notes

- Placement (SYNC_STATUS.md:103-105 and LONG_TAIL.md rule 2, "a task whose reach is shown under 200 articles, or which
  is synthetic-only"): the LONG_TAIL residuals are synthetic; QBEZENDEXP is a regression from this change, so v0.8.1
  (SYNC_STATUS row inflow); ENDDOCOPENENV, the general open-environment severity, stays v0.8.2. Of the shapes the
  round-0 review found, QBEZALIGN (the scan crossed a column end) is fixed here. PAIRNAN-SKIP (a later `(` taken past
  the picture's end with 0 errors) is fixed for an end the scan sees unexpanded — `\end{…}` and the picture's own
  `\endpicture` (`perfect_kernel_batchqbeziersep::qbezier_missing_pair_stops_at_an_environment_end`,
  `…_stops_at_its_own_environment_end`) — but not for an end reached by expansion, `\newcommand\ep{\end{picture}}` then
  `\ep`, which an unexpanded scan cannot see and TeX crosses too: that shape loses "B." as pdflatex does but with 0
  Errors where the base had 1 and kept the text (row QBEZENDEXP above).
- pict2e redefines only `\@bezier` (pict2e.sty:581), so `\qbezier`/`\bezier` keep the kernel's reading under it; its
  `\cbezier` (pict2e.sty:791-794, `\pIIe@@cbezier#1)#2(#3)#4(#5)#6(`) discards between its pairs the same way and is
  covered (`perfect_kernel_batchqbeziersep::pict2e_cbezier_commas_between_pairs`).

## Closes

- QBEZIERSEP — `\qbezier[20](0,0),(20,10),(40,0)` and `\bezier{30}(0,5),(20,15),(40,5)` drew nothing and printed the
  pairs as text: a `SkipToPair` parameter before the second and third pairs discards the balanced, unexpanded tokens
  before the next `(` as latex.ltx:17102's delimited `#2`/`#4` do. Where no whole pair follows (the scan meets a `\par`,
  an extra `}`, the input's end, a column end at brace count 0, an `\end` or the current environment's `\endX` that no
  start in the gap opened, or the pair's `,`/`)` scan fails or an item starts no number) it discards nothing and the
  pair is missing, an `expected:Pair` Error as before, the text kept (OXIDIZED_DESIGN_DIVERGENCES #1285).
  Witnesses math0210428 (E 8 → 0), math0502385 (20 → 0), quant-ph0509019 (8 → 0); KNOWN_PERL_ERRORS #1433; guards
  `perfect_kernel_batchqbeziersep::*`.
