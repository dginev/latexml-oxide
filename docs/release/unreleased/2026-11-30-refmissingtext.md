  - **An unresolved reference shows its label key, as Perl does.** A `\ref` (or `\pageref`, `\eqref`, `\autoref`,
    `\nameref`, `\cref`) to a label no element holds printed nothing ("See Theorem ."); it now prints the label key
    (`LABEL:nosuch`), marked `broken="1"` in the XML, beside the missing-label warning. A reference with its own text
    keeps it. Guard `perfect_kernel_batch79g::an_unresolved_ref_shows_its_label_key`.
