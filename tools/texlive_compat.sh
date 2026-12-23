#!/usr/bin/env bash
# texlive_compat.sh <latexml_oxide binary> <year> — one TeX Live year of .github/workflows/texlive-compat.yml, run
# inside that year's container (or on any machine whose PATH has the tree):
#
#   1. tools/texlive_formats.sh: the tree is TeX Live <year>, and both `--init` runs are clean and write their formats;
#   2. tools/artifact_check.sh tex: the first conversion builds both formats for the tree as a user's does, and hello, raw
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

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
bash "$TOOLS/texlive_formats.sh" "$BIN" "$YEAR" "$work" || exit

ARTIFACT_CHECK_DEV_BINARY=1 bash "$TOOLS/artifact_check.sh" "$BIN" tex
