#!/usr/bin/env python3
"""Audit the shipped crate tree for native (C/C++/asm) code that cargo-deny cannot see.

WHY THIS EXISTS
---------------
cargo-deny and cargo-about both reason over crate *manifests*. A `-sys` crate that
compiles vendored C reports only its Rust wrapper's `license =` field, so the native
library's real copyright holder and terms never appear in any automated audit. This is
not hypothetical: libmarpa statically linked MIT (Kegler) *and* LGPL-3.0/LGPL-2.1
(libavl, GNU obstack) code into every binary this project ever shipped, attributed
nowhere, while `cargo deny check licenses` reported "licenses ok" the whole time.

So this script audits the thing manifests cannot express: which shipped crates actually
compile or link native code. Every hit must be listed in AUDITED below with a reason.
A new one fails the build until a human looks at what it compiles and attributes it.

A version *bump* of an already-audited crate also fails by default -- a bump can swap the
vendored library wholesale -- UNLESS a recorded FINGERPRINTS sha proves the crate's native
source is byte-identical, in which case the hand verdict provably still holds and the bump
auto-accepts. Because the lockfile is gitignored, CI re-locks to the newest compatible patch
on every run; the fingerprint is what stops an identical-code patch bump (e.g. cc 1.4.3 ->
1.4.4) from reddening unrelated PRs while still failing on any genuine native-code change.

This is a *tripwire, not an oracle*: it tells you a crate pulls in native code and must
be checked by hand. It cannot read licenses out of a tarball.

Cross-check: docs/release/LICENSE_INVENTORY.md D.2 (the hand-audit table) and
THIRD-PARTY-NOTICES section 3 (the attributions themselves).

Usage:  python3 tools/audit_vendored_natives.py [--verbose]
Exit:   0 = every native-code crate is audited; 1 = an unaudited crate appeared.
"""

import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

# Everything here is anchored to the repo, never to the cwd. Both halves of this
# script have now been caught trusting the cwd, and both times the result was a
# confident green over a subset of the truth:
#   * RESOURCE_ROOTS was relative, so from any other directory rglob yielded nothing
#     and the script printed "ok resources/RelaxNG/svg/ (0 file(s))" -- exit 0 having
#     scanned no files at all.
#   * `cargo tree`/`cargo metadata` inherited the cwd, so running one directory down
#     resolved a DIFFERENT manifest: libmimalloc-sys (whose vendored C is (c) Microsoft
#     while its wrapper LICENSE.txt names Octavian Oncescu -- the exact case NOTICES 3.4
#     exists for) dropped out of the tree, the gate printed "OK: all 4 native-code crates
#     are audited", exited 0, and listed the disappearance as a "stale" entry inviting
#     someone to delete its attribution.
# That second one is the libmarpa path-prefix bug reincarnated. The lesson both times:
# a gate that reports success for work it never did is worse than no gate.
REPO_ROOT = Path(__file__).resolve().parent.parent
MANIFEST_ARGS = ["--manifest-path", str(REPO_ROOT / "Cargo.toml")]

# The feature sets we PUBLISH. Audit exactly what we ship -- no more, no less.
#
# There is more than one graph, and auditing one while calling the result "the shipped
# tree" is how libzmq hid: `cortex_worker` (published in the cortex-worker container
# image) is built `--features cortex`, which pulls zmq-sys -> zeromq-src, a crate that
# statically compiles 276 vendored LGPL-3.0 C++ files. It is absent from the
# runtime-bindings graph, so a gate that only ever looked there reported "all crates
# audited" while the notices described libzmq as dynamically linked MPL-2.0. Every
# graph we publish gets audited; the union must be covered by AUDITED.
# gen_notices.sh already had this shape (NOTICES_CARGO_FEATURES) -- the tripwire didn't.
#
# RELEASE_EXTRA_FEATURES (release.yml passes `kpathsea-build-from-source` on the
# Windows leg) is folded in rather than ignored: it is part of what we publish, and a
# per-target feature that pulled in a native crate would otherwise be invisible here.
# It adds no crates today (verified: same graph with and without) -- the point is that
# it cannot start to without this gate noticing.
SHIPPED_GRAPHS = {
    "downloads (latexml_oxide: tarballs, .zip, .deb)": [
        "--no-default-features",
        "--features",
        "runtime-bindings,kpathsea-build-from-source",
    ],
    "cortex-worker container image (cortex_worker)": [
        "--no-default-features",
        "--features",
        "cortex",
    ],
}

# The triples we actually publish (docs/release/RELEASING.md "What ships in a release";
# the build legs in .github/workflows/release.yml). KEEP IN SYNC when a target is added.
#
# Neither default nor `all` is right here. `cargo tree` defaults to the HOST target, so
# an ubuntu-only gate (CI `lint`, the release `notices` job) never sees the
# cfg(windows)/cfg(target_os="macos") crates that our Windows and macOS artifacts link
# -- fail-open. `--target all` overshoots the other way, dragging in wasm/haiku crates
# we never distribute, and a gate that cries wolf gets switched off. Measured here:
# 110 host / 143 all / 116 across these five.
RELEASE_TARGETS = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
]
TARGET_ARGS = [arg for t in RELEASE_TARGETS for arg in ("--target", t)]

# Crates whose native code has been audited by hand. Keep in sync with
# LICENSE_INVENTORY.md D.2. A crate here is NOT necessarily a licensing problem --
# it means someone checked what it compiles and recorded the answer.
def _audited_versions(entry):
    """An AUDITED version field is a single version or a tuple of them."""
    return entry if isinstance(entry, tuple) else (entry,)


