#!/usr/bin/env bash
# Offline self-test for the scripts the release, compatibility and image workflows run: docker_pull_retry.sh,
# texlive_compat.sh, release_binary.sh, container_smoke.sh (a fake `docker`, `gh` and TeX) and check_workflows.py.
# Their passing runs on real binaries, trees and images are the workflows' own.
set -euo pipefail
TOOLS="$(cd "$(dirname "$0")" && pwd)"
unset GITHUB_OUTPUT GITHUB_STEP_SUMMARY GITHUB_ACTIONS
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
mkdir "$T/bin"
export PATH="$T/bin:$PATH" T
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
script() { # script <path>, its text on stdin
  { echo '#!/usr/bin/env bash'; cat; } > "$1"
  chmod +x "$1"
}

# --- docker_pull_retry.sh: a pull that works after $T/failures failures.
script "$T/bin/docker" <<'E2'
case "$1" in
  pull) n=$(cat "$T/failures"); echo $((n - 1)) > "$T/failures"; [ "$n" -le 0 ] ;;
  system) exit 0 ;;
esac
E2
export PULL_BACKOFF=0
echo 2 > "$T/failures"
expect 0 "attempt 3" "a pull that fails twice" bash "$TOOLS/docker_pull_retry.sh" some/image
echo 9 > "$T/failures"
expect 1 "failed for some/image after 4 attempts" "a pull that keeps failing" bash "$TOOLS/docker_pull_retry.sh" some/image

# --- texlive_compat.sh: the year, the `--init` gate and the files written, on a fake tree and binary.
script "$T/bin/kpsewhich" <<< 'echo /opt/texlive/2025'
script "$T/engine" <<'E2'
[ -z "${INIT_SAYS:-}" ] || echo "$INIT_SAYS"
case "$1" in
  --init=plain.tex) echo x > resources/dumps/plain.2025.dump.txt ;;
  --init=latex.ltx) [ -n "${NO_LATEX:-}" ] || echo x > resources/dumps/latex.2025.dump.txt
                    echo x > resources/dumps/texlive.2025.version ;;
esac
E2
compat="$TOOLS/texlive_compat.sh"
expect 1 "is TeX Live '2025', expected 2024" "compat: wrong year" bash "$compat" "$T/engine" 2024
expect 1 "--init=plain.tex on TeX Live 2025: exit 0, 1 Error/Fatal" "compat: an init with an Error" \
  env INIT_SAYS='x) Error:undefined:\foo Undefined' bash "$compat" "$T/engine" 2025
expect 1 "wrote no latex.2025.dump.txt" "compat: an init that writes no dump" \
  env NO_LATEX=1 bash "$compat" "$T/engine" 2025
expect 2 "not an executable" "compat: no binary" bash "$compat" "$T/absent" 2025

# --- release_binary.sh: a release run's own artifact, and one `gh` downloads.
asset=latexml-oxide-1.2.3-x86_64-unknown-linux-gnu.tar.gz
mkdir -p "$T/pack/latexml-oxide-1.2.3" "$T/release"
script "$T/pack/latexml-oxide-1.2.3/latexml_oxide" <<< 'echo latexml_oxide 1.2.3'
tar -czf "$T/release/$asset" -C "$T/pack" latexml-oxide-1.2.3
(cd "$T/release" && sha256sum "$asset" > "$asset.sha256")
# gh release download <tag> … --dir <dir>
script "$T/bin/gh" <<< '[ "$3" = 1.2.3 ] || { echo "release not found"; exit 1; }; cp "$T"/release/* "${@: -1}/"'
export GITHUB_REPOSITORY=o/r
fetch="$TOOLS/release_binary.sh"
cp -r "$T/release" "$T/own"
expect 0 "path=$T/own/latexml-oxide-1.2.3/latexml_oxide" "binary: from the run's artifact" \
  bash "$fetch" 1.2.3 x86_64-unknown-linux-gnu "$T/own"
expect 0 "from release 1.2.3 of o/r" "binary: downloaded" bash "$fetch" 1.2.3 x86_64-unknown-linux-gnu "$T/dl"
expect 1 "release not found" "binary: no such release" bash "$fetch" 9.9.9 x86_64-unknown-linux-gnu "$T/dl2"
zip=latexml-oxide-1.2.3-x86_64-pc-windows-msvc.zip
mkdir "$T/win"
cp "$T/pack/latexml-oxide-1.2.3/latexml_oxide" "$T/pack/latexml-oxide-1.2.3/latexml_oxide.exe"
(cd "$T/pack" && python3 -I -m zipfile -c "$T/win/$zip" latexml-oxide-1.2.3/latexml_oxide.exe)
(cd "$T/win" && sha256sum "$zip" > "$zip.sha256")
expect 0 "path=$T/win/latexml_oxide.exe" "binary: the Windows .zip" \
  bash "$fetch" 1.2.3 x86_64-pc-windows-msvc "$T/win"
cp -r "$T/release" "$T/bad"
echo junk >> "$T/bad/$asset"
expect 1 "does not match its .sha256" "binary: wrong sum" bash "$fetch" 1.2.3 x86_64-unknown-linux-gnu "$T/bad"

# --- container_smoke.sh: a fake docker whose container leaves $T/out (cli) or $T/out.zip (worker) and logs $T/log.
script "$T/bin/docker" <<'E2'
case "$1" in
  run) cat "$T/log"; exit "$(cat "$T/rc")" ;;
  cp) src="$T/$(basename "$2")"; [ -e "$src" ] && cp -r "$src" "$3" ;;
  inspect) echo LATEXML_DUMP_DIR=/dumps ;;
