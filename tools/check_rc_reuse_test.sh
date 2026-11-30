#!/usr/bin/env bash
# Offline self-tests for tools/check_rc_reuse.sh (scratch git repos + fake gh).

set -euo pipefail
# The pre-push hook (.githooks/pre-push -> tools/lint.sh) runs this with git's repo variables exported: in a linked
# worktree an absolute GIT_DIR, under which every `git -C <scratch>` below would act on the host repo (its shared
# config, index, branch and tags). Same guard as tools/perfect_kernel/next_entry_numbers_test.sh.
unset $(git rev-parse --local-env-vars)

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
CHECKER="$SCRIPT_DIR/check_rc_reuse.sh"

TMP_ROOT="$(mktemp -d)"
trap 'rm -rf "$TMP_ROOT"' EXIT

pass=0
fail=0

ok() {
  printf 'ok   %s\n' "$1"
  pass=$((pass + 1))
}

not_ok() {
  printf 'FAIL %s — %s\n' "$1" "$2" >&2
  fail=$((fail + 1))
}

make_repo() {
  local dir="$1"
  mkdir -p "$dir/latexml_core" "$dir/latexml_oxide" "$dir/docs"
  git -C "$dir" init -q
  git -C "$dir" config user.email "test@example.com"
  git -C "$dir" config user.name "Test"
  cat >"$dir/latexml_core/Cargo.toml" <<'EOF'
[package]
name = "latexml_core"
version = "0.7.0-rc1"
EOF
  cat >"$dir/latexml_oxide/Cargo.toml" <<'EOF'
[package]
name = "latexml"
version = "0.8.0-rc1"

[dependencies]
serde = "1.0.229"
latexml_core = {path = "../latexml_core", version = "0.7.0-rc1"}

[package.metadata.example]
version = "1"
EOF
  printf 'pub fn f() {}\n' >"$dir/latexml_core/lib.rs"
  printf '# Changelog\n\n## [0.8.0]\n' >"$dir/CHANGELOG.md"
  git -C "$dir" add .
  git -C "$dir" commit -q -m "rc1"
  git -C "$dir" tag 0.8.0-rc1
}

make_fake_gh() {
  local bin_dir="$1"
  local rc_sha="$2"
  local rc_tag="$3"
  local conclusion="$4"
  local assets_mode="$5" # both | missing_lock | api_fail

  mkdir -p "$bin_dir"
  cat >"$bin_dir/gh" <<EOF
#!/usr/bin/env bash
set -euo pipefail
if [ "$assets_mode" = "api_fail" ]; then
  echo "simulated gh api error" >&2
  exit 1
fi
endpoint="\${2:-}"
case "\$endpoint" in
  *workflows/release.yml/runs*)
    if [ "$conclusion" = "success" ] && printf '%s' "\$endpoint" | grep -q "head_sha=${rc_sha}"; then
      printf '998877\n'
    fi
    ;;
  *releases/assets/*)
    cat "\${FAKE_ASSET_DIR:?}/\${endpoint##*/}"
    ;;
  *releases*)
    if [ "$assets_mode" = "both" ]; then
      printf 'BUILD-INPUTS\t101\nCargo.lock\t202\n'
    elif [ "$assets_mode" = "missing_lock" ]; then
      printf 'BUILD-INPUTS\t101\n'
    fi
    ;;
esac
EOF
  chmod +x "$bin_dir/gh"
}

run_check() {
  local repo_dir="$1"
  local fake_bin="$2"
  local tag="$3"
  local out_file="$TMP_ROOT/out_$$_${RANDOM}"
  : >"$out_file"
  (
    cd "$repo_dir"
    PATH="$fake_bin:$PATH" TAG="$tag" REPO="dginev/latexml-oxide" GITHUB_OUTPUT="$out_file" \
      "$CHECKER" >/dev/null
  )
  cat "$out_file"
  rm -f "$out_file"
}

assert_skip() {
  local name="$1"
  local output="$2"
  local want="$3"
  local got
  got="$(printf '%s\n' "$output" | sed -n 's/^skip_tests=//p')"
  if [ "$got" = "$want" ]; then
    ok "$name"
  else
    not_ok "$name" "expected skip_tests=$want, got '$got' (full: $output)"
  fi
}

