#!/usr/bin/env bash
# Offline self-test for tools/release_dumps.sh and tools/ci_apt_install.sh's `@list` (made-up dumps, fake binaries).
set -euo pipefail
TOOLS="$(cd "$(dirname "$0")" && pwd)"
SCRIPT="$TOOLS/release_dumps.sh"
unset GITHUB_OUTPUT
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
npass=0
nfail=0
# expect <exit code> <text of the output> <name> <command>...
expect() {
  local code="$1" text="$2" name="$3" out rc=0
  shift 3
  out="$("$@" 2>&1)" || rc=$?
  if [ "$rc" = "$code" ] && grep -qF -- "$text" <<< "$out"; then
    echo "ok   $name"
    npass=$((npass + 1))
  else
    printf 'FAIL %s: exit %s (want %s), no "%s" in:\n%s\n' "$name" "$rc" "$code" "$text" "$out" >&2
    nfail=$((nfail + 1))
  fi
}
dumps() { # dumps <dir> <year>
  mkdir -p "$1"
  echo "plain $2" > "$1/plain.$2.dump.txt"
  echo "latex $2" > "$1/latex.$2.dump.txt"
  echo "kpathsea version" > "$1/texlive.$2.version"
}
set_of() { # set_of <dir>: a good packed set of 2025
  dumps "$1.src" 2025
  bash "$SCRIPT" pack "$1.src" "$1" > /dev/null
}

dumps "$T/made" 2025
expect 0 "year=2025" "pack names the year" bash "$SCRIPT" pack "$T/made" "$T/good"
expect 0 "TeX Live 2025 dumps are whole" "a packed set verifies" bash "$SCRIPT" verify "$T/good"
expect 0 "TeX Live 2025 dumps are whole" "its year is the expected one" bash "$SCRIPT" verify "$T/good" 2025
expect 1 "is not empty" "pack writes into an empty directory only" bash "$SCRIPT" pack "$T/made" "$T/good"
expect 1 "holds TeX Live 2025, expected 2026" "wrong year" bash "$SCRIPT" verify "$T/good" 2026
for f in plain.2025.dump.txt latex.2025.dump.txt texlive.2025.version SHA256SUMS; do
  set_of "$T/less-$f"
  rm "$T/less-$f/$f"
  expect 1 "missing or empty: $T/less-$f/$f" "missing $f" bash "$SCRIPT" verify "$T/less-$f"
done
set_of "$T/empty"
: > "$T/empty/latex.2025.dump.txt"
expect 1 "missing or empty" "an empty latex dump" bash "$SCRIPT" verify "$T/empty"
set_of "$T/sum"
echo changed >> "$T/sum/latex.2025.dump.txt"
expect 1 "does not match its SHA256SUMS" "wrong sum" bash "$SCRIPT" verify "$T/sum"
set_of "$T/short"
grep -v plain "$T/good/SHA256SUMS" > "$T/short/SHA256SUMS"
expect 1 "SHA256SUMS lists" "a sum list that names two of the three files" bash "$SCRIPT" verify "$T/short"
set_of "$T/two"
dumps "$T/two" 2024
expect 1 "a release embeds one year" "two years" bash "$SCRIPT" verify "$T/two"
expect 1 "a release embeds one year" "two years are not packed" bash "$SCRIPT" pack "$T/two" "$T/two-out"
mkdir "$T/none"
expect 1 "no dumps in" "no dumps" bash "$SCRIPT" verify "$T/none"
expect 1 "no such directory" "no directory" bash "$SCRIPT" verify "$T/nowhere"
expect 2 "usage" "no arguments" bash "$SCRIPT"

# `loaded`, on fake binaries that print the engine's load lines.
fake() { # fake <name> <shell code run in the conversion's directory>
  printf '#!/usr/bin/env bash\nD="$LATEXML_DUMP_DIR"\n%s\n' "$2" > "$T/$1"
  chmod +x "$T/$1"
}
loads='for k in plain latex; do echo "Info:dump_reader:loaded Loaded 9 entries from $D/$k.2025.dump.txt (0 skipped, 0 errors)"; done'
fake loads "$loads"
fake builds "$loads; mkdir \"\$LATEXML_FORMAT_CACHE/key\""
fake elsewhere "${loads//\$D\//\/home\/me\/resources\/dumps\/}"
fake errs "${loads//0 errors/3 errors}"
fake nodump 'echo "Info:latex_dump:missing no dump found"'
fake crashes "$loads; exit 1"
expect 0 "both TeX Live 2025 formats load" "loaded from the set" bash "$SCRIPT" loaded "$T/loads" "$T/good"
expect 1 "a format was built for this TeX tree" "a format built beside it" bash "$SCRIPT" loaded "$T/builds" "$T/good"
expect 1 "the plain format was not loaded from" "wrong path loaded" bash "$SCRIPT" loaded "$T/elsewhere" "$T/good"
expect 1 "the plain format was not loaded from" "a load with errors" bash "$SCRIPT" loaded "$T/errs" "$T/good"
expect 1 "the plain format was not loaded from" "no dump loaded" bash "$SCRIPT" loaded "$T/nodump" "$T/good"
expect 1 "hello.tex does not convert" "a conversion that fails" bash "$SCRIPT" loaded "$T/crashes" "$T/good"
expect 1 "does not match its SHA256SUMS" "loaded checks the sums first" bash "$SCRIPT" loaded "$T/loads" "$T/sum"
expect 2 "not an executable" "no binary" bash "$SCRIPT" loaded "$T/absent" "$T/good"

# The package list, with `sudo` replaced by one that prints apt's install line.
mkdir "$T/bin"
printf '#!/bin/sh\ncase " $* " in *" install "*) echo "$*" ;; esac\n' > "$T/bin/sudo"
chmod +x "$T/bin/sudo"
printf '# a comment\nalpha beta # why\n\n  gamma\n' > "$T/list"
apt() { PATH="$T/bin:$PATH" APT_MIRROR_LIST="$T/none/x" bash "$TOOLS/ci_apt_install.sh" "$@"; }
if grep -qsx 'Origin: Ubuntu' /var/lib/apt/lists/*InRelease; then
  expect 0 "--no-install-recommends one alpha beta gamma two" "@list among packages" apt one "@$T/list" two
  expect 0 "texlive-lang-czechslovak tex-gyre jing mupdf-tools poppler-utils" "the suite's list" \
    apt "@$TOOLS/ci_apt_suite.txt"
fi
expect 2 "no such package list" "a missing list" apt "@$T/nolist"
: > "$T/blank"
expect 2 "names no package" "an empty list" apt "@$T/blank"

echo "release_dumps_test: $npass passed, $nfail failed"
[ "$nfail" -eq 0 ]
