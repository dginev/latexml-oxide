#!/usr/bin/env bash
# ci_apt_install.sh — `apt-get install` on a GitHub-hosted Ubuntu runner that survives a slow mirror.
#
# The runner image's apt sources read a mirror list (/etc/apt/apt-mirrors.txt, a `mirror+file:` source: one
# URL per line, `priority:N` after a tab). apt moves to the next mirror only on a hard failure, and its http
# timeout fires only on silence, so a mirror that is alive but slow holds the job until the step's own
# timeout. Witness: PR #913's CI run 44384621418 (2026-11-18) — the three test shards whose runner listed
# us-east-2.ec2.archive.ubuntu.com first spent the step's 20 minutes on the 715 MB of archives; the eight
# that listed azure.archive.ubuntu.com fetched the same set in 8 s to 2 min 8 s.
#
# So the DOWNLOAD (`--download-only`, safe to interrupt; dpkg never runs under a timer) gets ATTEMPT_SECS.
# If it has not finished by then, the first mirror in the list is dropped and the download is retried for up
# to RETRY_SECS against the rest. Archives already fetched stay in apt's cache, so a retry continues rather
# than restarts. The install itself then runs from the cache.
#
# Usage: tools/ci_apt_install.sh <package | @list>...
#        `@list` names a file of packages, one or more to a line, `#` starting a comment (tools/ci_apt_suite.txt, the
#        set of every job that runs the whole Linux suite or builds the release's format dumps).
# Env:   ATTEMPT_SECS (default 300), RETRY_SECS (default 600), APT_MIRROR_LIST (default /etc/apt/apt-mirrors.txt)
set -euo pipefail

ATTEMPT_SECS="${ATTEMPT_SECS:-300}"
RETRY_SECS="${RETRY_SECS:-600}"
LIST="${APT_MIRROR_LIST:-/etc/apt/apt-mirrors.txt}"
APT=(apt-get -o Acquire::Retries=5 -o Acquire::http::Timeout=60 -o Acquire::https::Timeout=60)

(($#)) || { echo "usage: $0 <package | @list>..." >&2; exit 2; }
packages=()
for arg in "$@"; do
  if [[ $arg != @* ]]; then
    packages+=("$arg")
    continue
  fi
  [[ -r ${arg#@} ]] || { echo "::error::no such package list: ${arg#@}" >&2; exit 2; }
  read -r -d '' -a listed < <(sed 's/#.*//' "${arg#@}"; printf '\0')
  ((${#listed[@]})) || { echo "::error::the package list ${arg#@} names no package" >&2; exit 2; }
  packages+=("${listed[@]}")
done
set -- "${packages[@]}"

show_mirrors() {
  if [[ -f $LIST ]]; then
    echo "apt mirror list ($LIST):"
    sed 's/^/  /' "$LIST"
  fi
}

# ensure_ubuntu_index <seconds>: some runners come up with no apt source for Ubuntu at all — no source reads the mirror
# list (their logs never print "file:/etc/apt/apt-mirrors.txt Mirrorlist"), `apt-get update` fetches only
# packages.microsoft.com, and every install fails "Unable to locate package" (ubuntu-26.04 image 20261207.23.1,
# 2026-12-10; intermittent: other runners on the same image install fine; the failing ones listed
# us-east-1.ec2.archive.ubuntu.com first). When the update left no Ubuntu index, add the archive for this release
# explicitly and update again. The test reads the index's content, `Origin: Ubuntu`, not its file name: apt names a list
# file after the source URI, which for the images' `mirror+file:` source is the mirror list's path, not a host — so a
# runner whose sources work always passes it and never reaches the fallback.
ensure_ubuntu_index() {
  local secs=$1
  grep -qsx 'Origin: Ubuntu' /var/lib/apt/lists/*InRelease && return 0
  local id codename archive security
  id=$(. /etc/os-release && echo "${ID:-}")
  codename=$(. /etc/os-release && echo "${VERSION_CODENAME:-}")
  if [[ $id != ubuntu || -z $codename ]]; then
    echo "::error::apt update loaded no Ubuntu index and this is not an Ubuntu release with a codename (ID=${id})"
    return 1
  fi
  case $(dpkg --print-architecture) in
    amd64 | i386) archive=http://archive.ubuntu.com/ubuntu/ security=http://security.ubuntu.com/ubuntu/ ;;
    *) archive=http://ports.ubuntu.com/ubuntu-ports/ security=$archive ;;
  esac
  echo "::warning::apt update loaded no Ubuntu index; adding ${archive} for ${codename}"
  printf '%s\n' \
    'Types: deb' "URIs: ${archive}" "Suites: ${codename} ${codename}-updates ${codename}-backports" \
    'Components: main restricted universe multiverse' 'Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg' '' \
    'Types: deb' "URIs: ${security}" "Suites: ${codename}-security" \
    'Components: main restricted universe multiverse' 'Signed-By: /usr/share/keyrings/ubuntu-archive-keyring.gpg' |
    sudo tee /etc/apt/sources.list.d/ci-ubuntu-fallback.sources >/dev/null
  sudo timeout -k 10 "$secs" "${APT[@]}" update
}

# drop_unused_sources: the runner images also list packages.microsoft.com, from which nothing here installs; when it
# answers 403 the `apt-get update` fails and the whole step with it (main's runs for PRs 1318 and 1325, 2026-12-11/12,
# "install dependencies"). Its source files are set aside (renamed, not deleted) before the first update.
drop_unused_sources() {
  local f
  for f in /etc/apt/sources.list.d/*; do
    [[ -f $f ]] || continue
    if grep -qs 'packages\.microsoft\.com' "$f"; then
      echo "apt: setting aside ${f} (packages.microsoft.com; nothing installed from it)"
      sudo mv "$f" "$f.ci-disabled"
    fi
  done
}

# fetch <seconds> <package>...: refresh the indexes and download every archive the install needs, each
# within <seconds>.
fetch() {
  local secs=$1
  shift
  sudo timeout -k 10 "$secs" "${APT[@]}" update &&
    ensure_ubuntu_index "$secs" &&
    sudo timeout -k 10 "$secs" "${APT[@]}" install -y --no-install-recommends --download-only "$@"
}

show_mirrors
drop_unused_sources
if ! fetch "$ATTEMPT_SECS" "$@"; then
  echo "::warning::apt download did not finish in ${ATTEMPT_SECS}s; retrying without the first mirror"
  if [[ -f $LIST ]] && (($(grep -cE '^[a-z]+://' "$LIST") > 1)); then
    first=$(grep -m1 -E '^[a-z]+://' "$LIST")
    grep -vxF "$first" "$LIST" | sudo tee "$LIST.retry" >/dev/null
    sudo mv "$LIST.retry" "$LIST"
    show_mirrors
  fi
  fetch "$RETRY_SECS" "$@"
fi

sudo "${APT[@]}" install -y --no-install-recommends "$@"