# 1. Prerelease tag never skips
r="$TMP_ROOT/r1"; make_repo "$r"
sha="$(git -C "$r" rev-parse 0.8.0-rc1^{commit})"
fb="$TMP_ROOT/fb1"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "success" "both"
out="$(run_check "$r" "$fb" "0.8.0-rc1")"
assert_skip "prerelease tag never skips" "$out" "false"

# 2. Missing matching RC tag never skips
out="$(run_check "$r" "$fb" "0.9.0")"
assert_skip "missing matching RC tag never skips" "$out" "false"

# 3. Pure version + doc promotion with green RC + assets => skip_tests=true + asset IDs
r="$TMP_ROOT/r3"; make_repo "$r"
sha="$(git -C "$r" rev-parse 0.8.0-rc1^{commit})"
fb="$TMP_ROOT/fb3"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "success" "both"
sed -i 's/0\.7\.0-rc1/0.7.0/g' "$r/latexml_core/Cargo.toml" "$r/latexml_oxide/Cargo.toml"
sed -i 's/0\.8\.0-rc1/0.8.0/g' "$r/latexml_oxide/Cargo.toml"
printf 'Final notes.\n' >>"$r/CHANGELOG.md"
git -C "$r" add . && git -C "$r" commit -q -m "0.8.0"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "pure version+doc promotion approves reuse" "$out" "true"
if printf '%s\n' "$out" | grep -q '^build_inputs_asset_id=101$' && printf '%s\n' "$out" | grep -q '^cargo_lock_asset_id=202$'; then
  ok "emits BUILD-INPUTS and Cargo.lock asset IDs"
else
  not_ok "emits BUILD-INPUTS and Cargo.lock asset IDs" "$out"
fi

# 4. Missing Cargo.lock asset on RC draft => skip_tests=false
fb="$TMP_ROOT/fb4"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "success" "missing_lock"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "missing Cargo.lock asset refuses reuse" "$out" "false"

# 5. Failed RC run => skip_tests=false
fb="$TMP_ROOT/fb5"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "failure" "both"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "failed RC run refuses reuse" "$out" "false"

# 6. gh API error fails closed to skip_tests=false (exit 0)
fb="$TMP_ROOT/fb6"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "success" "api_fail"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "gh API failure falls back cleanly to full pipeline" "$out" "false"

# 7. Rust source change => skip_tests=false
r="$TMP_ROOT/r7"; make_repo "$r"
sha="$(git -C "$r" rev-parse 0.8.0-rc1^{commit})"
fb="$TMP_ROOT/fb7"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "success" "both"
printf 'pub fn f() { let _ = 1; }\n' >"$r/latexml_core/lib.rs"
git -C "$r" add . && git -C "$r" commit -q -m "code fix"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "Rust source change refuses reuse" "$out" "false"

# 8. External dependency version bump in Cargo.toml => skip_tests=false
r="$TMP_ROOT/r8"; make_repo "$r"
sha="$(git -C "$r" rev-parse 0.8.0-rc1^{commit})"
fb="$TMP_ROOT/fb8"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "success" "both"
sed -i 's/1\.0\.229/1.0.230/' "$r/latexml_oxide/Cargo.toml"
git -C "$r" add . && git -C "$r" commit -q -m "serde bump"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "external dependency bump refuses reuse" "$out" "false"

# 9. Workspace dep feature tweak in Cargo.toml => skip_tests=false
r="$TMP_ROOT/r9"; make_repo "$r"
sha="$(git -C "$r" rev-parse 0.8.0-rc1^{commit})"
fb="$TMP_ROOT/fb9"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "success" "both"
sed -i 's/version = "0.7.0-rc1"}/version = "0.7.0", default-features = false}/' "$r/latexml_oxide/Cargo.toml"
git -C "$r" add . && git -C "$r" commit -q -m "feature tweak"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "workspace dep feature change refuses reuse" "$out" "false"

