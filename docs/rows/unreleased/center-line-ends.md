## Rows

- v0.8.1:
  - ISSUE1134-DECLFLUSH — (issue 1134; DG 2026-12-04 "narrow + row") group the lines of a `\raggedright`/`\raggedleft`
    declaration in the XML as the environments' lines are, so several boxes on one declared line in a minipage,
    `\parbox` or `p{}` cell stay one line (LaTeXML.css stacks them; TeX one line); RED probes in
    `scratch_revISSUE1134css/`; 2
  - ISSUE1134-AR5IVCSS — (issue 1134; witness 1212.2548, ar5iv-css#80) in ar5iv.css's layers: an aligned line of SVG
    `<object>` images stays one centred line (`.ltx_p:is(.ltx_align_center,.ltx_align_left,.ltx_align_right)>.ltx_graphics
    {display:inline-block}`), a lone flush box sits at its margin; ships with the next ar5iv-css release and pin; 1
  - ISSUE1134-PICBODY — a `{picture}` directly in a picture's body runs `\everypar` twice (pdflatex once); decide the
    enclosing mode before `begin_mode` (dialect.rs:1719-1735); 1
  - ISSUE1134-VSPACE — `\end{picture}` then `\vspace` with no blank line loses the next paragraph's skip; images split by
    `\vspace` inside a `{center}` stay two stacked boxes where TeX keeps one line; 1
  - ISSUE1134-VBOX — `\includegraphics{a}\par\hbox{code}\includegraphics{b}` gives one `<p>` holding `code` and B; TeX
    sets two lines (needs a paragraph-start mark, tex.web `new_graf`); 1

## Notes

- ISSUE1134-STRIP: a cuted `{strip}` stacks its elements and takes the outer alignment (cuted: flush left), as on base.
- ISSUE1134-ANIMATE: `{animateinline}` is an `ltx:block` on its own line; TeX sets it in the line, as on base.
- ISSUE1134-HFILL: `\hfill` between two boxes of a line is a space; TeX pushes them to the margins.
- ISSUE1134-NEWLINE: `\newline` in a `{center}` stays in the line's `ltx:p` (cosmetic).
- ISSUE1134-FLOATMP: a `{center}` in a minipage in a float stays the float's.
- ISSUE1134-PICFLUSH: a lone `{picture}` set flush right stays at the left (its class is on an inner `svg`).
- ISSUE1134-DECLINDENT: `{\centering text\par}` puts the class on the paragraph container, so the line keeps its indent.
