## Rows

## Notes

- TOCCOPYREFERRER (KNOWN_PERL_ERRORS 1734, OD 1629): the label and glossary callers of `referrer_place` change no
  output today: their `referrers` are read only as "referenced at all" (`site_db.rs` `ambiguous`, `make_index.rs`
  `get_glossary_entries`), and a reference only in a toc copy still notes its owner.
- pdflatex does not cite a key that is only in a caption's short form when no list of figures is printed; we and Perl
  list it in the bibliography, now "Cited by" its figure.
- The ids of glossary keys without whitespace are unchanged, except beside another element of the same id, where the
  entry's `fragid` and links now follow its unique `xml:id`.

## Closes

- TOCCOPYREFERRER — a reference in `ltx:toccaption` / `ltx:toctitle` notes no referrer when the rendered caption or
  title repeats it, and its owner otherwise (`scan.rs` `referrer_place`). Witnesses 2609.36371, 2605.26503, 2603.04553,
  1608.06578. Guard `perfect_kernel_batchpostlinks::a_toc_copy_notes_no_referrer`
  (`index-bib/toc_copy_reference_notes_no_referrer`).
- GLSIDSPACE — a glossary entry's id drops its key's whitespace (`make_index.rs` `glossary_entry_id`). Witnesses
  2307.12187, 1702.05630, 2411.16456. Guard `perfect_kernel_batchpostlinks::a_glossary_entry_id_has_no_whitespace`.
- GLSIDUNIQUE — the entry's id is made unique in the document before the element, its `fragid` and the database take
  it. Guard `perfect_kernel_batchpostlinks::a_glossary_entry_id_is_unique_beside_a_user_target`.
