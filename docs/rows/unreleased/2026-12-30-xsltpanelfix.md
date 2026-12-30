## Rows

v0.8.2:

  - BOXROWSHARE — [figures] one share rule for every kind of panel in a box's row (text, formula, image, table), on one
    flex container per TeX row (with FIGROWCONTAINER; FIGURE_MODEL.md 5.4 / TABLES); the table rule of XSLTPANEL then
    only scrolls. Today an overfull row (0.485 + 0.52 of the box, one line in TeX; 1603.07142 Table 1's shape) stacks
    at 1280 px for two text, two formula and two image minipages and stands in a row only for tables; an image row in
    a `\makebox[0pt]` shows no image under `LaTeXML.css`; 2
  - PANELVALIGN — [figures] a panel's `[t]`/`[c]`/`[b]` is not in the row: a folded table says `vattach="middle"` for
    all three, an image panel nothing, and the sheets set every row alike (`LaTeXML.css` at the top, ar5iv.css at the
    bottom) where TeX centres `[c]` (1603.07142 Table 1: the shorter table hangs at the bottom under ar5iv.css); 1

## Notes

- XSLTPANEL (follow-up to OD #1568, FIGURE_MODEL.md §7 row 4): a row of a box whose panels are tables. The tables are
  real `<table>`s, each in a panel's `ltx_flex_cell` with `--ltx-panel-width`; `LaTeXML.css` gives such a cell its share
  of the row from a flex basis of 1px (from 0 the cells shared the line of a row break and were 0 px wide) and a line
  of its own below 40rem. Guards `perfect_kernel_batchspantable::a_box_row_of_tables_stands_in_cells`,
  `a_panel_minipage_holding_tables_keeps_its_flex_row`, `browser_render_box_tables::rows_of_tables_in_a_box_are_seen`;
  repros `alignment/panel_box_row_of_tables_stands_in_cells.tex`, `panel_box_rows_of_tables_are_seen.tex`,
  `panel_box_table_rows_engine_break.tex`, `panel_minipage_holding_tables_keeps_flex_row.tex`. ar5iv-css needs the
  same rule: without it the cells stand one above the other there, as the tables did.
- The float model's own share rule (`LaTeXML.css`, "a row whose fill is not stated", basis 0) keeps its rows apart: its
  cells have the panel gap as padding, so a row break never shares their line.
- A float of tables whose own panels are tables (no box) keeps today's cells, which wrap when the tables with their
  margins fill the line (batch TABLES).
