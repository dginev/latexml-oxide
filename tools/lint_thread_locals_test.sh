#!/usr/bin/env bash
# Offline self-test for tools/lint_thread_locals.py: a scratch tree with the seven reset roots and one planted
# file of cells; each violation must fail with its word, the clean variants pass.

set -euo pipefail
LINT="$(cd "$(dirname "$0")" && pwd)/lint_thread_locals.py"
TMP_ROOT="$(mktemp -d)"
trap 'rm -rf "$TMP_ROOT"' EXIT
pass=0
fail=0

# tree <name> <cells.rs text> [baseline text]: the roots, and `reset_conversion_state` calling reset_x and reset_y
tree() {
  local dir="$TMP_ROOT/$1" crate
  mkdir -p "$dir/latexml_core/src" "$dir/latexml_oxide/src" "$dir/tools"
  printf '%s\n' 'pub fn reset_conversion_state() { cells::reset_x(); cells::reset_y(); }' \
    'pub fn initialize_report() { reset_conversion_state(); }' > "$dir/latexml_core/src/lib.rs"
  printf '%s\n' 'fn initialize_singletons() {}' 'fn initialize_session_logged() {}' > "$dir/latexml_oxide/src/converter.rs"
  for crate in latexml_engine latexml_package latexml_contrib; do
    mkdir -p "$dir/$crate/src"
    printf '%s\n' 'pub fn reset_conversion_state() {}' > "$dir/$crate/src/lib.rs"
  done
  printf '%s\n' "$2" > "$dir/latexml_core/src/cells.rs"
  if [ $# -ge 3 ]; then printf '%s\n' "$3" > "$dir/tools/lint_thread_locals_baseline.txt"; fi
}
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
RESET_X='pub fn reset_x() { X.with(|x| x.set(0)); }
pub fn reset_y() {}'

tree clean 'thread_local! {
  /// A doc comment, then the tag, then an attribute.
  // tl: conversion(reset_x)
  #[allow(dead_code)]
  static X: Cell<u8> = const { Cell::new(0) };
  // tl: conversion(reset_y)
  static Y: RefCell<Vec<u8>> = RefCell::new(Vec::new());
  // tl: process
  static P: Cell<u8> = const { Cell::new(0) };
}
// thread_local! { static IN_A_COMMENT: u8 = 0 }
const TEXT: &str = "thread_local! { static IN_A_STRING: u8 = 0 }";
// tl: guard
thread_local!(static G: Cell<u8> = const { Cell::new(0) });
pub fn reset_x() { X.with(|x| x.set(0)); }
// one call away: reset_y names a function that names the cell
pub fn reset_y() { drop(take_y()); }
fn take_y() -> Vec<u8> { Y.with(|y| y.take()) }
fn read_p() -> u8 { P.with(|p| p.get()) }
#[cfg(test)]
mod tests {
  thread_local! {
    // tl: test
    static T: Cell<u8> = const { Cell::new(0) };
  }
}'
expect clean 0 'OK: 5 thread_local! cells (2 conversion, 1 process, 1 guard, 1 test; 0 baselined, untagged).'

tree untagged "thread_local! {
  static X: Cell<u8> = const { Cell::new(0) };
}
$RESET_X"
expect untagged 1 'UNTAGGED latexml_core/src/cells.rs:2: X'

tree baselined "thread_local! {
  static X: Cell<u8> = const { Cell::new(0) };
}
$RESET_X" $'# a comment\nlatexml_core/src/cells.rs\tX'
expect baselined 0 '(0 conversion, 0 process, 0 guard, 0 test; 1 baselined, untagged).'

tree not_reset 'thread_local! {
  // tl: conversion(reset_x)
  static X: Cell<u8> = const { Cell::new(0) };
}
pub fn reset_x() { /* X in a comment */ let _ = "X"; }
pub fn reset_y() {}'
expect not_reset 1 'NOT-RESET latexml_core/src/cells.rs:3: X: no `fn reset_x`'

tree no_such_fn "thread_local! {
  // tl: conversion(reset_nowhere)
  static X: Cell<u8> = const { Cell::new(0) };
}
$RESET_X"
expect no_such_fn 1 'NOT-RESET latexml_core/src/cells.rs:3: X: no `fn reset_nowhere`'

tree off_path "thread_local! {
  // tl: conversion(reset_z)
  static Z: Cell<u8> = const { Cell::new(0) };
}
pub fn reset_z() { Z.with(|z| z.set(0)); }
pub fn reset_x() {}
pub fn reset_y() {}"
expect off_path 1 'OFF-PATH latexml_core/src/cells.rs:3: Z: reset_z() is not reached from the reset roots'

# called from a root, but through a function whose name does not say it resets
tree off_path_name 'thread_local! {
  // tl: conversion(reset_z)
  static Z: Cell<u8> = const { Cell::new(0) };
}
pub fn reset_z() { Z.with(|z| z.set(0)); }
pub fn reset_x() { note_x(); }
fn note_x() { reset_z(); }
pub fn reset_y() {}'
expect off_path_name 1 'OFF-PATH latexml_core/src/cells.rs:3: Z'

tree process_reset "thread_local! {
  // tl: process
  static X: Cell<u8> = const { Cell::new(0) };
}
$RESET_X"
expect process_reset 1 'RESET latexml_core/src/cells.rs:3: X: a `process` cell, yet reset_x() on the reset path names it'