AUDITED = {
    # ---- Crates whose native code REACHES A SHIPPED BINARY. These drive disclosures.
    "zeromq-src": ("0.2.6+4.3.4",
        "Vendors libzmq 4.3.4 (277 C/C++ files) and compiles it into cortex_worker: "
        "cc::Build::new().cpp(true) + 'cargo:rustc-link-lib=static=zmq'. NOT in "
        "latexml_oxide -- reached only via --features cortex, so it is disclosed for "
        "the cortex-worker image only. Its vendor/COPYING(.LESSER) are GPL-3.0 + "
        "LGPL-3.0 -- NOT the MPL-2.0 that zeromq.org advertises, which arrived only "
        "AFTER 4.3.x. Verified against the built binary: `ldd cortex_worker` shows no "
        "libzmq.so, yet ZeroMQ's own C++ source names are inside it. libzmq's "
        "static-linking exception relieves LGPL-3.0 s4/s5 and GPL-3.0 s6, so this owes "
        "attribution but NO relink. THIRD-PARTY-NOTICES 3.1.",
    ),
    "zmq-sys": ("0.12.0",
        "The Rust binding; declares 'MIT/Apache-2.0', which covers itself and NOT the "
        "libzmq its build script compiles. `links = \"zmq\"` + a vestigial "
        "[package.metadata.system-deps] read as 'links a system library', but "
        "build/main.rs is 16 lines with no branch and unconditionally invokes "
        "zeromq_src -- there is no system-linking path. See zeromq-src above.",
    ),

    # ---- Build-tooling and test fixtures: native files present, NOT linked into any
    # shipped binary, so no disclosure is owed. Each verdict verified by looking at the
    # file, not at the name. Recorded so the gate stays loud on substance and quiet here.
    "cc": (("1.4.0", "1.4.2", "1.4.3", "1.4.4", "1.8.0"),
        "src/detect_compiler_family.c -- a probe compiled to identify the host "
        "toolchain, never linked into our binary. The crate itself is pure Rust. "
        "Re-verified at 1.4.0: still the only non-Rust file in the crate, and still "
        "nothing but #ifdef/#pragma message lines, so it emits diagnostics and no "
        "object code. 1.4.0 -> 1.4.2 diffed 2026-08-12: detect_compiler_family.c "
        "byte-identical, still the only native file, license MIT OR Apache-2.0 "
        "unchanged. 1.4.2 -> 1.4.3 diffed 2026-08-14: detect_compiler_family.c "
        "byte-identical (sha 97ca4b021495), still the only native file, license "
        "MIT OR Apache-2.0 unchanged. 1.4.3 -> 1.4.4 verified 2026-08-21: "
        "detect_compiler_family.c still the ONLY native file, sha256 unchanged "
        "(97ca4b021495611e828becea6187add37414186a16dfedd26c2947cbce6e8b2f), "
        "license MIT OR Apache-2.0 unchanged. 1.4.4 -> 1.8.0 verified 2026-10-13: "
        "detect_compiler_family.c byte-identical; one new native file, "
        "src/detect_cpp_stdlib.cpp (tool.rs:452 include_bytes!), the same probe shape "
        "for the C++ standard library: an #include <cstddef> and one #ifdef/#pragma "
        "message, so diagnostics only, no object code, never linked; license MIT OR "
        "Apache-2.0 unchanged.",
    ),
    "walkdir": (("2.5.0", "2.5.1"),
        "compare/nftw.c -- a benchmark comparison against C's nftw(3), not built. 2.5.0 -> 2.5.1 "
        "verified 2026-11-21: nftw.c byte-identical (sha256 6b900b0ac78ce8ece199...), still the only "
        "native file, no build.rs; license Unlicense/MIT unchanged.",
    ),
    "nix": (("0.31.3", "0.32.0"),
        "test/test_kmod/hello_mod/hello.c -- a Linux kernel-module test fixture, not built "
        "(0.32.0: the same one native file, byte-identical; FINGERPRINTS below); zip 9 depends on "
        "nix only on macOS and the BSDs (zip-9.0.3 Cargo.toml:263, zip-9.5.1 :275, feature \"fs\"), "
        "so no Linux build compiles nix at all; license MIT.",
    ),
    # Both versions audited: the same uncompiled reference/*.cpp shape.
    # (A tuple lists every audited version — needed because the lockfile is
    # gitignored, so different machines/CI can resolve different compatible
    # versions during a release window and the audit must hold on all of them.)
    "ar_archive_writer": (("0.5.2", "0.5.3"),
        "reference/*.cpp -- LLVM's originals kept beside the Rust reimplementation for "
        "reference; not compiled, not linked.",
    ),
    "libloading": ("0.8.9",
        "tests/nagisa{32,64}.dll -- test fixtures.",
    ),
    "system-deps": ("6.2.2",
        "src/tests/lib/libteststatic.a -- a test fixture.",
    ),
    "clang-sys": ("1.9.1",
        "links = \"clang\": libclang is loaded by bindgen at BUILD time. No libclang "
        "code enters our binary. Re-verified at 1.9.1 (2026-07-29): file inventory "
        "identical to the audited 1.8.1 apart from an added Cargo.lock, license still "
        "Apache-2.0, links key unchanged, and build.rs compiles no C (no cc::Build). "
        "The only native-ish file is tests/header.h, a test fixture.",
    ),
    "prettyplease": ("0.2.37",
        "links = \"prettyplease02\" is the cargo version-lock trick, not a native "
        "library: zero native files, build.rs is pure Rust.",
    ),
    "rayon-core": ("1.13.0",
        "links = \"rayon-core\": same version-lock trick. Its build.rs says so outright "
        "-- \"we're not *actually* linking\".",
    ),
    "pericortex": ("0.2.9",
        "Ours (dginev). The 'vendored archive' is 1508.01222.zip, an arXiv test paper "
        "-- data, not code. 0.2.9 re-checked 2026-10-20: no build.rs, no native source, "
        "the same zip byte for byte; the diff is Rust only (harness.rs fleet RSS helper).",
    ),

    # The dginev/marpa fork's sys crate, published to crates.io as
    # `libmarpa-asf-sys` (the upstream `libmarpa-sys` name is taken). Registry-
    # sourced now (was a git dep); consumed via the `package = "marpa-asf"` alias.
    # 0.3.1 (published on crates.io) builds marpa_obs.c from its own modified
    # copy; 0.3.0 (verbatim) is no longer resolved.
    "libmarpa-asf-sys": ("0.3.1",
        "Vendors libmarpa 8.6.2 as a tarball, built with one modified file: c/marpa_obs.c "
        "(GNU obstack, LGPL-2.1+; 16 KiB chunks and a per-thread chunk cache, the change "
        "recorded in its header) replaces the tarball's copy. From 0.3.1 the manifest "
        "declares '(MIT OR Apache-2.0) AND MIT AND LGPL-2.1-or-later AND LGPL-3.0-or-later': "
        "marpa.c/marpa_ami.c/marpa_codes.c are MIT (c) Jeffrey Kegler; "
        "marpa_avl.c/marpa_tavl.c are LGPL-3.0+ (Ben Pfaff's libavl); "
        "marpa_obs.c is LGPL-2.1+ (GNU obstack), its modified source shipped in the crate. "
        "Attributed in THIRD-PARTY-NOTICES 3.3; static LGPL link -> relink note 3.5."
    ),
    "libmimalloc-sys": ("3.7.3",
        "Official Microsoft mimalloc crate (github.com/microsoft/mimalloc). Vendors "
        "mimalloc C 3.7.3 (MI_MALLOC_VERSION 30703) compiled via cc::Build from "
        "mimalloc/src/static.c; MIT ((c) 2018-2025 Microsoft Corporation, Daan Leijen; "
        "mimalloc/LICENSE). Attributed in THIRD-PARTY-NOTICES 3.4."
    ),
    "kpathsea_sys": ("0.2.3", 
        "Links libkpathsea (LGPL-2.1+), fetched at build time at KPSE_REF -- no "
        "license file in the crate to scan. STATICALLY linked on every release leg: "
        "Linux + macOS via tools/build_static_kpathsea.sh, Windows via kpathsea_sys "
        "build_from_source. (The subprocess-kpsewhich backend is a RUNTIME fallback "
        "-- e.g. MiKTeX -- not a build-time one, so it does not avoid the static "
        "link.) Attributed in THIRD-PARTY-NOTICES 3.2; static LGPL -> relink 3.5."
    ),
    "libxml": (("0.3.21", "0.3.22", "0.3.23", "0.3.24", "0.3.25", "0.3.26", "0.3.27", "0.3.28"),
        "Binds libxml2 -- (c) Daniel Veillard, MIT -- whom the crate's own 'MIT' "
        "field does not name as holder. Linked via pkg-config + rustc-link-lib "
        "rather than compiled here, and STATIC on every release leg "
        "(tools/build_static_libxml.sh, built --without-zlib/lzma/icu so nothing else "
        "comes with it). Permissive, so no relink duty. Attributed in NOTICES 3.1. "
        "0.3.19 -> 0.3.21 diffed 2026-08-02 (crates.io tarballs): pure-Rust wrapper "
        "changes only (set_linked visibility, get_namespaces array free); build.rs "
        "still link-only, zero cc::Build, no native files, license field 'MIT' "
        "unchanged. 0.3.21 -> 0.3.22 diffed 2026-10-13 (registry sources): build.rs "
        "and src/wrapper.h (the bindgen header) byte-identical, Rust-only changes "
        "(the HTML well-formedness error handler removed from c_helpers.rs), license "
        "field 'MIT' unchanged. 0.3.22 -> 0.3.23 diffed 2026-10-31 (git tags v0.3.22..v0.3.23 "
        "of KWARC/rust-libxml, our release): build.rs and src/wrapper.h byte-identical, no C "
        "source, Rust-only changes (xpath::Expression, Node::with_property, the wrapper's "
        "stack name copies and in-place value reads), license field 'MIT' unchanged. "
        "0.3.23 -> 0.3.24 diffed 2026-11-15 (registry sources): src/wrapper.h byte-identical; "
        "build.rs still link-only (the pkg-config probe factored into a function, now also "
        "MSVC's fallback when vcpkg finds no libxml2; pkg-config a build-dependency on every "
        "target), zero cc::Build, no C source; Rust-only changes (the borrowed read-only "
        "API: RoNode reads, Document::wrap_readonly), license field 'MIT' unchanged. "
        "0.3.24 -> 0.3.25 diffed 2026-11-23 (registry sources): build.rs and src/wrapper.h "
        "byte-identical, no C source, Rust-only changes (cached wrappers of nodes libxml2 "
        "frees read as Node::null(), linking refusals return errors), license field 'MIT' "
        "unchanged. 0.3.25 -> 0.3.26 diffed 2026-11-24 (registry sources): src/wrapper.h "
        "byte-identical; build.rs still link-only (bindgen only: __max_align_t opaque too, the "
        "unused -DPKG-CONFIG define dropped), zero cc::Build, no C source; Rust-only changes "
        "(NUL-byte and length errors instead of panics, try_from_* schema constructors, "
        "Document::copy_node), license field 'MIT' unchanged. 0.3.26 -> 0.3.27 diffed "
        "2026-11-24 (git v0.3.26..v0.3.27 of KWARC/rust-libxml, our release): build.rs and "
        "src/wrapper.h byte-identical, no C source, Rust-only changes (the loop check of a link, "
        "is_within, no longer walks to the top of the tree), license field 'MIT' unchanged. "
        "0.3.27 -> 0.3.28 diffed 2026-11-28 (registry sources): build.rs, src/wrapper.h and "
        "src/c_helpers.rs byte-identical, zero cc::Build, no C source, build-dependencies "
        "unchanged; Rust-only changes (a DTD-default property removal returns Ok, an element "
        "under an attribute refused, set_content/set_name parity, a NULL-document guard), "
        "license field 'MIT' unchanged (the LICENSE file's copyright years only, 2021 -> 2027)."
    ),
    "libxslt": ("0.1.5",
        "Binds libxslt/libexslt -- (c) Daniel Veillard, MIT -- same shape as libxml "
        "above, same static link, built --without-crypto so libgcrypt (LGPL-2.1) stays "
        "OUT of the closure. If that flag is ever dropped, an LGPL library enters the "
        "static link and 3.5's relink note must cover it. Attributed in NOTICES 3.1."
    ),
    "vcpkg": ("0.2.15",
        "Build-dependency of libsqlite3-sys: a pure-Rust LOCATOR for vcpkg-installed "
        "system libraries on Windows. Compiles nothing and vendors no C; with our "
        "`bundled` sqlite it is not even consulted at build time. Flagged only for "
        "its test fixtures. No code enters the shipped binary; no notice owed."
    ),
    "libsqlite3-sys": (("0.38.1", "0.38.2", "0.39.1", "0.40.0", "0.41.0"),
        "Bundles the SQLite amalgamation (sqlite3.c) behind rusqlite's `bundled` "
        "feature, compiled in for the ObjectDB --dbfile store. SQLite is PUBLIC "
        "DOMAIN by explicit dedication (the 'blessing' header in sqlite3.c) -- no "
        "license obligations, no notice owed; the crate's own MIT covers the "
        "bindings. Diffed 2026-08-03 at adoption. 0.38.1 -> 0.38.2 diffed "
        "2026-08-12: bundled sqlite3/sqlite3.c md5-identical (SQLite 3.53.2), "
        "license MIT unchanged; only build.rs (an MSRV cfg_select! macro + import "
        "reorder) and metadata changed -- no native-code or link change. "
        "0.38.2 -> 0.39.1 diffed 2026-11-09 (RUSTSEC-2026-0459, rusqlite 0.41.1): "
        "bundled sqlite3.c SQLite 3.53.2 -> 3.54.1, the same public-domain blessing "
        "header, the same sqlite3/ file set; license MIT unchanged; build.rs gains a "
        "cfg_select! source-dir choice for the `bundled-sqlcipher` feature (not "
        "enabled here) and rustfmt reflows -- the shipped closure is still SQLite "
        "alone, public domain, no notice owed. 0.39.1 -> 0.40.0 diffed 2026-11-16 "
        "(rusqlite 0.42.0, dependabot #890): sqlite3/sqlite3.c byte-identical (SQLite "
        "3.54.1), the same native file set, build.rs identical, license MIT; only "
        "metadata and the optional sqlcipher pieces (bindgen file, sqlcipher-src pin, "
        "not enabled here) changed -- no native-code or link change. 0.40.0 -> 0.41.0 "
        "diffed 2026-12-16 (rusqlite 0.44.0, dependabot #1341): bundled sqlite3.c "
        "SQLite 3.54.1 -> 3.55.0, the same public-domain dedication (144 "
        "'disclaims copyright' / 143 blessing headers in both), the same sqlite3/ "
        "file set; license MIT unchanged; build.rs gains a wasm32-unknown-unknown "
        "branch that defers to the target-only sqlite-wasm-rs dependency, never "
        "built for our targets -- the shipped closure is still SQLite alone, public "
        "domain, no notice owed."
    ),
    "psm": (("0.1.31", "0.1.32"),
        "Compiles its own portable stack-manipulation asm shims, and ships a prebuilt "
        "wasm32.o (a target we do not release). Own copyright, covered by the crate's "
        "own MIT OR Apache-2.0 -- no third-party native code, so cargo-about's "
        "per-crate text is accurate. No separate notice owed. 0.1.31 -> 0.1.32 diffed "
        "2026-08-02: metadata only (rust-version floor), shims byte-identical."
    ),
    "stacker": (("0.1.24", "0.1.25"),
        "Compiles its own small C shim (src/arch/windows.c -> GetCurrentFiber). Own "
        "copyright, covered by the crate's own MIT OR Apache-2.0. No notice owed. "
        "0.1.24 -> 0.1.25 diffed 2026-08-02: windows.c unchanged; build.rs branch "
        "restructure and a target_os=motor cfg, no new native code."
    ),
    "signal-hook": ("0.4.7",
        "src/low_level/extract.c, its own siginfo_t shim, compiled only under its feature "
        "`extended-siginfo-raw`, which we do not enable (default features): build.rs is then an "
        "empty main. Own copyright, MIT OR Apache-2.0. No notice owed."
    ),
}

