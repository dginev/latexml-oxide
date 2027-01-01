## Rows

v0.8.1:

  - AUTHORCELLNOALIGN — [frontmatter] a `\multicolumn` cell of an author line after `\noalign{\smallskip}`, `\tabularnewline`
    or `\cr` is not known as a cell (tex.web §785 lets `\noalign` stand before `\omit`): a false `\omit` Error, and "Univ A"
    lost where a note or another line follows. Input: `\author{Ann Able \tabularnewline \multicolumn{1}{c}{\textit{Univ A}}
    \tabularnewline Paris}`. 0.8.0 right; no paper seen. Cure (`field_notes.rs` `at_a_row_start`, `rehearsal.rs`
    `cell_ends`): a `\noalign` group prints nothing, both commands end a row, and every `\omit` is recorded with a flag "at a
    row's start", which alone silences the Error. With it: `field_notes`'s pin in `perfect_kernel_batche0.rs` names `\omit`
    too; 2

v0.8.2:

  - AUTHORTABLEMACROS — [frontmatter] an author table of the paper's own `\maketitle` with two columns (`{cc}`, names parted by
    `&`): false `&` and `\omit` Errors, both affiliations at the last author; in 0.8.0 too. No paper seen; 2
  - AUTHORLINESCOPE — [frontmatter] a definition, a flag or a size set in one line of the author block acts in the other lines
    and in `\date`, where LaTeX's table keeps it in its cell; in 0.8.0 too. No paper seen; 2
  - AUTHORCELLBANG — [frontmatter] `\multicolumn{1}{!{x}c!{y}}{Univ A}` (array's `!{}`) in an author line prints "xc!y" and
    loses the text; right in a body table; in 0.8.0 too. No paper seen; 1
  - AUTHOROWNTABFONT — [frontmatter] the italics of a `\multicolumn` cell in the author's own `{tabular}` inside `\author` are
    lost with a Warning; 0.8.0 right. No paper seen; 1
  - AUTHORCELLTWO — [frontmatter] a paper's macro that prints two `\multicolumn` cells (`\two{Univ A}{City}`) gives the first
    affiliation twice, with an `\omit` Error; 0.8.0 has the words right, the Error too. Cure: an item cut inside a macro's
    body needs the macro expanded first (`emitter/cells.rs`). `\two{Ann Able}{Univ A} \and …` puts the affiliation into the
    name. Repro `author_macro_of_two_multicolumn_cells`; no paper seen; 2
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
  columns) the Error stays. Wherever nothing printed stands before it, in any class, it is read without one, as in 0.8.0: a
  font switch, a definition, a space, `\vspace`, a robust macro, a class whose author line is no table.

## Closes

- AUTHORCHECKCOMMA: the inks one command prints are compared as one run, an item by its whole entry
  (`observer/emitter/ink_check.rs`, `runs_of`, `in_flush_order`). Guards: the rows of
  `sectioning-frontmatter/author_comma_a_macro_prints_beside_a_test`, `author_number_after_a_comma_beside_a_test`.
- AUTHORLOOP, its last part: the nine papers' `\multicolumn{1}{c}{affiliation}` (2301.10034, 2309.15098, 2411.09009,
  2509.23203, 2603.14463, 2609.37287, 2609.33667, 2609.37590, 2410.20315) has no `\omit` Error. Guards: the rows of
  `sectioning-frontmatter/author_multicolumn_cell_*`, `author_entry_over_two_multicolumn_cells`.