tree stale_tagged "thread_local! {
  // tl: conversion(reset_x)
  static X: Cell<u8> = const { Cell::new(0) };
}
$RESET_X" $'latexml_core/src/cells.rs\tX'
expect stale_tagged 1 'STALE baseline entry (the cell is gone or tagged: delete the line): latexml_core/src/cells.rs: X'

tree stale_gone "$RESET_X" $'latexml_core/src/cells.rs\tGONE'
expect stale_gone 1 'STALE baseline entry (the cell is gone or tagged: delete the line): latexml_core/src/cells.rs: GONE'

tree two_tags "thread_local! {
  // tl: guard
  // tl: process
  static X: Cell<u8> = const { Cell::new(0) };
}
pub fn reset_x() {}
pub fn reset_y() {}"
expect two_tags 1 'BAD-TAG latexml_core/src/cells.rs:4: X: 2 tags, one wanted'

tree unknown_tag "thread_local! {
  // tl: sometimes
  static X: Cell<u8> = const { Cell::new(0) };
}
pub fn reset_x() {}
pub fn reset_y() {}"
expect unknown_tag 1 'BAD-TAG latexml_core/src/cells.rs:3: X: `// tl: sometimes` is not'

tree test_outside_tests "thread_local! {
  // tl: test
  static X: Cell<u8> = const { Cell::new(0) };
}
pub fn reset_x() {}
pub fn reset_y() {}"
expect test_outside_tests 1 'BAD-TAG latexml_core/src/cells.rs:3: X: `test` on a cell outside'

# a tag separated from its cell by an ordinary comment is not the cell's
tree tag_not_adjacent "thread_local! {
  // tl: guard
  // an ordinary comment
  static X: Cell<u8> = const { Cell::new(0) };
}
pub fn reset_x() {}
pub fn reset_y() {}"
expect tag_not_adjacent 1 'UNTAGGED latexml_core/src/cells.rs:4: X'

# the project's wrappers (aux_macros.rs): `thread_static!` declares a static, `thread_root!` a function
tree wrapper_untagged "thread_static! {
  /// A doc comment.
  static X: RefCell<Vec<&'static std::thread::LocalKey<u8>>> = RefCell::new(Vec::new());
}
$RESET_X"
expect wrapper_untagged 1 'UNTAGGED latexml_core/src/cells.rs:3: X'

tree root_untagged "thread_root! {
pub fn x_root() -> RefCell<Vec<u8>> = RefCell::default();
}
$RESET_X"
expect root_untagged 1 'UNTAGGED latexml_core/src/cells.rs:2: x_root'

tree wrapper_baselined "thread_static! {
  static X: RefCell<u8> = RefCell::new(0);
}
thread_root! {
fn x_root() -> RefCell<u8> = RefCell::default();
}
$RESET_X" $'latexml_core/src/cells.rs\tX\nlatexml_core/src/cells.rs\tx_root'
expect wrapper_baselined 0 '(0 conversion, 0 process, 0 guard, 0 test; 2 baselined, untagged).'

# a root is reset through its function: the reset path names `y_root`
tree wrapper_tagged 'thread_static! {
  // tl: conversion(reset_x)
  pub static X: RefCell<u8> = RefCell::new(0);
}
thread_root! {
// tl: conversion(reset_y)
fn y_root() -> RefCell<u8> = RefCell::default();
}
pub fn reset_x() { *X.borrow_mut() = 0; }
pub fn reset_y() { *y_root().borrow_mut() = 0; }'
expect wrapper_tagged 0 'OK: 2 thread_local! cells (2 conversion, 0 process, 0 guard, 0 test; 0 baselined, untagged).'

tree wrapper_not_reset 'thread_static! {
  // tl: conversion(reset_y)
  static X: RefCell<u8> = RefCell::new(0);
}
pub fn reset_x() { *X.borrow_mut() = 0; }
pub fn reset_y() {}'
expect wrapper_not_reset 1 'NOT-RESET latexml_core/src/cells.rs:3: X: no `fn reset_y`'

tree root_not_reset 'thread_root! {
// tl: conversion(reset_x)
fn y_root() -> RefCell<u8> = RefCell::default();
}
pub fn reset_x() {}
pub fn reset_y() { *y_root().borrow_mut() = 0; }'
expect root_not_reset 1 'NOT-RESET latexml_core/src/cells.rs:3: y_root: no `fn reset_x`'

# production code after a closed `#[cfg(test)]` module is not test code
tree test_after_test_module "#[cfg(test)]
mod tests {}
thread_local! {
  // tl: test
  static X: Cell<u8> = const { Cell::new(0) };
}
pub fn reset_x() {}
pub fn reset_y() {}"
expect test_after_test_module 1 'BAD-TAG latexml_core/src/cells.rs:5: X: `test` on a cell outside'

# `#[cfg(test)]` on the block itself is test code
tree test_on_block "#[cfg(test)]
thread_local! {
  // tl: test
  static X: Cell<u8> = const { Cell::new(0) };
}
pub fn reset_x() {}
pub fn reset_y() {}"
expect test_on_block 0 '(0 conversion, 0 process, 0 guard, 1 test; 0 baselined, untagged).'

tree no_root "$RESET_X"
rm "$TMP_ROOT/no_root/latexml_contrib/src/lib.rs"
expect no_root 1 'NO-ROOT latexml_contrib:reset_conversion_state'

printf '%s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
