## Rows

LONG_TAIL:

  - INLINETABLE — [post] a tabular in a heading or `\author`, an `\emph`, a link, a note, a `\textsuperscript`, an `\item[…]` or an
    `inparaenum` item stays spans, without spanning cells (2607.04939). Repro `alignment/table_in_inline_content_stays_inline`; 1

## Notes

  - SIDEFLOATS: two `subtable`s side by side in one minipage stack: the XML keeps no width or `\hfill` to tell one line from two.
    `red_tests/SPANTABLE/alignment/attack_two_subtables_in_one_box`.
  - EPUBPOPOVER: epubcheck refuses the note marks' `popover` and `popovertarget` in EPUB pages (RSC-005); any `\footnote`.
  - UNDERLINESTUB: `$\underline{x+y}$`: Chrome draws the `munder`'s stretchy macron as a stub under the plus.

## Closes

  - SPANTABLE
