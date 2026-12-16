## Rows

Closed by PICLABELS (ar5iv issues 28, 57, 293; OD #1299, KPE #1447, #1442): PICCOLORLINE — picture lines, curves,
circles, ovals and frames were black whatever the colour; PICTEXTMODEL — a label's nested font run was an `svg:text`
inside an `svg:text` (MAIN1323) or a `foreignObject` (OVERPICSVG), and sibling runs of one `\put` were drawn over each
other: now one `svg:text` of `tspan`s (which also takes the font-run labels out of PICFODEPTH's raised
`foreignObject`s); PICMAKEBOXCENTER (text) — `\makebox[W][c|r]{text}` anchored at W/2 or W; SVGOPACITYDOT — pgfmath's
`0.` in a pgf group's opacity; PICRUNFAMILY — a run's `\texttt`/`\textsf`/`\textrm` is its `tspan`'s `font-family`
(PICLABELS r1), a family SVG cannot name keeps its label a `foreignObject`; PICLABELDECOR — a label's own frame,
background or underline round characters (`\colorbox{white}{\textbf{(a)}}`, `\fbox{\textcolor{red}{(c)}}`) was
dropped (a bare `svg:text` on main): now one `foreignObject`; PICLABELID — a label's own id is its `svg:text`'s `id`,
the id its `foreignObject` had or its own where main drew a bare `svg:text` (`\put(…){\small\textbf{(1)} Hashing}`
keeps `p1.pic1.1`; beyond Perl, whose `svg:text` has no id, LaTeXML.model:329; PICLABELS r2). Witnesses 2003.04321
(3 white scale bars, 1 group's opacities), 2201.05989 Fig. 3 (5 labels), 2211.09760 Fig. 1 (2 groups), 2405.00666
(12 red frames); 2412.15262 and 2401.13599 byte-identical; 2510.17772 and 2409.06474 identical but for their labels'
new ids.

Residuals found by PICLABELS's probes; each is the same on main (MAIN1325).

v0.8.1:

  - PICMAKEBOXMATH — [post] `\makebox[0pt]{$L=16$}` in a picture (`<ltx:text align="center" width="0.0pt">` holding a
    Math) is a `foreignObject` 0 px wide at the `\put` point, so the formula starts there instead of being centred on
    it (2003.04321 Fig. 9: 30 such labels). Options: the engine records the content's natural width on the text (as
    `\@makebox` measures it) and `convert_foreign` shifts by (W − w)/2; or a 0-wide `foreignObject` with CSS
    `display:flex; justify-content:center` round an overflowing span (browser check needed). Repro
    `scratch_OVERPICLABELS/r4/r4.tex`. The same for a decorated label in `\makebox[0pt]`: `\makebox[0pt]{\fbox{Fbx}}`
    is a framed `foreignObject` 0 px wide that starts at its point, where pdflatex centres it (main: an unframed bare
    `<text>Fbx</text>` at the point; repro `graphics-post/picture_decorated_label_is_one_foreign_object.tex`).
    Also coloured text in the same 0-wide box (2003.04321 Figs. 21, 22: the label starts at its point, the rest white on
    white; ar5iv issue 28); 1
  - PICSIBLINGSPACE — [core] the space between two font runs of one `\put` (`\put(…){\textbf{(1)} Hashing}`) is dropped
    by the document (Document.pm:747-749 `openText` drops whitespace where the `ltx:g` takes no text), so the joined
    runs read "(1)Hashing" where pdflatex sets "(1) Hashing" (2201.05989 Fig. 3, five labels). A leading space
    (`\put(8,-3){ \small …}`) is TeX-visible too (it shifts the label). Fix shape: keep a space in a picture group as a
    font run (`<ltx:text> </ltx:text>`); golden churn. Perl-origin; 2
  - PICSIBLINGMIXED — [post] a `\put` label of a font run followed by a formula (`\put(…){\textbf{a} $x$}`: an
    `ltx:text` and an `ltx:Math` siblings in the `ltx:g`) draws the text and the formula's `foreignObject` both at the
    group's origin, over each other. Fix shape: a group with mixed siblings is one `foreignObject` holding them in
    order. Perl the same; 1
  - PICMAKEBOXSPREAD — [post] `\makebox[W][s]{Ess Tee}` in a picture (`align="justified"`) starts at the point,
    the words not spread across W as pdflatex sets them (`\hbox to W` with the interword glue stretched). Option:
    `textLength`=W with `lengthAdjust="spacing"` on the `svg:text` (stretches letter spacing too in Chrome; browser
    check needed). Synthetic; 1
  - PICSVGDPI — [post] the picture's `svg` box, a `foreignObject`'s size and an `svg:rect`'s pt `width` are sized at
    96 dpi (svg.rs `DPI`, `to_px`), its coordinates and group transforms at the engine's 100 (Dimension.pm:102
    `pxValue`; Perl's SVG.pm:73 `to_px` uses `Image::DPI` = 100 for both): a 200pt picture's `svg` is 265.67 px wide
    while a `\put(200,0)` sits at 276.74 (Perl's `Image::DPI`, Util/Image.pm:37). The inside-a-picture side of
    PGFSVGDPI; same on main; a one-constant fix with picture-wide churn (every svg width, every foreignObject). The
    engine side is not a constant: `px_value` reads `DPI` from the state (numeric_ops.rs:173, `\usepackage[dpi=N]
    {latexml}`), while svg.rs's `ENGINE_DPI` (the `\makebox[W]` anchor's scale) is hard-coded 100, so the anchors
    drift under a non-default DPI (suspected, not probed; Perl SVG.pm `to_px` assumes the same). Rust-only; 2
