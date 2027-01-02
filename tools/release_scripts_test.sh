#!/usr/bin/env bash
# Offline self-test for the scripts the release, compatibility and image workflows run: docker_pull_retry.sh,
# texlive_compat.sh, texlive_suite.sh and its report, release_binary.sh, release_assets.sh, container_smoke.sh (a fake
# `docker`, `gh`, `cargo-nextest` and TeX), make_release.sh's tag check and check_workflows.py.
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
  env INIT_SAYS='Error:undefined:\foo Undefined' bash "$compat" "$T/engine" 2025
expect 1 "wrote no latex.2025.dump.txt" "compat: an init that writes no dump" \
  env NO_LATEX=1 bash "$compat" "$T/engine" 2025
expect 2 "not an executable" "compat: no binary" bash "$compat" "$T/absent" 2025

# --- texlive_suite.sh: a share that proves nothing is red, a failing test is not. The binaries, nextest and tree are fake.
mkdir "$T/archive"
echo x > "$T/archive/suite.tar.zst"
script "$T/archive/cargo-nextest" <<'E2'
case "$2" in
  list) [ -z "${LIST_RC:-}" ] || exit "$LIST_RC"; echo "$TESTS" ;;
  run) [ "${RUN_RC:-0}" != 4 ] || exit 4
       mkdir -p target/nextest/ci
       echo "${JUNIT-<testsuites><testsuite name=\"b\"><testcase name=\"m::one\"/></testsuite></testsuites>}" > target/nextest/ci/junit.xml
       exit "${RUN_RC:-0}" ;;
esac
E2
export TESTS='{"rust-suites": {"b": {"testcases": {"m::one": {"ignored": false}}}}}'
script "$T/engine2" <<'E2'
case "$1" in
  --init=*) exec "$T/engine" "$@" ;;
  *) [ -z "${NO_LOAD:-}" ] || exit 0
     for kind in plain latex; do echo "Loaded 9 entries from $LATEXML_DUMP_DIR/$kind.2025.dump.txt (1 ms, 0 errors)"; done ;;
esac
E2
share() { # share <NAME=value>... -- <year> <k/n>: on a fresh checkout, results in $T/share
  local given=()
  while [ "$1" != -- ]; do given+=("$1"); shift; done
  rm -rf "$T/checkout" "$T/share"
  mkdir -p "$T/checkout/target/ci"
  cp "$T/engine2" "$T/checkout/target/ci/latexml_oxide"
  (cd "$T/checkout" && env SUITE_AS_OWNER=1 ${given[@]+"${given[@]}"} bash "$TOOLS/texlive_suite.sh" "$2" "$3" "$T/archive" "$T/share")
}
expect 0 "PASS share 1/1: 1 tests ran on TeX Live 2025" "suite: a share that runs" share -- 2025 1/1
expect 0 "PASS share 1/1" "suite: a share with a failing test" share RUN_RC=100 -- 2025 1/1
expect 1 "is TeX Live '2025', expected 2024" "suite: the wrong year's container" share -- 2024 1/1
expect 1 "nextest list exited 127: the archive does not load" "suite: an archive that does not load" share LIST_RC=127 -- 2025 1/1
expect 1 "wrote no latex.2025.dump.txt" "suite: a format that is not built" share NO_LATEX=1 -- 2025 1/1
expect 1 "1 Error/Fatal" "suite: a format built with an Error" share INIT_SAYS='Error:undefined:\foo Undefined' -- 2025 1/1
expect 1 "the formats do not load" "suite: a format that is not loaded" share NO_LOAD=1 -- 2025 1/1
expect 1 "nextest run exited 4: the tests did not run" "suite: no test selected" share RUN_RC=4 -- 2025 1/1
expect 1 "nextest run exited 104" "suite: nextest itself fails" share RUN_RC=104 -- 2025 1/1
expect 1 "nextest wrote no verdict" "suite: no verdict" share JUNIT='<testsuites/>' -- 2025 1/1
expect 2 "usage" "suite: a share that is none" share -- 2025 0
rm "$T/archive/suite.tar.zst"
expect 1 "no suite.tar.zst" "suite: no archive" share -- 2025 1/1
mkdir -p "$T/held/resources/dumps"
echo x > "$T/held/resources/dumps/latex.2025.dump.txt"
expect 2 "is there already" "formats: another run's formats" bash "$TOOLS/texlive_formats.sh" "$T/engine" 2025 "$T/held"

