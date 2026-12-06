## Rows

v0.8.1:

  - SNJNLRAGGED — sn-jnl.cls:424-425 (2412.01641's copy; every copy read) redefines `\raggedleft`/`\raggedright`
    without latex.ltx's `\let\\\@centercr`, so a `>{\raggedleft}p{…}` last column's `\\` ends its row (pdflatex 0
    `!`); ours used the kernel's: two rows merged per table, 76 Errors in 2408.07095; 3

## Notes

- SNJNLRAGGEDCENTER: sn-jnl keeps latex.ltx's `\centering`, so a `>{\centering}p{…}` last column errs in pdflatex
  and ours; CONTROL repro `class-bindings/snjnl_centering_last_cell_ends_no_row`.

## Closes

- SNJNLRAGGED: the binding defines `\raggedleft`/`\raggedright` as the class does (`sn_jnl_cls.rs`), 2408.07095 76 → 0
  Errors (39 → 51 rows); guard `perfect_kernel_batchsnjnlragged::snjnl_ragged_cell_keeps_row_end`.
- REGTAIL: drop 2408.07095 from the `\omit`/`\noalign` item; its article probe erring in both is latex.ltx's own
  `\raggedleft` (`\let\\\@centercr`, :15419-15420; CONTROL repro
  `class-bindings/article_raggedleft_last_cell_ends_no_row`).
