## Rows

v0.8.1:

  - SPANMATHLOCAL — a local assignment after `\span\omit` in a math `array` cell is lost at the next `\span` (tex.web
    §791 keeps it): `\psspan 4` overruns the row, 60 errors in 2503.06763; 2
  - SPANREVERT — a math-array cell's `tex=` after `\sp@n`/`\psspan` shows `\lx@intercol` and an unbalanced `\hbox{`
    (its `}` comes after `\end{array}`), 2503.06763; 1
  - PSMATRIXFIGLOSS — 2503.06763 Figure 13's psmatrix (`\nput`, `\ovalnode*`; source lines 1879-1946) converts to its
    caption only, with no Warning (content loss; base the same; not root-caused); 2

v0.8.2:

  - MSCOUNTLATEX — plain's `\mscount` is defined in LaTeX mode (KPE #1413), so a raw pst-node.tex (pst-circ) `\psspan`
    loops to Fatal:TooManyErrors; pdflatex 0 `!`; 2

## Notes

- PSSPANLOOP: `\psspan` in a math array cell leaves an `XMApp` of the cell's letter and an empty or space `XMText`
  (the `\sp@n` text after the span), base the same for a raw `\sp@n`.
- Repros (RED, no guard): `local_assignment_survives_span_in_math_cell_red` (SPANMATHLOCAL);
  `psspan_raw_pst_node_tex_loops_red`, `mscount_undefined_in_latex_red` (MSCOUNTLATEX).
- PSSPAN209: `\documentclass{article}\newcount\mscount\usepackage{pst-node}`, then `a \psspan 2 & b & c\\` in a 4-column
  tabular: pdflatex loops to a Fatal, ours spans (OD #1256).

## Closes

- PSSPANLOOP: pst-node's `\psspan` counts on `\@multicnt` (OD #1256): 2503.06763 501 errors + Fatal → 60 errors (all
  SPANMATHLOCAL), no Fatal. Guard rows `package-bindings/{psspan_counts_on_multicnt_pst_all_array,
  psspan_spans_pst_node_cells}`.
