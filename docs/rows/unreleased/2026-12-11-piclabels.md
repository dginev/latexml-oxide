## Rows

Closed by PICLABELS (ar5iv issues 28, 57, 293; OD #1299, KPE #1447, #1442): PICCOLORLINE — picture lines, curves,
circles, ovals and frames were black whatever the colour; PICTEXTMODEL — a label's nested font run was an `svg:text`
inside an `svg:text` (MAIN1323) or a `foreignObject` (OVERPICSVG), and sibling runs of one `\put` were drawn over each
other: now one `svg:text` of `tspan`s (which also takes the font-run labels out of PICFODEPTH's raised
`foreignObject`s); PICMAKEBOXCENTER (text) — `\makebox[W][c|r]{text}` anchored at W/2 or W; SVGOPACITYDOT — pgfmath's
`0.` in a pgf group's opacity. Witnesses 2003.04321 (3 white scale bars, 1 group's opacities), 2201.05989 Fig. 3 (5
labels), 2211.09760 Fig. 1 (2 groups), 2405.00666 (12 red frames); 2412.15262, 2510.17772, 2401.13599, 2409.06474
byte-identical.

Residuals found by PICLABELS's probes; each is the same on main (MAIN1325).

v0.8.1:

  - PICMAKEBOXMATH — [post] `\makebox[0pt]{$L=16$}` in a picture (`<ltx:text align="center" width="0.0pt">` holding a
    Math) is a `foreignObject` 0 px wide at the `\put` point, so the formula starts there instead of being centred on
    it (2003.04321 Fig. 9: 30 such labels). Options: the engine records the content's natural width on the text (as
    `\@makebox` measures it) and `convert_foreign` shifts by (W − w)/2; or a 0-wide `foreignObject` with CSS
    `display:flex; justify-content:center` round an overflowing span (browser check needed). Repro
    `scratch_OVERPICLABELS/r4/r4.tex`; 1
  - PICSIBLINGSPACE — [core] the space between two font runs of one `\put` (`\put(…){\textbf{(1)} Hashing}`) is dropped
    by the document (Document.pm:747-749 `openText` drops whitespace where the `ltx:g` takes no text), so the joined
    runs read "(1)Hashing" where pdflatex sets "(1) Hashing" (2201.05989 Fig. 3, five labels). A leading space
    (`\put(8,-3){ \small …}`) is TeX-visible too (it shifts the label). Fix shape: keep a space in a picture group as a
    font run (`<ltx:text> </ltx:text>`); golden churn. Perl-origin; 2
  - PICSIBLINGMIXED — [post] a `\put` label of a font run followed by a formula (`\put(…){\textbf{a} $x$}`: an
    `ltx:text` and an `ltx:Math` siblings in the `ltx:g`) draws the text and the formula's `foreignObject` both at the
    group's origin, over each other. Fix shape: a group with mixed siblings is one `foreignObject` holding them in
    order. Perl the same; 1
  - PICRUNFAMILY — [post] a font run's family (`\texttt`, `\textsf`) is not said on its `svg:tspan`/`svg:text`
    (Perl SVG.pm:244-245 drops it too), so `\put(…){\texttt{c}}` is drawn in the picture's serif; `monospace`/
    `sans-serif` would say it. Synthetic; 1