# 10. Non-[package] version = "..." change in Cargo.toml => skip_tests=false
r="$TMP_ROOT/r10"; make_repo "$r"
sha="$(git -C "$r" rev-parse 0.8.0-rc1^{commit})"
fb="$TMP_ROOT/fb10"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "success" "both"
sed -i 's/version = "1"/version = "2"/' "$r/latexml_oxide/Cargo.toml"
git -C "$r" add . && git -C "$r" commit -q -m "metadata version change"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "non-[package] version change refuses reuse" "$out" "false"

# 11. Latest RC selected over older green RC
r="$TMP_ROOT/r11"; make_repo "$r"
rc1_sha="$(git -C "$r" rev-parse 0.8.0-rc1^{commit})"
printf 'pub fn f() { let _ = 2; }\n' >"$r/latexml_core/lib.rs"
git -C "$r" add . && git -C "$r" commit -q -m "rc2"
git -C "$r" tag 0.8.0-rc2
sed -i 's/0\.8\.0-rc1/0.8.0/' "$r/latexml_oxide/Cargo.toml"
git -C "$r" add . && git -C "$r" commit -q -m "final"
fb="$TMP_ROOT/fb11"; make_fake_gh "$fb" "$rc1_sha" "0.8.0-rc1" "success" "both"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "latest RC selected over older green RC" "$out" "false"

# 12a. A promotion that folds the changelog entry files (deletes under docs/release/unreleased/) => skip_tests=true
r="$TMP_ROOT/r12a"; make_repo "$r"
mkdir -p "$r/docs/release/unreleased"
printf '  - **An entry.** Body.\n' >"$r/docs/release/unreleased/2026-11-29-x.md"
printf '# Changes\n\n## Changes\n' >"$r/docs/release/CHANGES_v0.8.0.md"
printf 'A page.\n' >"$r/docs/page.md"
git -C "$r" add . && git -C "$r" commit -q -m "entries" && git -C "$r" tag -f 0.8.0-rc1 >/dev/null
sha="$(git -C "$r" rev-parse 0.8.0-rc1^{commit})"
fb="$TMP_ROOT/fb12a"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "success" "both"
sed -i 's/0\.7\.0-rc1/0.7.0/g' "$r/latexml_core/Cargo.toml" "$r/latexml_oxide/Cargo.toml"
sed -i 's/0\.8\.0-rc1/0.8.0/g' "$r/latexml_oxide/Cargo.toml"
printf '\n### 0.8.0\n<!-- 1 entry -->\n\n  - **An entry.** Body.\n' >>"$r/docs/release/CHANGES_v0.8.0.md"
git -C "$r" rm -q docs/release/unreleased/2026-11-29-x.md
git -C "$r" add . && git -C "$r" commit -q -m "0.8.0"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "promotion folding the changelog entry files approves reuse" "$out" "true"

# 12b. Deleting any other doc still refuses reuse
git -C "$r" rm -q docs/page.md && git -C "$r" commit -q -m "drop a page"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "deleting another doc refuses reuse" "$out" "false"

# 12c. A promotion that also folds the registry entry files (deletes under docs/parity/unreleased/) => skip_tests=true
r="$TMP_ROOT/r12c"; make_repo "$r"
mkdir -p "$r/docs/release/unreleased" "$r/docs/parity/unreleased"
printf '  - **An entry.** Body.\n' >"$r/docs/release/unreleased/2026-11-29-x.md"
printf '### 1185. An entry\n' >"$r/docs/parity/unreleased/OD-1185.md"
printf '## 1359. A Perl error\n' >"$r/docs/parity/unreleased/KPE-1359.md"
printf '# Changes\n\n## Changes\n' >"$r/docs/release/CHANGES_v0.8.0.md"
printf '# OD\n\n### 1184. Old\n' >"$r/docs/parity/OXIDIZED_DESIGN_DIVERGENCES.md"
printf '# KPE\n\n## 1358. Old\n' >"$r/docs/parity/KNOWN_PERL_ERRORS.md"
git -C "$r" add . && git -C "$r" commit -q -m "entries" && git -C "$r" tag -f 0.8.0-rc1 >/dev/null
sha="$(git -C "$r" rev-parse 0.8.0-rc1^{commit})"
fb="$TMP_ROOT/fb12c"; make_fake_gh "$fb" "$sha" "0.8.0-rc1" "success" "both"
sed -i 's/0\.7\.0-rc1/0.7.0/g' "$r/latexml_core/Cargo.toml" "$r/latexml_oxide/Cargo.toml"
sed -i 's/0\.8\.0-rc1/0.8.0/g' "$r/latexml_oxide/Cargo.toml"
printf '\n### 0.8.0\n<!-- 1 entry -->\n\n  - **An entry.** Body.\n' >>"$r/docs/release/CHANGES_v0.8.0.md"
printf '\n### 1185. An entry\n' >>"$r/docs/parity/OXIDIZED_DESIGN_DIVERGENCES.md"
printf '\n## 1359. A Perl error\n' >>"$r/docs/parity/KNOWN_PERL_ERRORS.md"
git -C "$r" rm -q docs/release/unreleased/2026-11-29-x.md docs/parity/unreleased/OD-1185.md docs/parity/unreleased/KPE-1359.md
git -C "$r" add . && git -C "$r" commit -q -m "0.8.0"
out="$(run_check "$r" "$fb" "0.8.0")"
assert_skip "promotion folding the registry entry files approves reuse" "$out" "true"

