#!/usr/bin/env bash
# lint_class_tokens.sh — an `ltx_` class token with a variable part is made by one helper (a shrink-only ratchet).
#
# A class token built by hand from a value (`format!("ltx_float_{name}")`) writes whatever the value holds: a
# space makes two classes, an empty value a bare `ltx_float_`. `latexml_core::common::cleaners::class_token(prefix,
# name)` cleans the value and gives `None` when nothing is left; in XSLT `f:class-pref(prefix, string)` prefixes each
# token. A literal with no hole (`"ltx_title"`) is never matched.
#
# It FAILS on a line, not in tools/lint_class_tokens_baseline.txt, that holds
#   A (Rust)  `ltx_<name>` directly followed by a hole: `{…}` (format!/s!), `#1` / `#prop` or `&fn` (a constructor
#             template)
#   B (Rust)  a literal ending in a prefix, `ltx_<name>_"`, that is not the first argument of `class_token(` or of a
#             read of a prefix (`starts_with(`, `ends_with(`, `strip_prefix(`, `strip_suffix(`, `contains(`, `find(`,
#             `rfind(`, `replace(`, `trim_start_matches(`)
#   X (XSLT)  `'ltx_<name>',` followed by a value (in a `concat(`), unless the literal is `f:class-pref(`'s first
#             argument or the value is a call of `f:class-pref(`, `f:new-tokens(` or `f:eqn-colspan-class(`; and an
#             attribute value template `class="ltx_<name>{…}"`; and the text-node form `ltx_<name><xsl:value-of …/>`
# in latexml_{core,engine,package,contrib,post,math_parser}/src, latexml_oxide/{src,bin} and
# latexml_post/resources/XSLT/*.xsl. `#[cfg(test)] mod … { … }` blocks, `tests.rs`, `tests/` directories and `//`
# comment lines are not scanned.
#
# The baseline holds `<file>\t<the line, trimmed>`, sorted under LC_ALL=C, a repeated line once per copy; a permanent
# false positive carries a trailing `  # <reason>`. A baseline line that no longer matches fails too, so the file
# only shrinks.
#
# It matches spellings, so it does not see: a token assembled without `ltx_` in the same literal
# (`format!("{prefix}{name}")`), `concat()`/`join`/`push_str` of a value after a static class, a helper call broken
# over two lines (pattern B then lists it), or a class that does not start with `ltx_`. In XSLT two rarer forms
# pass: `concat(&quot;ltx_x_&quot;,$v)` and `<xsl:text>ltx_x_</xsl:text><xsl:value-of …/>`. Nor does it say that a
# `class_token` call is right.
#
# Usage:
#   tools/lint_class_tokens.sh           # check; exit 1 on a new line or a stale entry
#   tools/lint_class_tokens.sh --bless   # rewrite the baseline to the tree (reasons kept): for the first seeding,
#                                        # and for a merge whose `git diff` of the baseline is read by hand. The
#                                        # routine is by hand: delete a STALE line, fix a NEW one (or list it with
#                                        # its reason, when it is a false positive).
# Env: LINT_ROOT (default: the repository).

set -euo pipefail
cd "${LINT_ROOT:-$(dirname "$0")/..}"
# byte-wise collation for sort and comm alike (see tools/lint_xmlid_accessor.sh)
export LC_ALL=C
BASELINE=tools/lint_class_tokens_baseline.txt

ROOTS=()
for d in latexml_core/src latexml_engine/src latexml_package/src latexml_contrib/src latexml_post/src \
  latexml_math_parser/src latexml_oxide/src latexml_oxide/bin; do
  [ -d "$d" ] && ROOTS+=("$d")
done

