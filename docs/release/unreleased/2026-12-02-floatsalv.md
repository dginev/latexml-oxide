  - **A float that a Fatal error left unfinished keeps its number, its list entry and its label.** When a Fatal stops
    digestion inside a figure or table after its caption, the kept float now has its number (its `<tags>`), its id,
    its List of Figures or Tables entry, and the `\label` after the caption; before, the float had none of them and the
    label named the whole document, so a `\ref` to it pointed nowhere. Any float environment a binding defines with
    `\end` hooks (wrapfig, rotating, sidecap, subcaption, the float package) gets them the same way, and a sub-float
    closes before the float holding it, each in its own group. A captioned minipage or `\parbox` the error left
    unfinished inside such a float keeps its own caption's number and label, and the float keeps its own. Guard:
    `fatal_salvages_partial_document::a_digestion_fatal_closes_each_unfinished_construct`.