# 12. Shell-metacharacter tag safety
sentinel="$TMP_ROOT/pwned"
out="$(run_check "$r" "$fb" "0.8.0-\$(touch $sentinel)")"
assert_skip "shell metacharacters in tag do not skip or execute" "$out" "false"
if [ ! -e "$sentinel" ]; then
  ok "no command injection via TAG"
else
  not_ok "no command injection via TAG" "sentinel file created!"
fi

# 13. --verify-lock-diff: workspace-only version bump passes; third-party change fails
cat >"$TMP_ROOT/old.lock" <<'EOF'
[[package]]
name = "latexml"
version = "0.8.0-rc1"
dependencies = [
 "latexml_core",
 "serde",
]

[[package]]
name = "latexml_core"
version = "0.7.0-rc1"

[[package]]
name = "serde"
version = "1.0.229"
checksum = "aaaa"
EOF
cat >"$TMP_ROOT/new_ok.lock" <<'EOF'
[[package]]
name = "latexml"
version = "0.8.0"
dependencies = [
 "latexml_core",
 "serde",
]

[[package]]
name = "latexml_core"
version = "0.7.0"

[[package]]
name = "serde"
version = "1.0.229"
checksum = "aaaa"
EOF
cat >"$TMP_ROOT/new_bad.lock" <<'EOF'
[[package]]
name = "latexml"
version = "0.8.0"
dependencies = [
 "latexml_core",
 "serde",
]

[[package]]
name = "latexml_core"
version = "0.7.0"

[[package]]
name = "serde"
version = "1.0.230"
checksum = "bbbb"
EOF

if "$CHECKER" --verify-lock-diff "$TMP_ROOT/old.lock" "$TMP_ROOT/new_ok.lock" >/dev/null 2>&1; then
  ok "verify-lock-diff accepts workspace-only latexml* bump"
else
  not_ok "verify-lock-diff accepts workspace-only latexml* bump" "unexpectedly failed"
fi

if ! "$CHECKER" --verify-lock-diff "$TMP_ROOT/old.lock" "$TMP_ROOT/new_bad.lock" >/dev/null 2>&1; then
  ok "verify-lock-diff rejects third-party crate change"
else
  not_ok "verify-lock-diff rejects third-party crate change" "unexpectedly passed"
fi

