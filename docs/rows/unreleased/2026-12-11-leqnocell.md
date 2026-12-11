## Rows

Found by LEQNOCELL's probes and its reviews, on MAIN1317/MAIN1323 as on the branch.

v0.8.2:

  - SUBEQGROUPTAG — [binding] a `{subequations}` holding an unnumbered `{equation*}` gets a group tag pdflatex does
    not print (faux content; an all-`\notag` `{align}` inside gets none, as in pdflatex): `\documentclass{amsart}` +
    `\begin{subequations}\begin{equation*} x = 1 \end{equation*}\end{subequations}` prints "(1)" (also with
    `{equation*}` then `{align*}` inside, either order, and under `reqno`); pdflatex prints none. The tag's
    `rowspan` counts the equations but not a nested group's id row, so it stops one row short (repro
    `alignment/leqno_group_rowspan_rows_gain_no_tag_cell`, review probe q07); the fix updates guard table S0.E12 of
    `perfect_kernel_batchleqnocell`; 1

LONG_TAIL:

  - PARBOXDISPLAYNUM — [binding] a display inside a `\parbox` on an `{align}` row drops the number of the next row:
    `\documentclass{amsart}` + `\begin{align} a &= \parbox{3cm}{\begin{equation*} x \end{equation*}} \\ e &= 2
    \end{align}`: pdflatex numbers "e=2" (1), ours numbers neither row (pdflatex also leaves the parbox row unnumbered,
    as ours); 1
  - LEFTEQNTAG — [post] an `{eqnarray}` whose first row is `\lefteqn{…} \nonumber` becomes one tagged equation whose
    tag cell spans all three rows (`rowspan=3`, centred on them), where TeX sets (1) on row 2's baseline only:
    `\documentclass[leqno]{article}` + `\usepackage{amsmath}` + `\begin{eqnarray} \lefteqn{a+b+c+d} \nonumber \\
    &=& e \\ &=& f \nonumber \end{eqnarray}` (review probe q03); 1
  - EQNDUMMYCOLSPAN — [post] in a table that shows no tag, the dummy id row of a nested `ltx:equationgroup`
    (`inalignment`, `colspan` = ncolumns+3) is one column wider than its rows (ncolumns+2):
    `\begin{subequations}\begin{align*} a &= 1 \\ e &= 2 \end{align*}\end{subequations}` under amsart (guard table
    S0.E10, review probe q04); 1

## Notes

  - PAGEOVERFLOW: drop 227 (1403.1525) from the row's issue list (an untagged row of a leqno equation table keeps an
    empty tag cell: `doc_overflow_px` 29 → 0, OXIDIZED_DESIGN_DIVERGENCES #1297, guard
    `perfect_kernel_batchleqnocell::leqno_untagged_rows_keep_the_tag_column`); 2308.11188 also fixed (73 → 0). The
    row's other issues stay open.
  - EQNSPANRESID: reword to the two shapes still open — in the span form a row under a tag's `rowspan` > 1 falls one
    column left (`\begin{minipage}{8cm}\begin{equation}\begin{aligned} a&=1\\&=2\end{aligned}\end{equation}
    \end{minipage}` under amsart: row 2), and an `\intertext` splits the column grid; the leqno minimal it names
    (`align` with `leqno` in a minipage) is fixed by #1297, which gives an untagged row its tag cell in the span form
    too.
  - `ltx:constraint` rows (`aligned-constraints`, colspan ncolumns+2, +1 only for a tagged equation) would span one
    column short in a leqno table that shows a tag; neither Perl nor ours produces `ltx:constraint` from TeX input
    (only the schema and this XSLT name it), so it is left as Perl has it.
