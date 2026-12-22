#!/usr/bin/env bash
# The devcontainer, with nothing on the host but Docker or Podman and the devcontainer CLI.
#
#   scripts/dev.sh up [cpu|gpu]             # build and start it; cpu by default
#   scripts/dev.sh shell [cpu|gpu]          # a shell inside
#   scripts/dev.sh check [cpu|gpu]          # go-task check inside: the root, every module and the example
#   scripts/dev.sh run [cpu|gpu] -- CMD...  # any command inside
set -euo pipefail
cd "$(dirname "$0")/.."
command=${1:-}
shift $(($# > 0))
variant=${VARIANT:-cpu}
case ${1:-} in cpu | gpu) variant=$1 && shift ;; esac
[ "${1:-}" = -- ] && shift
docker=$(command -v docker || command -v podman || true)
if [ -z "$docker" ] || ! command -v devcontainer >/dev/null; then
  echo "Needs Docker or Podman and the devcontainer CLI: run scripts/install-host.sh" >&2
  exit 1
fi
dc() {
  devcontainer "$1" --docker-path "$docker" --workspace-folder . \
    --config ".devcontainer/$variant/devcontainer.json" "${@:2}"
}
case $command in
  up) dc up ;;
  shell) dc up >/dev/null && dc exec bash ;;
  check) dc up >/dev/null && dc exec go-task check ;;
  run) dc up >/dev/null && dc exec "$@" ;;
  *)
    sed -n '2,7s/^# \{0,1\}//p' "$0" >&2
    exit 1
    ;;
esac
