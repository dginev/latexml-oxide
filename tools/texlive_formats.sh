#!/usr/bin/env bash
# texlive_formats.sh <latexml_oxide binary> <year> <dir> — the kernel formats of one TeX Live year, built by `--init` into
# <dir>/resources/dumps:
#
#   1. the tree on PATH is TeX Live <year> (an image tag can move on);
#   2. `--init=plain.tex` and `--init=latex.ltx` exit 0 with no Error or Fatal, and write both dumps and the version stamp.
#
# For texlive_compat.sh and texlive_suite.sh. Exits 1 on the first step that fails, and 2 when <dir> holds formats already:
# theirs would pass for the new ones. Self-test: tools/release_scripts_test.sh.
set -uo pipefail

usage="usage: $0 <latexml_oxide binary> <TeX Live year> <dir>"
BIN="${1:?$usage}"
YEAR="${2:?$usage}"
DIR="${3:?$usage}"
[ -f "$BIN" ] && [ -x "$BIN" ] || { echo "::error::not an executable: $BIN"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")"

# As tools/make_formats.sh reads it: an official tree names its year in its path, a distribution's in pdftex's banner.
ambient="$(kpsewhich -var-value=SELFAUTOPARENT 2> /dev/null | sed -n 's:.*/\([0-9]\{4\}\)[A-Za-z]*$:\1:p')"
[ -n "$ambient" ] ||
  ambient="$(pdflatex --version 2> /dev/null | head -n 3 | sed -n 's:.*TeX Live \([0-9]\{4\}\).*:\1:p' | head -n 1)"
if [ "$ambient" != "$YEAR" ]; then
  echo "::error::the TeX tree on PATH is TeX Live '$ambient', expected $YEAR"
  exit 1
fi
echo "PASS year: TeX Live $YEAR"

mkdir -p "$DIR/resources/dumps" || exit 1
for f in "$DIR"/resources/dumps/*.dump.txt; do
  [ ! -e "$f" ] || { echo "::error::$f is there already"; exit 2; }
done
log="$(mktemp)"
trap 'rm -f "$log"' EXIT
for init in plain.tex latex.ltx; do
  # `--init` keeps its diagnostics to itself without LATEXML_INIT_DEBUG (ini_tex.rs).
  (cd "$DIR" && LATEXML_INIT_DEBUG=1 NO_COLOR=1 "$BIN" --init="$init") > "$log" 2>&1
  rc=$?
  errors=$(sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -acE '^(Error|Fatal):[^:[:space:]]+:')
  if [ "$rc" -ne 0 ] || [ "$errors" -ne 0 ]; then
    echo "::error::--init=$init on TeX Live $YEAR: exit $rc, $errors Error/Fatal"
    sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -aE '^(Error|Fatal):[^:[:space:]]+:' | head -n 20
    [ "$errors" -ne 0 ] || tail -n 20 "$log"
    exit 1
  fi
  echo "PASS init: --init=$init, 0 Error/Fatal"
done
for f in "plain.$YEAR.dump.txt" "latex.$YEAR.dump.txt" "texlive.$YEAR.version"; do
  [ -s "$DIR/resources/dumps/$f" ] || { echo "::error::--init on TeX Live $YEAR wrote no $f"; exit 1; }
done
wc -c "$DIR"/resources/dumps/*
