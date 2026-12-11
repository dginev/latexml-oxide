## Rows

Found by LEQNOCELL's probes (`~/data/pk_wt/scratch_LEQNOCELL/m/`), on MAIN1317 as on the branch.

LONG_TAIL:

  - PARBOXDISPLAYNUM — [binding] a display inside a `\parbox` on an `{align}` row drops the number of the next row:
    `\documentclass{amsart}` + `\begin{align} a &= \parbox{3cm}{\begin{equation*} x \end{equation*}} \\ e &= 2
    \end{align}`: pdflatex numbers "e=2" (1), ours numbers neither row (pdflatex also leaves the parbox row unnumbered,
    as ours); 1

## Closes

  - PAGEOVERFLOW, its issue 227 shape (M3): an untagged row of a leqno equation table keeps an empty tag cell, so it no
    longer falls one column left (1403.1525 S3.EGx2 `doc_overflow_px` 29 → 0, ar5iv issue 227; 2308.11188 73 → 0;
    OXIDIZED_DESIGN_DIVERGENCES #1297; guard `perfect_kernel_batchleqnocell::leqno_untagged_rows_keep_the_tag_column`).
    The other PAGEOVERFLOW issues stay open. EQNSPANRESID: its leqno half's minimal (`align` with `leqno` in a
    minipage) shifts only an untagged row, fixed here in the span form too; a row under a `rowspan` greater than 1
    (`equation` holding `aligned` in a minipage) still shifts in the span form, and the `\intertext` half is unchanged.