# Signals that a crate brings native code into the binary. Deliberately broad: a false
# positive costs one line in AUDITED, a false negative costs an unattributed library.
VENDORED_ARCHIVE_SUFFIXES = (".tar.gz", ".tgz", ".tar.xz", ".tar.bz2", ".zip")
# .m/.mm: ObjC -- two of our five release triples are macOS. .o: a prebuilt object,
# as psm ships for wasm32.
NATIVE_SOURCE_SUFFIXES = (".c", ".cc", ".cpp", ".cxx", ".S", ".s", ".asm", ".m", ".mm", ".cu")
# A crate can ship a PREBUILT library and link it with no build.rs, no `links`,
# and no sources -- native code with none of the other four signals.
PREBUILT_LIB_SUFFIXES = (".a", ".lib", ".so", ".dylib", ".dll", ".o", ".obj")
# libfoo.so.1 / libfoo.so.0.0.0 -- versioned sonames that no suffix test catches.
PREBUILT_SO_RE = re.compile(r"\.so(\.\d+)+$")
# `rustc-link-lib` / pkg_config: the shape libxml/libxslt use -- link a system library
# with NO links key, NO cc::Build, NO vendored sources. They are the largest native
# surface in the binary (and static in release), and matched none of the other four
# signals, so the gate cheerfully reported "all N native-code crates audited" with the
# two biggest ones not in N. bindgen alone is NOT enough: it generates Rust bindings
# and implies nothing about linking.
BUILD_RS_NATIVE_RE = re.compile(
    r"cc::Build|cmake::|Build::new\(\)|\.compile\(|rustc-link-lib|pkg_config|pkg-config"
)