# --- texlive_suite_report.py: two shares of a suite of four, `m::bad` failing; then each way the year is red.
report="$TOOLS/texlive_suite_report.py"
rm -rf "$T/run"
for k in 1 2; do
  mkdir -p "$T/run/texlive-suite-2022-$k"
  printf '2022\t%s/2\n' "$k" > "$T/run/texlive-suite-2022-$k/share"
  echo '{"rust-suites": {"b": {"testcases": {"m::one": {"ignored": false}, "m::bad": {"ignored": false}, "m::off": {"ignored": true}}},
    "c": {"testcases": {"m::one": {"ignored": false}, "two": {"ignored": false}}}}}' > "$T/run/texlive-suite-2022-$k/tests.json"
done
echo '<testsuites><testsuite name="b"><testcase name="m::one"/><testcase name="m::bad"><failure type="test failure"
  message="thread &#39;m::bad&#39; (12) panicked at x.rs:1:&#10;2 != 3"/></testcase></testsuite></testsuites>' > "$T/run/texlive-suite-2022-1/junit.xml"
echo '<testsuites><testsuite name="c"><testcase name="m::one"/><testcase name="two"/></testsuite></testsuites>' > "$T/run/texlive-suite-2022-2/junit.xml"
printf 'two\tno foo.sty\n' > "$T/run/texlive-suite-2022-2/skips.tsv"
year() { # year <list's text> [<command on a copy of the results, in it>]
  rm -rf "$T/run2"
  cp -r "$T/run" "$T/run2"
  printf "$1" > "$T/known"
  (cd "$T/run2" && eval "${2:-true}")
  python3 -I "$report" check 2022 "$T/run2" "$T/known"
}
expect 0 "| 4 | 3 | 0 | 1 | 1 | 0 | 0 |" "report: a known failure" year '# none\nb m::bad  # old babel\n'
expect 0 "    x.rs:1: 2 != 3" "report: a known failure shows this run's message" year 'b m::bad  # old babel\n'
expect 0 "two  # no foo.sty" "report: names what was skipped" year 'b m::bad  # x\n'
expect 1 "fails and is not in known: b m::bad (share 1/2)" "report: a new failure" year ''
flaky='sed -i.orig "s/<testcase name=.two.\/>/<testcase name=\"two\"><flakyFailure type=\"x\"\/><\/testcase>/" texlive-suite-2022-2/junit.xml'
expect 0 "| 4 | 3 | 1 | 1 | 1 | 0 | 0 |" "report: a flaky test" year 'b m::bad  # x\n' "$flaky"
expect 0 "| 4 | 3 | 1 | 1 | 1 | 0 | 0 |" "report: a listed flaky test" year 'b m::bad  # x\nc two  # by the load\n' "$flaky"
# Two parts of a folder of repros, in two shares, are one test.
parts() { # parts <p1's result> <p2's result>
  local k name='"guard_rows::f::p1": {"ignored": false}, "guard_rows::f::p2": {"ignored": false}'
  for k in 1 2; do
    sed -i.orig "s/\"two\": {/$name, &/" "texlive-suite-2022-$k/tests.json"
    sed -i.orig "s|</testsuites>|<testsuite name=\"c\"><testcase name=\"guard_rows::f::p$k\">${!k}</testcase></testsuite>&|" \
      "texlive-suite-2022-$k/junit.xml"
  done
}
red='<failure message=\"x.rs:7: a row\"/>'
expect 0 "| 5 | 3 | 0 | 2 | 1 | 0 | 0 |" "report: a listed folder, one part failing" \
  year 'b m::bad  # x\nc guard_rows::f  # old tikz\n' 'parts "" "$red"'
expect 0 "    x.rs:7: a row x.rs:7: a row" "report: a folder has the messages of its parts" \
  year 'b m::bad  # x\nc guard_rows::f  # old tikz\n' 'parts "$red" "$red"'
expect 1 "fails and is not in known: c guard_rows::f (share 2/2)" "report: a new failure in a part" \
  year 'b m::bad  # x\n' 'parts "" "$red"'
