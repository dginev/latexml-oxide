#!/usr/bin/env bash
# tools/lint.sh — the single source of truth for the quality gate.
#
# Called by BOTH `.github/workflows/CI.yml` (the `lint` job) and
# `.githooks/pre-push`, so the two cannot drift. They had: the hook ran the
# xml:id ratchet, fmt and clippy; CI ran fmt, clippy, rustdoc, cargo-deny, the
# vendored-native audit and cargo-machete. Neither was a superset, so a push
# could pass the hook and still fail CI on a check the hook never ran (and the
# ratchet was never enforced in CI at all). This script runs the union.
#
# Unlike CI, it does NOT stop at the first failure: it runs every check and
# reports all of them at the end. CI's fail-fast hides check N+1 behind check
# N, which turns one bad push into a sequence of one-fix-per-run cycles.
#
# Usage:
#   tools/lint.sh                # run everything, summarize failures
#   tools/lint.sh --fail-fast    # stop at the first failure (CI-like)
#
# Env:
#   LINT_PROFILE  cargo profile for clippy/rustdoc. CI sets `ci` (tuned for the
#                 RAM-bounded runner). Local default is the dev profile — per
#                 CLAUDE.md, local dev should not mimic CI's stripped profile.
#   LINT_STRICT   1 = a missing required tool is an error (CI sets this).
#                 unset/0 = warn loudly and continue (local convenience).
#
# Bypass in an emergency: `git push --no-verify`.

set -uo pipefail

cd "$(dirname "$0")/.."
# The pre-push hook runs this with git's repository variables exported (in a linked worktree, an absolute GIT_DIR).
# Clear them, so every check and every self-test's scratch repo finds its repository from its own directory and
# a scratch `git init`/`git config`/`git commit` can never reach this checkout's shared config, branch or tags.
unset $(git rev-parse --local-env-vars 2>/dev/null)

fail_fast=0
[ "${1:-}" = "--fail-fast" ] && fail_fast=1

profile_args=()
[ -n "${LINT_PROFILE:-}" ] && profile_args=(--profile "$LINT_PROFILE")
locked_args=()
if [ "${CARGO_LOCKED:-0}" = "1" ]; then
  if [ ! -s Cargo.lock ]; then
    echo "lint.sh: CARGO_LOCKED=1 requires Cargo.lock" >&2
    exit 1
  fi
  locked_args=(--locked)
fi
# NOTE: expand this as ${profile_args[@]+"${profile_args[@]}"}, never as a bare
# "${profile_args[@]}". Under `set -u`, bash before 4.4 treats an EMPTY array's
# expansion as an unbound variable and exits. profile_args is empty on every
# local run (LINT_PROFILE unset — the pre-push path) and macOS ships bash 3.2 as
# /bin/bash, so the bare form would kill the hook there while passing on this
# ubuntu CI and on any bash 5 dev box.

if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
  BOLD=$'\033[1m'; RED=$'\033[31m'; GREEN=$'\033[32m'; YELLOW=$'\033[33m'; OFF=$'\033[0m'
else
  BOLD=''; RED=''; GREEN=''; YELLOW=''; OFF=''
fi

failed=()   # names of checks that failed
skipped=()  # names of checks skipped for a missing tool

step=0
# run <name> <fix-hint> -- <command...>
run() {
  local name="$1" hint="$2"; shift 3   # drop the literal `--`
  step=$((step + 1))
  printf '%s\n' "${BOLD}[$step] $name${OFF}"
  if "$@"; then
    printf '%s\n\n' "    ${GREEN}ok${OFF}"
  else
    printf '%s\n\n' "    ${RED}FAILED${OFF} — $hint"
    failed+=("$name")
    if [ "$fail_fast" = 1 ]; then
      summarize
      exit 1
    fi
  fi
}

# skip <name> <why> — record loudly. A skip must never read as a pass.
skip() {
  step=$((step + 1))
  printf '%s\n' "${BOLD}[$step] $1${OFF}"
  printf '%s\n\n' "    ${YELLOW}SKIPPED${OFF} — $2"
  skipped+=("$1")
}