# Native-source FINGERPRINTS: for a crate that bumps versions often, record the sha256 of
# every native SOURCE file it ships. When the shipped version is NOT in its AUDITED tuple
# but its native sources are byte-identical to this fingerprint, the audit AUTO-ACCEPTS the
# bump -- the hand verdict provably still holds because the compiled code did not change
# (only the wrapper's Rust / metadata did). A crate WITHOUT a fingerprint still hard-fails
# on any version change, and ANY sha mismatch or an added/removed native file here also
# hard-fails, so a bump that actually touches native code still demands a re-audit. This is
# what makes the gitignored lockfile survivable: CI re-locks to the highest compatible patch
# (e.g. cc 1.4.3 -> 1.4.4, native probe byte-identical) without a manual AUDITED edit each time.
FINGERPRINTS = {
    "signal-hook": {
        "src/low_level/extract.c":
            "3de30a01e9e2c7fcbca4228a385bdfdc417dccb02800a0dee447cee0ed16c484",
    },
    # The modified obstack and the libmarpa tarball 0.3.1 builds (AUDITED above).
    "libmarpa-asf-sys": {
        "c/marpa_obs.c":
            "e909c80d38eb1d7dcc757091d88a864cef47f2551fd2f2f9776a9e49d995a82c",
        "libmarpa-8.6.2.tar.gz":
            "60b80363d8319a496243c111ded203d326880decef2522f63cd8a7878ee693c4",
    },
    "nix": {
        "test/test_kmod/hello_mod/hello.c":
            "bcac6b19c5bd807e1f3878c15e426acc85785a8ade9840c3bb4d068635c9188c",
    },
    "cc": {
        "src/detect_compiler_family.c":
            "97ca4b021495611e828becea6187add37414186a16dfedd26c2947cbce6e8b2f",
        "src/detect_cpp_stdlib.cpp":
            "b2ef811b2eaec1bfa305241d3a2ba26ed4c9898dc3a5a076a4ec6fcab8410540",
    },
}


