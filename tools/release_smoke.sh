#!/usr/bin/env bash
# release_smoke.sh <latexml_oxide binary> <hello.tex> — the conversion smoke every release leg runs on the binary it
# ships, through tools/artifact_check.sh (release.yml; DG 2026-11-21, after rc1's macOS and Windows legs ran only
# `--version`).
#
# Converts <hello.tex> with the repository's resources/ moved aside, so the binary must serve its dumps, schema and
# XSLT/CSS from memory (CLAUDE.md "Self-contained, portable binary"), and fails unless the conversion exits 0, logs
# no Error or Fatal, and writes HTML that kept the text and carries LaTeXML's ltx_ classes. No TeX Live is needed:
# without it a release binary converts on the format dump embedded in it (one built with no dump to embed, on the
# no-dump branch, OXIDIZED_DESIGN_DIVERGENCES #1095); tools/artifact_check.sh asserts which format a binary loads.
# A second run, `--css=ar5iv.css --nodefaultresources`, must write the bundled ar5iv.css (tools/ar5iv-css.pin) from the
# binary beside the page, its banner line followed by the pinned file's exact bytes (AR5IV_CSS_SHA256), and link it as
# the page's only stylesheet. Two more runs, `--css=ar5iv.css` and `--css=./ar5iv.css` beside a user's own ar5iv.css
# in the destination, must leave that file as it was; in a destination apart from the source, a user's ar5iv.css must
# be kept as well, and an empty one written from the binary.
#
# Runs under the bash of every release runner: GNU bash on Linux, Git Bash on Windows, and macOS's bash 3.2.
set -uo pipefail

BIN="${1:?usage: $0 <latexml_oxide binary> <hello.tex>}"
TEX="${2:?usage: $0 <latexml_oxide binary> <hello.tex>}"
[ -x "$BIN" ] || { echo "::error::not an executable: $BIN"; exit 2; }
[ -s "$TEX" ] || { echo "::error::no such input: $TEX"; exit 2; }

# A native Windows binary needs Windows paths; Git Bash's automatic argument conversion skips `--opt=/path`.
native() { if command -v cygpath > /dev/null 2>&1; then cygpath -m "$1"; else printf '%s' "$1"; fi; }
sha256() { if command -v sha256sum > /dev/null 2>&1; then sha256sum | awk '{print $1}'; else shasum -a 256 | awk '{print $1}'; fi; }
pin="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/ar5iv-css.pin"
want="$(sed -n 's/^AR5IV_CSS_SHA256=//p' "$pin" 2> /dev/null | head -n1)"
[ -n "$want" ] || { echo "::error::no AR5IV_CSS_SHA256 in $pin"; exit 2; }

out="$(mktemp -d)"
hidden=""
restore() {
  if [ -n "$hidden" ] && [ -d "$hidden" ]; then mv "$hidden" resources; fi
  rm -rf "$out"
}
trap restore EXIT
if [ -d resources ]; then
  hidden="resources.release-smoke"
  mv resources "$hidden"
fi

NO_COLOR=1 "$BIN" --destination="$(native "$out")/hello.html" --log="$(native "$out")/hello.latexml.log" \
  "$(native "$TEX")" > "$out/log" 2>&1
