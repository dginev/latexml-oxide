## Rows

v0.8.1:

  - AMSREFSTRANSLATION — [binding] amsrefs' `translation={journal={…}, …}` and its sisters `reprint`, `partial` and
    `contribution` stay raw data, none of their words printed (Perl and 0.8.0 alike): 517 of 8,371 amsrefs papers have a
    `translation`, 18 to 21 each of the others (2605.26593, 1204.0299, 1808.10243). Cure: one composed
    `\bib@@field{ltx:bib-note}[role=translation]` each in `amsrefs_sty.rs`, its pieces in the order of the entry's own spec
    (amsrefs.sty:2539-2549, :2591-2622); a value without `=` is the key of a record there too (`record_fields`); red files `s03`
    to `s06` and `s08` of `PLAN_AMSREFSCOMPOUND`, section 7 of `HOSTILE_AMSREFSCOMPOUND`; 3

v0.8.2:

  - AMSREFSHOSTFIELDS — [bibliography] what no row of an incollection prints, though amsrefs does: the host's translator and
    organization (14 papers), its own date beside the entry's (`book={title={B}, date={1996}}, date={1949}`), a `contribution`
    inside `book`; also the issue number of an article that turns incollection, "Ann. Pure Appl. Logic 104 (1-3)" before
    (`feferman14` in the database of 1902.02756); a date as amsrefs prints it, "June 12, 1998" for 1998-06-12; and no comma
    behind the event of a book that has a title, as in biblatex entries with an `eventtitle` ("Kilo Workshop (Lima Town),
    2003-04-05 Pub."); a comma with nothing after it where the host is the last thing printed (amsrefs without pages; biblatex
    with an event, 2110.05534, 1405.4530). Rows in `make_bibliography.rs` `incollection`; the comma moves the guards of
    `bibliography_names_fields.rs`; 2
  - BIBLISTSKIPPED — [bibliography] `make_bibliography.rs` ("Skip if already populated", Perl MakeBibliography.pm:53) leaves a
    list that holds a `bibitem` as it is, and every `bibentry` beside it goes without a message: any stray text that opens a
    pseudo bibitem in an amsrefs list costs the whole list. Cure: convert the
    entries there too, or an Error that counts them; 2

## Closes

- AMSREFSCOMPOUND (v0.8.1): `book`, `conference`, `place` and repeated fields are read; the rest is AMSREFSTRANSLATION.
- AMSREFSBIBSTAR (LONG_TAIL): `\bib*` and the `\Define…` commands store records that names, `journal`, `publisher`, `book`,
  `conference` and `xref` take their fields from.
