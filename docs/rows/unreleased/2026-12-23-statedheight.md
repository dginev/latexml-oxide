## Rows

v0.8.2:

  - ADDVSPACE — [boxes] `\addvspace` is a no-op (sect12.rs:450), so a measured box lacks it: a tcolorbox after text in a minipage
    misses its before-skip (TeX 40.76pt, ours 31.16; 2402.03310 `S3.SS3.p2.pic1` 148.9pt, ours 134.7). Needs latex.ltx:9321's rule
    (the larger of `\lastskip` and its own), the end of the paragraph and an `\if@minipage` that a paragraph turns off; prints nothing; 2
  - SHORTSTACKPITCH — [picture] a `\shortstack` in a TikZ node has TeX's size but the page's line pitch, so its lines overprint the
    object above it (2511.21509 Fig. 1: gear icons over "Test", "Model"); belongs to TIKZNODETEXT part 2; 1
  - VBOXPACK — [boxes] vertical boxes packed otherwise than TeX's: `\vcenter` is let to `\vbox` (`\vcenter to20pt` 20+0pt, TeX
    12.5+7.5; `\vcenter{\xymatrix…}` 6.94+41.77, TeX 26.86+21.86), `\hrule` between boxes gets interline glue (28.31pt, TeX 11.65),
    `\smash` around a matrix keeps its size, `\nointerlineskip` acts twice after `\lastbox` (8.61pt, TeX 16.31), `{subfigure}`'s
    `[height]` is not read, `\subcaption` in `subfigure[t]` is 22pt too deep; 1
  - NODEMEASURE — [picture] text measured otherwise than TeX's: `\fontfamily{ptm}` too wide (111.6pt, TeX 95.4: a false line in
    2609.33213 Fig. 1), `\\[3pt]` in a `text width=` node not counted (15.67, TeX 17.17), `neurips_2025` keeps article's strut
    (2411.09238: +19pt per table); browser text wraps where TeX's does not, so a card's contents run over it (2609.33213 Fig. 1:
    "R_θ = Kr_θ" under the "∇_θ" label); two `\parbox`es side by side in one node print on top of each other; 1
  - STATEDHEIGHTNEST — [picture] a box with a stated height inside a `text width=` node, a table or `\fbox` in a node, or a
    tcolorbox is measured at that height but not drawn at it: `\node[text width=4cm]{\begin{minipage}[c][2cm][c]…` shows its
    text at the top; one of 125 papers with a tcolorbox and a stated height; 1

LONG_TAIL:

  - PARBOXHEIGHTREST — [boxes] what follows the length of a `\parbox`'s `[height]` is dropped (`[3cmx]` prints an x in TeX), and
    `[t][][b]` ignores its inner position (4.31+25.94pt, TeX 0+30.25; 2410.04179 writes the form); 0

## Notes

  - An empty `\begin{tabular}{l}\end{tabular}` measures 8.5+3.5pt (TeX 2.5+0): the row begun and never filled has a strut.
