  - **A lead-in author carries a class of its own**: the creator whose `before` is a lead-in line under the names
    ("with an appendix by", "in collaboration with") now has `class="ltx_author_leadin"`, which the HTML carries on
    its `ltx_creator` span, right after the `ltx_author_before` span holding the lead-in. A stylesheet that hides the
    binding's separators between the names (ar5iv's author grid hides every `ltx_author_before`) can now show the
    lead-in, whose words are no separator: `.ltx_author_before:has(+ .ltx_author_leadin)`. Guards:
    `perfect_kernel_batchfmwitness::author_segmentation_witnesses` (the `fmw_leadin_*` rows, every other row now
    asserting no class).
