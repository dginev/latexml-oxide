  - **latexml_core compiles for 32-bit targets again** (issue #1326, wasm32; checked for i686): tokens are counted in
    64 bits everywhere, so the runaway-token limit (`--token-limit`, `LATEXML_TOKEN_LIMIT`, latexml.sty's `tokenlimit`)
    and its 20G default keep their full range where `usize` is 32 bits; 64-bit builds behave as before. Guard:
    `gullet::token_limit_tests::token_limits_and_counts_past_u32_max_are_exact`.
