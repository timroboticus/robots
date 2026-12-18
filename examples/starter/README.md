# Starter: bring your own parts

A complete robot project, the way you would write one outside this repo: a robot built from real
parts (ours and one of your own), wired together, run by your own firmware in a simulated arena.
Copy this folder to start yours; it only depends on the platform's published modules.

```sh
rsync -a --exclude target examples/starter/ ~/my-robot/ && cd ~/my-robot
cargo run --release                              # your firmware drives (default)
cargo run --release -- --controller keyboard     # you drive, WASD / arrows
cargo test                                       # validates the robot, runs it headless
```

The first build downloads and compiles everything (a few minutes); nothing else is installed.

## What's in here

| Path | What it is |
| --- | --- |
| `my_parts/parts/*.ron` | Your parts, one file each. The example is a Benewake TF-Luna lidar. |
| `my_parts/materials.ron` | Optional: your materials, if the catalog's aren't enough. |
| `robots/my_robot.ron` | The robot: base, parts, wires, where each part is mounted. |
| `src/lib.rs` | Loads both catalogs and the design; `Explorer`, an example firmware. |
| `src/main.rs` | The app: arena, robot, viewer. |
| `tests/robot.rs` | Checks that the robot validates and that the firmware works. |

## 1. Describe a part

Make one RON file per part in `my_parts/parts/`, named after its `id`. Take every number from the
datasheet, and link it: see [`benewake-tf-luna.ron`](my_parts/parts/benewake-tf-luna.ron).

- `mass_kg`, `size_m` (X width, Y height, Z depth; sensors look along −Z) and `material`. Mass,
  size and material are what the physics uses.
- `pins`: `PowerIn`, `PowerOut(...)`, `Signal(...)`, `I2c(address, level)`, `Motor`. Logic levels
  say what voltage a pin drives and what it can take, so a 5 V signal into a 3.3 V pin is caught.
- `power`: allowed voltage range and current per power pin.
- `model`: how the engine simulates it. One of `Passive`, `Battery`, `Microcontroller`,
  `RangeSensor`, `Imu`, `Encoder`, `DcMotor`, `MotorDriver`, `LevelShifter` and `BallCaster`.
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

## Keep it working

`cargo test` runs the robot headless, without a window, deterministically for a seed. Add a test
for each behaviour you care about. To upgrade, bump the three git tags in `Cargo.toml` together:
`engine`, `framework` and `parts` must use the same engine version.
