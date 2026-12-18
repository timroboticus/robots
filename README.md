# robots

Root of the robot simulation platform: shared rules, docs, templates and tooling.
The actual code lives in git submodules under `modules/`.

## Quickstart

```sh
git clone --recurse-submodules <this repo>
cd robots
task setup
task check
```

Requirements: [Task](https://taskfile.dev) (go-task), [uv](https://docs.astral.sh/uv/), git, rustup.
On Fedora: `sudo dnf install go-task uv`. The binary is `go-task` there, because `task` is Taskwarrior;
add `alias task=go-task` to your shell if you want the short name.

## Devcontainer

Open the folder in VS Code and "Reopen in Container", or `task dev:up && task dev:shell`.
CPU variant works anywhere; the GPU variant needs the NVIDIA Container Toolkit.
See [.devcontainer/README.md](.devcontainer/README.md).

## Docs

- [Vision](docs/vision.md)
- [Architecture](docs/architecture.md)
- [Working with modules](docs/modules.md)
- [Decisions](docs/decisions/)
