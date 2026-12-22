#!/usr/bin/env bash
# Makes a root clone for one team at artifacts/team/NAME, every module on branch team-NAME from main. The clone
# shares the big downloads with this checkout. Teams commit there; the lead merges from it.
#   scripts/team-clone.sh NAME
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
team=$1
dest="$root/artifacts/team/$team"
git clone --quiet --branch main "$root" "$dest"
cd "$dest"
git checkout --quiet -b "team-$team"
for m in engine parts objects framework robots-gym perception training; do
  git config "submodule.modules/$m.url" "$root/modules/$m"
done
git -c protocol.file.allow=always submodule --quiet update --init
for m in engine parts objects framework robots-gym perception training; do
  git -C "modules/$m" checkout --quiet -B "team-$team" origin/main
done
mkdir -p artifacts
for a in objects robots models downloads; do ln -s "$root/artifacts/$a" "artifacts/$a"; done
echo "ready: $dest"
