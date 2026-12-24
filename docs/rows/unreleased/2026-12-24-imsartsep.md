## Closes

  - IMSARTBA's first half (2026-12-11-ar5ivaudit.md; ar5iv issue 321): the stray centred ", and" paragraph; its second half, the second
    "Abstract." heading, stays open (rows `sectioning-frontmatter/imsart_separators_between_author_calls`, `imsart_words_between_author_calls_stay`)

## Rows

LONG_TAIL:

  - ELSARTSEP — [binding] elsart, arximspdf, arxbj, pasj00, revtex4 and ifacconf papers type the same "," and "and" between their `\author`
    calls, still a stray paragraph: call `names_line::take_names_separator` there; 0705.1678, 0707.1142, 0805.3814, 0812.2506,
    0910.3821, 0809.4297, 1102.5241, 0705.3172, 1102.2108, 1701.08668; 1

## Notes

  - A separator after a `\footnote{…}` or `\email{…}` between two imsart authors stays a paragraph (2101.11179, 2105.12035), as before.
