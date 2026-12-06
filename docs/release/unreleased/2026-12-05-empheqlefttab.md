  - **empheq's `left=` and `right=` are each digested on their own, outside the alignment**: a tab a macro supplies is
    one Error, not a cell end; a matrix keeps its tabs; `\\` breaks a line and ends no row; a `\bf` in `left` no longer
    sets the display bold, in the `{equation}` form too. TeX sets `left`, the display and `right` as one formula, so a
    `\left` in `left` and its `\right` in `right` stay unpaired here: one "Extra \right." Error, as before. Guard rows
    `package-bindings/empheq_left_*` (`macro_tab_before_multicolumn`, `inner_alignment_before_multicolumn`,
    `box_first_row`), `empheq_right_box`, `empheq_equation_left_box`, `empheq_left_right_fence_pair_red`; guard
    `perfect_kernel_batchempheqlefttab::empheq_box_error_is_located_in_the_file`.
  - **A message raised while a footnote, a heading, an `\AtBeginDocument` hook or `\scantokens` is digested names its
    line in the file, as Perl does**, where it said `at Anonymous String.`; so does one raised in a `.rhai` binding's
    constructor argument. A box's source-map locator is unchanged. Guard
    `perfect_kernel_batchempheqlefttab::a_digested_argument_error_names_its_file_line`.
