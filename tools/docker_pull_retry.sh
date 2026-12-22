#!/usr/bin/env bash
# docker_pull_retry.sh <image> — `docker pull`, up to four times, reclaiming disk and backing off between attempts.
#
# For the multi-GB images texlive-compat.yml pulls: `docker run`'s implicit pull is one attempt, and runners come up with
# very different free space, so a first failure (the network, `no space left on device`) often clears once a half-pulled
# image is pruned. PULL_BACKOFF (seconds, default 10) scales the wait. Self-test: tools/release_scripts_test.sh.
set -u
image="${1:?usage: $0 <image>}"
for attempt in 1 2 3 4; do
  echo "=== docker pull attempt $attempt: $image ==="
  docker pull "$image" && exit 0
  echo "pull attempt $attempt failed; reclaiming space, backing off"
  df -h / | tail -n 1
  docker system prune -af > /dev/null 2>&1 || true
  [ "$attempt" -eq 4 ] || sleep $((attempt * ${PULL_BACKOFF:-10}))
done
echo "::error::docker pull failed for $image after 4 attempts"
exit 1
