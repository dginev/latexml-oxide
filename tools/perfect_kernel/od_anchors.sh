#!/usr/bin/env bash
# od_anchors.sh: every OD citation in a tracked .rs or .md file — `OXIDIZED_DESIGN #N`,
# `OXIDIZED_DESIGN_DIVERGENCES(.md) #N`, and the short forms `DIVERGENCES #N` and `OD #N` — resolves to a `### N.`
# heading (or stub) in docs/parity/OXIDIZED_DESIGN_DIVERGENCES.md, or to a "formerly OD #N" entry in
# docs/math/OXIDIZED_DESIGN_MATH.md; every `OXIDIZED_DESIGN_MATH(.md) #N` to a `### N.` there; and every OD stub's target
# exists: `→ KNOWN_PERL_ERRORS #M` a `## M.` in KNOWN_PERL_ERRORS.md, `→ OXIDIZED_DESIGN_MATH #M` a `### M.` in the math
# doc, `→ #M` an OD entry that is no stub, `→ Bindings beyond Perl's tree` a row ending `| #N |` in the table under OD's
# `## Bindings beyond Perl's tree`, `→ SYNC_STATUS` a "formerly OD #N" line in docs/SYNC_STATUS.md or its archive. An entry file
# not yet folded into its registry, docs/parity/unreleased/OD-<N>.md or KPE-<N>.md (docs/release/RELEASING.md step 2),
# counts as its registry's. Every catalog row `| #N |` has its `### N. → Bindings beyond Perl's tree` stub. OD numbers
# are permanent anchors (cited from code): a moved entry leaves a stub. Exit 1 and list the misses when one does not
# resolve, and name the cause when a registry has no headings or the catalog heading or table cannot be found.
# Usage: tools/perfect_kernel/od_anchors.sh [repo root, default: this checkout]
set -euo pipefail
root=${1:-$(git -C "$(dirname "$0")" rev-parse --show-toplevel)}
cd "$root"
od=docs/parity/OXIDIZED_DESIGN_DIVERGENCES.md
math=docs/math/OXIDIZED_DESIGN_MATH.md
kpe=docs/parity/KNOWN_PERL_ERRORS.md
sync=docs/SYNC_STATUS.md
sync_old=docs/archive/SYNC_SESSIONS_2026-12.md # the frozen list of Rust error fixes
shopt -s nullglob
od_entries=(docs/parity/unreleased/OD-*.md)
kpe_entries=(docs/parity/unreleased/KPE-*.md)
shopt -u nullglob
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# A feeder that matches nothing must not end the script silently under pipefail: each tolerates an empty match, and
# an empty registry or catalog is reported below by name.
{ grep -hoE '^### [0-9]+\.' "$od" ${od_entries[@]+"${od_entries[@]}"} | grep -oE '[0-9]+' || true
  grep -oE 'formerly OD #[0-9]+' "$math" | grep -oE '[0-9]+$' || true; } | sort -u > "$tmp/od"
{ grep -oE '^### [0-9]+\.' "$math" | grep -oE '[0-9]+' || true; } | sort -u > "$tmp/math"
{ grep -hoE '^## [0-9]+\.' "$kpe" ${kpe_entries[@]+"${kpe_entries[@]}"} | grep -oE '[0-9]+' || true; } |
  sort -u > "$tmp/kpe"
# The catalog: each table row ending `| #N |` under `## Bindings beyond Perl's tree`, up to the next heading, as
# "N line".
cat_head=$(grep -c "^## Bindings beyond Perl's tree" "$od" || true)
awk '/^## Bindings beyond Perl.s tree/ { p = 1; next } p && /^#/ { exit }
  p && /^\|.*\| #[0-9]+ \|$/ { n = $0; sub(/ \|$/, "", n); sub(/.*#/, "", n); print n, NR }' "$od" > "$tmp/catalog"
{ grep -ohE 'formerly OD #[0-9]+' "$sync" "$sync_old" | grep -oE '[0-9]+$' || true; } | sort -u > "$tmp/sync"
grep -HnE '^### [0-9]+\. ' "$od" ${od_entries[@]+"${od_entries[@]}"} > "$tmp/heads" || true
git ls-files -z -- '*.rs' '*.md' | xargs -0 grep -noE \
  '(OXIDIZED_DESIGN(_DIVERGENCES|_MATH)?(\.md)?|DIVERGENCES(\.md)?|\<OD)[]`)]?[ ,]*#[0-9]+' 2>/dev/null > "$tmp/cites" || true