summarize() {
  printf '%s\n' "${BOLD}── summary ──${OFF}"
  if [ ${#skipped[@]} -gt 0 ]; then
    printf '%s\n' "${YELLOW}skipped:${OFF} ${skipped[*]}"
  fi
  if [ ${#failed[@]} -gt 0 ]; then
    printf '%s\n' "${RED}failed:${OFF} ${failed[*]}"
    printf '%s\n' "${RED}✗ lint gate failed (${#failed[@]} check(s))${OFF}"
  else
    printf '%s\n' "${GREEN}✓ all checks passed${OFF}"
  fi
}

# A required tool is missing: an error under LINT_STRICT (CI), else a loud skip.
require_or_skip() {
  local tool="$1" name="$2" hint="$3"
  if command -v "$tool" >/dev/null 2>&1; then
    return 0
  fi
  if [ "${LINT_STRICT:-0}" = 1 ]; then
    step=$((step + 1))
    printf '%s\n' "${BOLD}[$step] $name${OFF}"
    printf '%s\n\n' "    ${RED}FAILED${OFF} — $tool not installed (LINT_STRICT=1)"
    failed+=("$name")
  else
    skip "$name" "$tool not installed — $hint"
  fi
  return 1
}

# 1. Cheap source ratchet first (no compile): ban new string-keyed xml: attribute
#    accessors. See docs/archive/XMLID_ACCESSOR_AUDIT_2026-06-08.md.
run "xml:id accessor ratchet" \
  "a new string-keyed xml: accessor landed; use the *_ns form" -- \
  tools/lint_xmlid_accessor.sh

# 1b. Single diagnostic vehicle: no raw log::{info,warn,error}! in workspace
#     crates (bypasses tally, caps, suppression, taxonomy).
run "raw log-diagnostic ban" \
  "use Info!/Warn!/Error!/Fatal! or emit_{info,warn,error,fatal}" -- \
  tools/lint_raw_log_diag.sh

# 1c. The process environment is written only before the first thread exists:
#     a write after a spawn is a use-after-free of `environ` under any concurrent
#     getenv (STABILITY_WITNESSES Cluster J). Allowlisted start-up/test sites only.
run "environment writes before the first thread" \
  "pass the value in-process, or allowlist the site in tools/lint_env_writes.sh with its ordering argument" -- \
  tools/lint_env_writes.sh

# 1c'. Every file-system read in the document-facing crates is judged on the name it opens or the engine's own:
#     a confined conversion reads only from its roots (OXIDIZED_DESIGN_DIVERGENCES #1183).
run "file-system reads judged or own behalf" \
  "judge the name with pathname::read_allowed, or list the line in tools/lint_fs_reads_allow.txt with its reason" -- \
  tools/lint_fs_reads.sh

# 1c''. Three shrink-only ratchets, each with a baseline beside it (the worklist) and a self-test below (1i): a
#     per-thread cell (thread_local!, thread_static!, thread_root!) says how long it lives, an `ltx_` class token
#     with a variable part is made by one helper, a property is never unwrapped. A baseline entry that no longer matches fails, so the baselines only shrink.
run "thread_local! cells carry a lifetime tag" \
  "tag the cell \`// tl: conversion(<reset_fn>)\`, \`// tl: process\`, \`// tl: guard\` or \`// tl: test\` on the line above its static (thread_local!, thread_static!) or fn (thread_root!) (tools/lint_thread_locals.py's header); a STALE line is deleted by hand from tools/lint_thread_locals_baseline.txt (no --bless)" -- \
  python3 -I tools/lint_thread_locals.py
run "class tokens made by one helper" \
  "use cleaners::class_token(prefix, name) in Rust, f:class-pref(prefix, string) in XSLT; a false positive is listed in tools/lint_class_tokens_baseline.txt with a trailing \`  # <reason>\`; a STALE line is deleted by hand (no --bless)" -- \
  tools/lint_class_tokens.sh
run "no unwrap on a property map" \
  "read the property with \`if let\` or \`?\`; a map that is not a whatsit's is listed in tools/lint_prop_unwrap_baseline.txt with its reason; a STALE line is deleted by hand (no --bless)" -- \
  python3 -I tools/lint_prop_unwrap.py

# 1d. The entry-number allocator sees open PR heads (offline: a fake gh, a scratch repo).
run "next_entry_numbers.sh self-test" \
  "fix tools/perfect_kernel/next_entry_numbers.sh (its self-test lists the failing check)" -- \
  tools/perfect_kernel/next_entry_numbers_test.sh

# 1d'. Every OXIDIZED_DESIGN citation and stub resolves: the numbers are permanent anchors, cited from code.
run "OD citations resolve" \
  "cite an entry that exists, or leave a stub under a moved entry's number (od_anchors.sh lists each miss)" -- \
  tools/perfect_kernel/od_anchors.sh

# 1e. Release RC-promotion reuse checker (offline scratch-repo unit tests, bash).
run "check_rc_reuse.sh self-test" \
  "fix tools/check_rc_reuse.sh (its self-test lists the failing check)" -- \
  tools/check_rc_reuse_test.sh

# 1f. The release page's folded "What's Changed" (offline fixtures, bash).
run "release_notes_details.sh self-test" \
  "fix tools/release_notes_details.sh (its self-test prints the expected and actual notes)" -- \
  tools/release_notes_details_test.sh

# 1g. The release's format dumps and the apt package list they are built from (offline: made-up dumps, fake binaries).
run "release_dumps.sh self-test" \
  "fix tools/release_dumps.sh or ci_apt_install.sh's @list (the self-test names the failing check)" -- \
  tools/release_dumps_test.sh

# 1h. The other scripts those workflows run, and the workflows' own links: needs, inputs, outputs, artifacts, scripts,
#     permissions (offline: fake docker, gh and TeX; the links need PyYAML and are skipped by name without it).
run "release scripts and workflow links self-test" \
  "fix the script the failing check names, or the workflow (python3 -I tools/check_workflows.py -v lists every link)" -- \
  tools/release_scripts_test.sh

# 1i. The three ratchets of 1c'' fire: each planted violation fails with its word, each clean variant passes, a stale
#     baseline entry fails (offline scratch trees through LINT_ROOT).
run "lint_thread_locals.py self-test" \
  "fix tools/lint_thread_locals.py (its self-test names the failing case)" -- \
  tools/lint_thread_locals_test.sh
run "lint_class_tokens.sh self-test" \
  "fix tools/lint_class_tokens.sh (its self-test names the failing case)" -- \
  tools/lint_class_tokens_test.sh
run "lint_prop_unwrap.py self-test" \
  "fix tools/lint_prop_unwrap.py (its self-test names the failing case)" -- \
  tools/lint_prop_unwrap_test.sh

# 2. Formatting must already be applied (check, don't rewrite). Nightly rustfmt: rustfmt.toml's options are
#    nightly-only, the one tool besides miri the stable build leaves on nightly (rust-toolchain.toml).
#    A host with no nightly rustfmt (a stable-only setup) gets a loud skip naming the install command; under
#    LINT_STRICT (CI, whose lint job installs it) its absence fails the gate.
if cargo +nightly fmt --version >/dev/null 2>&1; then
  run "rustfmt (check)" \
    "run: cargo +nightly fmt --all" -- \
    cargo +nightly fmt --all --check
elif [ "${LINT_STRICT:-0}" = 1 ]; then
  step=$((step + 1))
  printf '%s\n' "${BOLD}[$step] rustfmt (check)${OFF}"
  printf '%s\n\n' "    ${RED}FAILED${OFF} — nightly rustfmt not installed (LINT_STRICT=1): rustup toolchain install nightly --component rustfmt"
  failed+=("rustfmt (check)")
  if [ "$fail_fast" = 1 ]; then
    summarize
    exit 1
  fi
else
  skip "rustfmt (check)" "nightly rustfmt not installed (rustfmt.toml's options are nightly-only) — rustup toolchain install nightly --component rustfmt"
fi

# 3. Clippy across the whole workspace and all targets (tests/benches/bins).
run "clippy (deny warnings, workspace + all targets)" \
  "fix them (try: cargo clippy --fix)" -- \
  cargo clippy --workspace --all-targets ${locked_args[@]+"${locked_args[@]}"} ${profile_args[@]+"${profile_args[@]}"} -- -D warnings

# 4. Rustdoc. Gated HERE, on every push/PR, not only in rustdoc.yml — that
#    workflow runs on push to main, so a doc warning introduced by a PR would
#    only surface once it had already landed. A broken intra-doc link is
#    invisible on the deployed site (it renders as dead text, not an error), so
#    the warning is the only signal there is.
run "rustdoc (deny warnings)" \
  "fix the doc warning; do not #[allow] it — the link still dies on the site" -- \
  env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps ${locked_args[@]+"${locked_args[@]}"} ${profile_args[@]+"${profile_args[@]}"}

# 5. The complement to cargo-deny, which reasons over crate MANIFESTS and so is
#    blind to vendored C: a `-sys` crate reports its Rust wrapper's license, not
#    the native library's. That gap is why libmarpa statically linked
#    MIT + LGPL-3.0/LGPL-2.1 code into every binary we ever shipped, attributed
#    nowhere, while `cargo deny check licenses` said "licenses ok" throughout.
#    This fails when a crate compiling native code shows up unaudited.
#    See docs/release/LICENSE_INVENTORY.md §D.2 / §A "Scope limit".
#    Note it can also fail with no local change at all: Cargo.lock is gitignored,
#    so a fresh resolution picks up new upstream versions of audited crates
#    (cc 1.3.0 -> 1.4.0 broke main and every open PR on 2026-07-24).
run "vendored native code audit" \
  "re-check what the new version compiles, then update AUDITED + LICENSE_INVENTORY §D.2" -- \
  python3 tools/audit_vendored_natives.py --verbose

# 6. cargo-deny. Best-effort by design: CI covers this with the PINNED
#    EmbarkStudios/cargo-deny-action (see the rationale in CI.yml — the floating
#    @v2 tag broke main once), so the action, not this line, is CI's gate. Here
#    it just lets a local run catch a license/advisory problem before pushing.
if command -v cargo-deny >/dev/null 2>&1; then
  run "cargo-deny (advisories + licenses + bans + sources)" \
    "see deny.toml and docs/release/LICENSE_INVENTORY.md" -- \
    cargo deny --all-features check
else
  skip "cargo-deny" "not installed (CI covers it via the pinned action; install: cargo install --locked cargo-deny)"
fi

# 6b. cargo-about (THIRD-PARTY-NOTICES Rust dependency section). Release jobs
#     and the Dockerfile both run tools/gen_notices.sh; checking here prevents
#     about.toml from silently drifting out of step with deny.toml.
if require_or_skip cargo-about "cargo-about (notices license config)" \
     "install: cargo install --locked cargo-about --features cli"; then
  run "cargo-about (cli + cortex notice graphs)" \
    "update about.toml to match deny.toml (see docs/release/LICENSE_INVENTORY.md)" -- \
    bash -c '
      locked=()
      if [ "${CARGO_LOCKED:-0}" = "1" ]; then locked=(--locked); fi
      cargo about generate ${locked[@]+"${locked[@]}"} --no-default-features --features runtime-bindings about.hbs -o /dev/null \
        && cargo about generate ${locked[@]+"${locked[@]}"} --no-default-features --features cortex about.hbs -o /dev/null
    '
fi

# 7. Unused dependencies.
if require_or_skip cargo-machete "cargo-machete (unused dependencies)" \
     "install: cargo install --locked cargo-machete"; then
  run "cargo-machete (unused dependencies)" \
    "drop the unused dep, or allow it in Cargo.toml [package.metadata.cargo-machete]" -- \
    cargo machete
fi

# 8. Font-encoding fontmap drift vs pdftex's own golden (<enc>.enc ∘
#    glyphtounicode.tex). Needs the host TeX tree (kpsewhich + the .enc /
#    glyphtounicode.tex files), so it skips where those are absent — e.g. the
#    CI `lint` job, which installs no texlive. It runs for developers with a full
#    TL and on the pre-push hook; the per-slot conversion guard
#    (cluster_t1_ascii_tilde_circumflex_723) is the CI-side regression net.
if command -v kpsewhich >/dev/null 2>&1 && [ -n "$(kpsewhich glyphtounicode.tex 2>/dev/null)" ]; then
  run "fontmap drift (vs pdftex glyphtounicode golden)" \
    "a text-encoding fontmap slot drifted from <enc>.enc ∘ glyphtounicode.tex; fix the value or allowlist it with a reason in tools/fontmap_drift.py" -- \
    python3 tools/fontmap_drift.py
else
  skip "fontmap drift" "no TeX tree (kpsewhich/glyphtounicode.tex absent); the T1 conversion guard covers CI"
fi

summarize
[ ${#failed[@]} -eq 0 ]
