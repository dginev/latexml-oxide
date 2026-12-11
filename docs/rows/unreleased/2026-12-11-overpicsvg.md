## Rows

Closed by OVERPICSVG: OVERPICSVGTEXT — an overpic figure's image (and any boxed graphic in a picture `\put`) was a
`foreignObject` inside an `svg:text`, not drawn by browsers; a coloured picture label was black (OD #1293, KPE #1441,
guards `perfect_kernel_batchoverpicsvg`); overpic's own keys (`percent`, `abs`, `unit=`) no longer warn as unknown
`Gin` keys (the binding relaxes `\KV@errx` round its `\includegraphics`, as overpic.sty); the package options
`percent`/`permil`/`abs` and `\setOverpic` are ported (`\usepackage[abs]{overpic}` was read as `percent`). Witnesses 2201.05136, 2003.04321, 2406.16860, 2405.00666: 0 images inside an
`svg:text` (base 1, 59, 4, 128).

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
    pdflatex's. Repro `graphics-post/picture_boxed_graphic_in_put.tex` (shot beside pdflatex); 1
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
