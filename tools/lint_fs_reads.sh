#!/usr/bin/env bash
# lint_fs_reads.sh — every file-system read in the document-facing crates is a judged or an own-behalf one.
#
# A confined conversion reads only from its roots (OXIDIZED_DESIGN_DIVERGENCES #1183): a read is judged by
# `pathname::read_allowed` on the exact name it opens, or it is the engine's own (dumps, schema, caches, outputs).
# This lint keeps the inventory of read sites mechanical: a new one fails until it is judged and listed.
#
# It FAILS on a raw read primitive — `fs::read*`, `fs::exists`, `fs::copy`, `File::open`/`options`/`open_buffered`,
# `OpenOptions`, `read_dir`, `canonicalize`, `metadata`/`symlink_metadata`, `.exists()`/`.is_file()`/`.is_dir()` and
# their `Path::` call forms, `read_link`, libxml/libxslt `parse_*file*` and `TextReader::from_file`, `image::open`,
# `image::image_dimensions`, `imagesize::`, rusqlite's `Connection::open`, `libc::open` — and on an import that
# renames a read or brings one in unqualified (`use std::fs::{…}`, `std::fs as …`, `File as …`), in latexml_core,
# latexml_engine, latexml_package, latexml_contrib, latexml_post, latexml_oxide/src and latexml_oxide/bin, unless
# tools/lint_fs_reads_allow.txt lists that line. A space before `(` matches too, and a line ending in `fs`, `File`,
# `Path`, `::`, `.` or a name is joined with a next line that starts with `::`, `(` or (after `::`/`.`) a name before
# matching. latexml_math_parser and latexml_codegen are not scanned: the parser reads no file, and the proc macros run
# at compile time, never in a conversion.
#
# Each entry is `<file>:<count>:<the line, trimmed>  # <reason>`: the reason names the read's row in the site table
# (the judgement that admits its name) or says "own behalf: <why>"; `<count>` is how many such lines the file holds
# (a new copy of an allowed line fails too). `<file>:*:*` admits a whole file that no conversion runs (the language
# server, test utilities, documentation generators). A stale entry fails as well. `#[cfg(test)] mod … { … }` blocks,
# `tests/` directories and `//` comment lines are not scanned. `Mouth::create` needs no entry: `Mouth::open_file`
# judges every file a mouth opens.
#
# An inventory aid, not a proof. It matches spellings, so it does not see: a helper in a listed file that takes a path
# from a new caller (the opener module the confinement work plans closes that class), a read a macro assembles, a
# subprocess (`Command::new`) that reads a file itself, a type alias of `File`, or a spelling its patterns do not list
# (method references, qualified-path and raw-identifier forms among them); review still reads every new read site.

set -euo pipefail
cd "${LINT_ROOT:-$(dirname "$0")/..}"
ALLOW_FILE=${LINT_FS_READS_ALLOW:-tools/lint_fs_reads_allow.txt}

PAT='\bfs::(read|read_to_string|read_dir|read_link|metadata|symlink_metadata|canonicalize|copy|exists|hard_link)\b'
PAT+='|\bFile::(open|open_buffered|options)\b|\bOpenOptions\b|\bopen_buffered\b|\bread_dir\s*\('
PAT+='|\.(canonicalize|exists|try_exists|is_file|is_dir|metadata|symlink_metadata|read_link)\s*\(\s*\)'
PAT+='|\bPath::(exists|try_exists|is_file|is_dir|metadata|symlink_metadata|read_dir|read_link|canonicalize)\s*\('
PAT+='|\bparse_(html_)?file(_with\w*)?\s*\(|\bTextReader::from_file\b|\bimage::(open|image_dimensions)\b'
PAT+='|ImageReader::open|\bimagesize::|\bConnection::open(_with_flags)?\b|\blibc::(open|openat|fopen|stat|lstat|access)\b'
# an import that renames a read primitive or brings one in unqualified (std's `fs`, not `os::unix::fs`; a space
# stands before each record's line)
PAT+='|[^:[:alnum:]_](std::)?fs::(\{|\*|\w+\s+as\b)|[^:[:alnum:]_](std::)?(fs|File|Path|OpenOptions)\s+as\b'

ROOTS=()
for d in latexml_core/src latexml_engine/src latexml_package/src latexml_contrib/src latexml_post/src \
  latexml_oxide/src latexml_oxide/bin; do
  [ -d "$d" ] && ROOTS+=("$d")
done

# "<file>\t<trimmed line>" for every hit outside test modules and comment lines, a line ending in a path or a name
# joined with a next line that continues the call.
hits=$(find "${ROOTS[@]}" -name '*.rs' -not -path '*/tests/*' | LC_ALL=C sort \
  | while IFS= read -r f; do
    awk -v F="$f" '
      function flush() { if (have) printf "%s\t %s\n", F, held; have = 0 }
      /^#\[cfg\(test\)\]/ { pend = 1; next }
      pend && /^(pub(\([a-z]+\))? )?mod [A-Za-z_0-9]+ *\{/ { skip = 1; pend = 0; next }
      { pend = 0 }
      skip { if ($0 ~ /^\}/) skip = 0; next }
      /^[ \t]*\/\// { next }
      {
        line = $0; sub(/^[ \t]+/, "", line); sub(/[ \t]+$/, "", line)
        if (have && (line ~ /^(::|\()/ && held ~ /[A-Za-z0-9_]$/ || line ~ /^[A-Za-z_(]/ && held ~ /(::|\.)$/)) {
          held = held line; next
        }
        flush(); held = line; have = 1
      }
      END { flush() }
    ' "$f"
  done | grep -E $'^[^\t]+\t.*('"$PAT"')' || true)

report=$(awk -F'\t' -v allow="$ALLOW_FILE" '
  BEGIN {
    while ((getline entry < allow) > 0) {
      if (entry ~ /^[ \t]*(#|$)/) continue
      file = entry; sub(/:.*/, "", file)
      rest = substr(entry, length(file) + 2)
      count = rest; sub(/:.*/, "", count)
      text = substr(rest, length(count) + 2)
      if (index(text, "  # ") == 0) { print "MALFORMED (no \"  # <reason>\"): " entry; bad = 1; continue }
      text = substr(text, 1, index(text, "  # ") - 1)
      if (count == "*") { whole[file] = 1; continue }
      want[file "\t" text] = count
    }
  }
  {
    if ($1 in whole) next
    sub(/^ /, "", $2)
    key = $1 "\t" $2
    seen[key]++
    if (!(key in want)) { print "UNLISTED " $1 ": " $2; bad = 1 }
  }
  END {
    for (key in want) {
      if (seen[key] + 0 != want[key] + 0) {
        split(key, part, "\t")
        print "COUNT " part[1] ": listed " want[key] ", found " seen[key] + 0 ": " part[2]; bad = 1
      }
    }
    exit bad
  }
' <<< "$hits") && status=0 || status=$?

if [ "$status" -ne 0 ] || [ -n "$report" ]; then
  echo "ERROR: a file-system read outside tools/lint_fs_reads_allow.txt. A confined conversion reads only what"
  echo "pathname::read_allowed admits as opened (OXIDIZED_DESIGN_DIVERGENCES #1183): judge the name the read opens,"
  echo "or list the line with its site-table row or \"own behalf: <why>\"."
  echo
  printf '%s\n' "$report" | LC_ALL=C sort
  exit 1
fi
entries=$(grep -cvE '^[[:space:]]*(#|$)' "$ALLOW_FILE")
echo "OK: every file-system read in the document-facing crates and binaries is a listed judged or own-behalf one ($entries entries)."
