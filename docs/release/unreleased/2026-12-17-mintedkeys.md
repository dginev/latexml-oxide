  - **minted's own options take effect.** `linenos` numbers a minted listing's lines (from `firstnumber`), `bgcolor`
    colours its background and `rulecolor` its frame, `autogobble` removes the indent its shown lines share (as minted 2
    does); `fontsize`, `style` and minted's other options are accepted without a Warning. `\setminted` and
    `\setmintedinline` (globally or for one language), `\inputminted`, a `\newmintedfile` command, `\mint`,
    `\mintinline` (when the document ships no `_minted` cache), tcolorbox's minted listings and
    `\newmint`/`\newmintinline` commands all apply their options; a `\newmint` command's `[options]` are no longer read
    as the start of its code, which ran to the end of the document. `escapeinside` and `mathescape` act as Pygments
    applies them, as in the PDF: an escape outside strings (and in a comment when `mathescape` and `texcomments` are
    off), `$…$` only in a comment, so a code `$` (Haskell's, a shell variable) stays code. The layout keys of a
    document's `\lstset` for its listings (`showspaces`, `numbers`, `frame`, `gobble`, `firstnumber`, …) no longer reach
    its minted listings, and an inline snippet's background no longer colours the next listing.
