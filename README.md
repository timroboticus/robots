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

## Train a robot

[`modules/training`](modules/training) teaches a rover with a Raspberry Pi 5 to drive to a goal:

```sh
go-task --dir modules/training train -- configs/goal.toml --name goal
go-task --dir modules/training eval -- runs/goal    # on arenas it has never seen
go-task --dir modules/training watch -- runs/goal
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
