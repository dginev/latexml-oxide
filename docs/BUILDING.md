# Building, testing and developing latexml-oxide

[← README](../README.md) · [Install](INSTALL.md) · [Usage](USAGE.md) · [docs index](README.md)

## Build from source

**1. Prerequisites.** Rust via [rustup](https://rustup.rs): its default stable is enough — the checked-in
`rust-toolchain.toml` pins the exact stable (with clippy; formatting is `cargo +nightly fmt` only), which rustup installs by itself on the first
`cargo` command; nightly works too, see [Toolchains](#toolchains-stable-and-nightly). Minimum supported Rust version (MSRV): 1.100 (stable); nightly also supported. Plus libxml2, libxslt
and a TeX Live installation:

* **Ubuntu / Debian**
  ```
  $ sudo apt install pkg-config libxml2-dev libxslt1-dev libkpathsea-dev mold \
                     texlive texlive-latex-extra texlive-science texlive-bibtex-extra \
                     texlive-publishers imagemagick ghostscript poppler-utils mupdf-tools
  ```
  On x86_64 Linux the build links with `mold` (`.cargo/config.toml`), so install it on
  any distribution.
* **macOS** (Homebrew)
  ```
  $ brew install pkgconf libxml2 libxslt texlive
  $ export PKG_CONFIG_PATH="$(brew --prefix libxml2)/lib/pkgconfig:$(brew --prefix libxslt)/lib/pkgconfig"
  ```
  libxml2 and libxslt are keg-only, hence the export (put it in your shell profile).
  MacTeX/BasicTeX works too: it ships no `libkpathsea`, so the build falls back to its
  `kpsewhich` (`/Library/TeX/texbin` on `PATH`), with slightly slower cold file lookups.
* **Windows** (MSVC toolchain, PowerShell)
  ```
  > vcpkg install libxml2:x64-windows-static-md libxslt:x64-windows-static-md
  > $env:VCPKG_ROOT = "<your vcpkg directory>"
  > $env:VCPKGRS_TRIPLET = "x64-windows-static-md"
  ```
  plus TeX Live for Windows, and LLVM for `bindgen` (set `LIBCLANG_PATH` if it is not
  found) — as in `.github/workflows/windows-ci-manual-trigger.yml`.

**2. Build and test**, from the repository root:

```
cargo build
tools/make_formats.sh          # Windows: tools\make_formats.ps1
cargo build
cargo test
```

`make_formats` runs the new binary with `--init=plain.tex` and `--init=latex.ltx` against
your TeX Live, writing the kernel format dumps to `resources/dumps/`; the second
`cargo build` embeds them in the binary. **Rerun the last three steps after updating TeX
Live:** a dump is used only with the TeX files it was built from, and without one every
executable — each test binary included — first builds its own format into a per-user
cache, which is slow.

**Without TeX Live** the build still works: `.cargo/config.toml` sets
`KPATHSEA_SKIP_TOOLCHAIN_CHECK`, so the `kpathsea` crate builds without finding
`libkpathsea` or `kpsewhich`. `make_formats` needs TeX Live, though, so such a binary has no
format dump and converts on the no-dump branch (`bootstrap → base → constructs`), with the
embedded bindings for the packages it knows; a package without a binding is reported missing, and
the log names the file-resolution backend (`Info:kpathsea:backend unavailable`). Packages written
in expl3 (siunitx, tikz's libraries, a document's own `\ExplSyntaxOn` code) report errors there:
expl3 itself comes from TeX Live. The test suite needs TeX Live too: its documents load
packages from it (CI's `notex` job checks a machine without it with `tools/notex_smoke.sh`, `notex-format` the
same binary on a format built elsewhere with `tools/artifact_check.sh`). A binary
built where TeX Live is, with its dumps embedded, runs on a machine without TeX Live on those
dumps. `cargo install` from crates.io does not read `.cargo/config.toml`; set the variable
yourself there.

[`cargo-nextest`](https://nexte.st) (`cargo install cargo-nextest`) runs the same suite
several times faster: `cargo nextest run --workspace`.

The browser tests render pages in Chrome and Firefox and skip, visibly, without them. CI runs them in one Linux shard.
To run them: `npm ci` and `npx playwright-core install firefox` in `latexml_oxide/tests/browser` (Chrome is the
system's), then
`LATEXML_BROWSER_TESTS=1 LATEXML_FIREFOX=<its executable> cargo nextest run -p latexml -E 'test(/^browser_render/)'`.

With [EPUBCheck](https://www.w3.org/publishing/epubcheck/) installed (`apt install epubcheck`), the EPUB tests
also validate the `.epub` they write; without it they print `Skip: …`, and
`LATEXML_EPUBCHECK_TESTS=1` turns that skip into a failure.

## Toolchains: stable and nightly

latexml-oxide builds, lints and tests on both stable and nightly Rust; both are maintained (DG 2026-11-29, D-34).
Minimum supported Rust version (MSRV): 1.100 (stable); nightly also supported. The MSRV is the stable `rust-toolchain.toml` pins (`rust-version` in the workspace `Cargo.toml`, inherited
by every crate) at minor-release precision: CI tests the pinned patch release (1.100.1), and a pin bump (below) raises
both in the same PR, so the declared minor release is always a tested one.

**Which to use.** Measured 2026-11-29 (stable 1.100.1, nightly 1.102; numbers for that day, not a promise):
* the shipped `maxperf` binary is built on **stable**, and is as fast or faster than the nightly one (≈ 5 % fewer
  cycles on a long document, `pst-calendar-doc`; no slower on short ones, within their measurement noise);
* for the fastest local builds use the **nightly aliases** below: a clean test build is ≈ 46 % slower on stable
  (155 s vs 106 s on 64 threads; an incremental one ≈ 15 %), because stable has no parallel rustc frontend; running
  the suite takes the same time on both;
* both toolchains are tested in CI.

* **Stable** is the default and what the releases ship: `rust-toolchain.toml` pins an exact stable (`1.100.1`), so a
  new stable's lints cannot break CI unannounced; a plain `cargo build`, `cargo nextest run --workspace` or
  `cargo build --profile maxperf` uses it, and a release records it (`TOOLCHAIN=` in its `BUILD-INPUTS` asset). The
  pin moves by one PR: `tools/check_rc_reuse.sh --resolve-stable` prints the current stable; set it as `channel` and
  as the workspace `Cargo.toml`'s `rust-version`, then
  run clippy, rustdoc and the suite on it and on nightly (the file's header has the commands); CI runs both.
* **Nightly** is opt-in with `+nightly`. The aliases in `.cargo/config.toml` add the nightly-only parallel rustc
  frontend (`-Zunstable-options --jobs-frontend=8`) to the build's rustflags, from any directory of the workspace:
  ```
  cargo +nightly nightly-build [--release | --profile maxperf]
  cargo +nightly nightly-test [filters]        # cargo nextest run --workspace
  cargo +nightly nightly-clippy                # --workspace --all-targets -- -D warnings
  ```
  For any other command set the flags through the environment, which cargo joins with `.cargo/config.toml`'s
  rustflags: `CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS="-Zunstable-options --jobs-frontend=8" cargo +nightly
  doc …` (a `RUSTFLAGS` variable would replace them instead). Passed as `--config`, nextest needs it **after**
  `nextest run`, as the alias has it: `cargo --config … nextest run` never reaches the `cargo test` nextest runs, and
  the build silently goes without the flags (0 of 85 rustc invocations carried them).
* **Nightly only:** formatting (`cargo +nightly fmt --all`: `rustfmt.toml` sets unstable options), miri
  (`tools/miri_check.sh`) and the AddressSanitizer CI job (`-Zsanitizer`).

The code uses no `#![feature]`; a future nightly-only feature goes behind a cfg the build script sets. Both toolchains
get the same machine code for calls: `.cargo/config.toml`'s `-Crelro-level=partial -Clink-arg=-Wl,-z,now` make
calls to the binary's own functions direct (what nightly's `-Zplt=yes` did) and keep a PIE with full RELRO. CI runs
its full matrix on stable, and fmt, miri and ASan on nightly (miri and ASan exist only there and stay required); its
nightly leg runs clippy and rustdoc on every pull request, and the test suite (four shards) on pushes to `main`, weekly
and on a manual run. Neither nightly-leg job is required for a merge (`ci-success` does not wait for them) or runs in a
release: a regression in an upstream nightly must not block a pull request or a release; a red nightly job shows on
the pull request and is fixed on its own. **The shipped `maxperf` binary must
be at least as fast on stable as on nightly** (D-34). A release can be built on nightly by setting the repository
variable `RELEASE_TOOLCHAIN` ([RELEASING](release/RELEASING.md)); its build then runs rustc's frontend on one thread
(`--jobs-frontend=1`, `tools/release_frontend_flags.sh`), since a parallel frontend is not guaranteed to give
bit-identical output.

## Build profiles

`Cargo.toml` defines named profiles for day-to-day development (`test`, the default), the RAM-bounded CI runner
(`ci`), local performance measurement (`release`, and `bench` for profiling: release with full debuginfo), and the
shipped distribution binaries (`maxperf` / `maxperf-cortex`). Use the default profile (`cargo build` / `cargo test`,
no flag) for everyday work; [CLAUDE.md](../CLAUDE.md) has the full profile table.

## Development Tips

The first build points this checkout's `core.hooksPath` at `.githooks/`; its pre-push
hook runs `tools/lint.sh` — rustfmt, clippy with `-D warnings`, rustdoc and the other
checks CI's `lint` job runs — and blocks the push on a failure. Run it directly to check
before pushing.

Three of its steps are source ratchets, each with a baseline in `tools/` that only shrinks (an entry that no longer
matches fails too) and a header that gives its rule and what it cannot see. `lint_thread_locals.py`: every `static`
of a `thread_local!` or `thread_static!`, and the `fn` of a `thread_root!`, carries, on the line above it,
`// tl: conversion(<reset_fn>)` (reset between conversions by that function, which must name the cell and be reached
from the conversion-start resets), `// tl: process` (never reset), `// tl: guard` (scoped to a call) or `// tl: test`
(inside a `#[cfg(test)]` item). `lint_class_tokens.sh`: an `ltx_` class token with a
variable part comes from `cleaners::class_token` in Rust and `f:class-pref` in XSLT, never from `format!` or
`concat()`. `lint_prop_unwrap.py`: a whatsit property is read with `if let` or `?`, never unwrapped or indexed
(test code is not scanned). A new cell, token or unwrap fails the step; fix the code rather than adding a baseline
line, except for a false positive, listed with a trailing `  # <reason>`. A STALE line is deleted by hand; `--bless`
is for the first seeding and for a merge read by hand. After a rebase a NEW line is the other branch's cell, token or
unwrap: read it, then fix or tag it.

This workspace is heavy for rust-analyzer (large proc-macro bodies); the checked-in `.vscode/settings.json`
ships a stability profile that keeps the IDE responsive.
Terminal `cargo build` / `cargo test` are unaffected.

To generate the project documentation locally, run:
```bash
$ cargo doc --workspace --no-deps --open
```

Test fixtures (`[name].tex` + `[name].xml` pairs) are discovered at compile time: after
adding one, run `cargo clean` so the build finds it.

A test that needs something outside the base TeX Live set — a package or class that some
TeX Live installs lack (a distro's partial package set, an older year), a minimal TeX Live
year, a program such as `jing` — declares it, and is skipped where it is not met. This is
Perl LaTeXML's `requires` (`LaTeXML/Util/Test.pm`, `check_requirements`): a fixture
directory's `tex_tests!` takes a table of `(test, Requirements)` rows (`"*"` for every
test), and a guard starts with `if !check_requirements(&["tcolorbox.sty"]) { return; }`, listing
every file of its load set a TeX Live may lack (or with
`Requirements::packages(…).texlive_min(2021).programs(&["jing"]).met()`). Files are looked
up the way the conversion finds them. A skip prints `Skip: <reason>` and appends
`<test>\t<reason>` to `test-skips.log` in the cargo target directory (or
`$LATEXML_TEST_SKIP_LOG`), which CI lists after the tests; a met requirement runs the test.

### The test suite on another TeX Live year

A pull request runs the suite on one TeX Live year. Weekly, `texlive-compat.yml` runs all of it on 2022, 2023, 2024 and
2026: one job builds the test binaries, each leg runs a third of them in that year's container (`tools/texlive_suite.sh`),
and a report per year (`tools/texlive_suite_report.py`, the table in the run's summary) compares the failures with
`tools/texlive_compat_known.<year>.txt`, one `<binary> <test>  # <cause>` per line. The run is red when an unlisted test
fails (twice: a test gets a second try, and the report names the flaky ones), when a listed one passes again or is gone,
and when a share of the suite did not run. A fix takes its tests out of the list in the same pull request. The aim is an
empty list. To write a year's list from a run, known causes kept:

```bash
gh workflow run texlive-compat.yml --ref <branch>       # both the gate and the suite
gh run download <run id> -p 'texlive-suite-2022-*' -D /tmp/suite-2022
python3 -I tools/texlive_suite_report.py write 2022 /tmp/suite-2022
```

A new entry holds the place of the failure; replace it with the cause. Write a list from this workflow only: a local run on
that year's tree differs in its tools and its speed, and a test that fails there alone would turn the next weekly run red.

## Build features

The Cargo features, and which the shipped binaries turn on. The releases build with `--no-default-features --features
runtime-bindings` (plus `kpathsea-build-from-source` on Windows), which is the default feature set named explicitly.

| Feature | Crate | In releases? | What it does |
|---|---|---|---|
| `runtime-bindings` | `latexml` → `latexml_contrib` | **yes** (a default) | Embeds the [Rhai](https://rhai.rs) interpreter so you can add or override TeX package/class bindings **at runtime** — no Rust toolchain, no recompile. See the [Rhai guide](parity/RHAI_BINDINGS_GUIDE.md). |
| `kpathsea` | `latexml_core` | **yes** (a default) | Resolves `.sty`/`.cls`/`.tfm` from your TeX tree via libkpathsea in-process, falling back to the `kpsewhich` subprocess when the library is absent (e.g. MacTeX). |
| `kpathsea-build-from-source` | `latexml` → `latexml_core` | Windows only | Compiles a static libkpathsea into the Windows binary, so it resolves files in-process with no DLL; inert elsewhere. |
| `test-utils` | `latexml` | no | Test-suite helpers, the A/B comparator and the developer binaries (`binding_audit`, `ab_audit`, `genschema_oxide`), with `glob`, `roxmltree` and `similar`. Not a default: the workspace's tests turn it on through the crate's dev-dependency on itself. |
| `token-locators` | `latexml` (+5 crates) | no | Widens `Token` from 8 to 12 bytes so each token carries its exact source offset through expansion into digestion — the precision build behind `--source-map`. Off everywhere else so normal conversions don't pay. |
| `cortex` | `latexml` | no (worker image only) | The `cortex_worker` binary for the arXiv-scale fleet. |
| `extended-install` | `latexml` | no | `test-utils` + `cortex`: every developer binary, for `cargo install --path latexml_oxide --features extended-install` from a checkout. A plain install gives `latexml_oxide` and `latexmlmath_oxide` only, and the published crate carries no other binary. |
| `jemalloc`, `dhat-heap` | `latexml` | no | Allocator swap / heap profiling, for performance work. |
