#!/usr/bin/env bash
# make_formats.sh — Rust-port equivalent of Perl LaTeXML's `make formats`.
#
# Builds latexml_oxide (if needed) and runs TWO --init invocations
# (mirroring Perl LaTeXML/Makefile.PL `formats` target which has two
# distinct dumps). Dumps are written with versioned filenames tagged by
# the ambient TeX Live release year (auto-detected via
# `kpsewhich -var-value=SELFAUTOPARENT`):
#   --init=plain.tex → resources/dumps/plain.YYYY.dump.txt
#   --init=latex.ltx → resources/dumps/latex.YYYY.dump.txt
# Multiple TL-year dumps coexist in resources/dumps/; the runtime picks
# the one that matches the ambient TL (with most-recent-year fallback).
#
# Call this once after checkout, after any TeX Live upgrade, or before
# running the test suite when matching a specific texlive is required
# (e.g. in CI). A binary run from the source tree reads the new dumps
# from resources/dumps/ at once; `latexml_engine/build.rs` also embeds
# them, so rebuild (`cargo build`) for a self-contained binary.
#
# Usage:
#   tools/make_formats.sh                  # debug build (default)
#   PROFILE=release tools/make_formats.sh  # optimized build
#
# Env:
#   PROFILE              any cargo profile: debug (default) | release | ci |
#                        maxperf | maxperf-cortex | … (the binary is looked up
#                        where cargo puts that profile: dev/test → debug/,
#                        bench → release/, a custom profile → <name>/)
#   CARGO_TARGET_DIR     honoured (the binary is looked up under it)
#   LATEXML_DUMP_DIR     optional override — where to write the dump
#                        (default: resources/dumps/)

set -euo pipefail

cd "$(dirname "$0")/.."
PROFILE="${PROFILE:-debug}"

case "$PROFILE" in
  *[!A-Za-z0-9_-]*)
    echo "PROFILE must be a cargo profile name, e.g. debug, release, ci or maxperf (got: '$PROFILE')" >&2
    exit 2 ;;
  debug | dev) CARGO_PROFILE_FLAG=""                ; PROFILE_DIR=debug ;;
  release)     CARGO_PROFILE_FLAG="--release"       ; PROFILE_DIR=release ;;
  test)        CARGO_PROFILE_FLAG="--profile test"  ; PROFILE_DIR=debug ;;
  bench)       CARGO_PROFILE_FLAG="--profile bench" ; PROFILE_DIR=release ;;
  *)           CARGO_PROFILE_FLAG="--profile $PROFILE"; PROFILE_DIR="$PROFILE" ;;
esac

# Always (re)build the binary — `cargo build` is the staleness authority.
# We build only the latexml_oxide bin target to avoid pulling in unrelated
# workspace members / test deps. A plain `[ -x "$BIN" ]` guard is unsafe when
# an older binary survives in a persistent build cache (e.g. the deploy
# Dockerfile's BuildKit `target/` cache mount): the guard would skip the
# rebuild and run that STALE binary, which then emits a yearless
# `plain.dump.txt` instead of `plain.YYYY.dump.txt` (pre-year-stamping naming),
# silently shipping dumps the runtime can't find. cargo is near-instant when
# nothing changed, so building unconditionally costs nothing.
BIN="${CARGO_TARGET_DIR:-target}/$PROFILE_DIR/latexml_oxide"
locked_args=()
if [ "${CARGO_LOCKED:-0}" = "1" ]; then
  [ -s Cargo.lock ] || { echo "[make_formats] CARGO_LOCKED=1 requires Cargo.lock" >&2; exit 2; }
  locked_args=(--locked)
fi
echo "[make_formats] building latexml_oxide ($PROFILE)..."
cargo build ${locked_args[@]+"${locked_args[@]}"} $CARGO_PROFILE_FLAG --bin latexml_oxide

# Generate BOTH dumps — strict mirror of Perl Makefile.PL `formats`
# target (LaTeXML/Makefile.PL):
#
#   $(INST_FMTDIR)/plain_dump.pool.ltxml: latexml --init=plain.tex
#   $(INST_FMTDIR)/latex_dump.pool.ltxml: latexml --init=latex.ltx
#
# Each captures the kernel-state delta from raw-loading its respective
# format file. Plain.tex contributes core TeX bindings (the
# \settabs/\sett@b chain, \matrix, \cases, etc.) that latex.ltx
# doesn't redefine — without the plain dump those CSes are missing
# at runtime. The binary writes each to resources/dumps/<basename>.dump.txt
# relative to CWD.
# The trailing component may carry a non-digit suffix: MacTeX/BasicTeX
# install to /usr/local/texlive/2026basic — accept `YYYY[suffix]`, like
# the runtime's `dump_paths::parse_year_str`.
TL_YEAR="$(kpsewhich -var-value=SELFAUTOPARENT 2>/dev/null | sed -n 's:.*/\([0-9]\{4\}\)[A-Za-z]*$:\1:p')"
# Fallback: Debian/Ubuntu's texlive package puts TL into /usr/share/texlive
# with no year-versioned hierarchy, so SELFAUTOPARENT returns `/`; Homebrew's
# texlive lives in a yearless Cellar path. Pick up the year from
# `pdflatex --version` instead ("TeX Live 2026" / "TeX Live 2026/Homebrew")
# — mirrors the runtime `dump_paths::detect_ambient_texlive_year` two-step
# strategy.
if [ -z "$TL_YEAR" ]; then
  TL_YEAR="$(pdflatex --version 2>/dev/null | head -3 | sed -n 's:.*TeX Live \([0-9]\{4\}\).*:\1:p' | head -1)"
