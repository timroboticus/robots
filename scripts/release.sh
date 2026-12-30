#!/usr/bin/env bash
# Releases the root's shared tools (the devcontainer image, the CI workflows and the git hooks) if they changed,
# then every module that has commits since its last tag, and the modules that depend on it.
# A module is tagged only after its CI is green. After a failure, fix it and run this again:
# modules that are already released are skipped.
#
#   scripts/release.sh <major|minor|patch> [--dry-run]     # SKIP_MACOS=1: don't wait for the Mac jobs
set -euo pipefail
cd "$(dirname "$0")/.."
shopt -s nullglob

source scripts/modules.sh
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

# Waits for run $2 of repository $1; true if it succeeded. `gh run watch` sometimes gives up while a run goes on.
# With SKIP_MACOS=1 its Mac jobs don't count, for when GitHub has no machine for them.
passed() {
  local jobs
  if [ -n "${SKIP_MACOS:-}" ]; then
    sleep 60 # until every job is listed
    while jobs=$(gh run view "$2" -R "$OWNER/$1" --json jobs -q '.jobs[] | select(.name | test("macos") | not) | .status + " " + .conclusion'); do
      if [ -n "$jobs" ] && ! grep -qv '^completed ' <<<"$jobs"; then
        ! grep -qvE ' (success|skipped)$' <<<"$jobs"
        return
      fi
      sleep 20
    done
    return 1
  fi
  gh run watch "$2" -R "$OWNER/$1" --interval 15 >/dev/null 2>&1 || true
  until [ "$(gh run view "$2" -R "$OWNER/$1" --json status -q .status)" = completed ]; do sleep 30; done
  [ "$(gh run view "$2" -R "$OWNER/$1" --json conclusion -q .conclusion)" = success ]
}

find_ci_run() {
  local id
  for _ in $(seq 40); do
    id=$(gh run list -R "$OWNER/$1" --commit "$(git rev-parse HEAD)" ${2:+--workflow "$2"} --json databaseId -q '.[0].databaseId // ""')
    if [ -n "$id" ]; then
      echo "$id"
      return
    fi
    sleep 3
  done
  die "$1: no CI run for this commit"
}

# Points the shared workflows and the image in this repo's tracked files at tools version $1.
repin_tools() {
  git ls-files -z -- '*.yml' '*.json' | xargs -0 -r sed -i -E \
    -e "s#(timroboticus/robots/\.github/workflows/[a-z-]+\.yml@v)[0-9]+\.[0-9]+\.[0-9]+#\1$1#" \
    -e "s#(ghcr\.io/timroboticus/robots-dev:)[0-9]+\.[0-9]+\.[0-9]+#\1$1#"
}

TOOLS=(.devcontainer .github/workflows/module.yml .github/workflows/image.yml)

# Tags the root as tools version $tools if its shared files changed, and waits for the image that the tag builds.
# Only the tag is pushed: the root's commit is still for you to review and push.
release_tools() {
  local old
  old=$(latest)
  if [ -n "$old" ] && git diff --quiet "v$old" HEAD -- "${TOOLS[@]}"; then
    tools=$old
    echo "tools: v$old is up to date"
    return
  fi
  tools=$(bump=${TOOLS_BUMP:-$bump}; next_version "${old:-0.0.0}")
  echo "tools: ${old:+v$old }-> v$tools"
  [ "$dry" != --dry-run ] || return 0
  repin_tools "$tools"
  git add -u -- .devcontainer .github templates examples/*/.devcontainer
  git diff --cached --quiet || git commit -q -m "Tools v$tools"
  git tag "v$tools"
  git push -q origin "v$tools"
  id=$(find_ci_run robots image.yml)
  echo "tools: waiting for the image, run $id"
  passed robots "$id" || die "tools: image run $id failed"
}

# What a release carries besides its code. robots-gym: the wheel that its CI built, so nobody has to compile the
# simulator to install it. objects: the prepared objects, which take a quarter of an hour to make from their
# downloads, so CI gets them from here; they are only made again when their sources changed. training: the teachers
# that are better than those of earlier releases, and its report of what was measured.
publish() {
  local module=$1 tag=$2 dir notes=()
  case $module in robots-gym | objects | training) ;; *) return ;; esac
  if gh release view "$tag" -R "$OWNER/$module" >/dev/null 2>&1; then return; fi
  dir=$(mktemp -d)
  if [ "$module" = objects ]; then
    (cd ../.. && "$task" room:objects)
    tar -czf "$dir/objects.tar.gz" -C ../../artifacts/objects --exclude made-from.sha256 .
  elif [ "$module" = training ]; then
    uv run --no-sync python -m training.teachers pack "$tag" "$dir"
    if [ -f "reports/$tag/notes.md" ]; then
      notes=(--notes-file "reports/$tag/notes.md")
      cp "reports/$tag/report.json" "$dir"
    fi
  else
    gh run download "$(find_ci_run "$module" ci.yml)" -R "$OWNER/$module" -n dist -D "$dir"
  fi
  gh release create "$tag" -R "$OWNER/$module" --verify-tag --title "$tag" --generate-notes "${notes[@]}" "$dir"/*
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
  repin_tools "$tools"
  if [ -z "$(git status --porcelain)" ] && [ "$(git rev-parse HEAD)" = "$(git rev-parse -q --verify "v$old^{commit}")" ]; then
    version[$module]=$old
    echo "$module: v$old is up to date"
  else
    new=$(manifest_version)
    if [ "$new" = "$old" ]; then new=$(next_version "$old"); fi
    version[$module]=$new
    echo "$module: v$old -> v$new"
    set_version "$new"
    # Only the computer that trained has runs to choose from, and to report on.
    if [ "$module" = training ] && [ -d runs ]; then
      "$task" teachers:pick -- --release "v$new"
      "$task" report:release -- "v$new"
      git add reports
    fi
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
    id=$(find_ci_run "$module" ci.yml)
    echo "$module: waiting for CI run $id"
    passed "$module" "$id" || die "$module: CI run $id failed"
    git tag "v$new"
    git push -q origin "v$new"
    echo "$module: released v$new"
  fi
  publish "$module" "v$new"
}

declare -A version=() submitted=()
tools=

if [ "$dry" = --dry-run ]; then
  release_tools
  for module in "${MODULES[@]}"; do
    cd "modules/$module"
    old=$(latest)
    commits=$(git rev-list --count HEAD ${old:+"^v$old"})
    dirty=$(git status --porcelain | wc -l)
    follows=
    for dep in "${!version[@]}"; do
      if git grep -q "timroboticus/$dep[\"/.@]" -- '*.toml' '*.md'; then follows+=" $dep"; fi
    done
    git grep -q "robots-dev:$tools-" -- '*.yml' '*.json' || follows+=" tools"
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

[ -z "$(git status --porcelain -- . ':!modules' ':!examples')" ] || die "commit the root's own changes first"
release_tools
curl -fsS "https://ghcr.io/token?scope=repository:$OWNER/robots-dev:pull" >/dev/null ||
  die "tools: the image is not public; make it so as .devcontainer/README.md says, then run this again"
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
for example in examples/*/; do (cd "$example" && update_locks && "$task" check); done
git add modules examples
git diff --cached --quiet || git commit -q -m "Move to the released modules"
echo "Done. Review the root commit, then push it."
