## Rows

Residual of issue 1326 (32-bit builds).

v0.8.2:

  - CI32BIT — [ci] nothing in CI builds a 32-bit target, so a new `usize` constant or literal above `u32::MAX` (or a
    `1 << 32` shift on `usize`) anywhere in the workspace breaks wasm32/i686 builds with every gate green; the guard
    `gullet::token_limit_tests::token_limits_and_counts_past_u32_max_are_exact` pins only the token-count types. A job:
    `cargo check -p latexml_core --lib --target i686-unknown-linux-gnu` (the cheapest that pins the issue; the workspace
    `--all-targets` check is wider). Setup the writer's local run lacked: `dpkg --add-architecture i386 && apt-get
    update`, `gcc-multilib`, `libxml2-dev:i386` (+ `libkpathsea-dev:i386`, or `--no-default-features` on
    `latexml_core`), `PKG_CONFIG_ALLOW_CROSS=1`, `PKG_CONFIG_PATH=/usr/lib/i386-linux-gnu/pkgconfig`; prove the recipe on
    a throwaway branch first. Cadence awaits DG (weekly + main pushes recommended); 1
