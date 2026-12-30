#!/usr/bin/env bash
# Builds and tests modules against the other modules in this checkout, not their released versions,
# in Cargo's `dev` profile. No committed file changes: Cargo works on a copy of each lock file.
#
#   scripts/local.sh test [module...]   # default: the modules that changed since their last tag
#   scripts/local.sh install            # robots-gym and perception into artifacts/venv; robots-gym as
#                                       # the released wheel if nothing under it changed
#   scripts/local.sh rooms ARGS...      # the objects module's rooms example, release build
#   scripts/local.sh exam ARGS...       # the exams module's program, release build; as ROBOTS_EXAM, training's
#                                       # lab examines with it
#   scripts/local.sh example NAME ARGS...   # runs examples/NAME
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
venv=${ROBOTS_VENV:-artifacts/venv}
[[ $venv = /* ]] || venv=$root/$venv
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$root/target}
if [ -n "${ROBOTS_CPU:-}" ] && command -v taskset >/dev/null; then
  threads=$(($(nproc) * ${ROBOTS_CPU%\%} / 100))
  taskset -cp "0-$((threads > 1 ? threads - 1 : 0))" $$ >/dev/null
fi
task=$(command -v go-task || command -v task)
source scripts/modules.sh

# Sets `args` to the Cargo options for the module whose lock file is $2.
use_siblings() {
  local lock=$CARGO_TARGET_DIR/local/$1/Cargo.lock module crate path
  mkdir -p "$(dirname "$lock")"
  cp "$2" "$lock"
  args=(--config "resolver.lockfile-path=\"$lock\"")
  for module in "${MODULES[@]}"; do
    grep -q "timroboticus/$module?" "$2" || continue
    crate=$module path=$root/modules/$module
    # Of this module the others use the safe crate.
    if [ "$module" = mujoco-sys ]; then crate=mujoco path+=/mujoco; fi
    [ -f "$path/Cargo.toml" ] || path+=/rust
    args+=(--config "patch.\"https://github.com/timroboticus/$module\".$crate.path=\"$path\"")
  done
}

# Prints the wheel that holds exactly the code of this checkout and runs on this computer, if any.
released_wheel() {
  local crate tag glibc
  [ "$(uname -sm)" = "Linux x86_64" ] || return 1
  glibc=$(getconf GNU_LIBC_VERSION 2>/dev/null) || return 1
  printf '2.35\n%s\n' "${glibc#* }" | sort -CV || return 1
  for crate in "${MODULES[@]}"; do
    [ "$crate" != exams ] || continue # it uses the simulator, and is no part of it
    [ -f "modules/$crate/Cargo.toml" ] || [ -f "modules/$crate/rust/Cargo.toml" ] || continue
    [ -z "$(git -C "modules/$crate" status --porcelain)" ] || return 1
    tag=$(git -C "modules/$crate" describe --tags --exact-match --match 'v*' 2>/dev/null) || return 1
    [ "$crate" = robots-gym ] ||
      grep -q "timroboticus/$crate\", tag = \"$tag\"" modules/{robots-gym/rust,engine}/Cargo.toml || return 1
  done
  echo "https://github.com/timroboticus/robots-gym/releases/download/$tag/robots_gym-${tag#v}-cp312-abi3-manylinux_2_35_x86_64.whl"
}

install() {
  local wheel
  uv venv --quiet --allow-existing --python 3.12 "$venv"
  if wheel=$(released_wheel); then
    echo "Nothing changed since the last release: installing the released simulator."
    if uv pip install --quiet --python "$venv" --reinstall-package robots-gym --reinstall-package perception \
      "robots-gym @ $wheel" ./modules/perception pytest && "$venv/bin/python" -c "import robots_gym"; then
      return
    fi
    echo "That didn't work."
  fi
  echo "Compiling the simulator from modules/, which takes minutes the first time and needs Rust."
  use_siblings robots-gym modules/robots-gym/rust/Cargo.lock
  MATURIN_PEP517_ARGS="--profile dev $(printf '%q ' "${args[@]}")" \
    uv pip install --quiet --python "$venv" --reinstall-package robots-gym --reinstall-package perception \
    ./modules/robots-gym ./modules/perception pytest
}

changed() {
  local dir tag
  for module in "${MODULES[@]}"; do
    dir=modules/$module
    tag=$(git -C "$dir" describe --tags --abbrev=0 --match 'v*' 2>/dev/null || true)
    if [ -z "$tag" ] || [ -n "$(git -C "$dir" status --porcelain)" ] || ! git -C "$dir" diff --quiet "$tag"; then
      echo "$module"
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
        use_siblings robots-gym modules/robots-gym/rust/Cargo.lock
        (cd modules/robots-gym/rust && cargo test "${args[@]}")
        "$venv/bin/python" -m pytest -q --disable-warnings modules/robots-gym
        ;;
      perception | training) "$task" --dir "modules/$module" check ;;
      *)
        if [ "$module" = exams ]; then "$task" --dir modules/exams networks; fi
        use_siblings "$module" "modules/$module/Cargo.lock"
        (cd "modules/$module" && cargo test --all-features "${args[@]}")
        ;;
    esac
  done
}

case ${1:-} in
  install) install ;;
  rooms)
    shift
    use_siblings objects modules/objects/Cargo.lock
    ROBOTS_OBJECTS=${ROBOTS_OBJECTS:-$root/artifacts/objects} \
      cargo run --quiet --release --manifest-path modules/objects/Cargo.toml --example rooms "${args[@]}" -- "$@"
    ;;
  exam)
    shift
    "$task" --silent --dir modules/exams networks
    use_siblings exams modules/exams/Cargo.lock
    ROBOTS_OBJECTS=${ROBOTS_OBJECTS:-$root/artifacts/objects} \
      cargo run --quiet --release --manifest-path modules/exams/Cargo.toml "${args[@]}" -- "$@"
    ;;
  example)
    name=$2
    shift 2
    use_siblings "$name" "examples/$name/Cargo.lock"
    cargo run --quiet --manifest-path "examples/$name/Cargo.toml" "${args[@]}" -- "$@"
    ;;
  test)
    shift
    if [ $# = 0 ]; then mapfile -t modules < <(changed); else modules=("$@"); fi
    if [ ${#modules[@]} = 0 ]; then echo "No module changed since its last tag."; fi
    run_tests "${modules[@]}"
    ;;
  *)
    sed -n '2,11s/^# \{0,1\}//p' "$0" >&2
    exit 1
    ;;
esac
