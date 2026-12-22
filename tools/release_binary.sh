#!/usr/bin/env bash
# release_binary.sh <tag> <target> <dir> — a release's binary for one platform, checked and unpacked in <dir>.
#
# Takes `latexml-oxide-<tag>-<target>.{tar.gz,zip}` and its `.sha256` from <dir> when they are there (a release run's own
# artifact), else downloads them from the GitHub Release <tag> with `gh` (GITHUB_REPOSITORY, GH_TOKEN), checks the sum,
# unpacks, runs `--version`, and prints `path=<binary>` (also to $GITHUB_OUTPUT). An absolute path, `C:/…` on Windows.
#
# Runs under GNU bash, Git Bash and macOS's bash 3.2. Self-test: tools/release_scripts_test.sh.
set -euo pipefail

usage="usage: $0 <tag> <target triple> <dir>"
tag="${1:?$usage}" target="${2:?$usage}" dir="${3:?$usage}"
case "$target" in
  *windows*) ext=zip exe=latexml_oxide.exe ;;
  *) ext=tar.gz exe=latexml_oxide ;;
esac
asset="latexml-oxide-$tag-$target.$ext"
mkdir -p "$dir"
if [ -s "$dir/$asset" ] && [ -s "$dir/$asset.sha256" ]; then
  echo "asset $asset, from $dir"
else
  echo "asset $asset, from release $tag of ${GITHUB_REPOSITORY:?}"
  gh release download "$tag" --repo "$GITHUB_REPOSITORY" --pattern "$asset" --pattern "$asset.sha256" --dir "$dir"
fi
cd "$dir"
if command -v sha256sum > /dev/null; then sha256sum -c "$asset.sha256"; else shasum -a 256 -c "$asset.sha256"; fi ||
  { echo "::error::$asset does not match its .sha256"; exit 1; }
if [ "$ext" = tar.gz ]; then
  tar -xzf "$asset"
elif command -v unzip > /dev/null; then
  unzip -q -o "$asset"
else
  7z x -y "$asset" > /dev/null
fi
here="$(if command -v cygpath > /dev/null 2>&1; then cygpath -m "$PWD"; else pwd; fi)"
bin="$(find . -name "$exe" -type f | head -n 1)"
[ -n "$bin" ] || { echo "::error::no $exe in $asset"; exit 1; }
bin="$here/${bin#./}"
chmod +x "$bin"
"$bin" --version
echo "path=$bin" | tee -a "${GITHUB_OUTPUT:-/dev/null}"
