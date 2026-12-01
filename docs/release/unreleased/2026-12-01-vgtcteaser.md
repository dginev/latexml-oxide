  - **A teaser set in a centred group of an older vgtc class joins the title page without an error.** The 2006 vgtc
    class prints its teaser inside the `{center}` group of its title, after the affiliation, so the teaser's figure
    stands in a logical block beside the affiliation and the graphics. Moving that block into the title page made it a
    plain block, which cannot hold a figure, and each figure in it (the teaser's, and each of its sub-figures) gave an
    `Error:malformed`. The block now keeps its kind there, as the title page allows, with its figures, graphics and
    caption, after the authors and before the abstract. Guard:
    `perfect_kernel_batchtitlefig::an_in_place_figure_in_the_title_block_joins_the_continued_title_page`.