def native_source_shas(pkg_dir):
    """{relative_posix_path: sha256} over every native SOURCE file the crate ships, vendored
    source archives included: libmarpa-asf-sys builds from a tarball plus one loose file, and a
    fingerprint of the loose file alone would auto-accept a bump that swapped the tarball."""
    return {
        p.relative_to(pkg_dir).as_posix(): hashlib.sha256(p.read_bytes()).hexdigest()
        for p in sorted(pkg_dir.rglob("*"))
        if p.is_file()
        and (p.suffix.lower() in NATIVE_SOURCE_SUFFIXES or p.name.lower().endswith(VENDORED_ARCHIVE_SUFFIXES))
    }


def fingerprint_holds(pkg_dir, fingerprint):
    """True iff the crate's native SOURCE files exactly match the recorded fingerprint --
    same set of paths, each byte-identical. A new/removed/changed native file breaks it."""
    return native_source_shas(pkg_dir) == fingerprint


def run(cmd):
    return subprocess.run(cmd, capture_output=True, encoding="utf-8", check=True).stdout


def shipped_packages():
    """(name, version) whose code can reach a published binary, over RELEASE_TARGETS.

    The explicit target list is load-bearing -- see RELEASE_TARGETS above. So is the
    union over SHIPPED_GRAPHS: one graph is not "what we ship".

    `-e normal,build`, NOT `-e normal`. This gate used to say build-dependencies "run at
    build time and are not linked in, so they owe no distribution notice" -- which is
    false for the `*-src` shape and was the second half of the libzmq miss. zeromq-src
    is a BUILD-dep of zmq-sys, and it compiles 276 vendored C++ files straight into the
    binary; `-e normal` cannot see it, so the only evidence left was zmq-sys's
    `links = "zmq"` -- which reads as "links a system library" and would have pointed a
    reviewer at exactly the wrong conclusion. Same shape as openssl-src, curl-sys.
    Dev-deps stay out (they are genuinely not shipped), hence not `-e all`.
    """
    pkgs = set()
    for feature_args in SHIPPED_GRAPHS.values():
        out = run(
            ["cargo", "tree", *MANIFEST_ARGS, *feature_args,
             "-e", "normal,build", "--prefix", "none", *TARGET_ARGS]
        )
        for line in out.splitlines():
            line = line.replace(" (*)", "").strip()
            if not line:
                continue
            parts = line.split()
            # `name vX.Y.Z [extra...]` -- the version is always field 1 and always starts
            # with 'v'. Anything else is a header/blank/continuation we do not want, but a
            # line we FAIL to parse must not vanish silently: that is how a shipped crate
            # becomes an unaudited crate. main() cross-checks against cargo metadata.
            if len(parts) >= 2 and re.fullmatch(r"v\d+\.\d+\.\d+.*", parts[1]):
                pkgs.add((parts[0], parts[1][1:]))
    if not pkgs:
        raise SystemExit("error: parsed zero crates from `cargo tree` — refusing to pass blind")
    return pkgs


