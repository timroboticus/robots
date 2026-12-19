#!/usr/bin/env bash
# Releases every module that has commits since its last tag, and the modules that depend on it.
# A module is tagged only after its CI is green. After a failure, fix it and run this again:
# modules that are already released are skipped.
#
#   scripts/release.sh <major|minor|patch> [--dry-run]
set -euo pipefail
cd "$(dirname "$0")/.."
shopt -s nullglob

# Modules on one line don't use each other, so their CI runs at the same time.
STAGES=(
  "engine perception"
  "parts objects"
  "framework"
  "robots-gym"
  "training"
)
OWNER=timroboticus
bump=${1:-}
dry=${2:-}
task=$(command -v go-task || command -v task)

die() {
  echo "error: $*" >&2
  exit 1
}
[[ $bump =~ ^(major|minor|patch)$ ]] || die "say major, minor or patch"

latest() { git tag --list 'v*' --sort=-v:refname | head -1 | tr -d v; }

manifest_version() {
  local file=Cargo.toml
  [ -f "$file" ] || file=pyproject.toml
  sed -n -E '0,/^version = /s/^version = "(.*)"/\1/p' "$file"
}

next_version() {
  local major minor patch
  IFS=. read -r major minor patch <<<"$1"
  case $bump in
    major) echo "$((major + 1)).0.0" ;;
    minor) echo "$major.$((minor + 1)).0" ;;
    patch) echo "$major.$minor.$((patch + 1))" ;;
  esac
}

# Points every pin of module $1 in this repo's tracked files at version $2.
repin() {
  git ls-files -z -- '*.toml' '*.md' | xargs -0 -r sed -i -E \
    -e "s#(timroboticus/$1\", tag = \"v)[0-9.]+#\1$2#" \
    -e "s#(timroboticus/$1(\.git)?@v)[0-9]+\.[0-9]+\.[0-9]+#\1$2#" \
    -e "s#(timroboticus/$1/releases/download/v)[0-9.]+/([a-z_]+)-[0-9.]+-#\1$2/\2-$2-#"
}

set_version() {
  local file
  for file in Cargo.toml rust/Cargo.toml pyproject.toml; do
    if [ -f "$file" ]; then sed -i -E "0,/^version = .*/s//version = \"$1\"/" "$file"; fi
  done
  for file in src/*/__init__.py; do
    sed -i -E "s/^__version__ = .*/__version__ = \"$1\"/" "$file"
  done
}

update_locks() {
  local lock
  for lock in Cargo.lock rust/Cargo.lock; do
    if [ -f "$lock" ]; then (cd "$(dirname "$lock")" && cargo metadata --format-version 1 >/dev/null); fi
  done
  if [ -f uv.lock ]; then uv lock; fi
}

find_ci_run() {
  local id
  for _ in $(seq 40); do
    id=$(gh run list -R "$OWNER/$1" --commit "$(git rev-parse HEAD)" --json databaseId -q '.[0].databaseId // ""')
    if [ -n "$id" ]; then
      echo "$id"
      return
    fi
    sleep 3
  done
  die "$1: no CI run for this commit"
}

# robots-gym's CI builds a wheel, so nobody has to compile the simulator to install it.
publish_wheel() {
  local module=$1 tag=$2 dir
  if gh release view "$tag" -R "$OWNER/$module" >/dev/null 2>&1; then return; fi
  dir=$(mktemp -d)
  gh run download "$(find_ci_run "$module")" -R "$OWNER/$module" -n wheel -D "$dir"
  gh release create "$tag" -R "$OWNER/$module" --verify-tag --title "$tag" --generate-notes "$dir"/*.whl
  rm -r "$dir"
}

# Checks module $1 here and pushes it, which starts its CI.
submit() {
  local module=$1 old new
  [ -z "$(git status --porcelain)" ] || die "$module has uncommitted changes"
  [ "$(git branch --show-current)" = main ] || die "$module is not on main"
  git fetch -q origin main --tags
  git merge-base --is-ancestor origin/main HEAD || die "$module is behind origin/main"

  old=$(latest)
  for dep in "${!version[@]}"; do repin "$dep" "${version[$dep]}"; done
  if [ -z "$(git status --porcelain)" ] && [ "$(git rev-parse HEAD)" = "$(git rev-parse -q --verify "v$old^{commit}")" ]; then
    version[$module]=$old
    echo "$module: v$old is up to date"
  else
    new=$(manifest_version)
    if [ "$new" = "$old" ]; then new=$(next_version "$old"); fi
    version[$module]=$new
    echo "$module: v$old -> v$new"
    set_version "$new"
    repin "$module" "$new"
    update_locks
    "$task" check
    git add -u
    git diff --cached --quiet || git commit -q -m "Release v$new"
    git push -q origin main
    submitted[$module]=1
  fi
}

# Tags module $1 once its CI is green.
finish() {
  local module=$1 new=${version[$1]} id
  if [ -n "${submitted[$module]:-}" ]; then
    id=$(find_ci_run "$module")
    echo "$module: waiting for CI run $id"
    gh run watch "$id" -R "$OWNER/$module" --interval 15 --exit-status >/dev/null || die "$module: CI run $id failed"
    git tag "v$new"
    git push -q origin "v$new"
    echo "$module: released v$new"
  fi
  if [ "$module" = robots-gym ]; then publish_wheel "$module" "v$new"; fi
}

declare -A version=() submitted=()

if [ "$dry" = --dry-run ]; then
  for module in ${STAGES[*]}; do
    cd "modules/$module"
    old=$(latest)
    commits=$(git rev-list --count HEAD ${old:+"^v$old"})
    dirty=$(git status --porcelain | wc -l)
    follows=
    for dep in "${!version[@]}"; do
      if git grep -q "timroboticus/$dep[\"/.@]" -- '*.toml' '*.md'; then follows+=" $dep"; fi
    done
    if [ "$commits" = 0 ] && [ -z "$follows" ]; then
      echo "$module: v$old is up to date ($dirty uncommitted files)"
    else
      new=$(manifest_version)
      if [ "$new" = "$old" ]; then new=$(next_version "$old"); fi
      version[$module]=$new
      echo "$module: v$old -> v$new ($commits commits${follows:+, follows$follows}; $dirty uncommitted files)"
    fi
    cd ../..
  done
  exit
fi

[ -z "$(git status --porcelain -- . ':!modules' ':!examples/starter')" ] || die "commit the root's own changes first"
for stage in "${STAGES[@]}"; do
  for step in submit finish; do
    for module in $stage; do
      cd "modules/$module"
      "$step" "$module"
      cd ../..
    done
  done
done

for dep in "${!version[@]}"; do repin "$dep" "${version[$dep]}"; done
(cd examples/starter && update_locks && "$task" check)
git add modules examples/starter
git diff --cached --quiet || git commit -q -m "Move to the released modules"
echo "Done. Review the root commit, then push it."
