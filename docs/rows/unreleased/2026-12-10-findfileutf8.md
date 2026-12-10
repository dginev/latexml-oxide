## Rows

LONG_TAIL (v0.8.2+):

  - UTF8SLICEAUDIT — [io] a read-only audit of the `str` slices at a constant byte index (`&s[..4]`, `&s[1..]`; about
    125 sites outside tests) for a multi-byte character at that index: the FINDFILEUTF8 sweep cleared every slice at
    another string's `len()` and every `split_at` (a prefix of the same string, or ASCII counted in bytes), not these;
    `speaks_for_after_notes` (collaborations.rs) slices `text` at a prefix of its full `to_lowercase()`, safe only
    because no `SPEAKS_FOR` phrase holds a `k` (U+212A KELVIN SIGN lowercases to ASCII `k`); 0 papers; 1
