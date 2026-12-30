## Notes

- XSLTPANEL (follow-up to OD #1568, FIGURE_MODEL.md §7 row 4): a row of a box whose panels are tables. The tables are
  real `<table>`s, each in a panel's `ltx_flex_cell` with `--ltx-panel-width`; `LaTeXML.css` gives such a cell its share
  of the row and a line of its own below 40rem. Guards `perfect_kernel_batchspantable::a_box_row_of_tables_stands_in_cells`,
  `a_panel_minipage_holding_tables_keeps_its_flex_row`; repros `alignment/panel_box_row_of_tables_stands_in_cells.tex`,
  `alignment/panel_minipage_holding_tables_keeps_flex_row.tex`. The same `LaTeXML.css` rule is owed to ar5iv-css: without
  it the cells stand one above the other there, as the tables did.
- Not covered: a row of image minipages in a box in running text (no flex row, the boxes are inline blocks) wraps when
  its shares sum to more than 1 (0.485 + 0.52), where TeX sets one overfull line; a float of tables whose own panels are
  tables (no box) keeps today's cells, which wrap when the tables with their margins fill the line.
