  - **biblatex's multicite commands keep their notes; `\citeyear` prints the year.** In a numeric or alphabetic
    style, `\cites[see][p.~3]{a}[Thm 2]{b}` printed "[1, 2]"; it now prints "[see 1, p. 3, 2, Thm 2]" as biblatex
    does, and `\parencites`, `\footcites` and `\textcites` keep their notes too (we print "Alpha [1, p. 3], Beta
    [2, Thm 2]", without biblatex's "and" before the last name).
    A list's own notes, `\cites(see)(and others)…`, were printed as text with the keys after them; they now go around
    the citations in every style. A single `\cite[see][p.~3]{a}` keeps its prenote. `\citeyear`, `\citetitle`,
    `\citeyearpar` and `\citefield` print their field in every style ("In 2001, Hales [13]" where "In [13], Hales
    [13]" was printed); an entry without that field keeps its label citation, "[3]", and `\citetitle` of an entry with no
    author shows its title. `\supercite` and `\supercites` drop their notes with biblatex's "Ignoring prenote/postnote argument"
    warnings, in the numeric styles that define them. A multicite command followed by a word keeps the space before it
    ("[1, 2] and more", not "[1, 2]and more"). Guards: `perfect_kernel_batchblxciteforms`.