expect 1 "passes: take it out of known: c guard_rows::f" "report: a listed folder that passes" \
  year 'b m::bad  # x\nc guard_rows::f  # x\n' 'parts "" ""'
expect 0 "| 5 | 4 | 1 | 1 | 1 | 0 | 0 |" "report: a listed folder with a flaky part" \
  year 'b m::bad  # x\nc guard_rows::f  # x\n' "parts '' '<flakyFailure type=\\\"x\\\"/>'"
expect 1 "1 of the suite's 6 tests have no verdict: c guard_rows::f::p2" "report: a part without a verdict" \
  year 'b m::bad  # x\n' 'parts "" ""; sed -i.orig "s/guard_rows::f::p2/two2/" texlive-suite-2022-2/junit.xml'
expect 1 "the results cannot be read: ParseError" "report: a cut verdict file" \
  year 'b m::bad  # x\n' 'echo "<testsuites><test" > texlive-suite-2022-2/junit.xml'
expect 1 "the results cannot be read: FileNotFoundError" "report: a missing verdict file" \
  year 'b m::bad  # x\n' 'rm texlive-suite-2022-2/junit.xml'
expect 1 "passes: take it out of known: c m::one" "report: a listed test that passes" year 'b m::bad  # x\nc m::one  # x\n'
expect 1 "is no longer a test: take it out of known: b gone" "report: a listed test that is gone" year 'b m::bad  # x\nb gone  # x\n'
expect 1 "known:1: not \`<binary> <test>  # <cause>\`" "report: a test listed without a cause" year 'b m::bad\n'
expect 1 "do not make one whole suite: 1/2" "report: a missing share" year 'b m::bad  # x\n' 'rm -r texlive-suite-2022-2'
expect 1 "do not make one whole suite: none" "report: no share" year 'b m::bad  # x\n' 'rm -r texlive-suite-2022-?'
expect 1 "is of TeX Live 2023" "report: another year's share" year 'b m::bad  # x\n' "printf '2023\t1/2\n' > texlive-suite-2022-1/share"
expect 1 "1 of the suite's 4 tests have no verdict: c two" "report: a test without a verdict" \
  year 'b m::bad  # x\n' 'sed -i.orig "s/<testcase name=.two.\/>//" texlive-suite-2022-2/junit.xml'
expect 1 "0 of the suite's 0 tests" "report: an empty suite" year '' \
  'for d in *; do echo "{\"rust-suites\": {}}" > $d/tests.json; echo "<testsuites/>" > $d/junit.xml; done'
expect 1 "no absent: write it from a run" "report: no list" python3 -I "$report" check 2022 "$T/run" "$T/absent"
expect 0 "1 failing of 4 tests, 1 without a cause" "report: writes a list" python3 -I "$report" write 2022 "$T/run" "$T/made"
expect 0 "b m::bad  # cause not known: x.rs:1: 2 != 3" "report: a new entry has the message" cat "$T/made"
expect 0 "| 4 | 3 | 0 | 1 | 1 | 0 | 0 |" "report: the list it wrote" python3 -I "$report" check 2022 "$T/run" "$T/made"
printf 'b m::bad  # old babel\nc two  # healed\n' > "$T/made"
expect 0 "1 failing of 4 tests, 0 without a cause" "report: writes over a list" python3 -I "$report" write 2022 "$T/run" "$T/made"
expect 0 "b m::bad  # old babel" "report: a cause is kept" cat "$T/made"
for list in "$TOOLS"/texlive_compat_known.*.txt; do
  [ -e "$list" ] || continue
  expect 0 "" "report: reads $(basename "$list")" python3 -I -B -c 'import sys; from pathlib import Path
sys.path.insert(0, sys.argv[1]); from texlive_suite_report import read_known; read_known(Path(sys.argv[2]))' "$TOOLS" "$list"
done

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

# --- release_assets.sh: the publishing job's files, and each way they can be wrong.
assets="$TOOLS/release_assets.sh"
mkdir "$T/pub"
for f in latexml-oxide-1.2.3-{x86_64-unknown-linux-gnu,aarch64-unknown-linux-gnu,aarch64-apple-darwin,x86_64-apple-darwin}.tar.gz \
  latexml-oxide-1.2.3-x86_64-pc-windows-msvc.zip latexml-oxide_1.2.3-1_{amd64,arm64}.deb; do
  echo "$f" > "$T/pub/$f"
  (cd "$T/pub" && sha256sum "$f" > "$f.sha256")