def package_dirs():
    """(name, version) -> (package dir, links), plus the set of OUR workspace package ids.

    Resolving by manifest_path rather than guessing a registry directory name is what
    makes crates whose on-disk dir is not `<name>-<version>` — e.g. libmarpa-asf-sys under
    the local `[patch]` redirect to `~/git/marpa` (a checkout hash path, not
    `<name>-<version>/`) visible at all -- a find(1)-by-dirname sweep silently misses
    them, which is its own way to lose a library.

    Workspace membership comes from cargo's own `workspace_members` ids, NOT from
    matching path prefixes. Prefix matching is a false-negative machine here: the
    workspace root's *parent* is `~/git`, so `startswith` would silently skip every
    crate checked out beside us -- including `~/git/marpa` when a developer enables the
    local `[patch]` that this repo's own Cargo.toml documents. That skipped libmarpa
    (the LGPL library) while the audit exited 0, and then reported it as a "stale" entry
    inviting someone to delete its attribution. Exactly the bug this script exists to
    catch, so it does not get to make it.
    """
    # Merged over every published graph, for the same reason shipped_packages() is:
    # a lookup table built from one feature set cannot place a crate that only the
    # other one pulls in, and an unplaceable crate is a hole in the audit.
    packages, workspace_ids = [], set()
    for feature_args in SHIPPED_GRAPHS.values():
        meta = json.loads(
            run(["cargo", "metadata", "--format-version", "1", *MANIFEST_ARGS, *feature_args])
        )
        packages.extend(meta["packages"])
        workspace_ids.update(meta["workspace_members"])
    meta = {"packages": packages, "workspace_members": workspace_ids}
    dirs = {}
    for pkg in meta["packages"]:
        build_script = next(
            (Path(t["src_path"]) for t in pkg.get("targets", []) if "custom-build" in t.get("kind", [])),
            None,
        )
        dirs[(pkg["name"], pkg["version"])] = (
            Path(pkg["manifest_path"]).parent,
            pkg.get("links"),
            pkg["id"],
            build_script,
        )
    return dirs, set(meta["workspace_members"])


def native_evidence(pkg_dir, links, build_script=None):
    """Why we think this crate brings in native code. Empty list = it doesn't."""
    why = []
    if links:
        why.append(f"links = \"{links}\"")

    # From cargo metadata's custom-build target, NOT a hardcoded `build.rs`: Cargo
    # honours `build = "build/main.rs"`, and rustversion in this very tree uses
    # build/build.rs -- so the hardcoded path was already reading nothing there. A
    # crate that fetches its sources at build time (the kpathsea_sys shape) with a
    # custom build-script path and no `links` key would evade every other signal.
    build_rs = build_script if build_script is not None else pkg_dir / "build.rs"
    if build_rs.is_file():
        try:
            if BUILD_RS_NATIVE_RE.search(build_rs.read_text(encoding="utf-8", errors="ignore")):
                why.append(f"{build_rs.name} builds/links native code")
        except OSError:
            pass

    archives, sources, prebuilt = [], 0, []
    for p in pkg_dir.rglob("*"):
        if not p.is_file():
            continue
        # endswith, not `.suffix`: a versioned shared object (libfoo.so.1) has
        # suffix ".1", so a suffix test silently misses ordinary library packaging.
        if p.name.endswith(VENDORED_ARCHIVE_SUFFIXES):
            archives.append(p.name)
        elif p.name.endswith(NATIVE_SOURCE_SUFFIXES):
            sources += 1
        elif p.name.endswith(PREBUILT_LIB_SUFFIXES) or PREBUILT_SO_RE.search(p.name):
            prebuilt.append(p.name)
    if archives:
        why.append(f"vendored archive(s): {', '.join(sorted(archives)[:3])}")
    if sources:
        why.append(f"{sources} native source file(s)")
    if prebuilt:
        why.append(f"prebuilt librar(ies): {', '.join(sorted(prebuilt)[:3])}")
    return why


# --- embedded resources (LICENSE_INVENTORY.md §B) ----------------------------
#
# The same failure mode, one level up: the embedding build.rs scripts walk their
# resource tree with NO filtering and include_str! every file, so anything dropped in
# there ships verbatim inside the binary. The inventory called all 108 RelaxNG files
# "PD (NIST)" until resources/RelaxNG/svg/ turned out to be W3C + Mozilla. Markers, not
# counts: a count gate fails on every legitimate new schema file (noise), while what
# actually matters is a NEW third-party copyright holder appearing among the embedded
# assets. Anchored to REPO_ROOT, never the cwd -- see the note there.
#
# EVERY embedded tree must be listed. `cargo package` cannot follow a `../` path, so the
# trees live inside the crates that embed them (CRATES_IO_PUBLISH.md B3a/B3b), and a
# root-only list silently stops covering whatever moves. It bit twice: B3a's XSLT/CSS/js
# left the audit unnoticed, and B3b would have printed "ok resources/RelaxNG/svg/ (0
# file(s))" and exited 0. The prefix-exists guard below turns that silence into a failure.
RESOURCE_ROOTS = [
    REPO_ROOT / "resources",
    REPO_ROOT / "latexml_core" / "resources",  # RelaxNG (B3b)
    REPO_ROOT / "latexml_post" / "resources",  # XSLT, CSS, javascript (B3a)
]
# Broad on purpose. The previous six fixed phrases missed "Copyright (c) 2024 Foo Inc"
# (a real notice with no license keyword) and, live in this repo,
# resources/dumps/texlive.YYYY.version -- which says "GNU Lesser GPL", not the
# "GNU Lesser General" the regex demanded. Match any copyright/licence assertion and let
# AUDITED_RESOURCES carry the verdicts; noise here costs one line, a miss costs a library.
THIRD_PARTY_MARKER_RE = re.compile(
    r"copyright\s*(?:\(c\)|\u00a9|[0-9]{4}|holder)"
    r"|\(c\)\s*[0-9]{4}"
    r"|all rights reserved"
    r"|licen[sc]ed under|license[sd]? under"
    r"|GNU (?:General|Lesser|Library)"
    r"|(?:Apache|MIT|BSD|MPL|ISC|Zlib|LGPL|GPL)[- ](?:License|[0-9])"
    r"|Mozilla Foundation|World Wide Web Consortium|W3C \(MIT, INRIA, Keio\)",
    re.IGNORECASE,
)

