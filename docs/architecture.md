# Architecture

What exists today. Why it is so is in the [decisions](decisions/).

## Layers

```
training (Python, SB3)          PPO, configs, runs, evaluation
        │ uses
perception (Python, ONNX)       other people's vision models, finding objects by name
        │ drives robots in
robots-gym (Python + Rust)      Gymnasium API, tasks, many simulations in parallel (PyO3)
        │ uses (framework, parts, objects and engine)
framework (Rust)                public API for defining robots, sensors, actuators, worlds
        │ uses                  ┌─ parts (data + Rust)   real parts and materials, as RON files
        │                       ├─ objects (data + Rust) real furniture and things, furnished rooms
        │                       │        │ use
engine (Rust + Bevy)  ◄─────────┘  ECS simulation: physics, parts models, wiring, power, materials
```

A catalog (`parts`, or a user's own) is data that the engine's generic models interpret. Users
consume `parts` beside `framework`; `framework` itself only uses it in examples and tests.

Each box is a separate module (git repo) under `modules/`. Arrows are the only allowed dependencies,
and they go through published APIs (see the outside-in rule in the root `CLAUDE.md`).

## Modules

| Module | Lang | Role |
| --- | --- | --- |
| [engine](https://github.com/timroboticus/engine) | Rust/Bevy | MuJoCo physics (body trees, joints), arenas, parts schema and models, wiring validation, power, onboard computers, controllers, light, robot cameras, visuals |
| [parts](https://github.com/timroboticus/parts) | RON + Rust | Real parts (MCU, computers, drivers, motors, sensors, camera, headlight, batteries, regulators, caster, omni wheel, CAN and USB adapters) and materials |
| [objects](https://github.com/timroboticus/objects) | Rust + Python tool | Real furniture and things, downloaded and prepared on the user's computer, and furnished rooms |
| [framework](https://github.com/timroboticus/framework) | Rust | Robots built from parts (design files, firmware blocks), on wheels, with limbs, or bolted down |
| [robots-gym](https://github.com/timroboticus/robots-gym) | Python + Rust | Gymnasium environments and tasks |
| [perception](https://github.com/timroboticus/perception) | Python | Runs vision models from ONNX files, and drives to an object by name |
| [training](https://github.com/timroboticus/training) | Python | PPO training and evaluation (Stable-Baselines3, PyTorch) |

## Physics

- Everything simulated is a tree of bodies on real joints (fixed, free, hinge, ball) made of
  geoms with real mass and materials, compiled into one MuJoCo model
  ([ADR 0004](decisions/0004-mujoco-physics-core.md)). Things at rest sleep,
  robots never do ([ADR 0011](decisions/0011-resting-things-and-dry-friction.md)). Bevy is the app and renderer.
- 960 Hz physics, 16 steps per 60 Hz update; circuits (sensors, firmware, motor torque) run in
  every step. Motors are hinge actuators with rotor inertia as joint armature.
- No hidden supports: without its caster, the rover tips onto its nose.
- Public APIs are Y-up; only the engine knows that MuJoCo is Z-up.

## Parts, power and controllers

- A part is a RON file: datasheet values, pins, power needs, and one of the engine's models
  ([ADR 0003](decisions/0003-parts-catalog-power-and-controllers.md)).
- A robot design wires parts together. Validation catches what would fail on a real bench:
  wrong voltages, 5 V into 3.3 V pins, I2C conflicts, missing drivers, overloaded regulators.
- While running, the battery drains through regulators into each part; unpowered parts stop.
  The controller (firmware) runs on the MCU at its loop rate and sees only what is wired to it.

## Light and cameras

- Arenas have light in real units: lamps (some flicker), sun, sky, windows, or almost nothing. The
  viewer uses the same light.
- Robot cameras are a ray tracer of our own on the graphics card, separate from the viewer. It computes
  the pictures of all worlds in one job ([ADR 0008](decisions/0008-robot-cameras.md)).
- A picture is recorded during physics and computed at the end of the step, so it includes motion blur
  and rolling shutter, and reaches the onboard computer after a delay.

## Training

- The policy stands in for the program on the robot's onboard computer. At 20 Hz it gets sensor
  readings, odometry and camera pictures, and sends throttle, steer and headlight to the microcontroller
  ([ADR 0005](decisions/0005-training-stack.md)).
- The size of the network sets the computer's delay, power draw and heat
  ([ADR 0006](decisions/0006-onboard-computer.md)).
- What is specific to robots on two driven wheels (actions, odometry, firmware) is in `framework` and
  in one file of `robots-gym`, `rust/src/wheeled.rs`. Robots that move differently add theirs beside it.

## Walking

- The humanoid walks with a policy that its designers trained, as a `Program` on its onboard computer
  ([ADR 0012](decisions/0012-humanoid-with-an-outside-policy.md)). A policy of yours steers it, as a person
  would: `rust/src/walker.rs` in `robots-gym`.
- Networks of ours join it on that computer: one corrects its walk ([0018](decisions/0018-our-legs-on-the-designers-policy.md)),
  one gets up after a fall, one climbs stairs, and two steer by depth pictures and turn the head: one roams, one runs an
  agility course ([0017](decisions/0017-an-agility-course.md)) ([ADR 0014](decisions/0014-a-head-that-turns.md),
  [0015](decisions/0015-climbing-stairs.md), [0016](decisions/0016-getting-up-where-it-fell.md)). They practise in MuJoCo Warp on the graphics card, on a model that our engine exports, and are judged in our own
  simulator ([ADR 0013](decisions/0013-practice-on-the-graphics-card.md)).
- A program ticks within the physics steps, so at its own rate (25 Hz here). Its angles reach the joint
  drives over CAN; each drive holds its joint like a spring with a damper, as far as motor and battery can.

## A small robot that one can build

- The Open Duck Mini is a design for a body too ([ADR 0024](decisions/0024-a-small-robot-that-one-can-build.md)). One small network of ours moves
  its legs 50 times per second: `rust/src/duck.rs` in `robots-gym`. Until it has practised (`gpu/duck.py` in `training`), it only stands.
- A `Switch` in the engine closes while something presses on the body that it is built into. Sensors can be wired to a computer's own pins.

## Arms

- An arm is a design for a body, like the humanoid, with its first link bolted down and a `hand`
  ([ADR 0019](decisions/0019-a-robot-arm.md)). A policy says which angles its joints should have; a `Program` on its computer moves them
  there at a speed that the servos can keep: `rust/src/arm.rs` in `robots-gym`. The table and what lies on it are in `table.rs`.
- Shapes of fingers are marked `grips`, which makes the world's friction hold things without creep. Worlds without
  them are as before.
- A depth camera on a post at the far edge of the table sees the thing. The arm's program works out from the distances
  where it is and how large: `rust/src/look.rs`. It knows its own shapes, so it can tell them from the thing, and keeps
  the last place while it hides a part of it.
- Wall adapters feed arm and computer (`PowerSource::Mains` in the engine): they never run out.
- Arm, table and block are exported for practice on the graphics card, like the humanoid. `gpu/pick.py` in `training` is
  the exercise; no network has been trained yet.

## An arm that drives

- LeKiwi is the arm on a base with three omni wheels ([ADR 0022](decisions/0022-a-robot-that-drives-and-grabs.md)): again a design for a
  body, whose wheels are joints without limits that turn by speed. Each roller of a wheel is a body on a free hinge.
- A policy says how fast it should go ahead, sideways and turn, and where the arm's joints should be. A `Program` on its computer works
  out the speeds of the wheels: `rust/src/kiwi.rs` in `robots-gym`.
- It has no IMU: its odometry comes from the wheels. It has two cameras, at its front and at its hand.
- A script fetches a block from the floor of a furnished room. It knows from `true_*` signals where the block and the robot are.
- It also fetches what is named, with its own senses ([ADR 0023](decisions/0023-fetching-what-is-named.md)). `FloorWatcher` in `perception`
  turns its pictures into places on the floor, `FetchSeenRule` in `robots-gym` decides and moves, and `examples/fetch.py` in `perception`
  connects the two, since neither may know the other.

## Not simulated yet

Dust that settles on things, and shelter from the wind ([ADR 0020](decisions/0020-wind-and-dust.md)). Damage to anything but
robots, limbs that come off, play in gears and worn tyres ([ADR 0026](decisions/0026-damage-and-heat.md)). Robots that practise on
the graphics card don't know damage there. Impacts don't bounce as their materials would.

## Boundaries

- The engine must run headless (for training) and with rendering (for humans).
- Simulation must be steppable deterministically with a seed, so training is reproducible.
- Anything a user's robot needs must be reachable through the framework API, not the engine internals.

## Real objects and other people's models

- `go-task room:setup` downloads real objects, a humanoid and a YOLO model from their makers into `artifacts/`, which
  git ignores. Nothing of theirs is in a repository ([ADR 0009](decisions/0009-real-objects.md),
  [ADR 0010](decisions/0010-outside-models.md)).
- Objects are triangle meshes for cameras and the viewer, and convex pieces for physics.
- A vision model runs on the real computer, but the robot gets each result only when its simulated
  onboard computer would have finished it, and that computer heats up accordingly.
- The viewer shows what the model sees, beside the distance sensors and the IMU.
