# Releasing

A release is automated end to end: bump the version, write the changelog, push a tag. GitHub Actions builds the
artifacts and publishes them to a new GitHub Release. The Linux assets build on `ubuntu-22.04` / `ubuntu-22.04-arm`
(glibc 2.35, the broadest binary compatibility), the macOS assets natively on `macos-15` (Apple Silicon) and
`macos-15-intel` (Intel), the Windows asset on `windows-latest`.

Published platforms: `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin` (Apple
Silicon), `x86_64-apple-darwin` (Intel Mac) and `x86_64-pc-windows-msvc` (one self-contained `.exe` in a `.zip`; see
[`WINDOWS_COMPATIBILITY_PLAN.md`](WINDOWS_COMPATIBILITY_PLAN.md)). musl is out of scope for now; see "Release asset
strategy" below.

## Release targets & order

Five targets. Only the tag is pushed by hand; from there `release.yml` publishes the
Release **and then calls `docker.yml`** to build the images, so targets 1-2 are one
automated chain. The other three are manual and hang off the **published GitHub
Release**, which is why their order is forced rather than a preference — Homebrew and
crates.io both need the release's assets/sha256s to exist.

```
tag X.Y.Z  →  release.yml: five build legs ‖ the test suites ‖ the TeX Live gate
                           │
                           ├─→ `release` job: GitHub Release (public)
                           │       │
                           │       ├─ MANUAL  dginev/homebrew-tap: ./update-formula.sh X.Y.Z
                           │       │          (reads the release's macOS .sha256 sidecars)
                           │       ├─ MANUAL  cargo publish --workspace  (needs the repo PUBLIC)
                           │       └─ MANUAL  ar5iv-editor deploy → latexml.rs
                           │
                           └─→ `containers` job  (needs: release, final tags only)
                                   └─→ docker.yml → ghcr.io (cli + cortex-worker) + :latest
```

| # | Target | How | Doc |
|---|---|---|---|
| 1 | **GitHub Release** (17 assets) | tag push → `release.yml` | this file |
| 2 | **Container images** (ghcr.io) | **automatic**: `release.yml`'s `containers` job calls `docker.yml` once the Release publishes | "Container images (GHCR)" below |
| 3 | **Homebrew tap** | manual: `dginev/homebrew-tap` → `./update-formula.sh X.Y.Z`, commit, push | that repo's README |
| 4 | **crates.io** (8 crates) | manual: `cargo publish --workspace` | [`CRATES_IO_PUBLISH.md`](CRATES_IO_PUBLISH.md) |
| 5 | **latexml.rs** (ar5iv-editor) | manual: that repo's `deploy/build-and-push.sh` + cloud rollout | ar5iv-editor `deploy/` |

The release page's body is `RELEASE_BODY.md` (install + the CHANGELOG slice, `tools/make_release.sh`) followed by
GitHub's generated notes, whose "What's Changed" pull-request list `release.yml` folds into a `<details>` block
(`tools/release_notes_details.sh`) so a long list does not swamp the page.

Also automatic, no action needed: `rustdoc.yml` republishes the GitHub Pages rustdoc on
every push to `main` — that is what crates.io's `documentation` link points at.

