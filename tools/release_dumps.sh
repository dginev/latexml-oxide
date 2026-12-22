#!/usr/bin/env bash
# release_dumps.sh — the one TeX Live year of format dumps a release embeds, from the job that builds them
# (.github/workflows/release-dumps.yml) to the jobs that embed or test them. The set is four files:
# `plain.<Y>.dump.txt`, `latex.<Y>.dump.txt`, `texlive.<Y>.version` and `SHA256SUMS` over the three.
#
#   release_dumps.sh pack <dumps dir> <out dir>       copy the year tools/make_formats.sh wrote and sum it; prints
#                                                     `year=<Y>` (and writes it to $GITHUB_OUTPUT)
#   release_dumps.sh verify <dir> [<year>]            the set is whole, of one year (of <year>), and matches its sums
#   release_dumps.sh loaded <latexml_oxide> <dir>     `verify`, then hello.tex converted on it: both formats load from
#                                                     <dir> with 0 errors and none is built for the TeX tree on PATH, so
#                                                     the suite that runs next runs on these bytes
#
# A failed check prints an `::error::` line and exits 1; a wrong call exits 2. Runs under the bash of every release
# runner: GNU bash on Linux, Git Bash on Windows, and macOS's bash 3.2. Self-test: tools/release_dumps_test.sh.
set -euo pipefail

usage="usage: $0 pack <dumps dir> <out dir> | verify <dir> [<year>] | loaded <latexml_oxide> <dir>"
die() { echo "::error::release dumps: $1"; exit 1; }
sha256() { if command -v sha256sum > /dev/null 2>&1; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }

# one_year <dir>: the year of the directory's dumps in $year; fails unless they are of exactly one.
one_year() {
  local f y
  year=""
  [ -d "$1" ] || die "no such directory: $1"
  for f in "$1"/plain.*.dump.txt "$1"/latex.*.dump.txt "$1"/texlive.*.version; do
    [ -e "$f" ] || continue
    y="$(basename "$f" | sed -n 's/^[a-z]*\.\(20[0-9][0-9]\)\.[a-z.]*$/\1/p')"
    [ -n "$y" ] || die "$f names no TeX Live year"
    [ -z "$year" ] || [ "$year" = "$y" ] || die "$1 holds dumps of TeX Live $year and $y; a release embeds one year"
    year="$y"
  done
  [ -n "$year" ] || die "no dumps in $1"
  for f in "plain.$year.dump.txt" "latex.$year.dump.txt" "texlive.$year.version"; do
    [ -s "$1/$f" ] || die "missing or empty: $1/$f"
  done
}

pack() {
  local out="$2"
  one_year "$1"
  mkdir -p "$out"
  [ -z "$(ls -A "$out")" ] || die "$out is not empty"
  cp "$1/plain.$year.dump.txt" "$1/latex.$year.dump.txt" "$1/texlive.$year.version" "$out/"
  (cd "$out" && sha256 "latex.$year.dump.txt" "plain.$year.dump.txt" "texlive.$year.version" > SHA256SUMS)
  cat "$out/SHA256SUMS"
  echo "year=$year" | tee -a "${GITHUB_OUTPUT:-/dev/null}"
}

verify() {
  local dir="$1" want="${2:-}" listed
  one_year "$dir"
  [ -z "$want" ] || [ "$year" = "$want" ] || die "$dir holds TeX Live $year, expected $want"
  [ -s "$dir/SHA256SUMS" ] || die "missing or empty: $dir/SHA256SUMS"
  # `-c` checks the files the list names, so the list must name these three.
  listed="$(tr -d '\r' < "$dir/SHA256SUMS" | awk '{ sub(/^\*/, "", $2); print $2 }' | LC_ALL=C sort | tr '\n' ' ')"
  [ "$listed" = "latex.$year.dump.txt plain.$year.dump.txt texlive.$year.version " ] ||
    die "$dir/SHA256SUMS lists \"$listed\""
  (cd "$dir" && sha256 -c SHA256SUMS) || die "$dir does not match its SHA256SUMS"
  echo "OK: the TeX Live $year dumps are whole and match their sums"
}

loaded() {
  local bin="$1" dir log kind
  [ -f "$bin" ] && [ -x "$bin" ] || { echo "::error::not an executable: $bin"; exit 2; }
  verify "$2"
  bin="$(cd "$(dirname "$bin")" && pwd)/$(basename "$bin")"
  dir="$(cd "$2" && pwd)"
  work="$(mktemp -d)"
  trap 'rm -rf "$work"' EXIT
  mkdir "$work/cache"
  cp "$(dirname "${BASH_SOURCE[0]}")/../latexml_oxide/tests/hello/hello.tex" "$work/"
  log="$work/log.txt"
  (cd "$work" && NO_COLOR=1 LATEXML_DUMP_DIR="$dir" LATEXML_DUMP_DIR_ONLY=1 LATEXML_FORMAT_CACHE="$work/cache" \
    "$bin" --timeout=180 --destination=hello.html hello.tex) > "$log" 2>&1 || {
    tail -n 40 "$log"
    die "hello.tex does not convert on $dir"
  }
  for kind in plain latex; do
    grep -F "entries from $dir/$kind.$year.dump.txt (" "$log" | grep -E 'Loaded [0-9]+ entries .*, 0 errors\)' || {
      grep -E 'dump_reader:loaded|other_tree|format_dumps' "$log" || true
      die "the $kind format was not loaded from $dir/$kind.$year.dump.txt"
    }
  done
  # A dump of another tree is passed over and one built for this tree, into the cache.
  [ -z "$(ls -A "$work/cache")" ] || die "a format was built for this TeX tree instead of using $dir"
  echo "OK: both TeX Live $year formats load from $dir; none was built"
}

case "${1:-}:$#" in
  pack:3) pack "$2" "$3" ;;
  verify:2 | verify:3) verify "$2" "${3:-}" ;;
  loaded:3) loaded "$2" "$3" ;;
  *) echo "$usage" >&2; exit 2 ;;
esac
