# Building, testing and developing latexml-oxide

[← README](../README.md) · [Install](INSTALL.md) · [Usage](USAGE.md) · [docs index](README.md)

## Build from source

**1. Prerequisites.** Rust via [rustup](https://rustup.rs) — the checked-in
`rust-toolchain.toml` selects stable Rust (with rustfmt and clippy); nightly works too, see
[Toolchains](#toolchains-stable-and-nightly) — plus libxml2, libxslt and a TeX Live installation:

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
packages from it (CI's `notex` job checks a machine without it with `tools/notex_smoke.sh`). A binary
built where TeX Live is, with its dumps embedded, runs on a machine without TeX Live on those
dumps. `cargo install` from crates.io does not read `.cargo/config.toml`; set the variable
yourself there.

[`cargo-nextest`](https://nexte.st) (`cargo install cargo-nextest`) runs the same suite
several times faster: `cargo nextest run --workspace`.

With [EPUBCheck](https://www.w3.org/publishing/epubcheck/) installed (`apt install epubcheck`), the EPUB tests
also validate the `.epub` they write; without it they print `SKIP epubcheck …`, and
`LATEXML_EPUBCHECK_TESTS=1` turns that skip into a failure.

## Toolchains: stable and nightly

latexml-oxide builds, lints and tests on both stable and nightly Rust; both are maintained (DG 2026-11-29, D-34).

* **Stable** is the default (`rust-toolchain.toml`, floating stable) and what the releases ship: a plain `cargo build`,
  `cargo nextest run --workspace` or `cargo build --profile maxperf` uses it. A release pins the exact stable version
  it resolved (`TOOLCHAIN=` in its `BUILD-INPUTS` asset).
* **Nightly** is opt-in with `+nightly`. From the repository root, the aliases in `.cargo/config.toml` add the
  nightly-only compile-speed flags of `.cargo/nightly.toml` (`-Zthreads=8`, the parallel rustc frontend):
  ```
  cargo +nightly nightly-build [--release | --profile maxperf]
  cargo +nightly nightly-test [filters]        # cargo nextest run --workspace
  cargo +nightly nightly-clippy                # --workspace --all-targets -- -D warnings
  ```
  or pass the file to any command: `cargo +nightly --config .cargo/nightly.toml <command>` (nextest:
  `cargo +nightly nextest run --config .cargo/nightly.toml …`). Cargo merges the file's rustflags with
  `.cargo/config.toml`'s; a `RUSTFLAGS` environment variable would replace both.
* **Nightly only:** formatting (`cargo +nightly fmt --all`: `rustfmt.toml` sets unstable options), miri
  (`tools/miri_check.sh`) and the AddressSanitizer CI job (`-Zsanitizer`).

The code uses no `#![feature]`; a future nightly-only feature goes behind a cfg the build script sets. Both toolchains
get the same machine code for calls: `.cargo/config.toml`'s `-Crelro-level=partial -Clink-arg=-Wl,-z,now` make
calls to the binary's own functions direct (what nightly's `-Zplt=yes` did) and keep a PIE with full RELRO. CI runs
its full matrix on stable, plus a nightly leg (clippy, rustdoc and the test suite on four shards) and fmt and miri on
nightly. **The shipped `maxperf` binary must be at least as fast on stable as on nightly** (D-34); a release can be
built on nightly by setting the repository variable `RELEASE_TOOLCHAIN` ([RELEASING](release/RELEASING.md)).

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

## Build features

The Cargo features, and which the shipped binaries turn on. The releases build with `--no-default-features --features
runtime-bindings` (plus `kpathsea-build-from-source` on Windows), which is the default feature set named explicitly.

| Feature | Crate | In releases? | What it does |
|---|---|---|---|
| `runtime-bindings` | `latexml` → `latexml_contrib` | **yes** (a default) | Embeds the [Rhai](https://rhai.rs) interpreter so you can add or override TeX package/class bindings **at runtime** — no Rust toolchain, no recompile. See the [Rhai guide](parity/RHAI_BINDINGS_GUIDE.md). |
| `kpathsea` | `latexml_core` | **yes** (a default) | Resolves `.sty`/`.cls`/`.tfm` from your TeX tree via libkpathsea in-process, falling back to the `kpsewhich` subprocess when the library is absent (e.g. MacTeX). |
| `kpathsea-build-from-source` | `latexml` → `latexml_core` | Windows only | Compiles a static libkpathsea into the Windows binary, so it resolves files in-process with no DLL; inert elsewhere. |
| `test-utils` | `latexml` | no | Test-suite helpers, the A/B comparator and the audit binaries (`binding_audit`, `ab_audit`), with `glob`, `roxmltree` and `similar`. Not a default: the workspace's tests turn it on through the crate's dev-dependency on itself. |
| `token-locators` | `latexml` (+5 crates) | no | Widens `Token` from 8 to 12 bytes so each token carries its exact source offset through expansion into digestion — the precision build behind `--source-map`. Off everywhere else so normal conversions don't pay. |
| `cortex` | `latexml` | no (worker image only) | The `cortex_worker` binary for the arXiv-scale fleet. |
| `jemalloc`, `dhat-heap` | `latexml` | no | Allocator swap / heap profiling, for performance work. |
