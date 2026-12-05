  - **A biblatex document keeps its own `\true`, `\false`, `\missing` and `\keyalias`.** biblatex's `.bbl` commands
    exist only while the `.bbl` is read, and under `natbib=true` `\defcitealias`, `\citetalias` and `\citepalias` print
    the alias. A bibliography entry's fields and the list's title use the document's own macros (a `\name` or `\cnt` of
    the document no longer loses words). Several keys of a `\cite`, `\parencite` or `\autocite` are separated by the
    `\multicitedelim` in force, the style's (alphabetic `[Ada01; Bro02]`, numeric `[1, 2]`) or the document's own
    (`\renewcommand*`, `\def`, `\DeclareDelimFormat`); a `\textcite`'s or `\citet`'s by a comma, as biblatex's
    `\textcitedelim` (the final "and" before the last key is not given yet). Guards
    `index-bib/biblatex_document_true_false_in_math.tex`, `biblatex_natbib_citealias.tex`,
    `biblatex_bbl_fields_use_document_macros.tex`, `biblatex_multicitedelim_alphabetic.tex`,
    `biblatex_multicitedelim_document.tex`, `biblatex_multicitedelim_declaredelimformat.tex`,
    `biblatex_textcitedelim_alphabetic.tex`, `biblatex_textcites_authoryear.tex`.