**Don't forget the tap.** `docs/INSTALL.md` tells macOS users `brew install
dginev/tap/latexml-oxide`. If the formula isn't bumped, every Homebrew user silently
keeps getting the *previous* version while the release page advertises the new one.

## RC tags vs final tags

`release.yml` decides purely on whether the tag contains a `-`:

```yaml
draft:      ${{ contains(github.ref_name, '-') }}
prerelease: ${{ contains(github.ref_name, '-') }}
```

* **`X.Y.Z-rcN`** → a **DRAFT prerelease**. Artifacts only, for cross-OS testing.
* **`X.Y.Z`** → a **public** Release, auto-published.
* **Pinned build inputs & fast RC → final promotion (`prepare`):** Every release
  run (RC or final) takes the exact stable Rust `rust-toolchain.toml` pins
  (`1.100.1`; its manifest must ship `clippy` and all 5 platform toolchains:
  `tools/check_rc_reuse.sh --resolve-stable <pin>`) and `Cargo.lock` **once** in the
  `prepare` job and shares them across every leg (all legs — including CI,
  Windows CI, dumps, notices, all 5 platform binaries, and the Docker images —
  compile with `RUSTUP_TOOLCHAIN` and `--locked`, so every shipped artifact and
  test suite sees the exact same compiler and dependency graph).
  Of the CI jobs that need nightly, fmt keeps a floating nightly; miri and ASan
  run on the release's nightly when one is pinned (below), otherwise on a
  floating nightly, and stay required; `nightly-lint` and `nightly-test` do not
  run in a release. **To build a release on nightly**, set the
  repository variable `RELEASE_TOOLCHAIN` (Settings → Secrets and variables →
  Actions → Variables) to a dated nightly (`nightly-2026-11-20`;
  `tools/check_rc_reuse.sh --resolve-nightly` names the newest complete one) before tagging:
  `prepare` takes it instead of the resolved stable, for every leg, and records
  it in `BUILD-INPUTS`; delete the variable afterwards. A build on nightly runs
  rustc's frontend on one thread (`--jobs-frontend=1`,
  `tools/release_frontend_flags.sh`, sourced by `make_release.sh` and the
  Dockerfile): nightly's parallel frontend is not guaranteed to give
  bit-identical output. The shipped `maxperf` binary must be at least as fast on
  stable as on nightly (D-34), so measure both before choosing nightly for speed.
  Every release attaches `BUILD-INPUTS` and `Cargo.lock` as permanent release
  assets. When tagging a final `X.Y.Z` after a passing, published `X.Y.Z-rcN`
  prerelease, `tools/check_rc_reuse.sh` checks that:
  1. `git diff` since the latest `X.Y.Z-rc*` tag touches *only* `Cargo.toml`
     `[package]` / intra-workspace `version` pins and docs (`CHANGELOG.md`,
     `README.md`, `docs/**`);
  2. that RC's `release.yml` push run concluded `success`; and
  3. that RC's published prerelease carries `BUILD-INPUTS` and `Cargo.lock` (if
     the RC is still an unpublished draft, `prepare` cannot read its assets with
     `contents: read` and falls back safely to the full pipeline).

  When all three hold, `prepare` reuses the RC's exact toolchain and
  `Cargo.lock` (updating only workspace crate versions via `cargo update
  --workspace`, verified by `--verify-lock-diff`) and skips the redundant 23
  test shards (`ci` + `windows-ci`). `dumps`, `texlive-compat`, `windows-tex`, `notices`, all 5 `maxperf`
  packaging legs (with `--version` verified to print `latexml_oxide X.Y.Z
  (revision <sha>)`), and `containers` (pinned to the same toolchain and
  `Cargo.lock`) still run. **Discipline:** any code or
  dependency change after an RC means cutting a new `-rc(N+1)` rather than
  shipping untested changes straight to a final tag. Finish documentation work that lives
  outside `CHANGELOG.md`, `README.md` and `docs/**` (crate `//!`/`///` docs, code comments,
  `CLAUDE.md`, the doc copies inside crates) before cutting the last RC: after it, such an edit
  turns the final into a full rebuild. Any non-version diff or reuse error
  falls back automatically to fresh build inputs and the full pipeline.
* **Dry-run `prepare` before pushing a tag.** The job lives in
  `.github/workflows/release-prepare.yml`, which `release.yml` calls and which also
  runs by hand on any branch, without a tag or a release, in a few Linux minutes:
  `gh workflow run release-prepare.yml --ref <branch you will tag> -f tag=<tag>`.
  The run's summary shows the toolchain, `skip_tests` and the RC it reuses. Before a
  final, expect `skip_tests=true` and the RC's toolchain; `false` means the final
  would rerun every suite, and the log says why (most often: the RC is still a draft,
  or the branch carries more than the version bump).

Two consequences worth knowing before you plan an RC:

* **Targets 2-5 do not happen for an RC.** The `containers` job is gated
  `if: ${{ !cancelled() && needs.release.result == 'success' && !contains(github.ref_name, '-') }}`,
  so an RC tag skips it; `docker.yml`'s
  other trigger, `release: published`, does not fire for a draft. To exercise the
  container path from an RC, publish its draft or use `docker.yml`'s
  `workflow_dispatch`. Both build `:X.Y.Z-rcN` only — **an RC never takes `:latest`**.
* **Never publish an RC to crates.io.** `cargo install` and `latexml = "0.8"` both
  ignore pre-releases, so an `-rcN` upload leaves `cargo install latexml` silently
  resolving to the previous stable — while the README *inside that crate* tells people
  to run exactly that.

### Publishing an RC for external download (keep it a prerelease)

An RC that is only a cross-OS smoke test can stay a draft. An RC meant to be
*used* — early adopters, a downstream consumer, an ar5iv/CorTeX deployment
pulling a binary — has to be **published** so its assets are fetchable. Publish
the draft, but **keep `prerelease: true`**:

```bash
gh release edit X.Y.Z-rcN --draft=false --prerelease --latest=false
```

A published prerelease is fully downloadable — by tag URL, by
`gh release download X.Y.Z-rcN`, and from the Releases page, where it carries a
"Pre-release" badge. What it does *not* do is claim the **"Latest"** badge or
answer `/releases/latest`; those stay on the last final release, which is
correct, because that endpoint is what unqualified "give me latexml-oxide"
tooling follows and an RC is not what such a caller should get.

Verify with the API rather than `gh release list` — its "Latest" column is
computed client-side and goes stale right after an edit:

```bash
gh api repos/dginev/latexml-oxide/releases/latest -q .tag_name   # expect the last FINAL X.Y.Z
gh api repos/dginev/latexml-oxide/releases -q '.[:4][] | "\(.tag_name) prerelease=\(.prerelease)"'
```

Three senses of "latest" collide in this file; they are independent, and an RC
takes **none** of them:

| sense | what it is | RC? |
|---|---|---|
| GitHub **"Latest"** badge / `/releases/latest` | newest non-draft non-prerelease Release | no — stays on the last final `X.Y.Z` |
| container **`:latest`** | Docker tag | no — `docker.yml` gates on `!contains(ref_name, '-')` |
| promoting an RC **to the final `X.Y.Z`** | relabelling RC artifacts as the release | no — see the next section |

Publishing an RC changes nothing about the artifacts: they stay named
`…-X.Y.Z-rcN-…`, `--version` still reports `X.Y.Z-rcN`, the `.deb` still carries
`X.Y.Z-rcN-1`, crates.io still must not receive an RC, and the Homebrew tap still
tracks the last final `X.Y.Z`. The next section is about why no edit to the
Release object can change any of that.

### "Can I just promote the RC draft to latest?"

**No — cut a fresh `X.Y.Z` tag.** The version string is baked into the *artifacts*, not
just the Release object, so flipping draft→published re-labels nothing:

* assets are named `…-X.Y.Z-rcN-…`; `docs/INSTALL.md`'s `VERSION=X.Y.Z` instructions 404,
* the `.deb` carries `X.Y.Z-rcN-1`, so a later real `X.Y.Z` is a *newer* apt version,
* the binary reports `X.Y.Z-rcN` from `--version` — which **fails the Homebrew
  formula's** `assert_match version.to_s, shell_output("#{bin}/latexml_oxide --version")`,
* the tap's formula fetches `…-#{version}-…tar.gz`, which does not exist for a plain
  `X.Y.Z` against RC assets,
* crates.io needs a stable version regardless (above).

`make_release.sh` enforces this from the other side: it refuses to build when the tag
does not equal `latexml_oxide/Cargo.toml`'s version. So an RC is a **test artifact**.
When happy: bump `Cargo.toml` `X.Y.Z-rcN` → `X.Y.Z`, tag `X.Y.Z`, and delete the RC
draft. The CHANGELOG's `## [X.Y.Z]` header then also starts matching, so the release
body carries real notes instead of the generic fallback.

## Release asset strategy

**A native binary is never cross-OS.** Linux compiles to ELF linked
against glibc; macOS compiles to Mach-O linked against libSystem. They
are not interchangeable at any level, so there is exactly **one artifact
per `(OS, arch)` target triple** — no single download serves both. The
asset filenames encode the triple (`…-<triple>.tar.gz`), so the scheme
scales to new targets without renaming.

What this means concretely:

- **Per-triple build legs, not cross-compilation.** Each platform builds
  on its own native runner (`release.yml`: `build-linux-x86_64`,
  `build-linux-arm64`, `build-macos`, `build-macos-intel` and `build-windows`).
  We do *not* cross-compile: each leg source-builds its own PIC static
  libxml2/libxslt/libkpathsea for the native toolchain (ELF vs Mach-O) and
  statically links them in.
- **Linux = x86_64 + aarch64, as both a tarball and a `.deb` each.** The
  arm64 leg (`build-linux-arm64`, `ubuntu-22.04-arm`) is a full build+gate
  peer of the x86_64 leg (`build-linux-x86_64`) — same static linkage, `ldd`
  self-contained check, conversion smoke + `tools/artifact_check.sh`, and 64 MB size
  budget — for AWS Graviton / Ampere / Raspberry Pi OS 64-bit / Apple-Silicon
  Linux VMs. `cargo deb` derives the control-file `Architecture:` from the
  native host; `make_release.sh` labels the filename `arm64` (vs `amd64`) from
  `RELEASE_TARGET`.
- **macOS = Apple Silicon (arm64) + Intel (x86_64), as separate tarballs.**
  arm64 is the arch the CI suite validates (`CI.yml` macOS job runs on arm64
  `macos-15`, #217). An arm64 binary will **not** run on an Intel Mac (Rosetta
  only translates the other direction), so Intel gets its own native leg
  (`build-macos-intel`) rather than a cross-compile or `lipo` universal binary.
  - **Intel runner:** `macos-15-intel`, the **last free-tier x86_64 macOS
    image**, available until ~Fall 2027, after which GitHub Actions drops Intel
    macOS entirely. **When that lands, revisit:** switch to a `lipo` universal
    binary built by cross-compiling x86_64 on the arm64 runner (the static C
    deps would need `-arch x86_64` in their `CFLAGS`/`--host`), or a
    self-hosted Intel Mac.
  - **Deployment target:** the Intel leg pins `MACOSX_DEPLOYMENT_TARGET=10.13`
    so the binary runs on older Intel Macs even though the runner's SDK is macOS 15.
- **Distribution linkage (self-contained):** every leg statically links
  libxml2, libxslt, libexslt and libkpathsea (Linux and macOS through
  `tools/build_static_libxml.sh` and `tools/build_static_kpathsea.sh`; Windows
  through vcpkg and `kpathsea_sys`'s `build_from_source`), and on Windows the CRT
  too (`+crt-static`), so the `.exe` imports only core OS DLLs. A `release.yml`
  step asserts with `ldd`/`otool`/`dumpbin` that none of them (and, on Windows,
  no VCRUNTIME) is dynamic. The per-OS runtime closure, and why it matters, is
  in "The churn-prone C libraries" below. libkpathsea is LGPL-2.1, so **every**
  published binary carries the relink obligation, discharged per
  `LICENSE_INVENTORY.md` §D.3 and `THIRD-PARTY-NOTICES` §7.
- **Editor-distributed binary:** the stricter "no host libxml2/libxslt" bar
  (`RELEASE_CRITERIA.md` §11) is met by these same CLI assets, so a VSCode
  extension can ship the binary directly.
- **Deferred matrix rungs:** a macOS `lipo` universal binary (folding the two
  macOS tarballs into one — see the Intel runner sunset note above), then musl
  (`RELEASE_CRITERIA.md` §3). Each new triple is one more
  native build leg in `release.yml` plus a `RELEASE_TARGET=<triple>` invocation
  of `tools/make_release.sh`.

## What ships in a release

The 17 assets attached to each GitHub Release: five platform builds (two Linux, two macOS, one Windows), each a
tarball or, on Windows, a `.zip`, with a `.sha256`; a `.deb` (+ `.sha256`) for each Linux arch; and three standalone
files, the aggregate `THIRD-PARTY-NOTICES` and the release's pinned build inputs, `BUILD-INPUTS` and `Cargo.lock`.
Every archive carries the binary plus `THIRD-PARTY-NOTICES`, `LICENSE`, `README.md`, `CHANGELOG.md` and
`docs/INSTALL.md`.

| Asset | Purpose |
|---|---|
| `latexml-oxide-X.Y.Z-x86_64-unknown-linux-gnu.tar.gz` | Portable Linux (x86_64) archive: stripped `latexml_oxide` binary, `README.md`, `CHANGELOG.md`, `LICENSE`, `THIRD-PARTY-NOTICES`, `docs/INSTALL.md`. |
| `latexml-oxide-X.Y.Z-x86_64-unknown-linux-gnu.tar.gz.sha256` | SHA-256 sidecar (ripgrep-style). |
| `latexml-oxide_X.Y.Z-1_amd64.deb` | Debian package (x86_64). With libxml2/libxslt/kpathsea statically linked, `$auto` resolves to just the glibc family — `Depends:` carries NO libxml2/libxslt SONAME, only the graphics/TeX tools (`imagemagick`, `mupdf-tools`, `poppler-utils`, `ghostscript`, `dvipng`, `dvisvgm`, `texlive-latex-{base,extra}`, `texlive-science`). |
| `latexml-oxide_X.Y.Z-1_amd64.deb.sha256` | SHA-256 sidecar. |
| `latexml-oxide-X.Y.Z-aarch64-unknown-linux-gnu.tar.gz` | Portable Linux (aarch64 / arm64) archive: same contents + self-contained linkage as the x86_64 tarball. For AWS Graviton, Ampere, Raspberry Pi OS 64-bit, Apple-Silicon Linux VMs. |
| `latexml-oxide-X.Y.Z-aarch64-unknown-linux-gnu.tar.gz.sha256` | SHA-256 sidecar. |
| `latexml-oxide_X.Y.Z-1_arm64.deb` | Debian package (aarch64). Same `Depends:` as the amd64 `.deb`; `cargo deb` sets `Architecture: arm64` from the native arm64 build host. |
| `latexml-oxide_X.Y.Z-1_arm64.deb.sha256` | SHA-256 sidecar. |
| `latexml-oxide-X.Y.Z-aarch64-apple-darwin.tar.gz` | Portable macOS (Apple Silicon) archive: same contents as the Linux tarball. No `.deb` on macOS; the Homebrew tap (`dginev/homebrew-tap`) is the analogue — bump it per release, see "Release targets & order". |
| `latexml-oxide-X.Y.Z-aarch64-apple-darwin.tar.gz.sha256` | SHA-256 sidecar. |
| `latexml-oxide-X.Y.Z-x86_64-apple-darwin.tar.gz` | Portable macOS (Intel) archive: built with a macOS 10.13 deployment target so it runs on older Intel Macs. |
| `latexml-oxide-X.Y.Z-x86_64-apple-darwin.tar.gz.sha256` | SHA-256 sidecar. |
| `latexml-oxide-X.Y.Z-x86_64-pc-windows-msvc.zip` | Windows (x86_64) archive: a single fully-static `latexml_oxide.exe` (`+crt-static`; static libxml2/libxslt/libkpathsea via `build_from_source`) — imports only core OS DLLs, no VC++ redistributable — plus the same `README.md`/`CHANGELOG.md`/`LICENSE`/`THIRD-PARTY-NOTICES` as the tarballs. Unzip and run; TeX Live or MiKTeX on PATH for host TeX resolution. |
| `latexml-oxide-X.Y.Z-x86_64-pc-windows-msvc.zip.sha256` | SHA-256 sidecar. |
| `THIRD-PARTY-NOTICES` | Aggregate license notices: hand-authored §1–4 (embedded TeX dumps; Perl-LaTeXML assets; the linked native libs incl. the vendored libmarpa/mimalloc and static-LGPL kpathsea) + the cargo-about Rust-crate appendix (§5) + the verbatim copyleft texts (§6) + the per-artifact source provenance for LGPL relinking (§7). Assembled once by the `notices` job and bundled byte-identically into every archive **and both `.deb`s** (the `.deb` gets it via `make_release.sh` swapping the path `cargo deb` reads, then reading the notices back out of the built package to prove it). The **container images** carry their own copy, generated by the Dockerfile's `notices` stage per-image — the CLI and cortex-worker link different feature graphs, so their §5 differs. |
| `BUILD-INPUTS` | The release's pinned build inputs, written by `prepare`: the toolchain (the exact stable), the `Cargo.lock` SHA-256, the bundled `ar5iv.css`'s tag, commit and SHA-256, the tag, the commit, the RC it reuses (if any) and `rustc -vV`. |
| `Cargo.lock` | The lockfile every leg built with (`--locked`). With `BUILD-INPUTS`, what a final reads back from its RC (`tools/check_rc_reuse.sh --fetch-release-inputs`) to reuse its inputs. |

The shipped `latexml_oxide` binary is fully self-contained — XSLT
stylesheets, CSS, JavaScript, and the RelaxNG schema tree are
embedded at build time (`include_str!` / `include_bytes!`). The format
dumps of **one TeX Live year** (2025) are also embedded, for a machine with no
TeX. They are NOT in git: `release.yml` first calls `release-dumps.yml`, one job
on the Ubuntu image, TeX Live packages (`tools/ci_apt_suite.txt`) and
`tools/make_formats.sh` of CI's Linux suite, whose `--init` runs must log no
Error or Fatal. Its artifact `embedded-dumps` holds
`{plain,latex}.YYYY.dump.txt`, `texlive.YYYY.version` and their `SHA256SUMS`;
**every** build leg (Linux x86_64 + aarch64, macOS arm64 + Intel, Windows
x86_64) downloads it into `resources/dumps/` and checks the sums and the year
before building (`tools/release_dumps.sh verify`), and the Linux `ci` jobs run
their tests on the same files. The dumps are OS/arch-agnostic text,
so all five binaries embed the exact same bytes. The year moves with the Ubuntu
image that both workflows name. Every leg builds with
`--profile maxperf` (`release.yml`), so each platform's download is one
optimized, self-contained artifact.

**The bundled ar5iv.css.** Release binaries also embed ar5iv-css's
`dist/ar5iv.min.css` as `ar5iv.css` (`--css=ar5iv.css --nodefaultresources`). Like
the dumps it is never committed: the one tracked input is the pin
`tools/ar5iv-css.pin` (tag, commit, SHA-256 of the file). `prepare` fetches it once
at the pinned commit with `tools/fetch_ar5iv_css.sh`, fails the release on a
SHA-256 mismatch, records the three values in `BUILD-INPUTS`, and hands it to the
five build legs and the CLI image as the `ar5iv-css` artifact (not `build-inputs`,
which the CI test legs also download), into the gitignored `resources/ar5iv-css/`;
`make_release.sh` verifies it again and `latexml_post/build.rs` embeds it behind an
MIT banner naming the release. `tools/release_smoke.sh` checks the written file
on every leg. A final reusing an RC's inputs refetches the same commit and falls
back to the full pipeline unless the RC's recorded SHA-256 equals the pin's (a pin
change is a `tools/` change, so it rules out reuse anyway). **To bump it**, after
an ar5iv-css release: set the three lines of `tools/ar5iv-css.pin` to its tag, the
tag's commit (`git -C ar5iv-css rev-parse <tag>^{commit}`) and
`git -C ar5iv-css show <tag>:dist/ar5iv.min.css | sha256sum`, then cut a new RC.
Dev and CI builds fetch nothing and lack it (`--css=ar5iv.css` there warns); a
local `make_release.sh` fetches it itself and leaves it in the checkout's
gitignored `resources/ar5iv-css/`, so later builds of that checkout embed it too
(harmless: it is used only on request). latexml-oxide's banner and notices say
2021-2027, as the pinned release's LICENSE does (from 0.9.6).

**Design requirement — portability.** A conversion must not *read* any of
latexml_oxide's *own* resources from disk during its main operation: the
binary carries them all and serves them from memory (XSLT/CSS/JS/schema via
the `embed:///` libxml2 input callback, format dumps via `include_str!`).
*Writing* files into the destination directory is expected and fine. This is
verified end-to-end: XSLT resolves with zero `.xsl` disk reads (`strace`),
and with no TeX tree and the dev-tree `resources/` moved aside it converts
from the embedded dumps (`tools/artifact_check.sh notex`). The host **TeX Live ecosystem is out of scope** —
reading `.sty`/`.cls`/`.tfm` from the user's texmf tree via `kpathsea` is
allowed and expected (see the runtime-dependency note below). See the
"Self-contained, portable binary" principle in
[`OXIDIZED_DESIGN.md`](../parity/OXIDIZED_DESIGN.md).

The churn-prone C libraries are STATICALLY linked, so only the platform's
core runtime stays dynamic:

- **Linux**: `libc`, `libm`, `libgcc_s`, `ld-linux` (the glibc family) —
  nothing else, so the binary runs on any glibc-2.35+ host regardless of its
  libxml2 SONAME (libxml2 2.14 moved `.so.2` → `.so.16`; a dynamically linked
  binary loads on only one side of that split).
- **macOS**: `libSystem` (plus `libiconv`).
- **Windows**: core OS DLLs only.

At *runtime* `select_kpaths` may still choose the subprocess-`kpsewhich` backend
where the linked-in kpathsea cannot serve the host (MiKTeX, whose file database a
static libkpathsea cannot read; MacTeX, which ships no libkpathsea); that works with
Homebrew TeX Live and MacTeX/BasicTeX alike and does not change the linkage.

TeX Live (`kpsewhich`, `pdflatex`) is required at runtime and not
bundled on any platform.

## macOS Gatekeeper & code signing

**Decision: ripgrep-style — ad-hoc signature only, NOT
notarized.** We deliberately do *not* enroll in the Apple Developer Program
or notarize the macOS tarballs. This matches ripgrep and the vast majority
of open-source Rust CLIs, and it is correct because of how Gatekeeper
actually works:

- **The "unidentified developer" prompt fires only on files carrying the
  `com.apple.quarantine` xattr**, which is set by *quarantine-aware* apps
  (browsers, Mail, AirDrop) — **not** by `curl`, `git`, or Homebrew. Our
  install instructions (`make_release.sh` release body) use `curl`, so the
  downloaded binary has no quarantine bit and Gatekeeper never prompts. A
  user who instead downloads the tarball *in a browser* will see the prompt;
  they clear it once with `xattr -d com.apple.quarantine <file>` or
  right-click → Open.
- **Code signing ≠ notarization.** A Developer ID signature alone no longer
  clears Gatekeeper for quarantined files (since Catalina); *notarization*
  (uploading to Apple's notary service) is what removes the browser-download
  warning. Both require the $99/yr program. We do neither.
- **arm64 needs *a* signature just to execute.** Apple Silicon kills any
  arm64 Mach-O without at least an ad-hoc signature. Because our macOS legs
  build **natively** (`macos-15` / `macos-15-intel`), the linker ad-hoc-signs
  automatically — but `strip` can invalidate that. So `make_release.sh`
  **re-applies an ad-hoc signature after strip** (`codesign --sign - --force`,
  dash = ad-hoc, no cert), and both macOS legs gate on
  `codesign --verify` (`verify code signature present` step). This costs
  nothing and prevents a `Killed: 9` regression.

**Primary macOS channel = Homebrew** (like ripgrep's homebrew-core). `brew`
strips quarantine, so a tap install is warning-free by construction — no
Apple Developer account, no notarization, aligned with the CC0 / public-domain
posture (a paid Apple identity would contradict the no-strings ethos, and
Homebrew removes the warning on the channel Mac users actually reach for). The
tap is `dginev/homebrew-tap`; its `./update-formula.sh X.Y.Z` reads the per-release
`.sha256` sidecars.

The bigger win: for a LaTeX converter the real setup friction is **TeX + the
graphics toolchain**, not the executable. The formula encodes the small
always-needed graphics tools as `depends_on`, so `brew install …` sets up the
whole runtime in one command, and caveats the (large, sometimes
already-present via MacTeX) TeX distribution rather than force-installing a
redundant copy. A tap lives in its own `dginev/homebrew-tap` repo as
`Formula/latexml-oxide.rb`:

```ruby
class LatexmlOxide < Formula
  desc "Rust port of LaTeXML — LaTeX to HTML/XML/MathML"
  homepage "https://github.com/dginev/latexml-oxide"
  version "X.Y.Z"                       # bump per release
  license "CC0-1.0"
  # 1:1 with the .deb's graphics Depends (imagemagick, mupdf-tools,
  # poppler-utils, ghostscript, dvisvgm) — all are real homebrew-core formulae.
  # `dvipng` (a .deb Depends) has NO standalone brew formula; on macOS it ships
  # only inside TeX Live / MacTeX, so it is covered via the TeX distribution
  # (caveats below), not a `depends_on` line.
  depends_on "dvisvgm"
  depends_on "ghostscript"
  depends_on "imagemagick"
  depends_on "mupdf-tools"
  depends_on "poppler"
  on_macos do
    on_arm do
      url "https://github.com/dginev/latexml-oxide/releases/download/#{version}/latexml-oxide-#{version}-aarch64-apple-darwin.tar.gz"
      sha256 "…"                        # from the .tar.gz.sha256 sidecar
    end
    on_intel do
      url "https://github.com/dginev/latexml-oxide/releases/download/#{version}/latexml-oxide-#{version}-x86_64-apple-darwin.tar.gz"
      sha256 "…"
    end
  end
  def install
    bin.install "latexml_oxide"
  end
  # TeX Live is the one heavy runtime dep. Caveat rather than `depends_on
  # "texlive"` so users with MacTeX/BasicTeX aren't forced into a redundant
  # ~5 GB brew copy. (Swap to `depends_on "texlive"` if you'd rather the
  # zero-TeX audience get a truly one-command setup.)
  def caveats
    <<~EOS
      latexml-oxide needs a TeX distribution at runtime (kpsewhich, pdflatex,
      and dvipng — TeX Live bundles dvipng, which has no standalone brew formula).
      Install one of:
        brew install texlive                 # Homebrew's (~5 GB, full TeX Live)
        # …or MacTeX / BasicTeX: https://tug.org/mactex/
      With MacTeX/BasicTeX, put /Library/TeX/texbin on PATH.
    EOS
  end
  test do
    # Runs the binary — also proves the (ad-hoc) code signature is valid,
    # since an unsigned/broken arm64 Mach-O is killed at exec.
    assert_match version.to_s, shell_output("#{bin}/latexml_oxide --version")
  end
end
```

`brew install dginev/tap/latexml-oxide` then gives Mac users a warning-free,
on-PATH, auto-upgradeable install with the graphics runtime already wired up —
the "easy start" the plain tarball can't match. Path to the front door
(`brew install latexml-oxide`, no tap): submit to **homebrew-core** once the
project clears its notability bar; until then the personal tap is the
pragmatic channel and the install guide should lead with it on macOS.

**If browser downloads ever become a support burden**, the upgrade is a
Developer ID sign + `xcrun notarytool submit --wait` job (needs the $99/yr
program + 5 GitHub secrets: base64 `.p12` cert, cert password, sign identity,
App Store Connect key/issuer). Note a **bare CLI binary cannot be
`stapler staple`d** (only `.app`/`.dmg`/`.pkg`), so notarization would rely on
Gatekeeper's *online* check unless wrapped in a `.pkg`. Not currently
warranted.

## Container images (GHCR)

Two images ship from a **single, unified root `Dockerfile`** selected with
`--target` (DRY: TeX Live, graphics tools, and the build toolchain are declared
once in shared `texbase` + `toolchain` stages; only the per-binary build command
and entrypoint differ):

- **`--target cli` → `ghcr.io/dginev/latexml-oxide`** — the plain `latexml_oxide`
  entrypoint plus a reproducible TeX Live + graphics environment, so a user
  needs no local TeX Live:
  ```
  docker run --rm -v "$PWD:/work" ghcr.io/dginev/latexml-oxide:X.Y.Z paper.tex
  ```
- **`--target worker` → `ghcr.io/dginev/latexml-oxide/cortex-worker`** — the
  turnkey CorTeX fleet harness (ZMQ, `cortex-worker-entrypoint.sh`; see
  `docker/README.md`).

Unlike the tarball/.deb (a prebuilt static binary), each image **builds its own**
binary from source and regenerates the kernel dumps against its own TeX Live, read
from disk via `LATEXML_DUMP_DIR` (the CLI's runtime-stage self-test converts a document
with no repo tree present and fails if the conversion builds a format). Both
link the system libxml2/libxslt/kpathsea
dynamically — static linkage is only for the portable tarball/.deb; inside a
fixed image the dynamic libs are always present.

`.github/workflows/docker.yml` is a **reusable workflow**. The normal path is
`release.yml`'s `containers` job calling it with `needs: release`, so images are built
only once the Release has actually published — `:latest` can never point at a version
with no downloadable release. It is also directly `workflow_dispatch`-able, and still
listens for `release: published` (the RC-draft path).

Each image is pushed by digest, then **run before it gets a tag** (`tools/container_smoke.sh`): `docker run`, the
entrypoint as PID 1, on a document with a PDF and an EPS figure must exit 0 with no Error and link both images, and
the CLI must load its prebuilt formats without building one. A failing image leaves an untagged digest and moves no
tag; `cli-merge` needs both architectures to pass.

> **Do not "simplify" this into a `release: published` listener.** The intuition that
> auto-publishing makes `published` fire on every release is backwards: release.yml
> publishes using **GITHUB_TOKEN**, and GitHub will not start a workflow from a
> GITHUB_TOKEN-authored event (recursion guard — only `workflow_dispatch` and
> `repository_dispatch` are exempt). The `published` path works for an RC precisely
> because a *human* clicks Publish. A release built that way goes green with no images
> at all. If images ever go missing, check this first.

> **Keep `!cancelled() && needs.release.result == 'success'` in the `containers` job's `if:`.** An `if:` with no
> status function gets an implicit `success()`, which is false when any ancestor job of the same file was skipped,
> transitively. A final that reuses its RC skips `ci` and `windows-ci`, so with a bare
> `!contains(...)` the job was skipped for 0.8.0 while `release` succeeded: a green run with no images (they were
> built afterwards by a `workflow_dispatch` with `latest` ticked). The same applies to any job added downstream of
> `release`. The skip stops at a call: the jobs of a called workflow read their own file's `needs:`, so a job skipped
> in `release.yml` does not skip `docker.yml`'s (their `!cancelled()` is a precaution). The other way round, a job
> skipped inside a called workflow may count for the caller's jobs below it, so those below `dumps`, whose workflow
> has such jobs, name their needs' results. `verify-images` then fails the run unless `containers` succeeded and both
> images carry the tag.

**The `:latest` contract.** `docker.yml` only moves `:latest` when passed
`latest: true`, which `release.yml`'s `containers` job does for a final tag whose release published, and a
dispatch does only when `latest` is ticked (the recovery path for a final whose images are missing). Every other path (dispatch, RC publish) pushes
`:X.Y.Z` and logs `:latest NOT moved`. This is deliberate: tagging `:latest`
unconditionally would let **rebuilding an older tag drag `:latest` backwards** and
an RC publish hand `:latest` to a prerelease. If you rebuild
the current newest release and *do* want `:latest` moved, tick the dispatch's
`latest` checkbox.

The CLI is multi-arch (amd64 + arm64) on **native runners** — no
QEMU emulation of the fat-LTO compile — merged into one manifest list tagged
`:X.Y.Z` + `:latest`; the worker is amd64-only (x86_64 fleet). The first push of
each package creates it private — make it public once in the repo's package
settings.

## Release procedure

1. **Bump the version** in `latexml_oxide/Cargo.toml`:

    ```toml
    [package]
    version = "X.Y.Z"   # was: X.Y.(Z-1)
    ```

   **Bump every sibling crate that changed since the last release too**, with
   honest 0.x semver (minor = API-affecting, patch = internal-only), and update
   every intra-workspace `path`+`version` pin (`latexml_oxide` and inter-crate).
   crates.io is immutable, so an unbumped changed sibling makes `cargo publish
   --workspace` publish the top crate against stale siblings. `cargo set-version`
   (cargo-edit) automates the cascade; verify with `cargo metadata` + `cargo check
   --workspace` (`.claude/skills/next-release/SKILL.md` step 1).

2. **Add a CHANGELOG entry** at the top of `CHANGELOG.md`:

    ```markdown
    ## [X.Y.Z] (theme summary)

    One line on the cycle. In short:

    - **…headline…** (four to six, one line each)

    Every change … is listed in [`docs/release/CHANGES_vX.Y.Z.md`](docs/release/CHANGES_vX.Y.Z.md).

    <details>
    <summary><b>Highlights</b></summary>

    - **…headline…** one or two sentences, a measured figure with its basis.

    </details>

    <details>
    <summary><b>Upgrading from X.Y.(Z-1)</b>: …</summary>

    - …each default, option, output or API change a user must act on…

    </details>
    ```

   The release page shows the short list; the highlights and the upgrade notes fold into `<details>` blocks. Keep a
   blank line after each `<summary>` and before each `</details>`, or GitHub renders the Markdown inside as plain
   text.

   No date in the heading. The section is a curated
   summary of at most ~100 lines: the headlines of the whole release
   cycle, read across the commit history and the version's changelog entries (a long campaign may have merged as one
   entry), then the upgrade notes. A fix landing between the release candidates and the final tag adds a line to the
   summary only when it changes a headline or an upgrade note; `CHANGELOG.md` gets only the release's summary at its
   tag.

   **Changelog entries.** A pull request never edits a `CHANGES_vX.Y.Z.md`: it adds its detailed entry as a new file,
   `docs/release/unreleased/<YYYY-MM-DD>-<slug>.md`: the day it was written, and the branch's slug — its name after the
   last `/`, lowercased, any character outside `[a-z0-9._-]` written as `-` (`pk/PARANOIDIN` gives `paranoidin`). No other
   pull request touches that path, so any number of pull requests from the same base merge cleanly, in any order. The
   file holds the entry exactly as it will stand in the list — `  - **Title.** body`, continuation lines indented by 4,
   several entries separated by a blank line — with no heading and no relative link (the fold moves the text up a
   directory). A correction is a new file, or an edit after the fold, never an edit to another pull request's file.
   `docs_tree::changelog` (`latexml_oxide/tests/cluster_cli.rs`, run on docs-only diffs too) checks the files, and each
   CHANGES group states its entry count, so a pull request that adds to a group instead fails it.

   **Registry entries.** The two numbered registries, `docs/parity/OXIDIZED_DESIGN_DIVERGENCES.md` (`### N. Title`) and
   `docs/parity/KNOWN_PERL_ERRORS.md` (`## N. Title`), take new entries the same way: each is its own file,
   `docs/parity/unreleased/OD-<N>.md` or `KPE-<N>.md`, holding the entry exactly as it will stand at the end of its
   registry, its first line the entry's heading and its relative links read from `docs/parity/`. The number is one the
   main session reserved (`tools/perfect_kernel/next_entry_numbers.sh` reads the registries, these files and every open
   pull request's head); two pull requests taking one number add the same path, so the second to merge conflicts
   instead of landing a duplicate. Only new entries take a file: extending or correcting an existing entry stays an
   edit in its registry. `tools/lint.sh` fails on an `OD #N` citation that resolves to no entry or entry file, so a
   number reserved but not yet in a file is written `OD N`.
   `docs_tree::registries` checks the names (`^(OD|KPE)-[1-9][0-9]*\.md$`), that the first line is the file's number
   at the registry's heading level, that no other heading of that level or above stands outside a code fence, and that
   no number is defined twice across the registry files and the entry files (OD across every `OXIDIZED_DESIGN*.md` and
   the math file, whose own numbers collide by value with the divergences' `#7`-`#63` on purpose; the math file is
   parked and takes no entry files).

   **The fold.** The release-prep pull request of each candidate folds the files into the version's list, and so does
   the promotion pull request when entries landed after the last candidate:

    ```bash
    LATEXML_FOLD_CHANGES=X.Y.Z-rcN cargo nextest run -p latexml --test cluster_cli --run-ignored only \
      -E 'test(=docs_tree::changelog::fold_unreleased_entries)'
    ```

   It writes them, newest first, as a counted `### X.Y.Z-rcN` group (`### X.Y.Z` at the promotion) at the top of
   `## Changes` in `docs/release/CHANGES_vX.Y.Z.md` — creating that file for a new version, which then gets its row in
   `docs/README.md` — and removes them, keeping `.gitkeep`; `LATEXML_FOLD_CHANGES=preview` with `--no-capture` prints
   the group instead; entries of one day fold in reverse name order, and a run with no changelog entry files refuses.
   The same run appends the registry entry files to the end of their registry, in number order, each after a blank
   line as the registries separate their entries, and removes them (the preview lists their headings). Every file is
   checked first, and a registry entry whose number is already a heading in any OD file (the math file included) or
   in KNOWN_PERL_ERRORS.md stops the run before anything is written. The CHANGES file and the registries are written
   before any entry file is removed: if the removal stops part-way, delete the folded files by hand (a second run
   refuses, the group being there already). Commit the result. `tools/check_rc_reuse.sh` accepts the promotion's
   deletions under `docs/release/unreleased/` and `docs/parity/unreleased/`, so a fold there still reuses the release
   candidate's binaries.

   `tools/make_release.sh` slices this section (from `^## [X.Y.Z]` to the next
   `## [` heading) into the GitHub release body; an `X.Y.Z-rcN` tag falls back to
   the `X.Y.Z` section, and a missing section to a plain link to the full
   changelog.

3. **Sanity-check the release build locally** (catches build-script,
   `cargo-deb` metadata, and embedded-resource regressions before they
   reach CI):

    ```bash
    cargo install cargo-deb     # one-time per developer
    bash tools/make_release.sh
    ```

   On success the script prints the artifact paths and their SHA-256
   hashes. On Linux it produces the tarball + `.deb` (+ sidecars) and the
   shared `RELEASE_BODY.md`; spot-check the `.deb`:

    ```bash
    dpkg-deb -I target/release-artifacts/latexml-oxide_X.Y.Z-1_amd64.deb
    dpkg-deb -c target/release-artifacts/latexml-oxide_X.Y.Z-1_amd64.deb
    ```

   The macOS leg is produced by CI's `build-macos` job, not this local
   Linux dry-run. To dry-run it on an Apple Silicon Mac (no `.deb`, no
   release body — that's emitted only on Linux):

    ```bash
    RELEASE_TARGET=aarch64-apple-darwin bash tools/make_release.sh
    ```

4. **PR, merge, tag.** Every repo edit goes through a branch and a PR — never a
   direct push to `main`. The release-prep PR carries the bumps and the
   CHANGELOG (first as `X.Y.Z-rcN`; the promotion to `X.Y.Z` is a second, tiny
   PR that also refreshes the `VERSION=` samples and `latexml = "X.Y"` library
   snippet in `docs/INSTALL.md`). Once the
   PR is merged and green, tag the merged commit. Tag format is bare `X.Y.Z` — no
   `v` prefix — matching the existing tag history.

    ```bash
    git tag -a X.Y.Z -m "…" <merged-sha>
    git push origin X.Y.Z
    ```

5. **Watch the workflow.** `Release` on the Actions tab. `prepare` comes first, then `dumps`
   (the one embedded TeX Live year), `notices` (assembles THIRD-PARTY-NOTICES
   once, handed to every leg) and `texlive-compat` (the TeX Live gate, below). Beside each other then:
   `build-linux-x86_64` (`ubuntu-22.04`: tarball, `.deb`, and the text of the release page) ‖
   `build-macos` (Apple Silicon, `macos-15`) ‖
   `build-macos-intel` (Intel, `macos-15-intel`) ‖ `build-linux-arm64`
   (`ubuntu-22.04-arm`) ‖ `build-windows` (`windows-latest`) ‖ `windows-ci` (the
   full Windows test suite, `windows-ci-manual-trigger.yml` called with
   `require_guards: true`: 3 required shards + 8 `perfect_kernel_*` guard shards,
   every one must pass; needs `prepare` alone) ‖ `ci` (the full `CI.yml` suite on Linux and macOS,
   `full: true`, its Linux jobs on the dumps the binaries embed) → `windows-tex` (the shipped `.exe` with TeX Live)
   → `release` → `containers` (final tags only; see "Container images (GHCR)") → `verify-images`.

   **`release` builds nothing.** It waits for every job above, collects the five legs' files, compares each with the
   `.sha256` its leg took (`tools/release_assets.sh`, which also wants the page's text, and `BUILD-INPUTS` of this tag
   and this `Cargo.lock`) and attaches the **17** assets; it alone may write to the repository. It publishes only when
   every one of them succeeded, except that a final that reuses its RC skips `ci` and `windows-ci`, and an RC does not
   need `windows-tex` to succeed. In a release a job of `ci` that was skipped fails `ci` (`CI success`), but for `docs-guards`, which runs on docs-only diffs alone. `tools/check_workflows.py` (in lint)
   tries every result of every job against both.

   **Time.** A rehearsal on `main` (2026-12-22, `04e1882a3e2`) took 74 minutes; 0.8.1-rc2, whose `release` job still
   built the x86_64 files, took 83. The longest leg is the build of the Windows test archive (58 minutes, then 15 for
   its shards); the Intel-macOS build on the slower `macos-15-intel` runner took 39 (120 allowed), the Windows artifact 26
   and `windows-tex` 15 after it (about an hour more when no TeX Live is cached for Windows), Linux 12.

   **The TeX Live gate** (`texlive-compat.yml`) runs this tree's binary in the containers of the five newest TeX Live
   years (`ghcr.io/tkw1536/texlive-docker:YYYY`, currently 2022–2026), with `tools/texlive_compat.sh`: both `--init`
   runs with no Error or Fatal, then `artifact_check.sh tex` (step 6). Only `release` waits for it, so a failing year
   stops the publication, not the builds. It also runs weekly and by hand. A new year is added there and in CI.yml's
   `TEXLIVE_NEWEST_SUPPORTED`.

   Weekly, and by hand, the same workflow runs **the full test suite** on 2022, 2023, 2024 and 2026, the years CI's Linux
   jobs leave out, and compares each year's failures with `tools/texlive_compat_known.<year>.txt`
   (docs/BUILDING.md, "The test suite on another TeX Live year"). A release does not run it yet. **What turns it on:** when
   the four lists hold no test and a weekly run is green, add `full_suite: true` to the `with:` of `texlive-compat` in
   `release.yml`. From then on an unlisted failure on any of these years stops the publication; list no test again. A failure
   that was the runner's: run that share again, `gh run rerun --job <id of "Suite on TeX Live YEAR (k/3)">` (the report names
   the share and follows it); the report's own job alone reads the same results again.

   **Rehearse it without a tag:** `gh workflow run release.yml --ref <branch> -f tag=X.Y.Z-rcN`, with the version in
   that branch's `latexml_oxide/Cargo.toml`, runs all of the above but the publish step, `containers` and
   `verify-images`: only a pushed tag reaches those. Its summary shows the files and the page the release would have.
   A tag without a `-` rehearses a final. For the dumps, the CI suite on them and the TeX Live gate alone:
   `gh workflow run release-dumps.yml --ref <branch> -f rehearse=true`.

6. **A final tag auto-publishes; an RC stays a draft.** For a bare `X.Y.Z` tag
   the workflow publishes a **public** Release directly (`release.yml` sets
   `draft: false` for a tag without a `-`), so a tag push is the last manual
   step. An `X.Y.Z-rcN` tag publishes a **draft** prerelease, which stays
   unpublished until the manual publish in "Publishing an RC for external
   download" above. This is safe because every asset is gated in-CI before publish:
   static-linkage checks (`ldd`/`otool`/`dumpbin`), the size budget, a code-signature
   + `--version` launch smoke on both macOS legs, and on all five legs
   `tools/artifact_check.sh <binary> notex resources/dumps`: with no TeX reachable
   (`env -i`, `PATH=/nonexistent`, `TEXMFCNF=/nonexistent`, a fresh home and temp
   dir, the dev-tree `resources/` moved aside) the shipped binary must load the
   format dump embedded in it (`Info:latex_dump:embedded using embedded TL<Y>`, then
   `Loaded N entries from <embedded TL<Y>>` with 0 errors, and plain's), the dump it decompresses
   must match `resources/dumps/latex.<Y>.dump.txt`, and `hello.tex`,
   `tools/notex_smoke.sh`'s article and `tools/artifact_check/expl3_ltcmd_hooks.tex`
   must convert with no Error or Fatal and keep their text; it then runs
   `tools/release_smoke.sh` (`resources/` moved aside, the bundled ar5iv.css). A
   Warning in the hello or expl3 conversion fails it (row NOTEX-L3BACKEND). The two Linux
   legs also run `artifact_check.sh <binary> tex`, report-only on ubuntu-22.04's TeX
   Live 2021: with a fresh `LATEXML_FORMAT_CACHE` the first conversion builds the
   plain and latex formats for the tree and loads them, neither embedded one
   (no `Warning:dump:build_failed`), and a raw-package
   document (`tools/artifact_check/raw_package.tex`, raw xparse.sty and expl3.sty)
   loads it with no "Mismatched LaTeX support files". Two "format path" lines, also in the
   run's summary, say what each format was loaded from. `windows-tex` runs the same `tex` check on
   the Windows `.exe` with TeX Live 2026: a final needs it, while an RC reports a failure and still drafts. Every check prints a
   `PASS`/`FAIL`/`NOTE` line; a `FAIL` fails the step. Plus CI.yml's macOS test job
   covers arm64 conversion paths on the same arch. If a published asset is later found broken, use *Failure
   recovery* below. (To re-add a human review gate, set `draft: true` and
   publish manually.)

   > Coverage note: the **Intel-macOS** asset (`…-x86_64-apple-darwin.tar.gz`)
   > is built on `macos-15-intel`, which no CI test job exercises — its only
   > automated gate is the launch/signature smoke. If you have an Intel Mac,
   > a periodic spot-check of a real conversion there is worthwhile.

7. **Check the page-render fleet on the published macOS and Windows binaries.**
   After an RC is published, dispatch `release-platform-check.yml` (`gh workflow
   run release-platform-check.yml -f tag=X.Y.Z-rcN`; with no `tag` it checks the
   newest published release). On `macos-15`, `macos-15-intel` and `windows-latest`
   it downloads the release asset, verifies its checksum, runs
   `tools/artifact_check.sh <binary> notex` (the tag's own copy; a tag before it runs
   `tools/release_smoke.sh` alone) and `tools/render_platform_check.sh`. The latter
   converts an 80-section split document three ways: with the automatic fleet, serially (`LATEXML_RENDER_JOBS=1`),
   and with the fleet again over the first run's output, so `writer::Staged`
   renames land on existing files. It requires byte-identical sites, an engaged
   fleet, no abandoned fleet and no Error. The fleet otherwise runs only in Linux
   measurements and in CI tests. If a platform fails, default the fleet to serial
   there before the final tag. The dispatch also runs `artifact_check.sh tex` (the tag's own copy) on the
   Windows binary with TeX Live 2026, required, and on the Linux one on `ubuntu-22.04` with its TeX Live 2021, report-only.

8. **After a final ships, remove its candidates' Release entries; keep their tags.**
   Once `X.Y.Z` is published, delete each `X.Y.Z-rcN` Release (`gh release delete
   X.Y.Z-rcN --yes`, without `--cleanup-tag`): the Releases page then lists finals and
   the current cycle's candidates only, while the tags keep the history the docs and
   workflow comments name.
   Never before the final is out: `release-prepare.yml` builds the final from the
   last RC's `Cargo.lock` and `BUILD-INPUTS` Release assets
   (`tools/check_rc_reuse.sh --fetch-release-inputs`), and testers download the RCs.

## Failure recovery

* **Workflow fails before publishing.** Fix the underlying issue,
  delete the tag (`git tag -d X.Y.Z && git push origin :refs/tags/X.Y.Z`),
  push the fix, re-tag.

* **Workflow publishes a broken release.** Don't reuse the tag. Bump
  to `X.Y.(Z+1)` and start over — the deleted-then-replaced tag flow
  is confusing for downstream installers that may have already cached
  the broken assets.

* **`make_release.sh` rejects the tag: it is not `Cargo.toml`'s version.**
  This means you tagged before bumping (or rehearsed another version's tag). Delete the tag, land the
  `latexml_oxide/Cargo.toml` bump by PR, and re-tag the merged commit.

* **`build-macos` OOMs / times out.** The fat-LTO `maxperf` link is the
  RAM peak; the free-tier `macos-15` runner is only 7 GB. If it OOMs,
  move that leg to a larger runner (`macos-15-xlarge`, paid) or relax the
  macOS leg's `codegen-units` for the link step. Do **not** drop the
  whole macOS asset silently — a missing target is a regression.

## Extending the workflow

* **New target triple.** Native binaries are never cross-OS, so each new
  triple is its own native build leg, not a cross-compile. Add a job in
  `.github/workflows/release.yml` modeled on `build-macos` (right runner,
  platform deps, dump download, `RELEASE_TARGET=<triple> bash
  tools/make_release.sh`, `artifact_check.sh`, upload artifact), then add the
  job to the `release` job's `needs:` and `if:`, collect its artifact there and
  name its files in `tools/release_assets.sh`, the list that is published.
  `tools/check_workflows.py` reports a step left out.
  `tools/make_release.sh` already accepts `RELEASE_TARGET` and derives
  per-OS behavior (strip flags, `.deb` only on Linux, sha256 tool); it
  builds **natively** (no `--target`), so `RELEASE_TARGET` must match the
  runner's host arch. For a macOS universal binary, `lipo`-merge the
  `build-macos-intel` (`macos-15-intel`) slice with the arm64 slice before
  staging.

* **Skip the .deb**: comment out the `cargo deb …` block in
  `tools/make_release.sh` and drop the `.deb` files from
  `tools/release_assets.sh` and the Linux legs' upload steps.

* **Embed additional resources**: add `include_str!` / `include_bytes!`
  hooks at the call site, then refresh the smoke test
  (`latexml_oxide/tests/001_single_binary_smoke.rs`) to assert the
  new asset appears.
