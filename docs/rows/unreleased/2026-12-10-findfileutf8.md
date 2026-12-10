## Rows

v0.8.1:

  - UTF8SLICEAUDIT — [frontmatter] (crash carve-out: a possible panic) a read-only audit of the `str` slices at a
    constant byte index (`&s[..4]`, `&s[1..]`; about 125 sites outside tests) for a multi-byte character at that index:
    the FINDFILEUTF8 sweep cleared every slice at another string's `len()` and every `split_at` (a prefix of the same
    string, or ASCII counted in bytes), not these. Audited safe (FINDFILEUTF8 review, behind an ASCII `starts_with` or
    a token slice): make_index.rs:1392, crossref.rs:1331/1341, make_bibliography.rs:4452, relocate.rs:875,
    email_block_calls.rs:754, title_code.rs:203, graphics.rs:2989. `speaks_for_after_notes` (collaborations.rs:236)
    slices `text` at a prefix of its full `to_lowercase()`, safe only because no `SPEAKS_FOR` phrase holds a `k`
    (U+212A KELVIN SIGN lowercases to ASCII `k`). Tagged `[frontmatter]`: the one fragile site found and the densest
    run of string slices are the frontmatter reader's, over author-written names and affiliations; reach unmeasured; 1
