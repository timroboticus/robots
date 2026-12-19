# 0007: Scripted releases and a prebuilt simulator

- Status: accepted
- Date: 2026-12-19

## Context

Releasing meant editing versions, pins and lock files by hand in up to five repos, and tags were
pushed before CI had finished. Anyone installing `training` compiled Bevy and MuJoCo from source,
which also took over 12 of the 13 minutes of its CI.

## Decision

- **One command releases** (`scripts/release.sh`, as `go-task release BUMP=minor`). It walks the modules
  in dependency order and tags one only after its CI is green on that exact commit. Finished modules
  are skipped, so a failed release is repeated with the same command. One bump applies to the whole
  round. A person reviews and pushes the root commit.
- **`robots-gym` publishes a wheel** for Linux x86_64 (`abi3`, Python 3.12 and newer), built by its CI
  and attached to the GitHub release. `training` installs it; other platforms compile the git tag.
- **CI files are copied, not shared.** `go-task dev:sync` copies them from the templates. A shared
  workflow would save about 20 lines per module, but one edit at the root could break every module.

## Consequences

- Training needs no Rust toolchain on Linux x86_64.
- The wheel is built on Ubuntu 24.04 and needs glibc 2.39 or newer, and `libwayland-client`. Older
  systems have to build from source until it is built in a manylinux container.
- Releases need the `gh` command, logged in.