done
for f in THIRD-PARTY-NOTICES Cargo.lock RELEASE_BODY.md; do echo x > "$T/pub/$f"; done
lock_sum="$(sha256sum < "$T/pub/Cargo.lock")"
printf 'TOOLCHAIN=1.100.1\nCARGO_LOCK_SHA256=%s\nGIT_TAG=1.2.3\n' "${lock_sum%% *}" > "$T/pub/BUILD-INPUTS"
# Git Bash marks a binary file with `*`.
(cd "$T/pub" && sha256sum --binary latexml-oxide-1.2.3-x86_64-pc-windows-msvc.zip > latexml-oxide-1.2.3-x86_64-pc-windows-msvc.zip.sha256)
wrong() { # wrong <text> <command on a copy of the files, in it>
  rm -rf "$T/pub2"
  cp -r "$T/pub" "$T/pub2"
  (cd "$T/pub2" && eval "$2")
  expect 1 "$1" "assets: $1" bash "$assets" 1.2.3 "$T/pub2"
}
expect 0 "OK: 17 files of 1.2.3, each sum matches" "assets: all there" bash "$assets" 1.2.3 "$T/pub/"
expect 1 "missing or empty: latexml-oxide-1.2.4-x86_64-unknown-linux-gnu.tar.gz" "assets: another tag's" \
  bash "$assets" 1.2.4 "$T/pub"
wrong '1_amd64.deb does not match its .sha256' 'echo junk >> latexml-oxide_1.2.3-1_amd64.deb'
wrong "1_arm64.deb.sha256 names 'latexml-oxide_1.2.3-1_amd64.deb'" \
  'cp latexml-oxide_1.2.3-1_amd64.deb.sha256 latexml-oxide_1.2.3-1_arm64.deb.sha256'
wrong 'missing or empty: latexml-oxide-1.2.3-x86_64-apple-darwin.tar.gz or its .sha256' \
  'rm latexml-oxide-1.2.3-x86_64-apple-darwin.tar.gz.sha256'
wrong 'missing or empty: BUILD-INPUTS' ': > BUILD-INPUTS'
wrong 'missing or empty: RELEASE_BODY.md' 'rm RELEASE_BODY.md'
wrong 'missing or empty: RELEASE_BODY.md' ': > RELEASE_BODY.md'
wrong "BUILD-INPUTS is of the tag '1.2.3-rc1'" 'sed -i.orig s/1.2.3/1.2.3-rc1/ BUILD-INPUTS; rm BUILD-INPUTS.orig'
wrong "Cargo.lock does not match BUILD-INPUTS' CARGO_LOCK_SHA256" 'echo junk >> Cargo.lock'
wrong 'not a file this release publishes: latexml-oxide-1.2.3-riscv64.tar.gz' ': > latexml-oxide-1.2.3-riscv64.tar.gz'

# --- make_release.sh: the tag is RELEASE_TAG's, not the branch a rehearsal runs on. (An unknown target stops it after the
# tag check, before it builds.)
version="$(sed -n 's/^version = "\(.*\)"$/\1/p' "$TOOLS/../latexml_oxide/Cargo.toml" | head -n 1)"
make_release="$TOOLS/make_release.sh"
expect 1 "unsupported RELEASE_TARGET='none'" "make_release: a rehearsal on a branch" \
  env RELEASE_TAG="$version" GITHUB_REF_NAME=pk/X RELEASE_TARGET=none bash "$make_release"
expect 1 "the tag '9.9.9'" "make_release: another version's tag" \
  env RELEASE_TAG=9.9.9 GITHUB_REF_NAME="$version" RELEASE_TARGET=none bash "$make_release"
expect 1 "the tag '9.9.9'" "make_release: another version's pushed tag" \
  env -u RELEASE_TAG GITHUB_REF_NAME=9.9.9 RELEASE_TARGET=none bash "$make_release"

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

# --- check_workflows.py: this repository's workflows, and one fault of each kind put into a copy. PyYAML or jq may be absent.
if python3 -I -c 'import yaml' 2> /dev/null && command -v jq > /dev/null; then
  check() { python3 -I "$TOOLS/check_workflows.py" "$@"; }
  expect 0 " 0 faults" "workflows: this repository's" check
  # GitHub's comparison of an unset input, and of values of two types.
  expect 0 "[True, False, True, False, False]" "workflows: \`==\` between two types" python3 -I -B -c 'import sys
