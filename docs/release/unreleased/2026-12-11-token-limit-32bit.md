  - **latexml_core compiles for 32-bit targets again** (issue #1326, wasm32; checked for i686): tokens are counted in
    64 bits everywhere, so the runaway-token limit (`--token-limit`, `LATEXML_TOKEN_LIMIT`, latexml.sty's `tokenlimit`)
    and its 20G default keep their full range where `usize` is 32 bits, and the box-memory budget no longer wraps
    to near zero there; 64-bit builds behave as before. For an outside caller of `latexml_core`, the token-limit
    functions (`set_token_limit`, `token_progress`, …) and the `Gullet` counters now take and return `u64`. Guard:
    `gullet::token_limit_tests::token_limits_and_counts_past_u32_max_are_exact`.
