## Closes

  - TABLEFTAT — a table that starts with `@{}` has no column space on its left

## Rows

v0.8.2:

  - HSSBOX gains: an `\hfil` measures 3.33pt, so `{@{x}c}` is 19.6pt wide (TeX 16.3) and `{c@{.}c}` 28.7pt (TeX 25.3)
  - TABULARYFIT — [alignment] a `tabulary` whose cells fit is as wide as the width it states, TeX as its content (tabulary.sty
    `\TY@checkmin`): `{300pt}{LL}` with `a&b` 300pt, TeX 35; 1
  - ATGAP — [alignment] a stated space between two columns shows as one cell's padding below 9pt and as both cells' from there on: `r@{\hskip8mm}c`
    has 16px, the PDF 30 (2504.05952; Perl 8px); 1
  - AMSMATCOLSEP — [math] amsmath's `matrix`, `pmatrix` and `cases` measure 10pt too narrow: a `pmatrix` 25pt, TeX 35; 1
  - EXTRACOLSEP — [alignment] `\extracolsep{4pt}` adds nothing to the columns after it: `{l@{\extracolsep{4pt}}lll}` 57pt, TeX 69; 1

LONG_TAIL:

  - DOUBLERULESEP — [alignment] `||` counts its two rules and no `\doublerulesep`: `{l||l}` 34.6pt, TeX 36.6; 1
  - WCOLWIDTH — [alignment] array.sty's `w{c}{20pt}` and `W` columns measure their content; `{w{c}{20pt}l}` 35pt, TeX 50; 1
  - SCOLWIDTH — [alignment] a siunitx `S` column measures its number, not its `table-format`; `{@{}S@{}}` was 2.7pt too wide and is 3.3pt
    too narrow; 1
  - TEMPLATEHSKIP — [math] a glue of the template stands in each cell of an array's `tex` for `{>{\hspace{3pt}}l}` and
    `{l<{\hskip3pt}}` (`trim_column_template` matches `\hspace` after a cell only); Perl the first alike; 1
  - ATSMALLSPACE — [alignment] a space under 2pt is not shown: the texts of `{c@{\,}c}` touch, and in `{c|@{\hspace{1pt}}c}` the text
    stands on the rule, where the PDF has 1pt (2001.10150); before TABLEFTAT a centred cell had the page's padding there; 1
  - RULESPACEMIX — [alignment] the space after a rule is the next column's, so where only some rows have it (a `\multicolumn` over its
    column) it can count beside a wider cell: `{l|@{\hskip 9pt}l@{\hskip 9pt}l}` under a `\multicolumn{2}` 61pt, TeX 52. A header beside a
    `\multicolumn{1}{c}` stands up to that space left of its column, 8px for `{l@{\quad}|@{\quad}cc}`; no paper seen among 3,000; 1
  - RULEWRAP — [alignment] a cell after a rule's own space of an em or more has no padding: its later lines stand on the rule when it wraps
    (2402.16276 at 390px); 1
  - CELLFILLEND — [alignment] `a\quad\hfill&` measures 47.9pt, TeX 44.6; 1
  - RULETEXT — [alignment] a text after a rule hides the rule: `{l|@{:}c}` has no border and the `:` in its first cell, Perl's scan alike; 1
  - EMPTYTEXT — [alignment] some empty boxes at a cell's end now print as a bare `<text/>` (2112.12027: 30, 2605.11363: 12); nothing shows on
    the page; no small input found; 1
  - TABUMATHTO — [alignment] a `tabu` in math does not take its width: `$\begin{tabu} to 200pt {lXX}…$` measures 725pt, TeX 200; no
    paper seen; 1

## Notes

  - With LaTeXML.css an inline table in an indented paragraph hands its 32px `text-indent` to every cell (before TABLEFTAT too).
  - A cell's `\quad` after an `@{…}` is shown (`Alignment::be_absorbed_mut`, `author_space`), where Perl shows a cell's own space from 1.5em on.
  - A column is as wide as its widest cell, spaces included, no longer the sum of the widest space on each side and the widest content.
  - A table without a row has no height (tex.web §774; `\begin{tabular}[b]{c}\end{tabular}` was 12pt high); `\xymatrix{}` is as wide as in TeX, 0pt.
  - GA6: one of its five copies is gone (`template_has_fill`); `kernel-alignment/halign_hfil_template_pads_its_left_red` is GREEN.
