#!/usr/bin/env bash
# practise-duck.sh NAME [--minutes 60] [--resume MODEL.pt]: teaches the Open Duck Mini to walk on the graphics card, with this
# clone's simulator and training module. Writes runs/NAME/policy.bin here. $ROBOTS_GPU (percent) limits its share.
set -euo pipefail
cd /home/timothy/Projects/robots/artifacts/night/duck-work
export ROBOTS_OBJECTS=$PWD/artifacts/objects ROBOTS_BODIES=$PWD/artifacts/robots PYTHONDONTWRITEBYTECODE=1
export PYTHONPATH=$PWD/artifacts/practice-path:$PWD/modules/training/src
# The packages for practice are those of the arm's clone, which are only read.
python=/home/timothy/Projects/robots/artifacts/night/arm-work/artifacts/practice/bin/python
name=$1; shift
mkdir -p runs
$python -W ignore -m robots_gym.practice runs/duck.json --robot open-duck-mini
exec $python -W ignore -m training.gpu.train modules/training/configs/duck-walk.toml --robot runs/duck.json --name "$name" "$@"
