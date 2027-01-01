## Rows

v0.8.2:

  - CURRENTGROUPTYPE — [kernel] (replaces the line of `2026-12-31-bindgaps5.md`) the types of `\currentgrouptype` other than an
    alignment's 6 are still 0: `{…}` 1, an `\hbox` 2, `\vbox` 4, `\vtop` 5, `\noalign` 7, `\sqrt` 9, `\begingroup` and
    environments 14, `$…$` 15, `\left` 16; a plain cell says 6 for TeX's 1. Answering 1 and 14 also switches on latex.ltx:15951-15956
    `\aftergroup\propagate@doendpe`, whose `\everypar` takes `\lastbox`: a decision per constructor without a TeX group comes
    first. 10 census papers read 16, none needs another. Repro `kernel-alignment/grouptype_of_other_groups_red`; 2
  - SPHINXLISTCAPTION — [binding] the captions of sphinx's code listings are lost, in 0.8.0 too:
    `\sphinxSetupCaptionForVerbatim{\sphinxcode{\sphinxupquote{diet.mod}}}` (2208.14314, `copt-userguide_en.tex:7575`, eleven of
    them). Cause not studied; 2

## Notes

- `\currentgrouptype` reads the innermost group frame: an alignment's own frame (`tex_tables.rs` `ALIGN_GROUP`) and its rows' and
  cells' (`alignmentStartColumn`) answer 6. The rows' and the alignment's are needed because a cell's first token is expanded
  before its frame opens (tex.web §785).
- A better recovery for an `\aftergroup` loop that never ends is a dead end: pdflatex gives up after 100 errors too.
- LaTeX's tables set `\@arstrutbox` in their own group (`tex_tables.rs` `set_arstrutbox`, the size of the row glue's strut); an
  amsmath `{matrix}` or `{cases}`, an `\@array` in TeX, leaves it empty: `$\begin{matrix}a\typeout{\the\ht\@arstrutbox}\end{matrix}$`
  says 0.0pt for 8.39996pt. No paper reads it there.
