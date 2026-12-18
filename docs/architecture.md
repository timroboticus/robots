# Architecture

Status: all layers exist.

## Layers

```
training (Python, SB3)          PPO, configs, runs, evaluation
        │ uses
robots-gym (Python + Rust)      Gymnasium API, tasks, many simulations in parallel (PyO3)
        │ uses (framework, parts and engine)
framework (Rust)                public API for defining robots, sensors, actuators, worlds
        │ uses                  ┌─ parts (data + Rust)   real parts and materials, as RON files
        │                       │        │ uses
engine (Rust + Bevy)  ◄─────────┘  ECS simulation: physics, parts models, wiring, power, materials
```

A catalog (`parts`, or a user's own) is data that the engine's generic models interpret. Users
consume `parts` beside `framework`; `framework` itself only uses it in examples and tests.

Each box is a separate module (git repo) under `modules/`. Arrows are the only allowed dependencies,
and they go through published APIs (see the outside-in rule in the root `CLAUDE.md`).

## Modules

| Module | Lang | Role | Status |
| --- | --- | --- | --- |
| [engine](https://github.com/timroboticus/engine) | Rust/Bevy | MuJoCo physics (body trees, joints), arenas, parts schema and models, wiring validation, power, onboard computers, controllers, visuals | v0.5.1 |
| [parts](https://github.com/timroboticus/parts) | RON + Rust | Real parts (MCU, computer, driver, motors, sensors, battery, regulators, caster) and materials | v0.4.1 |
| [framework](https://github.com/timroboticus/framework) | Rust | Robots built from parts (design files, firmware blocks) | v0.4.1 |
| [robots-gym](https://github.com/timroboticus/robots-gym) | Python + Rust | Gymnasium environments and tasks | v0.1.0 |
| [training](https://github.com/timroboticus/training) | Python | PPO training and evaluation (Stable-Baselines3, PyTorch) | v0.1.0 |

## Prototype (v0.1)

- First built on avian3d with a kinematic diff-drive robot (ADR 0002); its physics is replaced
  by MuJoCo (ADR 0004).
- `engine` is generic: seeded `ArenaLayout::generate(seed)`, and `ShapeVisual` + `ViewerPlugin`
  so rendering is optional.
- Not yet simulated: wind, dust, heat other than in onboard computers.

## Parts, power and controllers (v0.2)

See [ADR 0003](decisions/0003-parts-catalog-power-and-controllers.md).

- A part is a RON file: datasheet values, pins, power needs, and one of the engine's models
  (battery, regulator, MCU, range sensor, IMU, encoder, DC motor, motor driver, level shifter).
- A robot design wires parts together. Validation catches what would fail on a real bench:
  wrong voltages, 5 V into 3.3 V pins, I2C conflicts, missing drivers, overloaded regulators.
- While running, the battery drains through regulators into each part; unpowered parts stop.
  The controller (firmware) runs on the MCU at its loop rate and sees only what is wired to it.
- Run it: `go-task --dir modules/framework rover -- --controller avoid --seed 7`.

## MuJoCo physics (v0.4)

See [ADR 0004](decisions/0004-mujoco-physics-core.md).

- Everything simulated is a tree of bodies on real joints (fixed, free, hinge, ball) made of
  geoms with real mass and materials, compiled into one MuJoCo model. Bevy stays the app and
  renderer; public APIs stay Y-up.
- 960 Hz physics, 16 steps per 60 Hz update; circuits (sensors, firmware, motor torque) run in
  every step. Motors are hinge actuators with rotor inertia as joint armature.
- A robot design is built into such a tree: the plate, parts and motors as geoms, the wheels on
  hinges, and the casters as real parts. No hidden supports: without its caster, the rover tips
  onto its nose.

## Training (v0.5)

See [ADR 0005](decisions/0005-training-stack.md) and [ADR 0006](decisions/0006-onboard-computer.md).

- The policy stands in for the program on the robot's Raspberry Pi 5. At 20 Hz it gets sensor
  readings and odometry and sends throttle and steer to the ESP32.
- The size of the network sets the Pi's delay, power draw and heat.
- Run it: `go-task --dir modules/training train -- configs/goal.toml --name goal`, then `eval` and
  `watch` with `-- runs/goal`.

## Boundaries

- The engine must run headless (for training) and with rendering (for humans).
- Simulation must be steppable deterministically with a seed, so training is reproducible.
- Anything a user's robot needs must be reachable through the framework API, not the engine internals.
