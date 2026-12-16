  - **A numbered algorithm line's number is separated from its code again in the HTML**: an algpseudocode or
    algpseudocodex line read "1:return x" (on the page, when copied and to a screen reader) since numbered listing
    lines dropped their tags' whitespace; such a line now keeps one space after its number ("1: return x"), as the PDF
    shows it (an algorithmic or algorithm2e line, already apart on the page, gains the space in its text only). A
    `listings` line, whose spaces the page keeps, still starts its code at its number. Guard:
    `perfect_kernel_batchalgtaggap`.