esac
E2
page() { # page <log line>...: a good container's output
  rm -rf "$T/out" "$T/out.zip"
  mkdir "$T/out"
  printf '\211PNG\r\n' > "$T/out/a.png"
  echo '<svg xmlns="http://www.w3.org/2000/svg"/>' > "$T/out/b.svg"
  echo '<img src="a.png"> <object type="image/svg+xml" data="b.svg"></object> <img src="data:image/png;base64,xx">' \
    > "$T/out/figures.html"
  echo 0 > "$T/rc"
  printf '%s\n' "$@" > "$T/log"
}
loaded=("Loaded 9 entries from /dumps/plain.2025.dump.txt" "Loaded 9 entries from /dumps/latex.2025.dump.txt")
smoke="$TOOLS/container_smoke.sh"
page "${loaded[@]}"
expect 0 "OK: cli image img converts" "image: the CLI" bash "$smoke" cli img
python3 -I -m zipfile -c "$T/out.zip" "$T"/out/*
expect 0 "OK: worker image img converts" "image: the worker" bash "$smoke" worker img
rm "$T/out/b.svg"
expect 1 "links b.svg, which is missing or empty" "image: a linked figure is missing" bash "$smoke" cli img
page "${loaded[@]}"
echo '<img src="a.png">' > "$T/out/figures.html"
expect 1 "1 usable image(s) on the page, expected 2" "image: one figure dropped" bash "$smoke" cli img
page "${loaded[@]}" "Error:imageprocessing:failed_to_convert Graphics: every converter failed"
expect 1 "1 Error/Fatal line(s)" "image: a converter error" bash "$smoke" cli img
page "[format_dumps] no latex dump matches this TeX tree; building one"
expect 1 "0 of the 2 formats loaded from the image's LATEXML_DUMP_DIR (/dumps)" "image: formats not prebuilt" \
  bash "$smoke" cli img
page "${loaded[@]}"
echo 3 > "$T/rc"
expect 1 "docker run exited 3" "image: the container fails" bash "$smoke" cli img
rm -r "$T/out"
expect 1 "wrote no /tmp/out" "image: no output" bash "$smoke" cli img
expect 2 "usage" "image: an unknown kind" bash "$smoke" web img

# --- check_workflows.py: this repository's workflows, and one fault of each kind put into a copy. PyYAML may be absent.
if python3 -I -c 'import yaml' 2> /dev/null; then
  check() { python3 -I "$TOOLS/check_workflows.py" "$@"; }
  expect 0 " 0 faults" "workflows: this repository's" check
  mutate() { # mutate <file> <sed script>: a copy of the repository's workflows with one edit
    rm -rf "$T/repo"
    mkdir -p "$T/repo/.github"
    cp -r "$TOOLS/../.github/workflows" "$T/repo/.github/"
    ln -s "$TOOLS" "$T/repo/tools"
    sed -i.orig "$2" "$T/repo/.github/workflows/$1"
    if cmp -s "$T/repo/.github/workflows/$1" "$T/repo/.github/workflows/$1.orig"; then echo "the edit of $1 changed nothing" >&2; fi
  }
  fault() { # fault <text> <file> <sed script>
    mutate "$2" "$3"
    expect 1 "$1" "workflows: $1" check "$T/repo/.github/workflows"
  }
  fault 'needs `dump`, which is no job' release.yml 's/needs: \[prepare, dumps, notices\]/needs: [prepare, dump, notices]/'
  fault 'reads needs.dumps, which is not in its `needs:`' release.yml 's/needs: \[prepare, dumps, notices\]/needs: [prepare, notices]/'
  fault 'reads needs.dumps.outputs.year, which that job does not declare' release-dumps.yml 's/^      year:$/      years:/'
  fault 'downloads `embedded-dumps`, which no job it waits for uploads' release-dumps.yml 's/name: embedded-dumps/name: embedded-dump/'
  fault 'passes `dumps_artifact` to CI.yml, which declares no such input' CI.yml 's/^      dumps_artifact:/      dump_artifact:/'
  fault 'no earlier step'"'"'s id' CI.yml 's/id: tlfp/id: fingerprint/'
  fault 'tools/release_dump.sh does not exist' release.yml 's/release_dumps\.sh/release_dump.sh/'
  fault 'pass it through `env:`' release.yml 's/tag_name="$TAG"/tag_name="${{ github.ref_name }}"/'
  fault 'asks `packages: write`; the call grants `read`' release.yml 's/packages: write/packages: read/'
  fault 'names no needs.texlive-compat.result' release.yml "/needs.texlive-compat.result == 'success'/d"
  fault 'does not pass `dumps_artifact`' release.yml '/dumps_artifact: embedded-dumps/d'
  fault 'never runs `release_dumps.sh verify`' release.yml 's/release_dumps\.sh verify/release_dumps.sh year/'
  fault 'a skipped job above it skips it' release.yml '/^  containers:/,/^    uses:/{/^    if:/d;}'
  fault 'different version or packages' release.yml 's/^            collection-langgreek$//'
else
  echo "SKIP check_workflows.py: no PyYAML"
  # In CI a missing tool is a failure, as in tools/lint.sh.
  if [ "${LINT_STRICT:-0}" = 1 ]; then echo "FAIL PyYAML is not installed (LINT_STRICT=1)"; nfail=$((nfail + 1)); fi
fi

echo "release_scripts_test: $npass passed, $nfail failed"
[ "$nfail" -eq 0 ]
