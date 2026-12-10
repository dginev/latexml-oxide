## Rows

v0.8.1:

  - UTF8SLICEAUDIT — [frontmatter] (crash carve-out: a possible panic) a read-only audit of the `str` slices at a
    constant byte index (`&s[..4]`, `&s[1..]`; about 125 sites outside tests) for a multi-byte character at that index:
    the FINDFILEUTF8 sweep cleared every slice at another string's `len()` and every `split_at` (a prefix of the same
    string, or ASCII counted in bytes), not these. Audited safe (FINDFILEUTF8 review, behind an ASCII `starts_with` or a
    token slice): make_index.rs:1392, crossref.rs:1331/1341, make_bibliography.rs:4452, relocate.rs:875,
    email_block_calls.rs:754, title_code.rs:203, graphics.rs:2989. `speaks_for_after_notes` (collaborations.rs:236)
    slices `text` at a prefix of its full `to_lowercase()`, safe only because no `SPEAKS_FOR` phrase holds a `k` (U+212A
    KELVIN SIGN lowercases to ASCII `k`). Tagged `[frontmatter]`: the one fragile site found is the frontmatter
    reader's, over author-written names and affiliations; reach unmeasured; 1

LONG_TAIL:

  - BINDCASEFOLD — [io] a request differing from a built-in binding's name only in ASCII case
    (`\IfFileExists{Keyval.sty}`, `AMSSYMB.STY`) finds that binding, as Perl's `/i` fallback does (Pathname.pm:373,
    :392), where pdflatex on a case-sensitive file system says no (kpathsea folds case only outside system trees,
    texmf.cnf:789); guard row P of `perfect_kernel_batchfindfileutf8` pins today's answer. Kept as Perl parity;
    synthetic; 1
  - PATHNONASCIIGUARD — [io] a guard (a test or a `% row:` repro) that writes `éfoo.sty` beside the document and expects
    `\IfFileExists{éfoo.sty}` and `{./éfoo.sty}` to say "yes" (KNOWN_PERL_ERRORS #1430's trigger: Perl "no", pdflatex
    "yes"); a file system that cannot hold the name skips it visibly; synthetic; 1
