## Rows

LONG_TAIL:

  - BREAKGLUEREST — [kernel] what the space of a forced break (KNOWN_PERL_ERRORS 1789) leaves: (a) in a float
    `domain\linebreak-specific` gets a space, as `\lx@float@linebreak` (sect12.rs) puts its row end before what follows, and so does
    a minus typed as a hyphen (`mole$-$\linebreak cular`); (b) an e-mail address broken after a dot of its name
    (`bob.\break best@roma.it`) is two pieces, in an author block no longer the author's e-mail: no such use among about 1,000
    papers; (c) an `\hbox`, `\mbox`, an `l` cell, `\centerline`, a list label and a one-line caption show the space, where TeX
    prints the words joined; (d) a `\break` at the very end of a title, caption, note or address leaves a space there, which a page
    does not show; (e) `\author{Ann Able \break University of A \break Town A, Italy \break ann@a.org}` makes a creator of "Italy"
    (article), and in llncs the second author of `\and` an affiliation of the first: the same before the space, which now makes
    `Able\break University` read so too; 1

## Notes

- A forced `\linebreak` keeps its penalty on the list outside floats too, so `\lastpenalty` after it is -10000, as in TeX.
- `\clearpage` in a paragraph still joins the words around it: row CLEARPAGEPAR.

## Closes

- BREAKGLUE — guards: the rows of the repros this pull request adds.
