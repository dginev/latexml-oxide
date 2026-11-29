#!/usr/bin/env bash
# release_alloc_check.sh <latexml_oxide binary> — fail unless the shipped Linux binary's allocator initialises and it
# keeps the link flags.
#
# mimalloc starts through an ELF constructor in `.init_array`. mold 1.0.3 (Ubuntu 22.04's apt package) leaves Rust
# std's `#[used]` init entry in an `.init_array` output section of its own and points DT_INIT_ARRAY at that one only,
# so mimalloc's `_mi_auto_process_init` never runs: the process stays in mimalloc's "preloading" mode, takes every
# 64 KiB page straight from the OS (10,094 mmap / 19,395 munmap on a small document against 96 / 22), and ignores
# `MIMALLOC_*`. 0.7.6 and 0.8.0-rc1's x86_64 Linux binaries shipped it. Two checks:
#   1. structural — DT_INIT_ARRAYSZ covers every `.init_array` section (the loader runs only that range);
#   2. behavioural — `MIMALLOC_SHOW_STATS=1` prints mimalloc's `reserved` line, which only an initialised mimalloc does.
# And the link flags (`.cargo/config.toml`'s relro pair, restated by every leg that replaces RUSTFLAGS):
#   3. a PIE with full RELRO (`FLAGS_1` PIE and NOW, `BIND_NOW`, a `GNU_RELRO` segment);
#   4. x86_64: calls to the binary's own functions are direct. Without the pair ~518 K calls go through the GOT
#      (`call *…(%rip)`); with it ~82 K, nearly all in the precompiled std (STABLE143 spike, 2026-11-29).
set -uo pipefail

BIN="${1:?usage: $0 <latexml_oxide binary>}"
[ -x "$BIN" ] || { echo "::error::not an executable: $BIN"; exit 2; }

sections=$(readelf -SW "$BIN" | grep -c ' \.init_array ')
total=0
while read -r size; do total=$((total + 16#${size})); done < <(readelf -SW "$BIN" | grep ' \.init_array ' |
  sed -E 's/.*\.init_array +INIT_ARRAY +[0-9a-f]+ +[0-9a-f]+ +([0-9a-f]+) .*/\1/')
dt=$(readelf -dW "$BIN" | awk '/\(INIT_ARRAYSZ\)/ { print $3 }')
status=0
if [ -z "$dt" ] || [ "$dt" -ne "$total" ]; then
  echo "::error::DT_INIT_ARRAYSZ is ${dt:-missing} bytes but the binary's ${sections} .init_array section(s) hold ${total}: some constructors (mimalloc's) never run — a linker that splits .init_array (mold < 2)"
  status=1
fi
if ! MIMALLOC_SHOW_STATS=1 "$BIN" --version 2>&1 | grep -qE '^ *reserved *:'; then
  echo "::error::MIMALLOC_SHOW_STATS=1 printed no mimalloc statistics: the allocator never initialised"
  status=1
fi
dyn=$(readelf -dW "$BIN")
if ! grep -q 'FLAGS_1.*PIE' <<<"$dyn" || ! grep -qE 'BIND_NOW|FLAGS_1.*NOW' <<<"$dyn" || ! readelf -lW "$BIN" | grep -q GNU_RELRO; then
  echo "::error::not a PIE with full RELRO (FLAGS_1 PIE, BIND_NOW and a GNU_RELRO segment): a leg dropped -Crelro-level=partial -Clink-arg=-Wl,-z,now"
  status=1
fi
got_calls=""
if readelf -hW "$BIN" | grep -q 'X86-64'; then
  got_calls=$(objdump -d --no-show-raw-insn "$BIN" | grep -cE 'call +\*0x[0-9a-f]+\(%rip\)')
  if [ "$got_calls" -gt 250000 ]; then
    echo "::error::${got_calls} calls go through the GOT (~82 K expected): a leg dropped -Crelro-level=partial, so calls to the binary's own functions are indirect"
    status=1
  fi
fi
[ "$status" -eq 0 ] && echo "OK: allocator initialises (${sections} .init_array section(s), DT_INIT_ARRAYSZ=${dt}, mimalloc stats printed); PIE, full RELRO${got_calls:+, ${got_calls} GOT calls}"
exit "$status"
