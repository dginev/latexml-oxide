  - **Third-party package copies left the test fixtures**: whole or large copies of other authors' packages and
    classes (caption3.sty v1.8h, two bmcart.cls releases, svproc.cls, an MNRAS natbib copy, copies of book.cls and
    article.cls, two neurips_2022.sty copies, ragslab.sty, aas_macros.sty, kbordermatrix.sty), TeX Live's glosmathtools
    samples and a full arXiv paper source are no longer in the repository. The guards that read them take them from a
    local directory, `LATEXML_VENDORED_FIXTURES` or `background/vendored-fixtures/` (the glosmathtools samples first
    from the TeX tree's documentation), and are skipped visibly, with a `Skip:` line and a skip-log entry, where it is
    absent. Helpers: `latexml::util::test::{vendored_fixtures, doc_fixtures}`.
