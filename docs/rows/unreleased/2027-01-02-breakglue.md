## Rows

LONG_TAIL:

  - BREAKGLUEREST — [kernel] what the space of a forced break (KNOWN_PERL_ERRORS 1789) leaves: (a) `hep-th\break /0203026`
    (hep-th0406113) gets a space, as the sign stands after the break and `at\linebreak -79` needs one; (b) an address or e-mail broken
    after `@` or after a dot of its name (`ann@\break uio.no`, `bob.\break best@roma.it`) is two pieces, in an author block no longer
    the author's e-mail: no such use among about 1,000 papers; cure for the first: `@` beside `-`, `/` and `_` in `wants_gap`; (c) an
    `\hbox`, `\mbox`, an `l` cell, `\centerline`, a list label and a one-line caption show the space, where TeX prints the words
    joined; (d) a `\break` at the very end of a title, caption, note or address leaves a space there, which a page does not show; 1

## Notes

- A forced `\linebreak` keeps its penalty on the list outside floats too, so `\lastpenalty` after it is -10000, as in TeX.
- `\clearpage` in a paragraph still joins the words around it: row CLEARPAGEPAR.

## Closes

- BREAKGLUE — guards: the rows of the repros this pull request adds.
