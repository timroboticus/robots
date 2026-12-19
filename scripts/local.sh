#!/usr/bin/env bash
# Builds and tests modules against the other modules in this checkout, not their released versions,
# in Cargo's `dev` profile. No committed file changes: Cargo works on a copy of each lock file.
#
#   scripts/local.sh test [module...]   # default: the modules that changed since their last tag
#   scripts/local.sh install            # robots-gym and perception into artifacts/venv
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
venv=$root/artifacts/venv
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target}
task=$(command -v go-task || command -v task)

# Sets `args` to the Cargo options for the module whose lock file is $2.
use_siblings() {
  local lock=$CARGO_TARGET_DIR/local/$1/Cargo.lock crate
  mkdir -p "$(dirname "$lock")"
  cp "$2" "$lock"
  args=(--config "resolver.lockfile-path=\"$lock\"")
  for crate in engine parts objects framework; do
    grep -q "timroboticus/$crate?" "$2" || continue
    args+=(--config "patch.\"https://github.com/timroboticus/$crate\".$crate.path=\"$root/modules/$crate\"")
  done
}

install() {
  use_siblings robots-gym modules/robots-gym/rust/Cargo.lock
  uv venv --quiet --allow-existing --python 3.12 "$venv"
  MATURIN_PEP517_ARGS="--profile dev $(printf '%q ' "${args[@]}")" \
    uv pip install --quiet --python "$venv" --reinstall-package robots-gym --reinstall-package perception \
    ./modules/robots-gym ./modules/perception pytest
}

changed() {
  local dir tag
  for dir in modules/*/; do
    tag=$(git -C "$dir" describe --tags --abbrev=0 --match 'v*' 2>/dev/null || true)
    if [ -z "$tag" ] || [ -n "$(git -C "$dir" status --porcelain)" ] || ! git -C "$dir" diff --quiet "$tag"; then
      basename "$dir"
    fi
  done
}

run_tests() {
  local module
  for module in "$@"; do
    echo "==> $module"
    case $module in
      robots-gym)
        install
        "$venv/bin/python" -m pytest -q --disable-warnings modules/robots-gym
        ;;
      perception | training) "$task" --dir "modules/$module" check ;;
      *)
        use_siblings "$module" "modules/$module/Cargo.lock"
        (cd "modules/$module" && cargo test --all-features "${args[@]}")
        ;;
    esac
  done
}

case ${1:-} in
  install) install ;;
  test)
    shift
    if [ $# = 0 ]; then mapfile -t modules < <(changed); else modules=("$@"); fi
    if [ ${#modules[@]} = 0 ]; then echo "No module changed since its last tag."; fi
    run_tests "${modules[@]}"
    ;;
  *)
    sed -n '2,6s/^# \{0,1\}//p' "$0" >&2
    exit 1
    ;;
esac