rc=$?
esc=$'\033'
log="$(sed "s/${esc}\\[[0-9;]*m//g" "$out/log")"
status=0
fail() { echo "::error::release smoke: $1"; status=1; }
[ "$rc" -eq 0 ] || fail "latexml_oxide exited $rc"
errs=$(printf '%s\n' "$log" | grep -cE '^(Error|Fatal):')
[ "$errs" -eq 0 ] || fail "$errs Error/Fatal line(s)"
if [ ! -s "$out/hello.html" ]; then
  fail "no HTML written"
else
  grep -q 'ltx_' "$out/hello.html" || fail "the HTML has no ltx_ classes (embedded CSS/XSLT not applied)"
  grep -q 'Hello World' "$out/hello.html" || fail "the HTML lost the text \"Hello World\""
fi
if [ "$status" -ne 0 ]; then
  printf '%s\n' "$log" | tail -40
  exit 1
fi
echo "OK: $(basename "$TEX") converts clean with resources/ moved aside ($(wc -c < "$out/hello.html" | tr -d ' ') bytes, 0 errors)"

a5="$out/ar5iv"
NO_COLOR=1 "$BIN" --css=ar5iv.css --nodefaultresources --destination="$(native "$a5")/main.html" \
  --log="$(native "$a5")/main.latexml.log" "$(native "$TEX")" > "$out/log.ar5iv" 2>&1
rc=$?
log="$(sed "s/${esc}\\[[0-9;]*m//g" "$out/log.ar5iv")"
[ "$rc" -eq 0 ] || fail "--css=ar5iv.css: latexml_oxide exited $rc"
n=$(printf '%s\n' "$log" | grep -cE '^(Error|Fatal):|^Warning:.*ar5iv')
[ "$n" -eq 0 ] || fail "--css=ar5iv.css: $n Error/Fatal or ar5iv Warning line(s)"
grep -q '^/\*! ar5iv-css ' < <(head -n 1 "$a5/ar5iv.css" 2> /dev/null) || fail "ar5iv.css not written from the embedded copy"
got="$(tail -n +2 "$a5/ar5iv.css" 2> /dev/null | sha256)"
[ "$got" = "$want" ] || fail "ar5iv.css below its banner has sha256 $got, tools/ar5iv-css.pin wants $want"
links=$(grep -o '<link rel="stylesheet"[^>]*>' "$a5/main.html" 2> /dev/null)
[ "$links" = '<link rel="stylesheet" href="ar5iv.css" type="text/css">' ] || fail "stylesheet links: ${links:-none}"
if [ "$status" -ne 0 ]; then
  printf '%s\n' "$log" | tail -40
  exit 1
fi
echo "OK: --css=ar5iv.css --nodefaultresources writes the bundled ar5iv.css ($(wc -c < "$a5/ar5iv.css" | tr -d ' ') bytes, sha256 matches the pin) and links only it"

# A user's own ar5iv.css that is also the destination file is theirs: kept, not replaced by the bundled copy.
own='/* my own */ body{color:red}'
i=0
for spelling in ar5iv.css ./ar5iv.css; do
  i=$((i + 1))
  d="$out/own$i"
  mkdir -p "$d" && cp "$TEX" "$d/main.tex" && printf '%s\n' "$own" > "$d/ar5iv.css"
  NO_COLOR=1 "$BIN" --css="$spelling" --nodefaultresources --destination="$(native "$d")/main.html" \
    --log="$(native "$d")/main.latexml.log" "$(native "$d/main.tex")" > "$out/log.own" 2>&1
  rc=$?
  [ "$rc" -eq 0 ] || fail "--css=$spelling beside a user's ar5iv.css: latexml_oxide exited $rc"
  [ "$(cat "$d/ar5iv.css")" = "$own" ] || fail "--css=$spelling replaced the user's own ar5iv.css"
done
if [ "$status" -ne 0 ]; then
  sed "s/${esc}\\[[0-9;]*m//g" "$out/log.own" | tail -40
  exit 1
fi
echo "OK: --css=ar5iv.css and --css=./ar5iv.css keep a user's own ar5iv.css in the destination"

# A destination apart from the source: a user's ar5iv.css there is kept too, and an empty one is written from the binary.
for kind in sep empty; do
  d="$out/$kind"
  mkdir -p "$d"
  if [ "$kind" = sep ]; then printf '%s\n' "$own" > "$d/ar5iv.css"; else : > "$d/ar5iv.css"; fi
  NO_COLOR=1 "$BIN" --css=ar5iv.css --nodefaultresources --destination="$(native "$d")/main.html" \
    --log="$(native "$d")/main.latexml.log" "$(native "$TEX")" > "$out/log.$kind" 2>&1
  rc=$?
  [ "$rc" -eq 0 ] || fail "--css=ar5iv.css into a separate destination ($kind): latexml_oxide exited $rc"
done
[ "$(cat "$out/sep/ar5iv.css")" = "$own" ] || fail "--css=ar5iv.css replaced a user's ar5iv.css in a separate destination"
got="$(tail -n +2 "$out/empty/ar5iv.css" 2> /dev/null | sha256)"
[ "$got" = "$want" ] || fail "an empty ar5iv.css in the destination was not written from the bundled copy (sha256 $got)"
if [ "$status" -ne 0 ]; then
  sed "s/${esc}\\[[0-9;]*m//g" "$out/log.sep" "$out/log.empty" | tail -40
  exit 1
fi
echo "OK: a user's ar5iv.css in a separate destination is kept, and an empty one is written from the bundled copy"