# "<file>\t<trimmed line>" for every hit, sorted
current() {
  {
    if [ ${#ROOTS[@]} -gt 0 ]; then
      # grep's status 1 is "no file holds ltx_"; 2 is a file it could not read, which fails the lint
      files=$(grep -rl --include='*.rs' 'ltx_' "${ROOTS[@]}") || [ $? -eq 1 ] || {
        echo "ERROR: a source file could not be read" >&2
        exit 2
      }
      printf '%s\n' "$files" | { grep -vE '^$|/tests/|/tests\.rs$' || true; } | sort | while IFS= read -r f; do
        awk -v F="$f" '
          /^#\[cfg\(test\)\]/ { pend = 1; next }
          pend && /^(pub(\([a-z]+\))? )?mod [A-Za-z_0-9]+ *[{]/ { skip = 1; pend = 0; next }
          { pend = 0 }
          skip { if ($0 ~ /^[}]/) skip = 0; next }
          /^[ \t]*\/\// { next }
          /ltx_/ {
            line = $0; sub(/^[ \t]+/, "", line); sub(/[ \t]+$/, "", line)
            hit = line ~ /ltx_[A-Za-z0-9_-]*([{][^}]*[}]|#[A-Za-z0-9]|&[A-Za-z])/
            if (!hit) {
              rest = line
              gsub(/(class_token|starts_with|ends_with|strip_prefix|strip_suffix|contains|rfind|find|replace|trim_start_matches)\([ \t]*&?"ltx_[A-Za-z0-9_-]*_"/, "", rest)
              hit = rest ~ /ltx_[A-Za-z0-9_-]*_"/
            }
            if (hit) printf "%s\t%s\n", F, line
          }
        ' "$f"
      done
    fi
    if [ -d latexml_post/resources/XSLT ]; then
      find latexml_post/resources/XSLT -name '*.xsl' -type f | sort | while IFS= read -r f; do
        awk -v F="$f" '
          /ltx_/ {
            line = $0; sub(/^[ \t]+/, "", line); sub(/[ \t]+$/, "", line)
            rest = line
            gsub(/f:class-pref\([ \t]*\047ltx_[A-Za-z0-9_]*\047[ \t]*,/, "", rest)
            gsub(/\047[ \t]*,[ \t]*f:(class-pref|new-tokens|eqn-colspan-class)\(/, "", rest)
            if (rest ~ /ltx_[A-Za-z0-9_]*\047[ \t]*,[ \t]*[^\047 \t]/ || rest ~ /="[^"]*ltx_[A-Za-z0-9_]*[{]/ ||
                rest ~ /ltx_[A-Za-z0-9_]*<xsl:value-of/)
              printf "%s\t%s\n", F, line
          }
        ' "$f"
      done
    fi
  } | sort
}

# the baseline without comments and reasons, sorted (awk, not sed: `\t` in a sed bracket is GNU only)
listed() {
  awk '!/^[ \t]*(#|$)/ { at = match($0, /  # [^\t]*$/); print (at ? substr($0, 1, at - 1) : $0) }' "$BASELINE" | sort
}
# "<file>\t<line>" as "  <word> <file>: <line>"
show() { awk -v W="$1" '{ sub(/\t/, ": "); print "  " W " " $0 }'; }

now=$(current)

if [[ "${1:-}" == "--bless" ]]; then
  if [ -L "$BASELINE" ]; then
    echo "ERROR: $BASELINE is a symbolic link; --bless writes a regular file only." >&2
    exit 2
  fi
  old=$(mktemp)
  trap 'rm -f "$old"' EXIT
  if [ -f "$BASELINE" ]; then cp "$BASELINE" "$old"; fi
  {
    echo "# tools/lint_class_tokens_baseline.txt — the hand-built ltx_ class tokens tools/lint_class_tokens.sh admits."
    echo "# \`<file>\\t<the line, trimmed>\`, a permanent false positive with a trailing \`  # <reason>\`; it only shrinks."
    printf '%s\n' "$now" | sed '/^$/d' | awk -F'\t' -v old="$old" '
      BEGIN {
        while ((getline entry < old) > 0) {
          at = match(entry, /  # [^\t]*$/)
          if (entry !~ /^#/ && at) reason[substr(entry, 1, at - 1)] = substr(entry, at)
        }
      }
      { print $0 reason[$0] }
    '
  } > "$BASELINE"
  echo "Blessed $BASELINE ($(listed | wc -l) entries)."
  exit 0
fi

if [[ ! -f "$BASELINE" ]]; then
  echo "ERROR: $BASELINE missing. Run: tools/lint_class_tokens.sh --bless" >&2
  exit 2
fi

added=$(comm -13 <(listed) <(printf '%s\n' "$now") | sed '/^$/d')
stale=$(comm -23 <(listed) <(printf '%s\n' "$now") | sed '/^$/d')
status=0
if [[ -n "$added" ]]; then
  echo "ERROR: a class token built by hand from a value (NEW, not in $BASELINE):"
  printf '%s\n' "$added" | show NEW
  echo "Use latexml_core::common::cleaners::class_token(prefix, name) in Rust, f:class-pref(prefix, string) in XSLT:"
  echo "a raw value can hold a space (two classes) or be empty (a bare prefix). A line that builds no class (a false"
  echo "positive) is listed in $BASELINE as \`<file><TAB><the line, trimmed>  # <reason>\`."
  status=1
fi
if [[ -n "$stale" ]]; then
  echo "ERROR: STALE baseline entry (the line is gone or changed): delete the line from $BASELINE by hand"
  echo "(a changed line shows as STALE and NEW: fix the NEW one; --bless would admit it unread)."
  printf '%s\n' "$stale" | show STALE
  status=1
fi
[ "$status" -eq 0 ] || exit 1
total=$(listed | wc -l)
reasoned=$({ grep -vE '^[[:space:]]*(#|$)' "$BASELINE" || true; } | grep -cE '  # [^[:cntrl:]]*$' || true)
echo "OK: no new hand-built ltx_ class token ($total baselined, $reasoned of them false positives with a reason)."
