#!/usr/bin/env bash
# Runs a heavy command (cargo build/test, local.sh, GPU tests) in one of four slots shared by every session on this
# computer, at low priority, through sccache and mold where they are installed.
#   scripts/heavy.sh <command...>
set -uo pipefail
locks="$(cd "$(dirname "$0")/.." && pwd)/artifacts/slots"
mkdir -p "$locks"
export CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-4}
if [ -z "${RUSTC_WRAPPER:-}" ] && command -v sccache >/dev/null; then
  export RUSTC_WRAPPER=sccache SCCACHE_CACHE_SIZE=${SCCACHE_CACHE_SIZE:-60G}
fi
run=(nice -n 10)
if command -v mold >/dev/null; then run+=(mold -run); fi
while true; do
  for slot in 1 2 3 4; do
    exec 9>"$locks/$slot.lock"
    if flock -n 9; then
      echo "[heavy slot $slot] $*" >&2
      "${run[@]}" "$@"
      exit $?
    fi
  done
  sleep 5
done