fi
if [ -z "$TL_YEAR" ]; then
  echo "[make_formats] could not detect TeXLive year via kpsewhich SELFAUTOPARENT or pdflatex --version" >&2
  exit 3
fi

# Pin the binary's kpathsea to the SAME TeX Live the year was detected from.
# The binary prefers a linked (in-process) libkpathsea, which anchors on its
# compile-time distro tree — on a dual-TL host (vendor TL on PATH + distro TL
# in /usr/share/texlive) the year above says e.g. "2025" while latex.ltx /
# expl3-code.tex silently raw-load from the OLDER distro tree. That schism
# shipped a latex.2025.dump.txt whose expl3 was dated 2024-01-22 (TL2023
# vintage) while TL2025 ships 2025-11-06 — every post-2024 kernel API
# (\prop_gput_if_not_in:Nnn, tagging sockets, \IfPackageLoadedF, …) came out
# undefined (caught 2026-08-31 by the perfect-kernel corpus baseline).
# kpathsea honors TEXMF* env overrides in-process, so derive them from the
# ambient kpsewhich's own root when it has a texmf-dist.
TL_ROOT="$(kpsewhich -var-value=SELFAUTOPARENT 2>/dev/null)"
if [ -n "$TL_ROOT" ] && [ -d "$TL_ROOT/texmf-dist" ]; then
  export TEXMFROOT="$TL_ROOT"
  export TEXMFDIST="$TL_ROOT/texmf-dist"
  export TEXMFCNF="$TL_ROOT/texmf-dist/web2c"
  echo "[make_formats] pinned TEXMFROOT=$TL_ROOT (dual-TL guard)"
fi

# CLAUDE.md parity rule 4: both inits must log ZERO errors, as Perl's do. The
# init's diagnostics are suppressed unless LATEXML_INIT_DEBUG=1 (ini_tex.rs), so
# each init runs with it and its ANSI-stripped log is gated exactly as
# tools/texlive_compat.sh does. CI runs this script whenever the engine sources
# change (the dump-cache key), which is when an init regression can appear:
# batch 56g's `\errmessage` → Error made `--init=latex.ltx` log 6 errors that
# went unnoticed from 2026-07-20 until the release gate.
run_init() {
  local init="$1" log
  log="$(mktemp)"
  LATEXML_INIT_DEBUG=1 "$BIN" --init="$init" >"$log" 2>&1
  local status=$?
  local errors
  errors=$(sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -acE '^(Error|Fatal):' || true)
  if [ "$status" -ne 0 ] || [ "$errors" -ne 0 ]; then
    echo "[make_formats] --init=$init: exit=$status errors=$errors" >&2
    sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -aE '^(Error|Fatal):' | head -20 >&2
    rm -f "$log"
    exit 4
  fi
  rm -f "$log"
}

echo "[make_formats] generating plain.${TL_YEAR}.dump.txt (--init=plain.tex)..."
run_init plain.tex

echo "[make_formats] generating latex.${TL_YEAR}.dump.txt (--init=latex.ltx)..."
run_init latex.ltx

if [ -n "${LATEXML_DUMP_DIR:-}" ]; then
  mkdir -p "$LATEXML_DUMP_DIR"
  cp "resources/dumps/plain.${TL_YEAR}.dump.txt" "$LATEXML_DUMP_DIR/" 2>/dev/null || true
  cp "resources/dumps/latex.${TL_YEAR}.dump.txt" "$LATEXML_DUMP_DIR/"
  cp "resources/dumps/texlive.${TL_YEAR}.version" "$LATEXML_DUMP_DIR/" 2>/dev/null || true
  echo "[make_formats] dumps copied to $LATEXML_DUMP_DIR"
fi

echo "[make_formats] done."
echo "[make_formats]   plain dump: resources/dumps/plain.${TL_YEAR}.dump.txt"
echo "[make_formats]   latex dump: resources/dumps/latex.${TL_YEAR}.dump.txt"
kpsewhich --version | head -1 | sed 's/^/[make_formats] texlive: /'
