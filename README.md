# robots

Build a robot from real parts, wire it, and train it in simulated arenas. Physics, electronics and
the onboard computer are simulated; if a wire is wrong or the battery is flat, the robot shows it.

This repo holds the shared rules, docs, templates, examples and tooling. The code lives in git
submodules under `modules/`.

## The robots

| | What it can do by itself | Try it |
| --- | --- | --- |
| Rover, two wheels | Drives to a goal; finds an object by name with its camera | `go-task room:watch -- vase` |
| [Berkeley Humanoid Lite](https://lite.berkeley-humanoid.org) | Walks at 0.9 m/s, climbs steps of 12 cm, gets up, runs an agility course, goes to what you name | `go-task room:goto -- chair 5` |
| [SO-101](https://github.com/TheRobotStudio/SO-ARM100) arm on a table | Finds a block with its camera, and learned to bring it to a goal in 2 s | `go-task arm:watch -- 5 --learned` |
| [LeKiwi](https://github.com/SIGRobotics-UIUC/LeKiwi), the arm on three omni wheels | Drives in any direction; finds a ball with its cameras and brings it back, in 19 of 30 rooms | `go-task lekiwi:fetch -- "sports ball" 5` |
| [Open Duck Mini](https://github.com/apirrone/Open_Duck_Mini), two legs, 2 kg | Walks and turns as you steer it | `go-task duck:walk -- 5` |

All are made of parts that one can buy or print, down to bearings, cables and power. `go-task room:setup` once, and then
`go-task demo` shows them one after the other.

## Get started

Everything builds and runs in a devcontainer, so a computer needs only git, Docker (or Podman) and the
devcontainer CLI or VS Code. The script in step 1 installs those that are missing.

```sh
git clone --recurse-submodules https://github.com/timroboticus/robots && cd robots
scripts/install-host.sh       # 1. Docker, the devcontainer CLI; asks before sudo, --dry-run shows what it would do
scripts/dev.sh up             # 2. build and start the container: cpu, or `gpu` for an NVIDIA card
scripts/dev.sh shell          # 3. a shell inside, where every go-task command below works
scripts/dev.sh check          #    or run every module's checks in it
```

In VS Code, "Reopen in Container" does steps 2 and 3. Windows such as `room:play` need the gpu variant, which
mounts the display; see [.devcontainer/README.md](.devcontainer/README.md). To build on the computer itself instead,
`scripts/install-host.sh --native` installs Rust, uv, go-task, sccache and mold.

## Watch a trained rover

You need git, [uv](https://docs.astral.sh/uv/) and [go-task](https://taskfile.dev) (some systems call
it `task`). On Fedora: `sudo dnf install go-task uv`. This is for Linux x86_64, where the simulator is
installed prebuilt; elsewhere, also install what [Build your own robot](#build-your-own-robot) needs.

The policy was published with training v0.2.0, the only release that has one as a download; today's training still
runs it (19 of 20 unseen arenas, 2026-12-22).

```sh
git clone https://github.com/timroboticus/training && cd training
mkdir -p runs
curl -L https://github.com/timroboticus/training/releases/download/v0.2.0/rover-goal.tar.gz | tar xz -C runs
go-task watch -- runs/rover-goal
go-task eval -- runs/rover-goal    # on 200 arenas it has never seen
```

Train your own with `go-task train -- configs/goal.toml --name goal`; see the
[training README](https://github.com/timroboticus/training).

## Use only a part of the computer

Any `go-task` command here and in [training](https://github.com/timroboticus/training) takes `CPU=70` and `GPU=80`:
at most 70% of the processor's threads, and 80% of the graphics card's time and memory. To always keep to it, set
`ROBOTS_CPU=70` and `ROBOTS_GPU=80` in your shell; these win over the options. Simulating, training and compiling with
`scripts/local.sh` follow the first; practice on the graphics card (`gpu:train`) follows the second, drawing doesn't.

## Drive through a furnished room

A room with real furniture, and [YOLO](https://docs.ultralytics.com) marking what it recognises in the
rover's camera. Needs a graphics card with Vulkan, and on Linux x86_64 with glibc 2.43 or newer (Ubuntu
26.04, Fedora 44) nothing else but `libwayland-client`. Elsewhere, or after changing the Rust code, it compiles the simulator,
which needs what [Build your own robot](#build-your-own-robot) needs.

```sh
git clone --recurse-submodules https://github.com/timroboticus/robots && cd robots
go-task room:setup                      # once, and after changing the code
go-task room:play                       # you drive: find the chair
go-task room:play -- "potted plant" 5   # another object, in room 5
go-task room:watch -- vase              # the rover looks for it by itself
```

Arrow keys or WASD drive, `H` lights the headlight, `R` restarts the room, `N` goes to the next one, `V`
hides the pictures.

To just play, use the sandbox: there is no goal, and the room only changes when you press `R` or `N`.

```sh
go-task room:sandbox                    # the rover
go-task room:sandbox -- humanoid 5      # a humanoid that walks, in room 5
go-task room:sandbox -- humanoid 5 --stairs 10  # with steps of 10 cm up to a platform
go-task room:storm -- rover 5           # a dust storm: 12 m/s of wind, and one sees 8 m far
go-task room:sandbox -- humanoid 5 --wind 8 --dust 5  # or weather of your own
go-task room:roam -- 5                  # the same one, finding its own way
go-task room:course -- 5                # an agility course; add --furnished for one in a room
go-task room:goto -- chair 5            # the humanoid walks to the chair that its camera finds
```

The humanoid is [Berkeley Humanoid Lite](https://lite.berkeley-humanoid.org), walking with its designers'
policy. `W`/`S` walk, `A`/`D` turn and `Q`/`E` step sideways. `I`/`J`/`K`/`L` turn its head. Networks of ours let
it climb low steps, get up after a fall and find its way with a depth camera. Press `P` to shove it over.

The setup downloads the objects, the humanoid and the model from their makers and prepares them in `artifacts/`, which
git ignores, so nothing of theirs is in this repository. If you pass that folder on, their terms apply:
keep the `CREDITS.txt` files with it, and YOLO is AGPL-3.0.

## Move a robot arm

An [SO-101](https://github.com/TheRobotStudio/SO-ARM100), a small arm with a gripper that you can print and build, on a table with a
wooden block and a depth camera on a post, by which it finds the block. It needs only the simulator (`scripts/local.sh install`).

```sh
go-task arm:play            # you move it
go-task arm:watch -- 5      # a script moves the block to the green dot, on table 5
go-task arm:watch -- 5 --learned   # a network that learned it, four times as fast
go-task arm:eval            # the script on 50 tables; add --learned for the network
go-task arm:watch -- --thing baseball   # a real object, after go-task room:setup
```

`W`/`S`, `A`/`D` and `I`/`K` move the hand, the arrow keys tilt and roll it, `E` closes and `Q` opens the gripper. With `Tab`, the keys turn
single joints instead.

LeKiwi is the same arm on a base that drives in any direction. It needs the objects of `go-task room:setup`:

```sh
go-task room:lekiwi -- 5    # you drive it through room 5; Tab: the keys move its arm
go-task lekiwi:watch -- 5   # a script fetches a block from the floor, knowing where everything is
go-task lekiwi:eval         # the same script in 20 rooms
go-task lekiwi:fetch -- "sports ball" 5   # it finds a ball with its own cameras and brings it back
go-task lekiwi:exam -- apple              # the same in 30 rooms, without a window
```

## Build your own robot

[`examples/starter`](examples/starter) is a complete robot project with your own parts, wiring,
firmware and training settings: copy it and follow its README. It needs
[Rust](https://rustup.rs) and, on Linux,
[Bevy's system packages](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md).

[`examples/humanoid`](examples/humanoid) drives the humanoid from Rust and switches its networks while it runs.

```sh
go-task --dir examples/starter run                                    # its firmware drives
go-task --dir modules/framework rover -- --controller avoid --seed 7  # the reference rover
go-task room:humanoid -- --level 0.5                                  # the humanoid on a ninja course
```

## Work on the platform

```sh
git clone --recurse-submodules https://github.com/timroboticus/robots && cd robots
go-task setup
go-task check
```

Read [Working with modules](docs/modules.md) before changing one.

## Devcontainer

See [Get started](#get-started). The cpu variant works with any Docker or Podman; the gpu variant needs native
Docker or Podman on Linux with the NVIDIA Container Toolkit. `go-task dev:check` runs every check in it.
See [.devcontainer/README.md](.devcontainer/README.md).

## Docs

- [Vision](docs/vision.md)
- [Architecture](docs/architecture.md)
- [Working with modules](docs/modules.md)
- [Decisions](docs/decisions/)

## License

[MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