# There is deliberately NO "clear it if it carries the NIST public-domain notice" escape
# hatch. 43 embedded files do carry that notice, but none of them trips the marker regex
# above, so such a rule would be dead code -- dead code that could only ever ACT by
# clearing a genuinely third-party file that happened to quote the NIST phrase. If an
# upstream Perl-LaTeXML file ever grows a copyright header, the right outcome is that
# this gate flags it and a human looks, which is what happens with no rule at all.

# Embedded subtrees whose third-party origin is recorded. Prefixes are used ONLY where
# the whole subtree has one known upstream, never as a blanket for a mixed directory.
AUDITED_RESOURCES = {
    "latexml_core/resources/RelaxNG/svg/": (
        "W3C SVG 1.1 RELAX NG schema (c) 2001,2002 W3C, modifications (c) 2007 "
        "Mozilla Foundation. Permissive, but the notice must accompany all copies. "
        "Attributed in THIRD-PARTY-NOTICES 2.2; LICENSE_INVENTORY.md B."
    ),
    "resources/dumps/": (
        "TeX-Live-derived format dumps + their texlive.YYYY.version stamps, embedded by "
        "latexml_engine/build.rs. Attributed in THIRD-PARTY-NOTICES 1 (LaTeX kernel "
        "LPPL-1.3c; plain TeX, Knuth). The stamp also carries kpathsea's own banner "
        "((c) Karl Berry & Olaf Weber, LGPLv2.1+) -- kpathsea is attributed in 3.2. "
        "Gitignored build artifacts, so this prefix is usually empty outside a release."
    ),
    "resources/ar5iv-css/": (
        "ar5iv-css's dist/ar5iv.min.css (MIT, (c) 2021-2027 Deyan Ginev), the release-only bundled "
        "ar5iv.css: fetched at the commit tools/ar5iv-css.pin names by tools/fetch_ar5iv_css.sh, "
        "embedded by latexml_post/build.rs behind an MIT banner. Attributed in THIRD-PARTY-NOTICES 2.4. "
        "Gitignored, so this prefix is usually absent outside a release."
    ),
}


# Prefixes that may legitimately be absent from a checkout. `resources/dumps/` and
# `resources/ar5iv-css/` are gitignored and generated at release time, so git does not even
# create the directory in a fresh clone -- demanding it exist would fail every normal build.
RESOURCE_PREFIX_MAY_BE_ABSENT = {"resources/dumps/", "resources/ar5iv-css/"}


def audit_resources(verbose):
    """Flag embedded resources carrying an unaudited third-party copyright."""
    # Every audited prefix must still name a real directory: otherwise moving a tree is
    # invisible -- nothing scanned, nothing flagged, "ok <prefix> (0 file(s))", exit 0.
    missing = [
        prefix
        for prefix in AUDITED_RESOURCES
        if prefix not in RESOURCE_PREFIX_MAY_BE_ABSENT
        and not (REPO_ROOT / prefix).is_dir()
    ]
    if missing:
        print("ERROR: AUDITED_RESOURCES names prefix(es) that do not exist:")
        print()
        for prefix in sorted(missing):
            print(f"  {prefix}")
        print()
        print("An audited tree was moved, renamed, or deleted. Until the prefix is")
        print("corrected this gate scans NOTHING there and still exits 0. Point it at")
        print("the tree's new home (and add that home to RESOURCE_ROOTS), or drop the")
        print("entry if the assets no longer ship.")
        print()
        return 1

    hits = []
    for root in RESOURCE_ROOTS:
        if not root.is_dir():
            print(f"ERROR: resource root missing: {root}")
            return 1
        for p in root.rglob("*"):
            if not p.is_file():
                continue
            try:
                text = p.read_text(encoding="utf-8", errors="ignore")
            except OSError:
                continue
            if not THIRD_PARTY_MARKER_RE.search(text):
                continue
            hits.append(p.relative_to(REPO_ROOT).as_posix())

    unaudited = [h for h in hits if not any(h.startswith(k) for k in AUDITED_RESOURCES)]
    if verbose:
        print(f"Embedded resources carrying a third-party notice: {len(hits)} file(s)")
        for prefix in AUDITED_RESOURCES:
            n = sum(1 for h in hits if h.startswith(prefix))
            print(f"  ok  {prefix} ({n} file(s))")
        print()

    if unaudited:
        print("ERROR: embedded resource(s) carry an UNAUDITED third-party notice:")
        print()
        for h in sorted(unaudited)[:20]:
            print(f"  {h}")
        if len(unaudited) > 20:
            print(f"  ... and {len(unaudited) - 20} more")
        print()
        print("The build.rs scripts embed these trees verbatim, so they SHIP inside")
        print("the binary. Identify the holder + terms, attribute in")
        print("THIRD-PARTY-NOTICES section 2, add a row to LICENSE_INVENTORY.md B, and")
        print("record the path in AUDITED_RESOURCES in this file.")
        print()
    return 1 if unaudited else 0


