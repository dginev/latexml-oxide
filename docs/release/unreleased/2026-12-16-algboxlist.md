  - **An algorithm line in a box stays in its box**: an algorithmic `\STATE` inside a minipage, `\parbox` or tcolorbox
    within the listing is a numbered line of a listing inside that box, instead of an Error (`<ltx:listingline> isn't
    allowed in <ltx:_CaptureBlock_>`, shared with Perl) with the line moved out of the box; a `\STATE` in a `{quote}`
    within the listing no longer raises its Errors. Guards `perfect_kernel_batchalgboxlist::*`.
