## Rows

- v0.8.1:
  - AMSPTHOOK — (AMSTEXWAT) `\tenpoint`/`\eightpoint` leave out amsppt.sty:183/:214 `\the\tenpoint@`/`\the\eightpoint@`
    and amsppt.sty:87-88 `\addto` is unbound (amsppt.txt documents `\addto\tenpoint{…}`); witnesses math0210423 (E2),
    math0206177, math0512251, math9802092, math0006176, math-ph0206031, math0004134; fix: the two toks, `\the` at each
    macro's end, amsppt's `\addto`; 1
  - AMSFOOTMARK — (AMSTEXWAT) amsppt.sty:786-787 `\footmarkcount@` is undefined, read by label.def's footnote marks;
    witnesses 1007.3028, 0902.2281, 0907.1809, 0712.2290; minimal `\input amstex \documentstyle{amsppt} \document
    \the\footmarkcount@\enddocument`; 1
- v0.8.2:
  - AMSTOCINTERNALS — (AMSTEXWAT) amsppt.sty:477 `\toc@`, :554 `\penaltyandskip@` and `\eightrm` are undefined
    (1306.2002); bind them as the other utilities were; 1
  - AMSVERTCLOSE — (AMSTEXWAT) label.def's figure/caption code closes a group our `\midinsert`/caption opened in another
    mode ("Attempt to close a group that switched to mode vertical", `\@tempa` undefined; 0902.2281, 0907.1809
    tripods.tex:1169-1172); not root-caused; 2
  - LABELDEF-XY — (AMSTEXWAT) a raw `\input xypic` under AMS-TeX ends `Fatal:TooManyErrors` (`\xylet`, `\xydef`,
    `\stripRCS` undefined at xyidioms.tex:58 / xy.tex:118; 1803.00535); 1
  - AMSPPTCOPIES — (AMSTEXWAT census) papers copying amsppt's `\tenpoint` body hit amsppt.sty:157-183 internals
    (`\ifsyntax@`, `\bigsize@`, `\dotsspace@`; 1403.3323, math0011129 Fatal, q-alg9709001); 1

## Notes

- AMSTENRMFONT: `\font\tenrm=cmbx10` then `\tenpoint` is bold in TeX, roman here (the switches carry plain's specs).
- AMSSMCSERIES: `\tenpoint {\bf X {\smc caps}}` gives bold small caps; pdftex the medium CMCSC10.
- AMSDOCTENPOINT: amsppt.sty:549's `\document` runs `\tenpoint`, the binding's does not.
- AMSITEMMARK: label.def's `\itembox@` mark per roster item is never called by the binding's items (math0606311).
- AMSSTACKSTALE: the binding's `\demo`/`\remark`/`\proclaim`/`\roster` neither push nor pop `\envir@stack`.
- AMS67J-RECHECK: `\textonlyfont@` is now defined; recheck funct-an9706006 and math0002200 (67j residuals).

## Closes

- AMSTEXWAT
