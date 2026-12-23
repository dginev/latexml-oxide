#!/usr/bin/env bash
# free_runner_disk.sh — remove preinstalled toolchains from a GitHub-hosted Linux runner before it pulls a multi-GB image
# (texlive-compat.yml; the measurements are there). It deletes system directories: it refuses to run anywhere else.
set -u
[ "${GITHUB_ACTIONS:-}" = true ] || { echo "::error::$0 is for a GitHub runner only"; exit 2; }
echo "before:"; df -h / | tail -1
# ~15-25 GB total; the Android SDK alone is the biggest single win. `|| true` throughout: a path missing on a future
# runner image must not fail the job.
sudo rm -rf /usr/local/lib/android /opt/ghc /usr/local/.ghcup \
            /usr/share/dotnet /usr/share/swift /usr/local/share/powershell \
            /opt/hostedtoolcache/CodeQL /usr/local/share/chromium \
            /usr/local/share/boost 2>/dev/null || true
sudo docker image prune -af >/dev/null 2>&1 || true
echo "after:"; df -h / | tail -1
