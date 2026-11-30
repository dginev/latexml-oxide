#!/usr/bin/env bash
# miri_check.sh — run Miri (the MIR interpreter, UB detector) over the
# workspace's FFI-FREE pure-Rust `unsafe`.
#
# WHY SCOPED, NOT WHOLE-WORKSPACE: most of this project's `unsafe` is C FFI
# (libc waitpid/poll/fork in the LSP server, kpathsea, libxml2/libxslt via
# dlsym, getrusage, signal handlers) — Miri CANNOT execute extern "C" calls,
# so a blanket `cargo miri test` aborts on the first FFI call. See
# docs/release/SAFETY.md for the full `unsafe` inventory and which category each site
# is in. The categories with genuine UB potential that Miri *can* check are:
#  (1) the string-interner / arena (`latexml_core/src/common/arena.rs`): the
#      unchecked `resolve_unchecked` bounds-skip (cat. B) under a lend's shared
#      borrow, while the closure interns (the overflow page);
#  (2) the `runtime-bindings` (Rhai) trampoline's re-entrant `&mut Document`
#      round-trip (PR #248 B1), modeled libxml2-free in
#      `latexml_core::runtime_bindings_reentrancy_model` so Miri can adjudicate the
#      reborrow aliasing under BOTH Stacked and Tree Borrows.
# That is what this script exercises.
#
# FLAGS:
#  -Zmiri-disable-isolation : allow time/getrandom (harmless for these tests)
#  -Zmiri-ignore-leaks      : the engine's interner is a process-lifetime
#                             `LazyLock<RefCell<StringInterner>>` that
#                             never drops BY DESIGN; without this flag Miri
#                             reports the singleton as a "leak" (not UB).
#
# Usage: tools/miri_check.sh            # run arena + reentrancy model (SB+TB each)
#        tools/miri_check.sh <filter>   # run ONLY this test-name filter (SB)
set -euo pipefail

export MIRIFLAGS="${MIRIFLAGS:-} -Zmiri-disable-isolation -Zmiri-ignore-leaks"
# Miri ships with nightly only; the project builds on stable (rust-toolchain.toml), so a nightly is named here.
TOOLCHAIN="${RUSTUP_TOOLCHAIN:-nightly}"
locked_args=()
if [ "${CARGO_LOCKED:-0}" = "1" ]; then
  [ -s Cargo.lock ] || { echo "miri_check: CARGO_LOCKED=1 requires Cargo.lock" >&2; exit 2; }
  locked_args=(--locked)
fi

if ! rustup component list --toolchain "$TOOLCHAIN" 2>/dev/null | grep -q 'miri.*(installed)'; then
  echo "miri not installed; installing for the ${TOOLCHAIN} toolchain…" >&2
  rustup component add --toolchain "$TOOLCHAIN" miri
fi

run() { # <label> <extra-miriflags> <test-filter>
  echo "==> [$1] cargo +${TOOLCHAIN} miri test ${locked_args[*]+"${locked_args[*]}"} -p latexml_core --lib $3" >&2
  echo "    MIRIFLAGS=${MIRIFLAGS} $2" >&2
  MIRIFLAGS="${MIRIFLAGS} $2" cargo "+${TOOLCHAIN}" miri test ${locked_args[@]+"${locked_args[@]}"} -p latexml_core --lib "$3"
}

if [ "$#" -ge 1 ]; then
  # Explicit filter: single Stacked-Borrows run (ad-hoc / back-compat).
  run "stacked" "" "$1"
else
  # Default (CI): the arena and the runtime-bindings re-entrancy model, each
  # under BOTH Stacked and Tree Borrows (PR #248 B1 — the whole point of the
  # model is the aliasing soundness, which Tree Borrows checks more strictly).
  run "stacked" "" "arena"
  run "tree-borrows" "-Zmiri-tree-borrows" "arena"
  run "stacked" "" "reentrancy_model"
  run "tree-borrows" "-Zmiri-tree-borrows" "reentrancy_model"
fi