awk -v odf="$tmp/od" -v mf="$tmp/math" -v kf="$tmp/kpe" -v cf="$tmp/catalog" -v sf="$tmp/sync" -v hf="$tmp/heads" \
    -v odp="$od" -v mp="$math" -v kp="$kpe" -v cath="$cat_head" '
  BEGIN {
    while ((getline n < odf) > 0) { od[n] = 1; nod++ }; while ((getline n < mf) > 0) { m[n] = 1; nm++ }
    while ((getline n < kf) > 0) { k[n] = 1; nk++ }; while ((getline n < sf) > 0) s[n] = 1
    while ((getline l < cf) > 0) { split(l, a, " "); c[a[1]] = a[2]; nc++ }
    if (!nod) { print "od_anchors: no `### N.` headings in " odp " (a broken scan?)"; bad++ }
    if (!nm) { print "od_anchors: no `### N.` headings in " mp " (a broken scan?)"; bad++ }
    if (!nk) { print "od_anchors: no `## N.` headings in " kp " (a broken scan?)"; bad++ }
    cat = "`## Bindings beyond Perl'\''s tree`"
    if (cath != 1) {
      print "od_anchors: " odp " has " cath + 0 " headings " cat ", not one (missing, renamed or demoted?)"; bad++ }
    else if (!nc) { print "od_anchors: no catalog table rows ending `| #N |` under " cat " in " odp; bad++ }
    while ((getline h < hf) > 0) {
      file = h; sub(/:.*/, "", file); ln = substr(h, length(file) + 2); sub(/:.*/, "", ln)
      t = substr(h, length(file) + length(ln) + 3); sub(/^### /, "", t); n = t; sub(/\..*/, "", n); t = substr(t, length(n) + 3)
      head[n] = t; line[n] = file ":" ln }
    for (n in head) {
      t = head[n]; if (t !~ /^→ /) continue
      stubs++; where = line[n] ": stub #" n
      x = t; sub(/^→ [^#(]*#/, "", x); sub(/[^0-9].*$/, "", x)
      if (t ~ /^→ KNOWN_PERL_ERRORS #[0-9]/) { if (!(x in k)) { print where " → KNOWN_PERL_ERRORS #" x " has no heading"; bad++ } }
      else if (t ~ /^→ OXIDIZED_DESIGN_MATH #[0-9]/) { if (!(x in m)) { print where " → OXIDIZED_DESIGN_MATH #" x " has no heading"; bad++ } }
      else if (t ~ /^→ #[0-9]/) { if (!(x in head) || head[x] ~ /^(→|\(removed)/) { print where " → #" x " is no entry"; bad++ } }
      else if (t ~ /^→ Bindings beyond Perl.s tree/) { if (nc && !(n in c)) { print where " has no row | #" n " | in the catalog table"; bad++ } }
      else if (t ~ /^→ SYNC_STATUS/) { if (!(n in s)) { print where " has no \"formerly OD #" n "\" in SYNC_STATUS"; bad++ } }
      else { print where ": unrecognized stub target"; bad++ } }
    for (n in c) if (!(n in head) || head[n] !~ /^→ Bindings beyond Perl.s tree/) {
      print odp ":" c[n] ": catalog row | #" n " | has no stub `### " n ". → Bindings beyond Perl'\''s tree`"; bad++ } }
  { cite = $0; sub(/^[^:]*:[0-9]+:/, "", cite); n = cite; sub(/.*#/, "", n)
    loc = $0; sub(/:[^:]*$/, "", loc)
    if (cite ~ /_MATH/) { if (!(n in m)) { print loc ": OXIDIZED_DESIGN_MATH #" n " has no heading"; bad++ } }
    else if (!(n in od)) { print loc ": OXIDIZED_DESIGN #" n " has no heading or stub"; bad++ }
    total++ }
  END { printf "od_anchors: %d citations, %d stubs, %d unresolved\n", total, stubs, bad + 0; if (total == 0) { print "od_anchors: no citations found (a broken scan?)"; exit 1 }; exit (bad > 0) }' "$tmp/cites"
