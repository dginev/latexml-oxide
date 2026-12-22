#!/usr/bin/env bash
# texlive_compat.sh <latexml_oxide binary> <year> — one TeX Live year of .github/workflows/texlive-compat.yml, run
# inside that year's container (or on any machine whose PATH has the tree):
#
#   1. the tree on PATH is TeX Live <year> (an image tag can move on);
#   2. `--init=plain.tex` and `--init=latex.ltx` exit 0 with no Error or Fatal, and write both dumps and the version stamp;
#   3. tools/artifact_check.sh tex: the first conversion builds both formats for the tree as a user's does, and hello, raw
#      xparse.sty/expl3.sty and expl3/ltcmd/hook code convert on them with no Error and their text.
#
# INSTALL_LIBS=1 first installs the binary's libxml2 and libxslt with apt-get (the containers lack them).
# Exits 1 on the first step that fails. Self-test: tools/release_scripts_test.sh.
set -uo pipefail

usage="usage: $0 <latexml_oxide binary> <TeX Live year>"
BIN="${1:?$usage}"
YEAR="${2:?$usage}"
TOOLS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
[ -f "$BIN" ] && [ -x "$BIN" ] || { echo "::error::not an executable: $BIN"; exit 2; }
BIN="$(cd "$(dirname "$BIN")" && pwd)/$(basename "$BIN")"

if [ "${INSTALL_LIBS:-}" = 1 ]; then
  apt=(apt-get -o Acquire::Retries=5 -o Acquire::http::Timeout=60 -o Acquire::https::Timeout=60)
  "${apt[@]}" update && "${apt[@]}" install -y --no-install-recommends libxml2 libxslt1.1 ca-certificates ||
    { echo "::error::TL $YEAR: apt-get could not install libxml2 and libxslt"; exit 1; }
fi

# As tools/make_formats.sh reads it: an official tree names its year in its path, a distribution's in pdftex's banner.
ambient="$(kpsewhich -var-value=SELFAUTOPARENT 2> /dev/null | sed -n 's:.*/\([0-9]\{4\}\)[A-Za-z]*$:\1:p')"
[ -n "$ambient" ] ||
  ambient="$(pdflatex --version 2> /dev/null | head -n 3 | sed -n 's:.*TeX Live \([0-9]\{4\}\).*:\1:p' | head -n 1)"
if [ "$ambient" != "$YEAR" ]; then
  echo "::error::the TeX tree on PATH is TeX Live '$ambient', expected $YEAR"
  exit 1
fi
echo "PASS year: TeX Live $YEAR"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/resources/dumps"
for init in plain.tex latex.ltx; do
  log="$work/$init.log"
  # `--init` keeps its diagnostics to itself without LATEXML_INIT_DEBUG (ini_tex.rs).
  (cd "$work" && LATEXML_INIT_DEBUG=1 NO_COLOR=1 "$BIN" --init="$init") > "$log" 2>&1
  rc=$?
  errors=$(sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -acE '(Error|Fatal):[^:[:space:]]+:')
  if [ "$rc" -ne 0 ] || [ "$errors" -ne 0 ]; then
    echo "::error::--init=$init on TeX Live $YEAR: exit $rc, $errors Error/Fatal"
    sed 's/\x1b\[[0-9;]*m//g' "$log" | grep -aE '(Error|Fatal):[^:[:space:]]+:' | head -n 20
    [ "$errors" -ne 0 ] || tail -n 20 "$log"
    exit 1
  fi
  echo "PASS init: --init=$init, 0 Error/Fatal"
done
for f in "plain.$YEAR.dump.txt" "latex.$YEAR.dump.txt" "texlive.$YEAR.version"; do
  [ -s "$work/resources/dumps/$f" ] || { echo "::error::--init on TeX Live $YEAR wrote no $f"; exit 1; }
done
wc -c "$work"/resources/dumps/*

ARTIFACT_CHECK_DEV_BINARY=1 bash "$TOOLS/artifact_check.sh" "$BIN" tex
