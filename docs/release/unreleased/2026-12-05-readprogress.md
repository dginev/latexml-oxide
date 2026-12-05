  - **A `\read` or `\readline` loop over a file's equal lines is no box cycle**: each line read is input progress to the
    cycle guards, so 9,000 equal lines no longer end in `Fatal:Stomach:Recursion`; reading past the end still does.
    Guards `perfect_kernel_batchcyclepersist::a_read_loop_over_equal_lines_is_no_cycle` and its counted sibling.
