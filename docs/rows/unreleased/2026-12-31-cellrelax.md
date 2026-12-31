## Rows

v0.8.1:

  - CELLGROUPREST — [alignment] 13 papers still end a cell group badly after CELLRELAX and TABLENOTECR, each unchanged
    by both (same XML before and after): 1204.0028 (6 Errors), 1404.6546 (Fatal; 50 Errors on 0.8.0), 2104.14025 (67;
    a siunitx `S` table whose frame is `\lx@hidden@cr`), 2302.00761 (Fatal; 4 Errors on 0.8.0), 2601.00820 (Fatal; `S`
    table), 2603.14649 (19), astro-ph0403463 (Fatal), 0902.3958 (375), 1102.2782 (Fatal), 2402.09595 (Fatal, 1001),
    2211.11139 (13), 2304.01357 (21), 2305.17753 (18). All but the two marked are 0 Errors on 0.8.0 (astro-ph0403463: 1),
    and ten have fewer words than there (2402.09595: 15,351 for 176,008). Second mechanisms, not root-caused;
    `PLAN_CELLGROUP3` §4 (its 2102.05079 and 2601.13302 are clean on main); 3

v0.8.2:

  - AASNOTEINTABLE — [diagnostics] under aastex701 a `\tablenotetext` typed inside a `tabular` or among a
    deluxetable's data errs in pdflatex with or without `\\` ("Missing \endgroup inserted", 101 `!`: aastex701.cls:11967
    sets it as a `\vskip…\vrule` block); ours keeps the note silently, before and after TABLENOTECR. Minimal:
    `\documentclass{aastex701}` … `\begin{tabular}{cc} a & b \\ \tablenotetext{a}{x} c & d \\ \end{tabular}`. Open
    question: silent (content kept) or an Error where pdflatex errs; 1
  - CELLGROUPKEY — [alignment] `group_cell` (`alignment/template.rs`) is applied to every `Template::add_column` caller
    once array.sty is loaded (`\d@llarbegin` defined), not to templates that are array.sty's: columns built by
    cases.sty, IEEEtrantools, numprint, tabu and nicematrix get the group and its `\relax` whenever array.sty happens
    to be loaded, and blkarray's own `!{}` (`blkarray_sty.rs`) has no `\relax`. No paper seen; 1
  - ATEXPRMACROARGS — [alignment] `@{\two}` or `!{\two}` with a two-argument `\two` that boxes its arguments, under
    array.sty: pdflatex errs (101 `!`: the macro takes `\relax` and `\d@llarend`), ours is 0 Errors after CELLRELAX (1
    before). Minimal: `\newcommand\two[2]{\mbox{#1}\mbox{#2}}` … `\begin{tabular}{l@{\two}c!{\two}r} a & b & c\\
    \end{tabular}`. With a `\two` that does not box (`[#1|#2]`) the table is valid and ours now matches the PDF; 1
  - WCOLUMNENDMACRO — [alignment] a boxing two-argument macro at the end of a `w{c}{1cm}` cell reads `\textonly@unskip
    \d@llarend` in TeX (array.sty:463-474: the `\relax` follows the box's end) and errs there (pdflatex 2 `!`); ours
    hands it `\relax`: 0 Errors after CELLRELAX, 1 before. Minimal: `\newcommand\two[2]{\mbox{#1}\mbox{#2}}` …
    `\begin{tabular}{w{c}{1cm}c} a\two & b \\ \end{tabular}`. With a `\two` that does not box the table is valid; 1
  - DIAGBOXLASTCELL — [alignment] `x & y & \diagbox \\ \hline` (array + diagbox, the macro in a row's LAST cell
    with no arguments): pdflatex 0 errors (the macro takes `\\` and `\hline` as its arguments, set in its inner
    tabular); ours 1 Error "\noalign cannot be used here" (`tex_tables.rs`), on 0.8.0, before and after CELLRELAX. No
    paper seen; 1
  - RELAXDIGESTCOST — [performance] a `\relax` digested in a cell costs about 2,950 instructions (measured through
    CELLRELAX's per-cell token); a no-op token should cost a fraction of that. Find where the cell list pays for it
    before another per-cell token (`pcol_prefix_argument_takes_relax`) doubles the cost; 1

## Notes

- CELLRELAX and TABLENOTECR are regressions of pull request 1542 (the cell group, KNOWN_PERL_ERRORS 1605); Perl has no
  cell group and no such Errors.
- `tablenotetext_cr_in_a_multicolumn` was 0 Errors before with the note's break lost (on 0.8.0 too); it now has the break.
- `array_cell_end_relax_ifnextchar_macro_under_a_prefix` was red on 0.8.0 too (5 Errors).
- `kernel-alignment/pcol_prefix_argument_takes_relax` (the `\relax` after a p column's `>{…}`, array.sty:108) stays RED:
  another token of the same template, not in this batch.
- Measured: one more `\relax` per array.sty cell is +0.10 % (2505.08199) and +0.12 % (2001.07709) instructions:u; on
  documents that are only tables (30,000 cells, synthetic) +0.70 % and +1.72 %, above the 0.5 % limit: row
  RELAXDIGESTCOST.

## Closes

- CELLRELAX — with the array package a cell's template ends `… <{…} \relax \endgroup` (`group_cell`,
  `latexml_core/src/alignment/template.rs`; array.sty:97-103, :106-112) and an `@{…}` or `!{…}` ends with `\relax`
  (`array_sty.rs`; array.sty:422), so a macro that reads its missing arguments from the template (`\diagbox &`,
  `\backslashbox &`, `@{\extracolsep}`) takes what it takes in TeX and the cell's group ends. The kernel's tabular is
  unchanged. Witnesses 2206.09548, 2303.09381, 1711.06680, 2609.12935, 2312.07662; 1907.08103 is cured with them.
  Guards: the rows of `kernel-alignment/array_cell_end_relax_*` (ten red before, five controls) and
  `array_at_expression_relax_extracolsep_without_argument`, `array_at_and_bang_expression_relax_extracolsep`.
- TABLENOTECR — `\lx@deluxe@tablenotetext` (`deluxetable_sty.rs`) lets `\\` be `\@normalcr` in its own frame, as the
  classes set the note under `\@parboxrestore` (latex.ltx:16288; emulateapj.cls:1319, :1424-1427): `\\`, `\\*`,
  `\\[2pt]` and AASTeX 5's `\nl` in a note typed inside a table break the note's line, and the `\\` after the note ends
  the row. Witnesses astro-ph0010174, 0708.0835. Guards: the rows of `kernel-alignment/tablenotetext_cr_*` (nine red
  before) and the controls `tablenotetext_cr_emulateapj_deluxetable_CONTROL`,
  `tablenotetext_newline_emulateapj_deluxetable_CONTROL`, `footnote_cr_in_a_tabular_cell_CONTROL`.
