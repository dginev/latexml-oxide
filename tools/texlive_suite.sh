#!/usr/bin/env bash
# texlive_suite.sh <year> <k>/<n> <archive dir> <out dir> — one share of the full test suite on the TeX Live <year> that is
# on PATH, from binaries built elsewhere: a leg of .github/workflows/texlive-compat.yml, in that year's container. Run it at
# the root of a checkout that sits at the build's path: tests name files of the tree and of target/ as the compiler saw them.
#
# <archive dir> holds `suite.tar.zst` (`cargo nextest archive --cargo-profile ci --workspace`) and the `cargo-nextest` that
# wrote it. A failing test does not fail this script: <out dir> gets the verdicts for tools/texlive_suite_report.py, which
# holds them against the year's list. What does fail it is a share that proves nothing: another year's tree, an archive that
# does not load here, a format that is not built or not loaded, no test run.
#
# As root (a container) it first installs what the tests need, then goes on as the checkout's owner: root reads and writes
# what a user may not. Self-test: tools/release_scripts_test.sh.
set -uo pipefail

usage="usage: $0 <TeX Live year> <k>/<n> <archive dir> <out dir>"
YEAR="${1:?$usage}"
SHARE="${2:?$usage}"
FROM="${3:?$usage}"
OUT="${4:?$usage}"
TOOLS="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$PWD"
die() { echo "::error::suite on TeX Live $YEAR, share $SHARE: $1"; exit 1; }
[[ $SHARE =~ ^[1-9][0-9]*/[1-9][0-9]*$ ]] || { echo "$usage" >&2; exit 2; }
[ -s "$FROM/suite.tar.zst" ] && [ -s "$FROM/cargo-nextest" ] || die "no suite.tar.zst and cargo-nextest in $FROM"

if [ "$(id -u)" = 0 ] && [ -z "${SUITE_AS_OWNER:-}" ]; then
  apt=(apt-get -o Acquire::Retries=5 -o Acquire::http::Timeout=60 -o Acquire::https::Timeout=60)
  # The programs the tests call, but for TeX's: ci_apt_suite.txt's, and git, which a runner has.
  { "${apt[@]}" update && "${apt[@]}" install -y --no-install-recommends libxml2-utils jing mupdf-tools poppler-utils git; } \
    > /tmp/apt.log 2>&1 ||
    { tail -n 20 /tmp/apt.log; die "apt-get could not install what the tests need"; }
  owner="$(stat -c %u:%g "$ROOT")"
  home="$(mktemp -d)" && chown "$owner" "$home" || die "no home directory for $owner"
  exec setpriv --reuid="${owner%:*}" --regid="${owner#*:}" --clear-groups \
    env HOME="$home" LANG=C.UTF-8 SUITE_AS_OWNER=1 bash "$0" "$@"
fi

mkdir -p "$OUT" && OUT="$(cd "$OUT" && pwd)" || die "cannot write $OUT"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cp "$FROM/cargo-nextest" "$work/" && chmod +x "$work/cargo-nextest" || die "cannot copy cargo-nextest"
archive=(--archive-file "$FROM/suite.tar.zst" --extract-to "$ROOT" --extract-overwrite --workspace-remap "$ROOT" --profile ci)
junit="$ROOT/target/nextest/ci/junit.xml"
[ ! -e "$junit" ] || die "$junit is there already: another run's verdicts"

# Asks every test binary for its tests, so one that cannot load here (exit 127) stops the share.
"$work/cargo-nextest" nextest list "${archive[@]}" --message-format json > "$work/tests.json" ||
  die "nextest list exited $?: the archive does not load on this machine"

bash "$TOOLS/texlive_formats.sh" "$ROOT/target/ci/latexml_oxide" "$YEAR" "$ROOT" || die "no formats"
bash "$TOOLS/release_dumps.sh" pack "$ROOT/resources/dumps" "$work/dumps" > /dev/null &&
  bash "$TOOLS/release_dumps.sh" loaded "$ROOT/target/ci/latexml_oxide" "$work/dumps" || die "the formats do not load"

# A second try, so that one slow moment of the runner is no failure; the report names what needed it.
rc=0
LATEXML_TEST_SKIP_LOG="$OUT/skips.tsv" LATEXML_SVG_TESTS=1 \
  "$work/cargo-nextest" nextest run "${archive[@]}" --no-fail-fast --retries 1 --partition "slice:$SHARE" || rc=$?
# 100: a test failed. Anything else is nextest's own failure (4: no test to run; 104: a binary did not list its tests).
[ "$rc" = 0 ] || [ "$rc" = 100 ] || die "nextest run exited $rc: the tests did not run"
ran="$(grep -c '<testcase ' "$junit" 2> /dev/null)"
[ "${ran:-0}" -gt 0 ] || die "nextest wrote no verdict in $junit"
cp "$junit" "$work/tests.json" "$OUT/" && printf '%s\t%s\n' "$YEAR" "$SHARE" > "$OUT/share" || die "cannot write $OUT"
echo "PASS share $SHARE: $ran tests ran on TeX Live $YEAR"
