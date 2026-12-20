## Rows

Closed by OVERPICSVG: OVERPICSVGTEXT — an overpic figure's image (and any boxed graphic in a picture `\put`) was a
`foreignObject` inside an `svg:text`, not drawn by browsers; a coloured picture label was black (OD #1293, KPE #1442,
guards `perfect_kernel_batchoverpicsvg`); overpic's own keys (`percent`, `abs`, `unit=`) no longer warn as unknown
`Gin` keys (the binding relaxes `\KV@errx` round its `\includegraphics`, as overpic.sty); the package options
`percent`/`permil`/`abs` and `\setOverpic` (strict) are ported (`\usepackage[abs]{overpic}` was read as `percent`); the
label's span says `white-space:nowrap` inline, and each `ltx_p`/`ltx_td` in it (a box set at a measure, `\parbox`,
`minipage`, a `p{}` block, `normal`), so no label wraps under either stylesheet, `\scalebox`/`\resizebox`/`\rotatebox`
and `\shortstack` labels included; a `\\` in a label's own `\hbox` gives no line break (TeX's restricted horizontal
mode); stray content in a picture sits at its origin. Witnesses 2201.05136, 2003.04321, 2406.16860, 2405.00666:
0 images or `foreignObject`s inside an `svg:text` (base: 0/1, 0/108, 2/7, 128/190), 0 picture labels on two lines in
Chrome (round 0: 0, 2, 0, 58).

Residuals found by OVERPICSVG's probes; each is the same on main (MAIN1211).

v0.8.1:

  - OVERPICRASTER — [post/css] an overpic image that is a raster (PNG/JPEG) shows at its render's own pixel size under
    ar5iv.css's `width:auto;height:auto`, not at the picture's: 2405.00666 Figure 10's panels 113x85 px in 81x61 px
    pictures, so neighbouring panels overlap. The general raster row: repro
    `graphics-post/raster_render_keeps_its_density_size_red.tex` (RED, post-merge); 1
  - OVERPICLINEWIDTH — [engine] an `abs`-mode overpic sized `width=\linewidth` under a class that widens the text
    block with geometry (2406.16860's cambrian.cls, `margin=1in`: 450pt) gets our 345pt `\linewidth`, so its labels,
    placed in points, run past the smaller image (Figure 2's `\put(385,4)`). Not root-caused past the width; 1
  - PICSTRAYTEXT — [engine] text typed in a picture outside any `\put` opens an `ltx:text` that stays open: a later
    `\put(100,30){a}` becomes a nested `ltx:picture` inside it, and the next picture after `\qquad` is nested in it
    too (drawn inside the stray text's `foreignObject`, off its place). Repro
    `graphics-post/picture_stray_text_swallows_later_puts_red.tex` (RED); 2
  - PSRPUTSIZE — [post] a pstricks `\rput`/`\uput` group carries no `innerwidth`/`innerheight`, so its label's
    `foreignObject` takes the 1pt fallback: the label starts at the point instead of centring on it (`\rput(2.5,1.5){A
    \textbf{B} $x^2$ tail}`); the no-wrap span keeps it on one line. Fix site: pstricks_support's `\rput` box records its
    size; mechanism (RC_PICSVG): `\lx@ps@put` opens the `<ltx:g>` before its body is digested and `\lx@ps@put@end`
    records no size and drops the refpoint (default centre), so the label starts at the point; Perl the same
    (pstricks_support.sty.ltxml:884-891, a 1.38 px `foreignObject`); a fix goes beyond Perl (OD entry); 1
  - PICMATHTEXTOVERLAP — [post] sibling text and formula in one group each go to the group's origin: `\makebox(0,0){$x$
    text}`'s `Math` and `ltx:text`, `\put(…){$x$ math first}`, pstricks `\uput[0](3,0.5){\emph{up} put}` (the `emph`
    and "put" drawn on one another). Repro `graphics-axodraw/picture_label_mixed_text_and_math.tex`; fix site: svg.rs,
    a group's run of non-picture children as one `foreignObject`; 2
  - TIKZNODEWRAP — [post/css] a TikZ node's `foreignObject` label (the pgf LaTeXML driver, not svg.rs) wraps in Chrome
    when the browser font is wider than TeX's box, as the picture labels did: 2003.04321 S3.F8 "Lagrangian coordinates
    (z=∞)", "Variants 1-5 (z)" on two lines (main the same). Fix: the same inline `white-space:nowrap` on a node
    without `text width`; 1
  - PICBREAKHFIL — [post] a `\\` in a label's `\hbox` is `\@gnewline` (`\unskip … \nobreak\hfil\break`,
    latex.ltx:9262): its `\hfil` stretches in a box set wider than its text, `\framebox(100,20){Line1\\Line2}` and
    `\makebox[100pt][l]{mL\\mR}` spread the two words across the box in pdflatex; we drop the break and print them
    joined ("Line1Line2"). Option: where the dropped break's box has a `width`, keep a stretch gap. No corpus witness
    among 3,516 `\put` papers (review p1.tex P2, P17); 1
  - PICLABELNITS — [post] (N1) an `\hbox{a\\b}` inside a `\vbox` in a label keeps its break (TeX prints "ab"):
    the walk never re-enters `\hbox` mode below a vertical box; (N2) a `\verb` in a label can still wrap
    (`code.ltx_verbatim{white-space:pre-wrap}` in both stylesheets overrides the inherited nowrap); 1
  - PICBREAKBOXSIZE — [engine] a `\\` inside a `\scalebox` in a label (`\put(…){A \scalebox{0.8}{x\\y}}`) is dropped
    in the HTML ("A xy", as pdflatex), but the scaled box keeps the two-line `height`/`depth` the engine computed, so
    under LaTeXML.css "xy" sits a line below "A". Fix site: `\\` in restricted horizontal mode adds no line to the box's
    size (engine); 0
  - PICMINIPAGEAR5IV — [css] a `minipage` in a picture label (`\put(…){M \begin{minipage}[t]{50pt}…\end{minipage}}`)
    stays on one line under ar5iv.css (LaTeXML.css breaks it at 50pt, as pdflatex); its `foreignObject` is 458 px wide
    (the `\put` group's `innerwidth` is `\linewidth`, see the r1 SYNC note). Not root-caused past that; 0
