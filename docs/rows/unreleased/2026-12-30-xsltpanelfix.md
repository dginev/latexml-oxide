## Rows

v0.8.2:

  - BOXROWSHARE — [figures] one share rule for every kind of panel in a box's row (text, formula, image, table), on one
    flex container per TeX row (with FIGROWCONTAINER; FIGURE_MODEL.md 5.4 / TABLES); the table rule of XSLTPANEL then
    only scrolls. Today an overfull row (0.485 + 0.52 of the box, one line in TeX; 1603.07142 Table 1's shape) stacks
    at 1280 px for two text, two formula and two image minipages and stands in a row only for tables; an image row in
    a `\makebox[0pt]` shows no image under `LaTeXML.css`. With it: a box narrower than 0.125 of its line that holds
    content is counted as a sliver (`panel_rows.rs:597`, :923); a stacked panel table with a stated width
    (`tabularx`, `tabular*`) is set at its natural width (350 px in Chrome, 410 px in Firefox for TeX's 221 px at a
    390 px window); below 40rem a row of tables that would fit is stacked; a row of table minipages in a `\parbox`
    inside `\fbox` is stacked where TeX sets a row; a `\parbox{\textwidth}` in a float keeps its 460 px on a phone; 2
  - PANELVALIGN — [figures] a panel's `[t]`/`[c]`/`[b]` is not in the row: a folded table says `vattach="middle"` for
    all three, an image panel nothing, and the sheets set every row alike (a table cell at the middle, every other
    panel at the top under `LaTeXML.css` and at the bottom under ar5iv.css) where TeX follows the letter; 1

## Notes

- XSLTPANEL (follow-up to OD #1568, FIGURE_MODEL.md §7 row 4): a row of a box whose panels are tables. The tables are
  real `<table>`s, each in a panel's `ltx_flex_cell` with `--ltx-panel-width`; `LaTeXML.css` gives such a cell the
  flex basis `min-content` (the table's own floor, not its minipage's width), TeX's share as its grow factor and at
  most the box's width: the tables stand in a row where each fits whole and share what is left of it, else they wrap
  and stand whole (1509.02847 Table I, 1811.04248 Tables I and II: from a basis of 1px each cell scrolled its last
  column away); only a table wider than the whole box scrolls. From a basis of 0 the cells shared the line of a row
  break and were 0 px wide. Below 40rem each cell has a line of its own. Guards
  `perfect_kernel_batchspantable::a_box_row_of_tables_stands_in_cells`,
  `a_panel_minipage_holding_tables_keeps_its_flex_row`, `browser_render_box_tables::rows_of_tables_in_a_box_are_seen`,
  `tables_too_wide_for_their_row_stand_whole`, `a_table_wider_than_its_box_scrolls_in_its_cell`;
  repros `alignment/panel_box_row_of_tables_stands_in_cells.tex`, `panel_box_rows_of_tables_are_seen.tex`,
  `panel_box_table_rows_engine_break.tex`, `panel_box_tables_too_wide_stand_whole.tex`,
  `panel_box_table_wider_than_its_box_scrolls.tex`, `panel_minipage_holding_tables_keeps_flex_row.tex`. ar5iv-css
  carries the same rule from 0.9.15, in its own layer, where it also keeps a panel table at its own width (that
  sheet gives a minipage in a cell `width:100%`). Under 0.9.14 the new cells are drawn worse than the old tables
  (stretched, and cut off on a phone), so `tools/ar5iv-css.pin` moves to 0.9.15 with this change.
- The float model's own share rule (`LaTeXML.css`, "a row whose fill is not stated", basis 0) keeps its rows apart: its
  cells have the panel gap as padding, so a row break never shares their line.
- A float of tables whose own panels are tables (no box) keeps today's cells, which wrap when the tables with their
  margins fill the line (batch TABLES).
