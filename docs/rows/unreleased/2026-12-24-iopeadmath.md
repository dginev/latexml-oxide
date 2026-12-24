## Closes

  - IOPEADMATH (2026-12-11-ar5ivaudit.md; ar5iv issue 44; KNOWN_PERL_ERRORS #1643; rows `sectioning-frontmatter/iopart_ead_mark_leaves_the_address`,
    `iopart_eads_is_an_ead_per_address`, `iopart_eads_ties_and_breaks_part_addresses`, `iopart_eads_unspelt_addresses_in_order`,
    `iopart_eads_with_words_keeps_each_address`, `iopart_ead_separators_in_its_argument_are_no_paragraph`, `iopart_eads_inside_the_author`)

## Rows

LONG_TAIL:

  - IOPEADPLACE — [frontmatter] an iopart address no name spells, whose mark exactly one author bears (`\ead{$^*$anant@…}` with
    `$^{a,*}$` on one name), stays on a nameless creator; the mark could place it (`place.rs`, `resolver/post.rs`); 1202.5391; 1
  - IOPEADAT — [frontmatter] an iopart `\ead` list of addresses written without an `@` (`$^*$jz[at]cecs[dot]cl`) is not split, so an inner
    mark stays (`\lx@split@addresses`, `defs/general.rs`); hep-th0605186; 1
  - IOPEADUNDERLINE — [frontmatter] an underscore drawn as an underlined run of spaces (`j$\underline{\,\,\,}$inoue@…`) keeps its
    dollars in the address (`iopart_support_sty.rs` `\lx@address@printed`); physics0606068; 1

## Notes

  - A mark inside `\mailto` leaves the address in `\eads` (cond-mat0210487, hep-th0512236, quant-ph0309118); in a plain
    `\ead{\mailto{$^1$a@x}}` it stays, as before (probe).
  - `\eads` inside `\author{…}` is left to the author block's reader: a token of a field has a place (`prov` is not 0).
  - Synthetic: `\eads{\q}` with the `\mailto`s in `\q` makes one contact of them; `\ead{a@x, b@y}` inside `\author` doubles the first, as before.
  - Synthetic: `\dots`, `\cite` or `$^{\tt phone:123}$` between two addresses of `\eads` is dropped (`separators_and_marks_only`).
