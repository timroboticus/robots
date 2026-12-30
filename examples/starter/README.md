# Starter: bring your own parts

A complete robot project, the way you would write one outside this repo: a robot built from real
parts (ours and one of your own), wired together, run by your own firmware in a simulated arena,
and ready to train.
Copy this folder to start yours; it only depends on the platform's published modules.

```sh
rsync -a --exclude target examples/starter/ ~/my-robot/ && cd ~/my-robot
cargo run --release                              # your firmware drives (default)
cargo run --release -- --controller keyboard     # you drive, WASD / arrows
cargo run --release -- --robot my_robot_pi.ron   # another design, from robots/ or a path
cargo run --release -- --headless 10             # no window: prints where it is, each second for 10 s
cargo test                                       # validates the robot, runs it headless
```

You need a [Rust toolchain](https://rustup.rs), and on Linux
[Bevy's system packages](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md).
The first build downloads and compiles everything else: about 5 to 10 minutes, and again for `cargo test`,
which builds differently. Later builds take seconds.

## What's in here

| Path | What it is |
| --- | --- |
| `my_parts/parts/*.ron` | Your parts, one file each. The example is a Benewake TF-Luna lidar. |
| `my_parts/materials.ron` | Optional: your materials, if the catalog's aren't enough. |
| `robots/my_robot.ron` | The robot: base, parts, wires, where each part is mounted. |
| `robots/my_robot_pi.ron` | The same robot with a Raspberry Pi 5, for training. |
| `train.toml` | The training settings for it. |
| `src/lib.rs` | Loads both catalogs and a design; `Explorer`, an example firmware. |
| `src/main.rs` | The app: arena, robot, viewer. |
| `tests/robot.rs` | Checks that the robots validate and that the firmware works. |
| `examples/check.rs` | `go-task check-robot`: the whole robot checked at once. |

## 1. Describe a part

Make one RON file per part in `my_parts/parts/`, named after its `id`. Take every number from the
datasheet, and link it: see [`benewake-tf-luna.ron`](my_parts/parts/benewake-tf-luna.ron).

- `mass_kg`, `size_m` (X width, Y height, Z depth; sensors look along −Z) and `material`. Mass,
  size and material are what the physics uses.
- `pins`: `PowerIn`, `PowerOut(...)`, `Signal(...)`, `I2c(address, level)`, `Motor`. Logic levels
  say what voltage a pin drives and what it can take, so a 5 V signal into a 3.3 V pin is caught.
- `power`: allowed voltage range and current per power pin.
- `model`: how the engine simulates it. One of `Passive`, `Battery`, `Microcontroller`,
  `RangeSensor`, `Imu`, `Encoder`, `DcMotor`, `MotorDriver`, `LevelShifter`, `BallCaster` and
  `Computer`.
  Their fields are documented in the [engine README](https://github.com/timroboticus/engine#parts-catalog-catalog);
  the [parts catalog](https://github.com/timroboticus/parts/tree/main/catalog/parts) has a real
  example of each.

A part that needs a behaviour none of these models has (a servo, a camera, ...) needs a new model
in the engine first. Open an issue there.

Our parts come from `parts::catalog()`; yours are added with `PartCatalog::load_dir`. Ids must be
unique across both.

## 2. Wire the robot

In `robots/my_robot.ron`, list the parts (`name` + catalog `part` id) and the wires between pins
(`"buck.OUT" → "lidar.VCC"`). `build_robot` checks it like an engineer on a bench: unpowered
parts, voltages out of range, 5 V into 3.3 V pins, I2C address clashes, devices the
microcontroller can't reach, overloaded regulators. Errors stop the build; warnings are printed.

To check a design without Rust, use the Python simulator, which loads your parts the same way and needs a
robot with an onboard computer, like `my_robot_pi.ron`. With [uv](https://docs.astral.sh/uv/), on Linux
x86_64 with glibc 2.39 or newer, it takes about a second after the first download:

```sh
uv run --no-project --python 3.12 \
  --with https://github.com/timroboticus/robots-gym/releases/download/v0.17.0/robots_gym-0.17.0-cp312-abi3-manylinux_2_35_x86_64.whl \
  python -c 'from robots_gym import WorldConfig; WorldConfig("robots/my_robot_pi.ron", ("my_parts",)).build()'
```

To see the whole robot at once, `go-task check-robot -- my_robot_pi.ron` (or `cargo run --release --example check --
my_robot_pi.ron`) prints its errors and warnings, what each body weighs, what each supply has to deliver
(typical, peak and its limit), parts that are inside each other, and for a robot with joints what holds each joint
and its roles. `--json` prints the same as JSON. It exits with 1 when the robot fails. It needs framework v0.12.0 or
later (`framework::check`).

## 3. Mount the parts

`mounts` places every part. `Chassis(part, position_m, yaw_deg, pitch_deg)` puts it on the plate
(relative to the plate's center; −Z is forward), `LeftWheel`/`RightWheel(motor)` puts a motor and
its wheel at the axle, `Shaft(encoder, motor)` an encoder on a motor, and `Caster(part,
position_m, spacer_m)` a ball caster under the plate. The ride height follows from the motor and
wheel sizes; the build warns if your caster doesn't match it. Nothing holds the robot up but its
parts: without a caster it tips over.

## 4. Write firmware

A `Controller` runs on the microcontroller at its loop rate. In `tick` it reads what is wired to
the MCU (`io.range_m("lidar")`, `io.imu("imu")`, `io.encoder_count(...)`, `io.radio(channel)`)
and writes pins (`io.digital_write`, `io.pwm_write`). `DrivePins` drives a two-motor base through
an H-bridge driver with a soft start. See `Explorer` in [`src/lib.rs`](src/lib.rs).

Everything runs on a simulated battery: when it is flat, the robot stops.

## 5. Train it

A trained policy is a neural network, and it runs on a computer on board the robot: its weight,
current, heat and delay are simulated too. So training needs a robot with a `Computer` part wired
to the microcontroller, and encoders on both wheels. `robots/my_robot_pi.ron` adds a Raspberry Pi 5,
a 5 A regulator to feed it and a larger plate to hold it.

Training replaces your firmware with framework's `PolicyDrive`: the policy on the Pi sends throttle
and steer to the microcontroller, which drives the motors. Your `Explorer` isn't used.

`train.toml` names the robot and your parts folder. Run it from a checkout of
[training](https://github.com/timroboticus/training), which also needs
[uv](https://docs.astral.sh/uv/) and [go-task](https://taskfile.dev) (some systems call it `task`):

```sh
git clone https://github.com/timroboticus/training && cd training
go-task train -- /path/to/my-robot/train.toml --check           # finds mistakes without training
go-task train -- /path/to/my-robot/train.toml --name my-robot
go-task eval -- runs/my-robot      # how often it reaches the goal in unseen arenas
go-task watch -- runs/my-robot     # see it drive
```

Training takes about 14 minutes on a Ryzen 7 7800X3D. This robot then reached the goal in 84% of 200
unseen arenas: it has a single 2° wide lidar, where the reference rover has three range sensors and
reaches 97%.

`max_steer` (default 0.3) is the wheel command at full steer. It suits the reference rover in
robots-gym: above it, that rover spins faster than its tires hold. Check it for your robot, and set
it under `[world]` if needed.

## Keep it working

`cargo test` runs the robot headless, without a window, deterministically for a seed. Add a test
for each behaviour you care about. To upgrade, bump the three git tags in `Cargo.toml` together:
`engine`, `framework` and `parts` must use the same engine version.
