#!/usr/bin/env bash
# Offline self-test for tools/lint_class_tokens.sh: each planted hand-built token must fail with its word, each
# clean line pass, a stale baseline entry fail.

set -euo pipefail
LINT="$(cd "$(dirname "$0")" && pwd)/lint_class_tokens.sh"
TMP_ROOT="$(mktemp -d)"
trap 'rm -rf "$TMP_ROOT"' EXIT
pass=0
fail=0
RS=latexml_core/src/planted.rs
XSL=latexml_post/resources/XSLT/planted.xsl

# tree <name> <file> <text> [baseline text]: a scratch tree of one file (an empty baseline unless given)
tree() {
  local dir="$TMP_ROOT/$1"
  mkdir -p "$dir/latexml_core/src" "$dir/latexml_post/resources/XSLT" "$dir/tools"
  printf '%s\n' "$3" > "$dir/$2"
  printf '%s\n' "${4:-# empty}" > "$dir/tools/lint_class_tokens_baseline.txt"
}
# expect <name> <exit status> <word the output must hold>
expect() {
  local out status=0
  out=$(LINT_ROOT="$TMP_ROOT/$1" bash "$LINT" 2>&1) || status=$?
  if [ "$status" -eq "$2" ] && grep -qF -- "$3" <<< "$out"; then
    printf 'ok   %s\n' "$1"
    pass=$((pass + 1))
  else
    printf 'FAIL %s — wanted exit %s and "%s", got exit %s:\n%s\n' "$1" "$2" "$3" "$status" "$out" >&2
    fail=$((fail + 1))
  fi
}

tree format_hole "$RS" '  let class = format!("ltx_x_{v}");'
expect format_hole 1 'NEW latexml_core/src/planted.rs: let class = format!("ltx_x_{v}");'

tree positional_hole "$RS" '  let class = s!("a ltx_x_{}", v);'
expect positional_hole 1 'NEW latexml_core/src/planted.rs: let class = s!("a ltx_x_{}", v);'

tree template_arg "$RS" "  DefConstructor!(\"\\\\x{}\", \"<ltx:text class='ltx_x_#1'>#1</ltx:text>\");"
expect template_arg 1 "class='ltx_x_#1'"

tree template_prop "$RS" "  \"<ltx:text class='ltx_x_#kind'/>\","
expect template_prop 1 "class='ltx_x_#kind'"

tree prefix_concat "$RS" '  let class = "ltx_x_".to_string() + &v;'
expect prefix_concat 1 'NEW latexml_core/src/planted.rs: let class = "ltx_x_".to_string() + &v;'

# a helper call on the same line does not excuse a second, hand-built token
tree prefix_beside_helper "$RS" '  let (a, b) = (class_token("ltx_x_", v), "ltx_y_".to_owned() + v);'
expect prefix_beside_helper 1 '"ltx_y_".to_owned() + v'

tree xslt_concat "$XSL" "    <xsl:value-of select=\"concat('ltx_x_',\$v)\"/>"
expect xslt_concat 1 "NEW latexml_post/resources/XSLT/planted.xsl: <xsl:value-of select=\"concat('ltx_x_',\$v)\"/>"

tree xslt_avt "$XSL" '    <span class="ltx_x_{@kind}"/>'
expect xslt_avt 1 'NEW latexml_post/resources/XSLT/planted.xsl: <span class="ltx_x_{@kind}"/>'

# the text-node form: a value written after the literal inside an attribute
tree xslt_text_node "$XSL" '    <xsl:attribute name="class">ltx_tag ltx_x_<xsl:value-of select="$v"/></xsl:attribute>'
expect xslt_text_node 1 'NEW latexml_post/resources/XSLT/planted.xsl: <xsl:attribute name="class">ltx_tag ltx_x_<xsl:value-of'

# a reason holding the letter `t` and a backslash is stripped whole (no `\t` in a sed bracket)
tree reason_with_t "$RS" '  let class = format!("ltx_x_{v}");' \
  $'latexml_core/src/planted.rs\tlet class = format!("ltx_x_{v}");  # not a class: a path\\tail'
expect reason_with_t 0 '(1 baselined, 1 of them false positives with a reason)'

# reads of a prefix build nothing
tree prefix_reads "$RS" 'fn f(v: &str) -> bool {
  let a = v.ends_with("ltx_x_") || v.find("ltx_x_").is_some() || v.rfind("ltx_y_").is_some();
  let b = v.replace("ltx_x_", "");
  v.strip_suffix("ltx_x_").is_some()
}'
expect prefix_reads 0 'OK: no new hand-built ltx_ class token (0 baselined'

# the message names the route for a false positive
tree false_positive_route "$RS" '  let class = v == "ltx_x_";'
expect false_positive_route 1 '# <reason>'

tree clean_rust "$RS" 'fn f(v: &str) {
  let a = "ltx_title";
  let b = class_token("ltx_x_", v);
  let c = v.starts_with("ltx_x_") || v.contains("ltx_y_");
  // format!("ltx_x_{v}") in a comment
  let d = v.strip_prefix("ltx_x_");
}
#[cfg(test)]
mod tests {
  fn t(v: &str) { assert_eq!(format!("ltx_x_{v}"), "ltx_x_a"); }
}'
expect clean_rust 0 'OK: no new hand-built ltx_ class token (0 baselined'

tree clean_xslt "$XSL" "    <xsl:value-of select=\"f:class-pref('ltx_x_',@a)\"/>
    <xsl:value-of select=\"concat('ltx_x',f:new-tokens(@class,'ltx_x'))\"/>
    <xsl:value-of select=\"concat(' ',f:class-pref('ltx_y_',@b))\"/>
    <span class=\"ltx_title\"/>"
expect clean_xslt 0 'OK: no new hand-built ltx_ class token (0 baselined'

LISTED=$'latexml_core/src/planted.rs\tlet class = format!("ltx_x_{v}");  # a test reason'
tree listed "$RS" '  let class = format!("ltx_x_{v}");' "$LISTED"
expect listed 0 '(1 baselined, 1 of them false positives with a reason)'

tree second_copy "$RS" '  let class = format!("ltx_x_{v}");
  let class = format!("ltx_x_{v}");' "$LISTED"
expect second_copy 1 'NEW latexml_core/src/planted.rs: let class = format!("ltx_x_{v}");'

tree stale "$RS" '  let class = class_token("ltx_x_", v);' "$LISTED"
expect stale 1 'STALE latexml_core/src/planted.rs: let class = format!("ltx_x_{v}");'

printf '%s passed, %s failed\n' "$pass" "$fail"
[ "$fail" -eq 0 ]
