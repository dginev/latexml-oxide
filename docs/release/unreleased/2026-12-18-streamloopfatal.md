  - **A `--streaming` conversion that hits a loop limit writes a finished document**: when the pushback or token limit
    stops a streamed conversion, what was already converted is finished like any document (formulas parsed, no
    internal `_` attributes), and the unfinished part with the loop is dropped, as a normal conversion drops it. The
    raw partial output stays for the memory budget and the deadline, where finishing cannot complete. Guard
    `perfect_kernel_batchstreamloopfatal::a_streamed_loop_fatal_finishes_what_was_absorbed`.
  - **A conversion stopped by an infinite expansion loop keeps what it finished**: a streamed conversion that the
    loop guard stopped after a section with a formula the parser's first reading rejected wrote no
    document at all; it now writes the finished sections. Guard
    `perfect_kernel_batchstreamloopfatal::a_streamed_recursion_fatal_finishes_a_rejected_formula`.