sys.path.insert(0, sys.argv[1])
from check_workflows import Expression
print([Expression(e, {"inputs.on": True}).value() for e in (
  "inputs.x == false", "inputs.x != false", "inputs.x == '"''"'", "inputs.on == '"'true'"'", "inputs.x == '"'false'"'")])' "$TOOLS"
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
  fault 'pass it through `env:`' release.yml 's/tag_name="$RELEASE_TAG"/tag_name="${{ github.ref_name }}"/'
  fault 'asks `packages: write`; the call grants `read`' release.yml 's/packages: write/packages: read/'
  fault 'names no needs.texlive-compat.result' release.yml "/needs.texlive-compat.result == 'success'/d"
  fault 'does not pass `dumps_artifact`' release.yml '/dumps_artifact: embedded-dumps/d'
  fault 'never runs `release_dumps.sh verify`' release.yml 's/release_dumps\.sh verify/release_dumps.sh year/'
  fault 'a skipped job above it skips it' release.yml '/^  containers:/,/^    uses:/{/^    if:/d;}'
  # What a release decides: the publishing job, its build legs, CI.yml's required check.
  fault 'publishes without waiting for `texlive-compat`' release.yml \
    "s/dumps, texlive-compat, notices/dumps, notices/; /needs.texlive-compat.result == 'success'/d"
  fault 'publishes with build-windows = failure (push of 1.2.3-rc1)' release.yml \
    "/^  release:/,\$ {/needs.build-windows.result == 'success'/d;}"
  fault 'publishes with ci = skipped (push of 1.2.3)' release.yml "s/ && needs.prepare.outputs.skip_tests == 'true'))/))/"
  fault 'does not run on a push of 1.2.3, reusing its RC where every job is good' release.yml \
    "s/(needs.ci.result == 'success' || .*/needs.ci.result == 'success'/"
  fault 'build-linux-x86_64: uploads an artifact that no `artifact_check.sh' release.yml \
    '/^  build-linux-x86_64:/,/^  build-linux-arm64:/s/notex resources/tex resources/'
  fault 'build-macos: uploads an artifact that no `artifact_check.sh' release.yml \
    '/^  build-macos:/,/^  build-macos-intel:/s/- name: conversion smoke.*/- continue-on-error: true/'
  fault 'release: builds (`every asset is there' release.yml 's/bash tools\/release_assets.sh/cargo fetch; &/'
  fault 'does not collect `macos-tarball`, which build-macos built' release.yml \
    '/^  release:/,$ s/name: macos-tarball/name: windows-zip/'
  fault 'publishes files other than the ones' release.yml 's/bash tools\/release_assets.sh/ls/'
  fault 'the workflow also holds `contents: write`' release.yml '/^permissions:/,/^env:/s/contents: read/contents: write/'
  fault 'step `publish GitHub release` publishes on a rehearsal of 1.2.3' release.yml \
    "/if: .*github.event_name == 'push' }}/d"
  fault '`containers`, below it, runs on a rehearsal of 1.2.3' release.yml "s/github.event_name == 'push' && //"
  fault '`containers`, below it, does not run on a push of 1.2.3, reusing its RC' release.yml \
    '/^  containers:/,/^    uses:/s/!cancelled() && //'
  fault 'build-macos reports success when it fails' release.yml 's/^    runs-on: macos-15$/&\
    continue-on-error: true/'
  fault 'no job publishes the GitHub Release' release.yml 's/softprops\/action-gh-release/other\/publisher/'
  fault 'has no job `ci-success`' CI.yml 's/^  ci-success:/  gate:/'
  fault "passes in a release's call with lint = skipped" CI.yml '/true:skipped:\*)/d'
  fault "fails in a release's call where every job is good" CI.yml '/true:skipped:docs-guards)/d'
  fault 'passes outside a release with test = cancelled' CI.yml 's/success|skipped/success/; s/\*:skipped:\*)/*:skipped:*|*:cancelled:*)/'
  fault 'does not wait for `test`' CI.yml '/^  ci-success:/,$ s/asan, test, /asan, /'
  fault 'its `if:` must be `always()`' CI.yml '/^  ci-success:/,$ s/if: always()/if: success()/'
  fault 'test reports success when it fails' CI.yml 's/^  test:$/&\
    continue-on-error: true/'
  fault 'step `run tests` reports success when it fails' CI.yml 's/^      - name: run tests$/&\
        continue-on-error: true/'
  fault 'does not pass `require_guards: true`' release.yml 's/require_guards: true/require_guards: false/'
  fault 'windows-ci-manual-trigger.yml test reports success when it fails' windows-ci-manual-trigger.yml \
    's/continue-on-error: .*/continue-on-error: true/'
  fault 'step `every asset is there and matches its leg'"'"'s sum` reports success when it fails' release.yml \
    's/^        id: assets$/&\
        continue-on-error: true/'
  fault 'may go on when `tools/release_assets.sh` fails' release.yml 's/"$RELEASE_TAG" release-assets$/& || true/'
  fault 'may go on when `tools/artifact_check.sh` fails' release.yml 's/^            notex resources\/dumps$/& || true/'
  fault 'between the sums and the publish step' release.yml 's/^      - name: publish GitHub release$/      - run: strip release-assets\/*\
&/'
  fault 'publishes with `draft: false` on a push of 1.2.3-rc1' release.yml 's/^          draft: .*/          draft: false/'
  fault 'publishes with `prerelease: true` on a push of 1.2.3' release.yml 's/^          prerelease: .*/          prerelease: true/'
  fault 'publishes with `tag_name: latest` on a push of 1.2.3' release.yml 's/^          tag_name: .*/          tag_name: latest/'
  fault 'publishes on a rehearsal from the tag of 1.2.3' release.yml \
    "s/if: .*github.event_name == 'push' }}/if: \${{ github.ref_name != 'main' }}/"
  fault 'more than one job writes a release: release.yml release, rustdoc.yml build' rustdoc.yml \
    's/^            - name: Checkout Repository$/            - run: gh api -X POST "repos\/$GITHUB_REPOSITORY\/releases" -f tag_name=1\
&/'
  # The full suite on the other TeX Live years: when it runs, which years, and that nothing hides a failed step.
  c=texlive-compat.yml
  fault 'does not run weekly' $c "/^  suite-build:/,/runs-on/s/github.event_name == 'schedule' || //"
  fault 'runs in a release' $c '/^  suite-build:/,/runs-on/{/^    if:/d;}'
  fault 'suite-report: does not run weekly when `suite` failed' $c 's/!cancelled() && (\(.*\)) }}/\1 }}/'
  fault 'reports the years [2022, 2023, 2024]' $c '/^  suite-report:/,$ s/, 2026\]/]/'
  fault 'sets no KPSEWHICH' $c '/KPSEWHICH: echo/d'
  fault '0 leg and 1 report jobs' $c 's/tools\/texlive_suite\.sh/tools\/texlive_compat.sh/'
  fault 'step `formats and tests on this year` reports success when it fails' $c 's/^      - name: formats and tests on this year$/&\
        continue-on-error: true/'
  fault 'may go on when `tools/texlive_suite.sh` fails' $c 's/target\/suite-results$/& || true/'
  fault 'may go on when `tools/texlive_compat.sh` fails' $c 's/latexml_oxide "$TL_YEAR"$/& || true/'
  fault 'may go on when `tools/texlive_suite_report.py` fails' $c 's/check "$TL_YEAR" suite-results$/& || true/'
  fault 'no rule for `1`' release.yml "s/needs.dumps.result == 'success'/1 == 2/"
  fault 'no rule for `needs.*.result`' release.yml "s/!cancelled()$/& \&\& !contains(needs.*.result, 'failure')/"
  fault 'different version or packages' release.yml 's/^            collection-langgreek$//'
else
  echo "SKIP check_workflows.py: no PyYAML or no jq"
  # In CI a missing tool is a failure, as in tools/lint.sh.
  if [ "${LINT_STRICT:-0}" = 1 ]; then echo "FAIL PyYAML or jq is not installed (LINT_STRICT=1)"; nfail=$((nfail + 1)); fi
fi

echo "release_scripts_test: $npass passed, $nfail failed"
[ "$nfail" -eq 0 ]
