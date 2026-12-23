## Rows

v0.8.2:

  - JMLRADDRFIRST — [frontmatter] jmlr2e: an `\addr` typed before the `\name`s it stands over (`\addr U \\ \name A \\ \name B`)
    is a contact of no author (synthetic); 1
  - JMLRANDNAMES — [frontmatter] jmlr2e: in `\name A \and B \\ \name C \\ \addr U`, C is an affiliation (synthetic); 1
  - JMLRMAILDOMAINS — [frontmatter] jmlr2e: an e-mail of several hosts, `\email user@\{a.org, b.org\}`, is cut at its comma
    into authors (2207.07825); 1
  - GEOMSHEAD — [frontmatter] geophysics' `\ms{…}` and "Running head: …", which the manuscript form prints, are not in the
    output (2402.11313); 1
  - LATETITLE — [frontmatter] bullsrsl: a `\title` or `\author` after `\maketitle` enters the title page, where TeX prints
    nothing (synthetic); 1

LONG_TAIL:

  - MRWTWOCHAPTERS — [frontmatter] els-mrw: the title of a second `\chapter` after a `\maketitle` is lost without a Warning
    (synthetic); 1
  - GEOSYMMAIL — [frontmatter] an institute led by a symbol from `\footnotemark` or `\textsuperscript` gives an e-mail none of its authors spells to each of
    them (`owners::entry_address_owners`' "every symbol carrier"), under a number to none (2408.13578, 2405.05026); 1
  - SHAREDMAILOWNER — [frontmatter] an e-mail inside an address that two authors share, spelling neither, is a contact of an
    unnamed creator (`\lx@add@affiliation@shared[annotate=run]`; synthetic, memsait); 1
  - BULLSRSLOWNMT — [frontmatter] bullsrsl: a document that wraps `\maketitle` in its own gets the author notes twice, with a
    Warning (synthetic); 1
  - GEOSTARSTAR — [frontmatter] a name marked `**` with its own `\footnotetext` also gets the institute marked `*` (synthetic); 1
  - MEMSAITFOLDER — [frontmatter] `\documentstyle{sty/memsait}` with a `.cls` in that folder has no title page (synthetic); 1
  - SYMLETTERMARK — [frontmatter] a mark of a symbol and a letter (`\textsuperscript{†a}`) gives every institute to every author
    (synthetic); 1
  - GEOMARKMACRO — [frontmatter] geophysics: `\footnotemark[\Aff]` in an `\address` puts the institute under no author (synthetic); 1
  - JMLRMAILFIRST — [frontmatter] jmlr2e: an `\email` typed before its `\name` makes the block one author (synthetic); 1
  - JMLRGROUPED — [frontmatter] jmlr2e: `{\name A} … {\addr U}` in groups stays one author (synthetic); 1

## Notes

  - AMSPPTRESRES's item "a bibitem tagged "0"" is cured: the repro is now `amstex/amsppt_ref_without_a_key_has_no_label`
    (KNOWN_PERL_ERRORS #1588). The empty bibitem of a blank line after `\ref` stays, untagged.

## Closes

- SR2 part b (bullsrsl's keyed authors); SR2 stays open for part a (batch AUTHBLKCOPY)
- FMPOST15 CLUMPED: guard rows `package-bindings/{jmlr2e_names_share_the_address_under_them, jmlr2e_rows_without_and, jmlr2e_emails_under_the_shared_address}`
- FMPOST18 SHAUTO/T1, its geophysics papers: guard rows `class-bindings/{geophysics_address_entries_are_the_marked_names,
  geophysics_address_in_the_preamble_and_email, geophysics_footnote_symbols_beside_typed_numbers}`
