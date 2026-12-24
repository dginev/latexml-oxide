#!/usr/bin/env bash
# ci_tex_fingerprint.sh — what the CI engine-dump cache key must name about the TeX tree, as step outputs.
#
# A dump records the format sources it was built from: `# source` header lines with the name, size and
# CRC-32 of latex.ltx, expl3-code.tex, plain.tex, language.dat (the languages it installs), babel's hyphen.cfg and
# the kernel's first-aid file, looked up as latexml_engine/src/dump_paths.rs `format_sources` does. A process
# whose tree holds different files does not use that dump. So the key names those files' contents, not only the
# TeX Live year: two trees that report the same year can differ
# in them. Examples are Homebrew's texlive vs TeX-Live/setup-texlive-action, and an apt TeX Live update
# within a year.
#
# Writes to $GITHUB_OUTPUT (stdout outside Actions):
#   year=<the TeX Live year in pdflatex's banner>   (informative; keeps keys readable)
#   sources=<cksum over those files' CRC and size>
set -euo pipefail

out="${GITHUB_OUTPUT:-/dev/stdout}"
banner=$(pdflatex --version 2>/dev/null) || true
year=$(sed -n 's:.*TeX Live \([0-9]\{4\}\).*:\1:p' <<<"$banner")
year=${year%%$'\n'*}

sums=""
for query in base/latex.ltx l3kernel/expl3-code.tex plain/base/plain.tex; do
  path=$(kpsewhich "$query") || true
  path=${path%$'\r'} # kpsewhich.exe ends its line with CRLF under Git Bash
  if [[ -z $path || ! -r $path ]]; then
    echo "::error::kpsewhich resolves no readable $query: no TeX tree to key the engine dumps on" >&2
    exit 1
  fi
  sums+="$query $(cksum <"$path")"$'\n'
done

# language.dat as the binary stamps it (`languages_installed`): no comments, which carry the date it was written, the
# first language first and the others, each with its `=synonym` lines, sorted (Debian writes them in a random order).
languages_installed() {
  tr -d '\r' | sed -e '/^[[:space:]]*%/d' -e '/^[[:space:]]*$/d' \
    | awk '/^=/ { language = language "\t" $0; next } NR > 1 { print language } { language = $0 } END { print language }' \
    | { IFS= read -r first && printf '%s\n' "$first" && LC_ALL=C sort; }
}
# A tree may lack these.
for query in generic/config/language.dat generic/babel/hyphen.cfg firstaid/latex2e-first-aid-for-external-files.ltx; do
  path=$(kpsewhich "$query") || true
  path=${path%$'\r'}
  if [[ -n $path && -r $path ]]; then
    case $query in
      */language.dat) sums+="$query $(languages_installed <"$path" | cksum)"$'\n' ;;
      *) sums+="$query $(cksum <"$path")"$'\n' ;;
    esac
  fi
done
sources=$(printf '%s' "$sums" | cksum | cut -d' ' -f1)

printf 'year=%s\nsources=%s\n' "$year" "$sources" >>"$out"
printf '%s' "$sums" | sed 's/^/  /'
