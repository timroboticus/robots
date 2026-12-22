#!/usr/bin/env bash
# Shows what the robots can do, one window after the other: scripts/demo.sh [SECONDS]. Close a window to go on.
set -uo pipefail
cd "$(dirname "$0")/.."
export ROBOTS_OBJECTS=$PWD/artifacts/objects ROBOTS_BODIES=$PWD/artifacts/robots
seconds=${1:-20}
room=(modules/perception/examples/room.py artifacts/models/yolo26n.onnx)
gym=modules/robots-gym/examples

show() {
  echo
  echo "== $1"
  shift
  timeout "$seconds" "${ROBOTS_VENV:-artifacts/venv}/bin/python" -W ignore "$@" || true
}

show "The arm learned to bring the block to the green dot" $gym/arm.py watch 5 --learned
show "The humanoid runs a slalom to a post that its camera has to find" "${room[@]}" course 5
show "... and walks to the plant that it recognises" "${room[@]}" goto "potted plant" 204
show "LeKiwi fetches a block from the floor" $gym/lekiwi.py watch 5
show "Open Duck Mini walks on its own two legs; hold W, A, S or D to steer it, P shoves it" $gym/duck.py 5 --by-itself
show "The rover looks for a vase by itself" "${room[@]}" watch vase
show "A dust storm: hold W and see how far the humanoid gets" "${room[@]}" sandbox humanoid 5 --wind 8 --dust 5
