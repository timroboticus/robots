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
On Fedora: `sudo dnf install go-task uv`.

## Build your own robot

[`examples/starter`](examples/starter) is a complete robot project with your own parts, wiring
and firmware: copy it and follow its README.

```sh
go-task --dir examples/starter run                                    # its firmware drives
go-task --dir modules/framework rover -- --controller avoid --seed 7  # the reference rover
```

## Devcontainer

Open the folder in VS Code and "Reopen in Container", or `task dev:up && task dev:shell`.
CPU variant works anywhere; the GPU variant needs the NVIDIA Container Toolkit.
See [.devcontainer/README.md](.devcontainer/README.md).

## Docs

- [Vision](docs/vision.md)
- [Architecture](docs/architecture.md)
- [Working with modules](docs/modules.md)
- [Decisions](docs/decisions/)
