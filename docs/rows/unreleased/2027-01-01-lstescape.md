## Rows

v0.8.2:

  - LSTESCAPEVERBROWS — [listings] a `\par` inside an escape breaks no row: `p\par q` prints "pq", two rows in the PDF (0.8.0
    too; `\\` gives its `break`). The lines of a fancyvrb environment there are texts of one `listingline` with no `break`
    between them: on a page they stand on rows of their own, each as wide as the line (2410.12375), but a reader of the text
    alone gets "p_1q_2r"; `\obeylines` in an escape the same. Fix: a `break` in the row. Cells `ba`, `bb` of
    `listings-algorithms/listings_escape_cells_still_wrong_red.tex`; 1
  - LSTESCAPEEDGESPACE — [listings] a space at the start or the end of an escape is dropped (`p(*@ q@*)` prints "pq", pdflatex
    "p q"): a mouth over a string begins and ends at a line's edge, the escape inside a line (`Mouth::excerpt`); Perl alike. 15
    of 376 papers with an escape have one beside code (2309.11151). Cells `aa`, `ab` of the same file; 1
  - LSTESCAPEINPUT — [listings] `\input` inside an escape reads its lines with spaces between them ("r s", pdflatex "rs", and
    0.8.0): the file has a mouth of its own, without the escape's catcodes (OD 1320). No paper seen. Cell `ac`; 1
  - LSTESCAPEENDMATH — [listings] `escapebegin` and `escapeend` are not run around a `mathescape` formula (lstmisc.sty:325,
    :350): `escapeend=.` prints no point. No paper seen. Cell `ae`; 1

LONG_TAIL:

  - LSTESCAPECRFIVE — [listings] a catcode an escape assigns to `^^M`, `@` or `=` is not seen when the document has it already:
    `{\catcode13=5 p⏎q}` joins the lines (TeX "p q"), and in an environment `\makeatletter\foo@bar\makeatother\foo@bar` reads
    `\foo@bar` twice (TeX, and 0.8.0, `\foo` and "@bar" the second time). The mouth cannot tell the assignment from none.
    No paper seen. Cells `ad`, `af`; 1

## Notes

  - LSTESCAPE: a listings escape is read by a mouth of its own that holds listings' catcodes around the listing (`^^M` active; in an
    environment `@` a letter, `=` other) until the text assigns others (`Mouth::excerpt`, OD 1320). `\the\catcode13` and
    `` \the\catcode`\@ `` in an escape therefore print the document's 5 and 12, where TeX prints 13 and 11.
  - An escape in which a command meets the end of the text instead of a line's end (`(*@\begin{Verbatim}⏎p⏎\end{Verbatim}@*)`,
    1 `!` in pdflatex) still ends in "Infinite digestion loop": NESTEDMOUTHRUNAWAY.

## Closes

- LSTESCAPE — its first part, LSTESCAPEEOL: 2410.12375 and 2501.08120 convert whole (a Fatal since pull request 1496); the other
  parts are merged (pull request 1775).
- LSTSHORTESCAPE — `@` is a letter in the escape of a listing environment (1803.10228: 1 Error to 0, "@cps[Unit]" printed).
- LSTESCAPETYPEDCR — a typed `^^M` in an escape is the same active character and keeps the next word.
