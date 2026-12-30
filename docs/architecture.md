# Architecture

What exists today. Why it is so is in the [decisions](decisions/).

## Layers

```
training (Python)               PPO: rsl-rl on MuJoCo Warp or MuJoCo for bodies, Stable-Baselines3 for wheels;
        │                       configs, runs, exams
        │ uses                  perception (Python, ONNX): other people's vision models, finding objects by
        │                       name; uses no module, its examples drive robots in robots-gym
        │                       exams (Rust): judges a robot's networks in robots-gym's worlds; training
        │                       runs its released program
robots-gym (Python + Rust)      Gymnasium API, tasks, many simulations in parallel (PyO3)
        │ uses (framework, parts, objects and engine)
framework (Rust)                public API for defining robots, sensors, actuators, worlds
        │ uses                  ┌─ parts (data + Rust)   real parts and materials, as RON files
        │                       ├─ objects (data + Rust) real furniture and things, furnished rooms
        │                       │        │ use
engine (Rust + Bevy)  ◄─────────┘  ECS simulation: physics, parts models, wiring, power, materials
        │ uses
mujoco-sys (Rust)               Google's MuJoCo as a static library, and its C API for Rust
```

A catalog (`parts`, or a user's own) is data that the engine's generic models interpret. Users
consume `parts` beside `framework`; `framework` itself only uses it in examples and tests.

Each box is a separate module (git repo) under `modules/`. Arrows are the only allowed dependencies,
and they go through published APIs (see the outside-in rule in the root `CLAUDE.md`).

## Modules

| Module | Lang | Role |
| --- | --- | --- |
| [mujoco-sys](https://github.com/timroboticus/mujoco-sys) | Rust | MuJoCo: static libraries from Google's source, raw bindings, a safe crate `mujoco` |
| [engine](https://github.com/timroboticus/engine) | Rust/Bevy | MuJoCo physics (body trees, joints), arenas, parts schema and models, wiring validation, power, onboard computers, controllers, light, robot cameras, visuals |
| [parts](https://github.com/timroboticus/parts) | RON + Rust | Real parts (MCU, computers, drivers, motors, sensors, camera, headlight, batteries, regulators, caster, omni wheel, CAN and USB adapters) and materials |
| [objects](https://github.com/timroboticus/objects) | Rust + Python tool | Real furniture and things, downloaded and prepared on the user's computer, and furnished rooms |
| [framework](https://github.com/timroboticus/framework) | Rust | Robots built from parts (design files, firmware blocks), on wheels, with limbs, or bolted down |
| [robots-gym](https://github.com/timroboticus/robots-gym) | Python + Rust | Gymnasium environments and tasks |
| [exams](https://github.com/timroboticus/exams) | Rust | Examines a robot's networks: the arenas, the tasks and the program `exam` ([ADR 0064](decisions/0064-exams-are-a-module.md)) |
| [perception](https://github.com/timroboticus/perception) | Python | Runs vision models from ONNX files, and drives to an object by name |
| [training](https://github.com/timroboticus/training) | Python | PPO training and evaluation: practices of bodies in batches on MuJoCo Warp or MuJoCo with rsl-rl, wheeled robots with Stable-Baselines3 |

## Physics

- Everything simulated is a tree of bodies on real joints (fixed, free, hinge, ball) made of
  geoms with real mass and materials, compiled into one MuJoCo model
  ([ADR 0004](decisions/0004-mujoco-physics-core.md)), through our own bindings
  ([ADR 0063](decisions/0063-own-mujoco-bindings.md)). Things at rest sleep,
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
- Each kind of robot implements robots-gym's `Machine` trait for itself, in its own file
  ([ADR 0050](decisions/0050-a-trait-for-each-kind-of-robot.md)): robots on two driven wheels in `rust/src/wheeled.rs`,
  with their firmware in `framework`. A new kind is one more implementation; settings and signals ask what it can do.

## Walking

- The humanoid walks with a policy that its designers trained, as a `Program` on its onboard computer
  ([ADR 0012](decisions/0012-humanoid-with-an-outside-policy.md)). A policy of yours steers it, as a person
  would: `rust/src/walker.rs` in `robots-gym`.
- Networks of ours join it on that computer: one corrects its walk ([0018](decisions/0018-our-legs-on-the-designers-policy.md)),
  one gets up after a fall, one climbs stairs, and two steer by depth pictures and turn the head: one roams, one runs an
  agility course ([0017](decisions/0017-an-agility-course.md)); a sixth runs a ninja course ([0054](decisions/0054-a-ninja-course.md)) ([ADR 0014](decisions/0014-a-head-that-turns.md),
  [0015](decisions/0015-climbing-stairs.md), [0016](decisions/0016-getting-up-where-it-fell.md)). They practise in MuJoCo Warp on the graphics card, on a model that our engine exports, and are judged in our own
  simulator ([ADR 0013](decisions/0013-practice-on-the-graphics-card.md)).
- A program ticks within the physics steps, so at its own rate (25 Hz here). Its angles reach the joint
  drives over CAN; each drive holds its joint like a spring with a damper, as far as motor and battery can.

## A small robot that one can build

- The Open Duck Mini is a design for a body too ([ADR 0024](decisions/0024-a-small-robot-that-one-can-build.md)). One small network of ours moves
  its legs 50 times per second: `rust/src/duck.rs` in `robots-gym`. It practised in `gpu/duck.py` in `training`; robots-gym ships it as `walk.bin`.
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
  the exercise; robots-gym ships its network as `so101/pick.bin`.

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

## Variety and tools for training

- Worlds come from generators that can be combined: arenas, uneven ground (`TerrainConfig`, a heightfield), stairs,
  the course and furnished rooms. Each draws from a salted seed of its own, places things on a `Ground`
  (`height_at`) and checks itself. `Physics::penetrations` and `go-task worlds:audit` look for anything inside
  anything in every kind of world with every robot ([ADR 0037](decisions/0037-environment-generation.md)).
  Generators check what they made as the physics engine sees it: objects' `furnish` spawns each room into a `World` of
  its own and asks engine's `start_penetrations`; nothing starts inside anything else
  ([ADR 0047](decisions/0047-nothing-starts-inside-anything-else.md)).
- Imperfect hardware, each off by default and switched in `WorldConfig`: bounce by material, IMU bias and drift,
  sensor offsets, bus time and lost messages, gear play that grows with wear, dust on lenses
  ([ADR 0038](decisions/0038-imperfect-hardware.md)).
- Every robot is built slightly differently: the parts catalog gives tolerances, `Circuit::vary` and `Spread` draw them
  per episode (`WorldConfig.spread`), and `practice()` exports the ranges for the practices on the graphics card
  ([ADR 0039](decisions/0039-every-robot-built-slightly-differently.md)).
- `framework::check` checks a robot as a whole (`go-task check-robot` in the starter). `framework::variants` describes
  families of designs; robots-gym draws one per episode (`WorldConfig.variants`) and `generations` searches them
  ([ADR 0040](decisions/0040-checking-and-varying-designs.md)).
- Objects vary per room in size, proportions, colour, density and friction (`WorldConfig.object_variety`,
  [ADR 0041](decisions/0041-variants-of-objects.md)).
- Each practice says what success is (`training.gpu.checks`, parts by roles), and a preflight sets states by hand in
  which every reward term must fire before it starts. Rewards, thresholds and the curriculum are config tables
  ([ADR 0042](decisions/0042-success-tests-preflight-and-curriculum.md)).
- `robots_gym.scenarios` keeps test seeds apart from training seeds; `WorldConfig.at(level)` makes a world harder;
  `TaskSampler` draws spoken tasks for a robot's roles. Exams write records that `go-task exams` compares with
  Wilson ranges, and `go-task report` compares runs ([ADR 0044](decisions/0044-scenarios-exams-and-spoken-tasks.md)).
- `robots_gym.record` saves episodes and replays them bit for bit, in the viewer too
  ([ADR 0045](decisions/0045-episodes-recorded-and-replayed.md)).
- Practices simulate in MuJoCo Warp on an NVIDIA card and in plain MuJoCo on the processor otherwise;
  `go-task gpu:bench` measures both ([ADR 0036](decisions/0036-simulators-behind-one-interface.md)).

## Not simulated yet

Dust that settles on things other than lenses and windows, and shelter from the wind ([ADR 0020](decisions/0020-wind-and-dust.md)). Damage to anything but
robots, limbs that come off and worn tyres ([ADR 0026](decisions/0026-damage-and-heat.md)). Robots that practise on
the graphics card don't know damage there.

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
