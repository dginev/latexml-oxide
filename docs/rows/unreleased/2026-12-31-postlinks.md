## Rows

## Notes

- TOCCOPYREFERRER (KNOWN_PERL_ERRORS 1734, OD 1629): the label and glossary callers of `referrer_place` change no
  output today: their `referrers` are read only as "referenced at all" (`site_db.rs` `ambiguous`, `make_index.rs`
  `get_glossary_entries`), and a reference only in a toc copy still notes its owner.
- pdflatex does not cite a key that is only in a caption's short form when no list of figures is printed; we and Perl
  list it in the bibliography, now "Cited by" its figure.

## Closes

- TOCCOPYREFERRER — a reference in `ltx:toccaption` / `ltx:toctitle` notes no referrer when the rendered caption or
  title repeats it, and its owner otherwise (`scan.rs` `referrer_place`). Witnesses 2609.36371, 2605.26503, 2603.04553,
  1608.06578. Guard `perfect_kernel_batchpostlinks::a_toc_copy_notes_no_referrer`
  (`index-bib/toc_copy_reference_notes_no_referrer`).
