#!/usr/bin/env bash
# release_assets.sh <tag> <dir> — the files a release publishes, collected in <dir> from the jobs that made them.
#
# Each of the five platform archives and two .deb files is there with a `.sha256` that names it and matches it (the sum
# make_release.sh took on the build leg), and so are the three files without one. A file it does not list fails too: a
# new leg's artifact must be named here to be published. BUILD-INPUTS must name <tag> and the sum of this Cargo.lock.
# RELEASE_BODY.md, the page's text (make_release.sh, on the Linux x86_64 leg), must be beside them: the step that appends
# the generated notes would create it without the text. It is not among the files printed.
#
# Prints the files, also as the multi-line output `files` of a workflow step ($GITHUB_OUTPUT). A fault prints an
# `::error::` line each and exits 1. Self-test: tools/release_scripts_test.sh.
set -euo pipefail

usage="usage: $0 <tag> <dir>"
tag="${1:?$usage}" dir="${2:?$usage}"
dir="${dir%/}"
summed=(
  "latexml-oxide-$tag-x86_64-unknown-linux-gnu.tar.gz"
  "latexml-oxide_$tag-1_amd64.deb"
  "latexml-oxide-$tag-aarch64-unknown-linux-gnu.tar.gz"
  "latexml-oxide_$tag-1_arm64.deb"
  "latexml-oxide-$tag-aarch64-apple-darwin.tar.gz"
  "latexml-oxide-$tag-x86_64-apple-darwin.tar.gz"
  "latexml-oxide-$tag-x86_64-pc-windows-msvc.zip"
)
plain=(THIRD-PARTY-NOTICES BUILD-INPUTS Cargo.lock)
faults=0
fault() {
  echo "::error::release assets: $1"
  faults=$((faults + 1))
}

[ -d "$dir" ] || { echo "::error::release assets: no such directory: $dir"; exit 1; }
files=()
for f in "${summed[@]}"; do
  files+=("$f" "$f.sha256")
  [ -s "$dir/$f" ] && [ -s "$dir/$f.sha256" ] || { fault "missing or empty: $f or its .sha256"; continue; }
  # `<sum>  <file>`, or `<sum> *<file>` from Git Bash.
  read -r want named _ < <(tr -d '\r' < "$dir/$f.sha256") || true
  got="$(sha256sum "$dir/$f")"
  if [ "${named#\*}" != "$f" ]; then
    fault "$f.sha256 names '${named#\*}'"
  elif [ "$want" != "${got%% *}" ]; then
    fault "$f does not match its .sha256"
  else
    echo "$want  $f"
  fi
done
for f in "${plain[@]}"; do
  files+=("$f")
done
for f in "${plain[@]}" RELEASE_BODY.md; do
  [ -s "$dir/$f" ] || fault "missing or empty: $f"
done
if [ -s "$dir/BUILD-INPUTS" ] && [ -s "$dir/Cargo.lock" ]; then
  input() { sed -n "s/^$1=//p" "$dir/BUILD-INPUTS"; }
  got="$(sha256sum "$dir/Cargo.lock")"
  [ "$(input GIT_TAG)" = "$tag" ] || fault "BUILD-INPUTS is of the tag '$(input GIT_TAG)'"
  [ "$(input CARGO_LOCK_SHA256)" = "${got%% *}" ] || fault "Cargo.lock does not match BUILD-INPUTS' CARGO_LOCK_SHA256"
fi
listed="$(printf '%s\n' "${files[@]}")"
while IFS= read -r path; do
  f="${path#"$dir"/}"
  [ "$f" = RELEASE_BODY.md ] || grep -qxF -- "$f" <<< "$listed" || fault "not a file this release publishes: $f"
done < <(find "$dir" -mindepth 1)
[ "$faults" -eq 0 ] || exit 1
{
  echo "files<<END_OF_FILES"
  printf '%s\n' "${files[@]/#/$dir/}"
  echo END_OF_FILES
} | tee -a "${GITHUB_OUTPUT:-/dev/null}"
echo "OK: ${#files[@]} files of $tag, each sum matches"
