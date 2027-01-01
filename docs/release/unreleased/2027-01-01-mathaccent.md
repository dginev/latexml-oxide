  - **A LaTeX 2.09 paper keeps its formulas after `{\Bbb} C`** (a regression): an alphabet used before and written alone reads
    nothing. amsmath's accents are `\mathaccentV{hat}05E`, as in amsmath: a paper with its own copy of `accents` converts
    without Errors, and an accent that stands last in another (`\tilde{\nabla\tilde}`) keeps its place.