def main():
    verbose = "--verbose" in sys.argv
    dirs, workspace_ids = package_dirs()
    shipped = shipped_packages()

    found, found_dir, unresolved = {}, {}, []
    for name, version in sorted(shipped):
        entry = dirs.get((name, version))
        if entry is None:
            # A shipped crate cargo metadata could not place. Never shrug this off:
            # an unplaceable crate is an unaudited crate.
            unresolved.append(f"{name} v{version}")
            continue
        pkg_dir, links, pkg_id, build_script = entry
        # Skip only OUR OWN workspace crates (CC0, audited by definition), identified
        # by cargo's package ids -- not by path shape. See package_dirs().
        if pkg_id in workspace_ids:
            continue
        why = native_evidence(pkg_dir, links, build_script)
        if why:
            # Keyed by (name, version), matching AUDITED. Keying by name alone silently
            # drops all but the last version of a crate shipped at two versions -- live
            # here today (getrandom x3, hashbrown x2). Two versions of one native crate
            # can vendor two different libraries.
            found[(name, version)] = why
            found_dir[(name, version)] = pkg_dir

    if unresolved:
        print("ERROR: shipped crate(s) that cargo metadata could not locate:")
        for u in unresolved:
            print(f"  {u}")
        print("\nCannot audit what cannot be found; failing rather than passing blind.")
        return 1

    # Match on (name, version), not name. AUDITED's text pins what a SPECIFIC version
    # vendors ("libmarpa 8.6.2"); a bump can change the vendored library wholesale, so
    # inheriting the old verdict by name is how a stale "ok" outlives the thing it
    # described. A bump is cheap to clear -- re-check and edit one line.
    unaudited = {k: v for k, v in found.items() if k[0] not in AUDITED}
    # A version bump of an AUDITED crate fails UNLESS a fingerprint (above) proves the
    # crate's native source is byte-identical to the recorded baseline — then the hand
    # verdict provably still holds and the bump is auto-accepted (the lockfile is gitignored,
    # so CI re-locks to the newest compatible patch on every run; without this, every such
    # bump reddens unrelated PRs until someone re-audits identical code by hand).
    rebumped, fp_accepted = {}, []
    for k in found:
        if k[0] not in AUDITED or k[1] in _audited_versions(AUDITED[k[0]][0]):
            continue
        fp = FINGERPRINTS.get(k[0])
        if fp is not None and fingerprint_holds(found_dir[k], fp):
            fp_accepted.append(k)
        else:
            rebumped[k] = AUDITED[k[0]][0]
    for name, version in sorted(fp_accepted):
        print(f"note: {name} v{version} is not in AUDITED, but its native source is "
              f"byte-identical to the recorded fingerprint — auto-accepted (verdict holds).")
    stale = [n for n in AUDITED if n not in {k[0] for k in found}]

    if rebumped:
        print("ERROR: audited crate(s) changed version — the recorded verdict may no longer hold:")
        print()
        for (name, got), was in sorted(rebumped.items()):
            versions = ", ".join(f"v{v}" for v in _audited_versions(was))
            print(f"  {name}: audited at {versions}, tree has v{got}")
            print(f"      recorded: {AUDITED[name][1][:100]}...")
        print()
        print("A version bump can swap the vendored library (and its license) entirely.")
        print("Re-check what this version compiles, then update AUDITED + LICENSE_INVENTORY §D.2.")
        return 1

    if verbose or unaudited:
        print("Shipped crates that compile or link native code:\n")
        for (name, version), why in sorted(found.items()):
            mark = "NEW " if (name, version) in unaudited else "ok  "
            print(f"  {mark}{name} v{version}")
            for w in why:
                print(f"        - {w}")
        print()

    if stale:
        # Deliberately NOT phrased as "prune these". An earlier version of this script
        # skipped crates by path prefix, which made libmarpa-asf-sys vanish from the tree
        # and surface here -- so the note was cheerfully inviting someone to delete the
        # attribution of a library that was still very much being linked in. Removing
        # an entry is only safe once you have confirmed the crate is genuinely gone.
        print("NOTE: audited crate(s) not seen in the shipped tree this run:")
        for n in stale:
            print(f"  - {n}")
        print()
        print("  Do NOT prune them from AUDITED on this basis alone. First confirm the")
        print("  crate is really gone (`cargo tree -e normal | grep <name>`) rather than")
        print("  merely unresolved -- a crate that is still linked but went unseen is a")
        print("  silently unattributed library, which is the failure this script exists")
        print("  to prevent. If it is genuinely gone, drop it here and from")
        print("  LICENSE_INVENTORY.md §D.2 together.")
        print()

    if unaudited:
        print("ERROR: unaudited crate(s) bring native code into the shipped binary:")
        print()
        for name, version in sorted(unaudited):
            print(f"  {name} v{version}")
        print()
        print("cargo-deny/cargo-about CANNOT catch this: they read the crate manifest,")
        print("which describes the Rust wrapper, not the C it compiles. Someone must")
        print("look at what the build script actually compiles and its real copyright.")
        print()
        print("For each crate above:")
        print("  1. Read its build.rs -- which sources does it compile?")
        print("  2. Find those sources' real license + copyright holder (check inside")
        print("     any vendored tarball; check per-FILE headers, not just COPYING --")
        print("     libmarpa is MIT overall but has LGPL files).")
        print("  3. If it differs from the crate's `license =`, attribute it by name in")
        print("     THIRD-PARTY-NOTICES section 3 and add a row to LICENSE_INVENTORY.md D.2.")
        print("  4. If it is copyleft AND statically linked, also ship the license text")
        print("     (licenses/ + tools/gen_notices.sh) and check the relink note 3.5.")
        print("  5. Record the verdict in AUDITED in this file.")
        return 1

    print(f"OK: all {len(found)} native-code crates in the shipped tree are audited.")
    return audit_resources(verbose)


if __name__ == "__main__":
    sys.exit(main())
