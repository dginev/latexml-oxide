## Rows

LONG_TAIL:

  - TABTITLE — [post] a document without a `<title>` (a cover page set by hand, its title among other lines) takes its first
    heading or caption for the browser tab: "References", "1Introduction" (the navigation's title, `crossref.rs`; Perl
    gives "References" too; hep-th9309126, 1402.2554); 1
  - COVERTITLEPAGE — [kernel] a hand-set title followed by `{titlepage}` puts the abstract above the whole cover
    (pdflatex: below it); before this change too; 1

## Closes

  - TITLEPAGEHIDES (a title set by hand before `{abstract}` was promoted to `<title>` and hidden by the `<titlepage>` made
    of the author block after it; that cover now continues the title block, `place_frontmatter`; guards
    `structure/promote_center_title`, `sectioning-frontmatter/hand_set_title_before_the_author_block_is_displayed`,
    `perfect_kernel_batch86g::continued_titlepage_keeps_the_title_displayed`; witnesses 1009.0953, 0709.4163, 1308.2175,
    2210.01579)
  - DEDUPPROMOTED (such a title printed again after the abstract lost its second print; guard
    `sectioning-frontmatter/hand_set_title_printed_again_after_the_abstract_is_kept`)
