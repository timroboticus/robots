# 0048: One published image, one CI, tools only in the image

- Status: proposed
- Date: 2026-12-22

## Context

Every module had a byte-identical copy of `.devcontainer/`, its CI workflow, its pre-commit configuration and
`rust-toolchain.toml` or `.python-version`. A change took seven commits and the copies drifted: the Python CI
files had diverged, and `go-task dev:sync` copied only the Rust files. ADR 0007 kept CI copied so that one root
edit could not break every module. CI also skipped what matters most: the humanoid and room tests in robots-gym,
robots-gym's Rust tests and the Warp practices in training.

## Decision

- **One image.** `.devcontainer/Dockerfile` is published as `ghcr.io/timroboticus/robots-dev:X.Y.Z-cpu` and
  `X.Y.Z-gpu` by `.github/workflows/image.yml` when the root is tagged `vX.Y.Z`. `gpu` is `cpu` plus the NVIDIA
  variables. The image pins every tool: Rust 1.100.1 with rustfmt and clippy, Python 3.12 (`UV_PYTHON`), uv,
  go-task, pre-commit, sccache. What a devcontainer.json repeated (user, volumes, setup, extensions) is in the
  image's `devcontainer.metadata` label.
- **Modules name it.** Each module and the starter keep `.devcontainer/{cpu,gpu}/devcontainer.json` with the image
  at a tag, the gpu one also with `--gpus` and the display sockets. No Dockerfile, `uv` wrapper or README there.
- **No tool files in modules.** `rust-toolchain.toml`, `.python-version` and `.pre-commit-config.yaml` are gone.
  The hooks are `.devcontainer/pre-commit.yaml`, in the image at `$ROBOTS_HOOKS`. A module's `go-task check` is
  those hooks on every file (format, lint, types) and then its tests; `go-task setup` installs them as git hooks.
- **One CI.** `.github/workflows/rust-module.yml` and `python-module.yml` (`workflow_call`) run `go-task check` in
  the cpu image. A module's `ci.yml` calls one at the root's tag. The Python one can build a Rust crate, fetch the
  robots' bodies and the objects into a cache (the objects at the version robots-gym pins), run more tasks and
  keep the wheel.
- **Versions.** The root's tags `vX.Y.Z` version the image, the workflows and the hooks together. `go-task
  release` first tags the root if any of them changed since its last tag (pushing only the tag), waits for the
  image, then pins `@vX.Y.Z` and `robots-dev:X.Y.Z` in every module, template and the starter, as it pins
  module versions. A module whose pins moved is released.
- **CI tests what matters.** robots-gym's CI runs with the humanoid, the duck and the objects, adds its Rust
  `cargo test`, and runs `go-task audit` (the world audit of ADR 0047) on a few seeds. training's check installs
  the `warp` extra, so its practices run on the processor, as their tests already ask.
- **One module list.** `scripts/modules.sh`, in dependency order, for `release.sh`, `local.sh` and
  `team-clone.sh`. `.gitmodules` still names them, since git reads only that.

## Consequences

- One root edit changes every module's CI at its next release, not before: modules move when release pins the
  new tag, and each module's CI must be green on it before it is tagged. That answers ADR 0007's worry.
- The package must be public for the modules' CI and outside users to pull it without a login.
- Host builds keep working with the host's own tools, but nothing keeps them at the image's versions.
- An image change costs a root tag and a release round.