# 14. --resolve-stable: prints [pkg.rust]'s exact version (CRLF-safe, other tables' `version` keys ignored), and
#     fails when a required component is unavailable or the version cannot be read.
# write_manifest <path> <version> [<missing section>] [<date>]
write_manifest() {
  local path="$1"
  local version="$2"
  local missing_sec="${3:-}"
  local mdate="${4:-2026-11-25}"
  mkdir -p "$(dirname "$path")"
  {
    printf 'manifest-version = "2"\r\n'
    printf 'date = "%s"\r\n\r\n' "$mdate"
    printf '[pkg.cargo]\r\nversion = "0.101.0 (abcdef012 2026-11-20)"\r\n\r\n'
    [ -n "$version" ] && printf '[pkg.rust]\r\nversion = "%s (20ddd0171 2026-11-25)"\r\n\r\n' "$version"
    local sec avail
    for sec in \
      pkg.rustc.target.x86_64-unknown-linux-gnu \
      pkg.cargo.target.x86_64-unknown-linux-gnu \
      pkg.rustfmt-preview.target.x86_64-unknown-linux-gnu \
      pkg.clippy-preview.target.x86_64-unknown-linux-gnu \
      pkg.miri-preview.target.x86_64-unknown-linux-gnu \
      pkg.rustc.target.aarch64-unknown-linux-gnu \
      pkg.cargo.target.aarch64-unknown-linux-gnu \
      pkg.rustc.target.aarch64-apple-darwin \
      pkg.cargo.target.aarch64-apple-darwin \
      pkg.rustc.target.x86_64-apple-darwin \
      pkg.cargo.target.x86_64-apple-darwin \
      pkg.rustc.target.x86_64-pc-windows-msvc \
      pkg.cargo.target.x86_64-pc-windows-msvc; do
      avail="true"
      [ "$sec" = "$missing_sec" ] && avail="false"
      printf '[%s]\r\navailable = %s\r\n\r\n' "$sec" "$avail"
    done
  } >"$path"
}

make_fake_curl() {
  local bin_dir="$1"
  local dist_dir="$2"
  mkdir -p "$bin_dir"
  cat >"$bin_dir/curl" <<EOF
#!/usr/bin/env bash
set -euo pipefail
out=""
url=""
while [ \$# -gt 0 ]; do
  case "\$1" in
    -o) out="\$2"; shift 2 ;;
    -*) shift ;;
    *)  url="\$1"; shift ;;
  esac
done
rel="\${url#https://fake.dist/}"
src="${dist_dir}/\${rel}"
if [ ! -f "\$src" ]; then
  exit 22
fi
cp "\$src" "\$out"
EOF
  chmod +x "$bin_dir/curl"
}

# 14a. A complete manifest resolves to [pkg.rust]'s version
d1="$TMP_ROOT/dist1"; cb1="$TMP_ROOT/cb1"
write_manifest "$d1/channel-rust-stable.toml" "1.100.1" ""
make_fake_curl "$cb1" "$d1"
got="$(PATH="$cb1:$PATH" STABLE_BASE_URL="https://fake.dist" "$CHECKER" --resolve-stable 2>/dev/null || true)"
if [ "$got" = "1.100.1" ]; then
  ok "resolve-stable prints the exact version of a complete manifest"
else
  not_ok "resolve-stable prints the exact version of a complete manifest" "got '$got'"
fi

# 14b. A manifest missing clippy fails non-zero
d2="$TMP_ROOT/dist2"; cb2="$TMP_ROOT/cb2"
write_manifest "$d2/channel-rust-stable.toml" "1.100.1" "pkg.clippy-preview.target.x86_64-unknown-linux-gnu"
make_fake_curl "$cb2" "$d2"
if ! PATH="$cb2:$PATH" STABLE_BASE_URL="https://fake.dist" "$CHECKER" --resolve-stable >/dev/null 2>&1; then
  ok "resolve-stable exits non-zero when clippy is unavailable"
else
  not_ok "resolve-stable exits non-zero when clippy is unavailable" "unexpectedly succeeded"
fi

# 14c. A manifest missing the Windows rustc fails non-zero
d3="$TMP_ROOT/dist3"; cb3="$TMP_ROOT/cb3"
write_manifest "$d3/channel-rust-stable.toml" "1.100.1" "pkg.rustc.target.x86_64-pc-windows-msvc"
make_fake_curl "$cb3" "$d3"
if ! PATH="$cb3:$PATH" STABLE_BASE_URL="https://fake.dist" "$CHECKER" --resolve-stable >/dev/null 2>&1; then
  ok "resolve-stable exits non-zero when a release triple's rustc is unavailable"
else
  not_ok "resolve-stable exits non-zero when a release triple's rustc is unavailable" "unexpectedly succeeded"
fi

