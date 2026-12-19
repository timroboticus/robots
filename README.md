# robots

Build a robot from real parts, wire it, and train it in simulated arenas. Physics, electronics and
the onboard computer are simulated; if a wire is wrong or the battery is flat, the robot shows it.

This repo holds the shared rules, docs, templates, examples and tooling. The code lives in git
submodules under `modules/`.

## Watch a trained rover

You need git, [uv](https://docs.astral.sh/uv/) and [go-task](https://taskfile.dev) (some systems call
it `task`). On Fedora: `sudo dnf install go-task uv`. This is for Linux x86_64, where the simulator is
installed prebuilt; elsewhere, also install what [Build your own robot](#build-your-own-robot) needs.

```sh
git clone https://github.com/timroboticus/training && cd training
mkdir -p runs
curl -L https://github.com/timroboticus/training/releases/download/v0.2.0/rover-goal.tar.gz | tar xz -C runs
go-task watch -- runs/rover-goal
go-task eval -- runs/rover-goal    # on 200 arenas it has never seen
```

Train your own with `go-task train -- configs/goal.toml --name goal`; see the
[training README](https://github.com/timroboticus/training).

## Build your own robot

[`examples/starter`](examples/starter) is a complete robot project with your own parts, wiring,
firmware and training settings: copy it and follow its README. It needs
[Rust](https://rustup.rs) and, on Linux,
[Bevy's system packages](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md).

```sh
go-task --dir examples/starter run                                    # its firmware drives
go-task --dir modules/framework rover -- --controller avoid --seed 7  # the reference rover
```

## Work on the platform

```sh
git clone --recurse-submodules https://github.com/timroboticus/robots && cd robots
go-task setup
go-task check
```

Read [Working with modules](docs/modules.md) before changing one.

## Devcontainer

Open the folder in VS Code and "Reopen in Container", or `go-task dev:up && go-task dev:shell`.
CPU variant works anywhere; the GPU variant needs the NVIDIA Container Toolkit.
See [.devcontainer/README.md](.devcontainer/README.md).

## Docs

- [Vision](docs/vision.md)
- [Architecture](docs/architecture.md)
- [Working with modules](docs/modules.md)
- [Decisions](docs/decisions/)

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
