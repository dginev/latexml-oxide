## Rows

v0.8.2:

  - AUTHORCELLTWO — [frontmatter] a paper's macro that prints two `\multicolumn` cells (`\two{Univ A}{City}`) gives the first
    affiliation twice, with an `\omit` Error; 0.8.0 has the words right, the Error too. Cure: an item cut inside a macro's
    body needs the macro expanded first (`emitter/cells.rs`). Repro `author_macro_of_two_multicolumn_cells`; no paper seen; 2
  - AUTHORMAILMATH — [frontmatter] a formula after an address (`ann@a.org $\alpha$`) becomes a note of the author, with a
    Warning, with or without a cell; in 0.8.0 too. Repro `author_mail_beside_a_formula`; 2
  - AUTHORTABLEINCELL — [frontmatter] a tabular of the author's own inside a `\multicolumn` cell stands in the name, with an
    `\omit` Error; in 0.8.0 too. Repro `author_own_tabular_in_a_multicolumn_cell`; no paper seen; 2
  - AUTHORENTRYFONTS — [frontmatter] an affiliation in two font groups (`{\bf Univ A}, {\it City}`) or with a note in its
    middle (`\textit{Univ A}\thanks{Grant}, Paris`) is written as plain text with a Warning, with or without a cell; in
    0.8.0 too. Repro `author_entry_of_two_font_groups`; 2

## Notes

- AUTHORCELL: a `\multicolumn` cell of an author line is known by the `\omit` the reading executed at the row's start, so a
  `\let` copy or a paper's macro counts. Where TeX refuses it (after text, in a group, a macro with an optional argument, two
  columns) the Error stays; after a font switch, a definition or a space of the author's own, which leave no print, it is
  read without one, as in 0.8.0.

## Closes

- AUTHORCHECKCOMMA: the inks one command prints are compared as one run, an item by its whole entry
  (`observer/emitter/ink_check.rs`, `runs_of`, `in_flush_order`). Guards: the rows of
  `sectioning-frontmatter/author_comma_a_macro_prints_beside_a_test`, `author_number_after_a_comma_beside_a_test`.
- AUTHORLOOP, its last part: the nine papers' `\multicolumn{1}{c}{affiliation}` (2301.10034, 2309.15098, 2411.09009,
  2509.23203, 2603.14463, 2609.37287, 2609.33667, 2609.37590, 2410.20315) has no `\omit` Error. Guards: the rows of
  `sectioning-frontmatter/author_multicolumn_cell_*`, `author_entry_over_two_multicolumn_cells`.
