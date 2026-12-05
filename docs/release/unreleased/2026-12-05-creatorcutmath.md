  - **An author list cut at its `\and`s keeps each name's formulas whole.** A name ending or opening on a formula's
    superscript or on math (`Bob Baker$^{2}$`, `\(^{2}\)`, `$^{1}$Ann Able`, `Ann \(\mathcal{A}\)`) no longer ends
    inside math, which gave an Error per name.
    Guards: the `creator_cut_*` rows in `sectioning-frontmatter`.
