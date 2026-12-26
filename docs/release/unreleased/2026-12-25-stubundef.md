  - **A command used before its definition is defined after it**: the error for an undefined command counted as its
    definition, so a later `\newcommand`, `\newenvironment` or `\newif` was dropped and every further use printed the
    mark. The name now stays undefined, as in TeX.
