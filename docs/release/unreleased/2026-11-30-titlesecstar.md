  - **A starred titlesec heading keeps its format's before-code.** titlesec sets a numberless title (starred, or
    past `secnumdepth`) with the same format as a numbered one, only without the number: the before-code that takes
    the title (`\MakeUppercase`, brackets, a font, an `explicit` `#1.`) now applies to it, as the after-code already
    did; the keyed `\titleformat{name=\section,numberless}` form sets such titles with a format of their own. Keys
    are read in order as keyval and titlesec read them (a repeated `numberless` or `page` key combines as titlesec
    combines it); `page=odd` is the one-sided format and `page=even` is ignored. Guard rows
    `sectioning-frontmatter/titlesec_{,explicit_}numberless_title_takes_the_before_code`,
    `sectioning-frontmatter/titlesec_numberless_key_formats_the_unnumbered_title`,
    `sectioning-frontmatter/titlesec_keyed_page_and_keyval_keys`, `sectioning-frontmatter/titlesec_keyed_value_spellings`,
    `sectioning-frontmatter/titlesec_format_parameter_without_explicit`.