# 14d. No [pkg.rust] version (only another table's `version`) fails non-zero; so does no manifest at all
d4="$TMP_ROOT/dist4"; cb4="$TMP_ROOT/cb4"
write_manifest "$d4/channel-rust-stable.toml" "" ""
make_fake_curl "$cb4" "$d4"
if ! PATH="$cb4:$PATH" STABLE_BASE_URL="https://fake.dist" "$CHECKER" --resolve-stable >/dev/null 2>&1 &&
  ! PATH="$cb4:$PATH" STABLE_BASE_URL="https://fake.dist/none" "$CHECKER" --resolve-stable >/dev/null 2>&1; then
  ok "resolve-stable exits non-zero without a [pkg.rust] version or a manifest"
else
  not_ok "resolve-stable exits non-zero without a [pkg.rust] version or a manifest" "unexpectedly succeeded"
fi

# 14e. A pinned version reads that release's manifest and must match it; a missing miri does not matter on stable
d5="$TMP_ROOT/dist5"; cb5="$TMP_ROOT/cb5"
write_manifest "$d5/channel-rust-1.100.1.toml" "1.100.1" "pkg.miri-preview.target.x86_64-unknown-linux-gnu"
write_manifest "$d5/channel-rust-1.99.0.toml" "1.99.1" ""
make_fake_curl "$cb5" "$d5"
got="$(PATH="$cb5:$PATH" STABLE_BASE_URL="https://fake.dist" "$CHECKER" --resolve-stable 1.100.1 2>/dev/null || true)"
if [ "$got" = "1.100.1" ] &&
  ! PATH="$cb5:$PATH" STABLE_BASE_URL="https://fake.dist" "$CHECKER" --resolve-stable 1.99.0 >/dev/null 2>&1 &&
  ! PATH="$cb5:$PATH" STABLE_BASE_URL="https://fake.dist" "$CHECKER" --resolve-stable 1.98.0 >/dev/null 2>&1 &&
  ! "$CHECKER" --resolve-stable stable >/dev/null 2>&1; then
  ok "resolve-stable <X.Y.Z> checks the pinned release's manifest and its version"
else
  not_ok "resolve-stable <X.Y.Z> checks the pinned release's manifest and its version" "got '$got'"
fi

# 15. --resolve-nightly: parses line-2 date (CRLF-safe), steps back over missing
#     components (miri/clippy/rustfmt/target rustc) or 404 days, and fails when
#     no complete nightly exists in the lookback window.
# 15a. Complete day-0 manifest (with CRLF + line-1 manifest-version) resolves directly
n1="$TMP_ROOT/ndist1"; nb1="$TMP_ROOT/nb1"
write_manifest "$n1/channel-rust-nightly.toml" "1.102.0-nightly" "" "2026-11-20"
make_fake_curl "$nb1" "$n1"
got="$(PATH="$nb1:$PATH" NIGHTLY_BASE_URL="https://fake.dist" "$CHECKER" --resolve-nightly 2>/dev/null || true)"
if [ "$got" = "nightly-2026-11-20" ]; then
  ok "resolve-nightly parses line-2 date and accepts complete day-0 manifest"
else
  not_ok "resolve-nightly parses line-2 date and accepts complete day-0 manifest" "got '$got'"
fi

# 15b. Day 0 missing miri, day -1 missing clippy, day -2 404, day -3 complete => picks day -3
n2="$TMP_ROOT/ndist2"; nb2="$TMP_ROOT/nb2"
write_manifest "$n2/channel-rust-nightly.toml" "1.102.0-nightly" "pkg.miri-preview.target.x86_64-unknown-linux-gnu" "2026-11-20"
write_manifest "$n2/2026-11-19/channel-rust-nightly.toml" "1.102.0-nightly" "pkg.clippy-preview.target.x86_64-unknown-linux-gnu" "2026-11-19"
# 2026-11-18 intentionally absent (simulates 404 / no nightly published)
write_manifest "$n2/2026-11-17/channel-rust-nightly.toml" "1.102.0-nightly" "" "2026-11-17"
make_fake_curl "$nb2" "$n2"
got="$(PATH="$nb2:$PATH" NIGHTLY_BASE_URL="https://fake.dist" "$CHECKER" --resolve-nightly 2>/dev/null || true)"
if [ "$got" = "nightly-2026-11-17" ]; then
  ok "resolve-nightly steps back over missing miri/clippy and 404 days"
