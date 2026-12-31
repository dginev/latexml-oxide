#!/usr/bin/env bash
# Offline self-test for tools/lint_prop_unwrap.py: each planted unwrap must fail with its word, each clean line pass.

set -euo pipefail
LINT="$(cd "$(dirname "$0")" && pwd)/lint_prop_unwrap.py"
TMP_ROOT="$(mktemp -d)"
trap 'rm -rf "$TMP_ROOT"' EXIT
pass=0
fail=0

# tree <name> <rust source> [baseline text]: a scratch tree of one file
tree() {
  local dir="$TMP_ROOT/$1"
  mkdir -p "$dir/latexml_core/src" "$dir/tools"
  mkdir -p "$(dirname "$dir/latexml_core/src/$PLANT")"
  printf '%s\n' "$2" > "$dir/latexml_core/src/$PLANT"
  if [ $# -ge 3 ]; then printf '%s\n' "$3" > "$dir/tools/lint_prop_unwrap_baseline.txt"; fi
}
PLANT=planted.rs
# expect <name> <exit status> <word the output must hold>
expect() {
  local out status=0
  out=$(LINT_ROOT="$TMP_ROOT/$1" python3 -I "$LINT" 2>&1) || status=$?
  if [ "$status" -eq "$2" ] && grep -qF -- "$3" <<< "$out"; then
    printf 'ok   %s\n' "$1"
    pass=$((pass + 1))
  else
    printf 'FAIL %s — wanted exit %s and "%s", got exit %s:\n%s\n' "$1" "$2" "$3" "$status" "$out" >&2
    fail=$((fail + 1))
  fi
}

tree unwrap 'fn f(props: &M) { let id = props.get("id").unwrap(); }'
expect unwrap 1 'UNLISTED latexml_core/src/planted.rs:1: props.get("id").unwrap()'

tree broken_chain 'fn f(props: &M) {
  let id = props
    .get("id")
    .cloned()
    .unwrap();
}'
expect broken_chain 1 'UNLISTED latexml_core/src/planted.rs:2: props.get("id").cloned().unwrap()'

tree get_property_expect 'fn f(w: &W) { let font = w.get_property("font").expect("x"); }'
expect get_property_expect 1 'UNLISTED latexml_core/src/planted.rs:1: .get_property("font").expect('

tree deref_unwrap 'fn f(w: &W) { let font = match *self.get_property("font").unwrap() { _ => 1 }; }'
expect deref_unwrap 1 '.get_property("font").unwrap()'

tree properties_remove 'fn f(w: &mut W) { let b = w.get_properties_mut().remove("body").unwrap(); }'
expect properties_remove 1 'get_properties_mut().remove("body").unwrap()'

tree index 'fn f(props: &M) { let id = &props["id"]; }'
expect index 1 'UNLISTED latexml_core/src/planted.rs:1: props["id"]'

tree clean 'fn f(props: &M, w: &W, tags: &T) -> Option<()> {
  let id = prop_string!(props, "id");
  let n = props.get("id").map(|v| v.to_string());
  let t = tags.get("x").unwrap();
  let font = w.get_property("font")?;
  // props.get("id").unwrap() in a comment
  if let Some(body) = props.get("body") {}
  let all = props.len();
}'
expect clean 0 'OK: no property-map unwrap outside the baseline (0 baselined).'

# test code is not scanned: a `#[cfg(test)]` module (a brace in a string inside it), a tests.rs, a tests/ directory
tree test_module 'fn f(props: &M) -> Option<()> { props.get("id")?; None }
#[cfg(test)]
mod tests {
  fn t(w: &W) { let s = "}"; w.get_property("font").unwrap(); }
}'
expect test_module 0 'OK: no property-map unwrap outside the baseline (0 baselined).'

# production code after the test module closes is scanned again
tree after_test_module '#[cfg(test)]
mod tests {
  fn t(w: &W) { w.get_property("font").unwrap(); }
}
fn f(w: &W) { w.get_property("font").unwrap(); }'
expect after_test_module 1 'UNLISTED latexml_core/src/planted.rs:5: .get_property("font").unwrap()'

PLANT=sub/tests.rs
tree tests_file 'fn t(w: &W) { w.get_property("font").unwrap(); }'
expect tests_file 0 'OK: no property-map unwrap outside the baseline (0 baselined).'
PLANT=tests/planted.rs
tree tests_dir 'fn t(w: &W) { w.get_property("font").unwrap(); }'
expect tests_dir 0 'OK: no property-map unwrap outside the baseline (0 baselined).'
PLANT=planted.rs

LISTED=$'latexml_core/src/planted.rs\tprops.get("id").unwrap()  # a test reason'
tree listed 'fn f(props: &M) { let id = props.get("id").unwrap(); }' "$LISTED"
expect listed 0 '(1 baselined)'

tree second_copy 'fn f(props: &M) { let id = props.get("id").unwrap(); }
fn g(props: &M) { let id = props.get("id").unwrap(); }' "$LISTED"
expect second_copy 1 'UNLISTED latexml_core/src/planted.rs:1: props.get("id").unwrap() (listed 1, found 2)'

tree stale 'fn f(props: &M) { let id = prop_string!(props, "id"); }' "$LISTED"
expect stale 1 'STALE baseline entry'

tree no_reason 'fn f(props: &M) { let id = props.get("id").unwrap(); }' $'latexml_core/src/planted.rs\tprops.get("id").unwrap()'
expect no_reason 1 'MALFORMED baseline entry'

printf '%s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
