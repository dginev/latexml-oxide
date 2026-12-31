## Rows

v0.8.2:

  - ROWNUMRUNSON — [tables] colortbl's count `\rownum` runs on from one table to the next under one `\rowcolors`, and
    past hidden rows (a `\cmidrule`, tabularx's trial settings, a deluxetable's head, a `\substack`), one more per table (colortbl.sty:234,
    :261); ours, as Perl's, counts each table from 1, so a second table's stripes can be swapped:
    `\rowcolors{1}{red}{blue}` before two 2-row tables starts the second blue in TeX, red here. xcolor's `table` the
    same, 0.8.0 too; 1
  - STRIPEOVERCOL — [tables] `\rowcolors` over `\columncolor`: the cell shows the column's colour where TeX shows the
    stripe (Perl the same), also in the colortbl manual's own example (its row 13, a `\multicolumn` with a
    `\columncolor`); a `\rowcolor` over `\columncolor` is right; 1
  - MATRIXSTRIPE — [tables] amsmath's `pmatrix`, its siblings and `cases` are `\array`s in TeX, so a `\rowcolors` in
    force stripes them; ours leaves them plain (0.8.0 too); an `array` is striped; 1
  - ROWCOLORSRULES — [tables] `\rowcolors*[\hline]{3}{…}{…}` rules only the striped rows (colortbl.sty:252-257), ours
    every row; and the rule before the first row is missing in `longtable`, `tabularx`, `tabular*` and `array`
    (`\@tabular@before` runs for `tabular` alone); 1
  - PAGECOLORTEX — [math] the `tex=` of an `array` writes `\cellcolor{red}`, and a template's `\columncolor{red}`, as
    `\pagecolor{red}` in the cell (0.8.0 too); 1

## Notes

- COLORTBLROWS: with colortbl alone, `\rowcolor{red!50}` and now `\rowcolors{1}{red!50}{}` paint xcolor's mix without an
  Error, where LaTeX says "Undefined color `red!50'": `lookup_color_obj` (`color_sty.rs`) reads the `!` for every package.
- XCOLORTABLE: `\rowcolors` now ends with `\ignorespaces` (colortbl.sty:260); what remains is that the command exists
  without the option `table`.

## Closes

- ROWCOLORLEAK, MATHROWLEAK, ROWCOLORSARRAY: OD #1642; rows `alignment-bindings/colortbl_rowcolor_and_a_table_in_a_cell`,
  `alignment-bindings/colortbl_rowcolor_ends_with_its_row`, `alignment-bindings/colortbl_row_colours_in_an_array`.
- ROWOVERCOL: a `\rowcolor` over a `\columncolor` shows the row's colour (cured before this batch; `e1` of
  `alignment-bindings/colortbl_rowcolor_ends_with_its_row`); its `\rowcolors` form is STRIPEOVERCOL.
