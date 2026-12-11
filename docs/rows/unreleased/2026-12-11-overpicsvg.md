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

  - PICDPI — [post] a picture's coordinates are px at the engine's 100 dpi (`pxValue`, the `\put` translates, line
    points) while svg.rs sizes the SVG root and each `foreignObject` at CSS 96 dpi (svg.rs `DPI`; OD #1189), a rect's
    `pt` sides are CSS pt, and an image's hints are at 96: every label sits 4.2 % farther from the picture's origin than over its
    image (overpic `\put(60,40)` on a 200pt image: x 166 px, pdflatex 159; `\put(80,5)` 221 against 212). Fix site:
    svg.rs, one basis for the drawing (the top group `scale(0.96)` with the inner `to_px` at the engine's DPI and the
    `foreignObject`/`svg:text` counter-scaled), golden SVG strings move in `cluster_xslt_split`; 2
  - PICFODEPTH — [post] a `foreignObject` in a picture sits at `translate(0,h+d)` with height `h` (Perl
    `convertNode` L176-181), so content with depth is raised by its depth: `\put(120,60){\fbox{…}}` 4.5 px above
    pdflatex's. OVERPICSVG moved the mixed labels (`A \textbf{B}`, `y = $x$`) into this class, 3-6 px higher than
    their former `svg:text` (Perl's h+d placement); a `\parbox[t]` label rises by its whole depth; in its 1pt box, stray
    text straddles the picture's bottom edge under LaTeXML.css (`align-items:center`) and sits on it under ar5iv.css,
    while a lone stray formula straddles it under ar5iv.css too (its `:has(>…>math:only-child)` rule centres it). Repros `graphics-post/picture_boxed_graphic_in_put.tex` (shot beside pdflatex),
    `picture_label_stays_on_one_line.tex`; 2
  - PICOVERLAY — [post] not cured by OVERPICSVG: xfig's `\begin{picture}(0,0)\includegraphics{…}\end{picture}`
    overlay gives a 0x0 `svg` root, and Chrome paints nothing of it, `overflow="visible"` or not (the image's box is
    laid out, no pixels); 1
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
    size; 1
  - PICMATHTEXTOVERLAP — [post] sibling text and formula in one group each go to the group's origin: `\makebox(0,0){$x$
    text}`'s `Math` and `ltx:text`, `\put(…){$x$ math first}`, pstricks `\uput[0](3,0.5){\emph{up} put}` (the `emph`
    and "put" drawn on one another). Repro `graphics-axodraw/picture_label_mixed_text_and_math.tex`; fix site: svg.rs,
    a group's run of non-picture children as one `foreignObject`; 2
  - TIKZNODEWRAP — [post/css] a TikZ node's `foreignObject` label (the pgf LaTeXML driver, not svg.rs) wraps in Chrome
    when the browser font is wider than TeX's box, as the picture labels did: 2003.04321 S3.F8 "Lagrangian coordinates
    (z=∞)", "Variants 1-5 (z)" on two lines (main the same). Fix: the same inline `white-space:nowrap` on a node
    without `text width`; 1
  - PICVBOXHSIZE — [engine/post] a `\vbox` with its own `\hsize` in a picture label (`\put(0,0){V \vbox{\hsize=50pt
    a long vbox text that TeX breaks}}`, also put alone) records `vattach` but no `width` (only the `\put` group's
    `innerwidth` has it), so svg.rs cannot tell it from an unmeasured box and keeps it on one line where pdflatex
    breaks it at 50pt (three lines). Put ALONE (`\put(10,10){\vbox{\hsize=60pt …}}`, also `\vtop`) this is a
    REGRESSION against main and round 1, which wrapped it at its width (69 px inside the 79.7 px foreignObject; now
    one 166 px line past the box): OVERPICSVG's put-alone-is-a-label rule marks the unmeasured `ltx:inline-block`
    nowrap. No corpus witness: 7 of 3,516 census `\put` papers put a `\vbox`/`\vtop` alone, all unaffected
    (review probes scratch_revOVERPICSVG2/tex/p1.tex P6, P10). Cheapest fix (post): `is_measured_box` counts an
    untransformed `ltx:inline-block`/`ltx:inline-logical-block` with `vattach` as measured (a vertical box is set at
    `\hsize`; `ltx:tabular` is another element); else the `\vbox` constructor records its width; 1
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