else
  not_ok "resolve-nightly steps back over missing miri/clippy and 404 days" "got '$got'"
fi

# 15c. Day 0 missing rustfmt, day -1 missing windows rustc, day -2 complete => picks day -2
n3="$TMP_ROOT/ndist3"; nb3="$TMP_ROOT/nb3"
write_manifest "$n3/channel-rust-nightly.toml" "1.102.0-nightly" "pkg.rustfmt-preview.target.x86_64-unknown-linux-gnu" "2026-11-20"
write_manifest "$n3/2026-11-19/channel-rust-nightly.toml" "1.102.0-nightly" "pkg.rustc.target.x86_64-pc-windows-msvc" "2026-11-19"
write_manifest "$n3/2026-11-18/channel-rust-nightly.toml" "1.102.0-nightly" "" "2026-11-18"
make_fake_curl "$nb3" "$n3"
got="$(PATH="$nb3:$PATH" NIGHTLY_BASE_URL="https://fake.dist" "$CHECKER" --resolve-nightly 2>/dev/null || true)"
if [ "$got" = "nightly-2026-11-18" ]; then
  ok "resolve-nightly steps back over missing rustfmt and platform rustc"
else
  not_ok "resolve-nightly steps back over missing rustfmt and platform rustc" "got '$got'"
fi

# 15d. No complete nightly in lookback window => fails non-zero
n4="$TMP_ROOT/ndist4"; nb4="$TMP_ROOT/nb4"
write_manifest "$n4/channel-rust-nightly.toml" "1.102.0-nightly" "pkg.miri-preview.target.x86_64-unknown-linux-gnu" "2026-11-20"
write_manifest "$n4/2026-11-19/channel-rust-nightly.toml" "1.102.0-nightly" "pkg.miri-preview.target.x86_64-unknown-linux-gnu" "2026-11-19"
make_fake_curl "$nb4" "$n4"
if ! PATH="$nb4:$PATH" NIGHTLY_BASE_URL="https://fake.dist" NIGHTLY_LOOKBACK_DAYS=2 \
    "$CHECKER" --resolve-nightly >/dev/null 2>&1; then
  ok "resolve-nightly exits non-zero when lookback window has no complete nightly"
else
  not_ok "resolve-nightly exits non-zero when lookback window has no complete nightly" "unexpectedly succeeded"
fi

# 16. --fetch-release-inputs: downloads the tag's BUILD-INPUTS + Cargo.lock, checks the lock's SHA-256 against
#     BUILD-INPUTS and the toolchain's shape, prints the toolchain; any failure exits non-zero and leaves
#     neither file behind (release-prepare.yml's reuse path and docker.yml's pinning both rely on that).
fa="$TMP_ROOT/fetch_assets"
mkdir -p "$fa"
printf '[[package]]\nname = "x"\nversion = "1.0.0"\n' >"$fa/202"
lock_sha="$(sha256sum "$fa/202" | awk '{print $1}')"
fetch_into() { # <bin dir> <dest>
  PATH="$1:$PATH" REPO=o/r FAKE_ASSET_DIR="$fa" "$CHECKER" --fetch-release-inputs 0.8.0-rc1 "$2"
}
fetch_refused() { # <label> <bin dir> <dest>
  if fetch_into "$2" "$3" >/dev/null 2>&1 || [ -e "$3/Cargo.lock" ] || [ -e "$3/BUILD-INPUTS" ]; then
    not_ok "$1" "accepted, or left a file in $3"
  else
    ok "$1"
  fi
}
fb="$TMP_ROOT/fetch_bin"
make_fake_gh "$fb" "unused" "0.8.0-rc1" "success" "both"
printf 'TOOLCHAIN=nightly-2026-11-20\nCARGO_LOCK_SHA256=%s\n' "$lock_sha" >"$fa/101"
got="$(fetch_into "$fb" "$TMP_ROOT/f1" 2>/dev/null || true)"
if [ "$got" = "nightly-2026-11-20" ] && cmp -s "$fa/202" "$TMP_ROOT/f1/Cargo.lock" && cmp -s "$fa/101" "$TMP_ROOT/f1/BUILD-INPUTS"; then
  ok "fetch-release-inputs downloads verified inputs and prints the toolchain"
