#!/usr/bin/env bash
# container_smoke.sh cli|worker <image> — what a user's `docker run` of a published image does with figures
# (.github/workflows/docker.yml, before the image gets its tag).
#
# Runs the image as shipped, its entrypoint as PID 1, on tools/container_smoke/figures.tex (one PDF and one EPS figure),
# and fails unless it exits 0 with no Error or Fatal and the page links two images, each there and a web image. The
# 0.8.0 images failed every PDF and EPS figure this way (a process running as PID 1 lost its converters' exit status),
# while the Dockerfile's build-time self-tests, which run under /bin/sh, passed.
#   cli     `latexml_oxide` on the document; it must also load both formats from the image's LATEXML_DUMP_DIR and build none.
#   worker  `cortex_worker --standalone` on the document as a ZIP, as the fleet gets it.
#
# Needs docker and python3. Self-test: tools/release_scripts_test.sh.
set -uo pipefail

usage="usage: $0 cli|worker <image>"
KIND="${1:?$usage}"
IMAGE="${2:?$usage}"
case "$KIND" in cli | worker) ;; *) echo "$usage" >&2; exit 2 ;; esac
SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/container_smoke"

work="$(mktemp -d)"
name="container-smoke-$KIND-$$"
trap 'docker rm -f "$name" > /dev/null 2>&1; rm -rf "$work"' EXIT
fails=0
fail() { echo "::error::container smoke ($KIND): $1"; fails=$((fails + 1)); }

# The output is copied out of the stopped container: a bind-mounted output directory would hold root's files.
if [ "$KIND" = cli ]; then
  docker run --name "$name" -v "$SRC:/work:ro" "$IMAGE" --destination=/tmp/out/figures.html figures.tex \
    > "$work/log" 2>&1
else
  python3 -I -m zipfile -c "$work/in.zip" "$SRC"/figures.tex "$SRC"/fig-pdf.pdf "$SRC"/fig-eps.eps
  docker run --name "$name" -v "$work/in.zip:/in.zip:ro" "$IMAGE" --standalone --input /in.zip --output /tmp/out.zip \
    > "$work/log" 2>&1
fi
rc=$?
[ "$rc" -eq 0 ] || fail "docker run exited $rc"
if [ "$KIND" = cli ]; then
  docker cp "$name:/tmp/out" "$work/out" > /dev/null || fail "the container wrote no /tmp/out"
else
  docker cp "$name:/tmp/out.zip" "$work/out.zip" > /dev/null && python3 -I -m zipfile -e "$work/out.zip" "$work/out" ||
    fail "the container wrote no result ZIP"
fi

sed 's/\x1b\[[0-9;]*m//g' "$work/log" > "$work/log.txt"
n=$(grep -cE '^(Error|Fatal):[^:[:space:]]+:' "$work/log.txt")
[ "$n" -eq 0 ] || fail "$n Error/Fatal line(s)"
if [ -s "$work/out/figures.html" ]; then
  images=0
  # An SVG may be placed by <object> or <embed>. The page's own logo is a `data:` URI.
  for src in $(grep -oE '<(img|object|embed) [^>]*' "$work/out/figures.html" | grep -oE ' (src|data)="[^":]+"' |
    sed 's/.*="//; s/"$//' | sort -u); do
    f="$work/out/$src"
    if [ ! -s "$f" ]; then
      fail "the page links $src, which is missing or empty"
    # No pipe: `grep -q` leaves at its match, and under pipefail a `head` still writing then fails the check (uutils).
    elif ! { grep -qa 'PNG' < <(head -c 4 "$f") || grep -qa '<svg' < <(head -c 400 "$f"); }; then
      fail "$src is neither a PNG nor an SVG"
    else
      images=$((images + 1))
      echo "  image $src, $(wc -c < "$f" | tr -d ' ') bytes"
    fi
  done
  [ "$images" -eq 2 ] || fail "$images usable image(s) on the page, expected 2 (one PDF, one EPS figure)"
else
  fail "no figures.html"
fi

if [ "$KIND" = cli ]; then
  dumps="$(docker inspect --format '{{range .Config.Env}}{{println .}}{{end}}' "$IMAGE" | sed -n 's/^LATEXML_DUMP_DIR=//p')"
  n=$(grep -cF "entries from ${dumps:-<no LATEXML_DUMP_DIR>}/" "$work/log.txt")
  [ "$n" -eq 2 ] || fail "$n of the 2 formats loaded from the image's LATEXML_DUMP_DIR (${dumps:-unset})"
  grep -qF '[format_dumps]' "$work/log.txt" && fail "the first run built a format"
fi

if [ "$fails" -ne 0 ]; then
  tail -n 60 "$work/log.txt"
  exit 1
fi
echo "OK: $KIND image $IMAGE converts a PDF and an EPS figure$([ "$KIND" = cli ] && echo ', on its prebuilt formats')"