else
  not_ok "fetch-release-inputs downloads verified inputs and prints the toolchain" "got '$got'"
fi
printf 'TOOLCHAIN=nightly-2026-11-20\nCARGO_LOCK_SHA256=%s\n' "0000" >"$fa/101"
fetch_refused "fetch-release-inputs refuses a Cargo.lock whose SHA-256 does not match" "$fb" "$TMP_ROOT/f2"
printf 'TOOLCHAIN=stable\nCARGO_LOCK_SHA256=%s\n' "$lock_sha" >"$fa/101"
fetch_refused "fetch-release-inputs refuses a toolchain that is neither an exact stable nor a dated nightly" "$fb" "$TMP_ROOT/f3"
printf 'TOOLCHAIN=1.100.1\nCARGO_LOCK_SHA256=%s\n' "$lock_sha" >"$fa/101"
got="$(fetch_into "$fb" "$TMP_ROOT/f6" 2>/dev/null || true)"
if [ "$got" = "1.100.1" ]; then
  ok "fetch-release-inputs accepts an exact stable toolchain"
else
  not_ok "fetch-release-inputs accepts an exact stable toolchain" "got '$got'"
fi
printf 'TOOLCHAIN=nightly-2026-11-20\nCARGO_LOCK_SHA256=%s\n' "$lock_sha" >"$fa/101"
fb2="$TMP_ROOT/fetch_bin2"
make_fake_gh "$fb2" "unused" "0.8.0-rc1" "success" "missing_lock"
fetch_refused "fetch-release-inputs refuses a release without a Cargo.lock asset" "$fb2" "$TMP_ROOT/f4"
fb3="$TMP_ROOT/fetch_bin3"
make_fake_gh "$fb3" "unused" "0.8.0-rc1" "success" "api_fail"
fetch_refused "fetch-release-inputs fails cleanly when the API fails" "$fb3" "$TMP_ROOT/f5"

# 15. The hook's environment: a host repo with a linked worktree, its absolute GIT_DIR exported. This test, run
#     nested from inside the host worktree, must pass and leave the host untouched (no `core.bare`, identity, tag,
#     commit or index change).
if [ -z "${CHECK_RC_REUSE_TEST_NESTED:-}" ]; then
  host="$TMP_ROOT/host"
  git init -q -b main "$host"
  printf 'tracked\n' >"$host/file.txt"
  git -C "$host" add -A
  git -C "$host" -c user.name=h -c user.email=h@h commit -qm host
  git -C "$host" worktree add -q -b hostbranch "$TMP_ROOT/hostwt"
  host_gitdir="$(git -C "$TMP_ROOT/hostwt" rev-parse --absolute-git-dir)"
  host_state() {
    echo "bare=$(git -C "$host" config core.bare) user=$(git -C "$host" config user.name || true)"
    echo "refs=$(git -C "$host" for-each-ref --format='%(refname) %(objectname)' | tr '\n' ' ')"
    echo "status=$(git -C "$TMP_ROOT/hostwt" status --porcelain | tr '\n' ' ')"
  }
  before="$(host_state)"
  nested="$(cd "$TMP_ROOT/hostwt" && GIT_DIR="$host_gitdir" CHECK_RC_REUSE_TEST_NESTED=1 bash "$SCRIPT_DIR/$(basename "$0")" 2>&1 || true)"
  case "$nested" in
    *" passed, 0 failed"*) ok "nested self-test under an exported GIT_DIR passes" ;;
    *) not_ok "nested self-test under an exported GIT_DIR passes" "$(printf '%s\n' "$nested" | tail -3)" ;;
  esac
  if [ "$(host_state)" = "$before" ]; then
    ok "nested self-test leaves the host repo untouched"
  else
    not_ok "nested self-test leaves the host repo untouched" "before: $before / after: $(host_state)"
  fi
fi

printf '%d passed, %d failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
