# Architecture

Status: draft. The engine and framework exist as a prototype; the Python layers are still proposals.

## Layers

```
training (Python, PyTorch)      policies, algorithms, experiment runs
        │ uses
gym env (Python)                Gymnasium API over the engine
        │ uses (bindings)
framework (Rust)                public API for defining robots, sensors, actuators, worlds
        │ uses
engine (Rust + Bevy)            ECS simulation: physics, materials, thermal, wind, dust, power
```

Each box is a separate module (git repo) under `modules/`. Arrows are the only allowed dependencies,
and they go through published APIs (see the outside-in rule in the root `CLAUDE.md`).

## Planned modules

| Module | Lang | Role | Status |
| --- | --- | --- | --- |
| [engine](https://github.com/timroboticus/engine) | Rust/Bevy | Physics setup, seeded arenas, joint motors, visuals | prototype (v0.1.1) |
| [framework](https://github.com/timroboticus/framework) | Rust | Robot definitions (diff drive) and control (`DriveCommand`) | prototype (v0.1.0) |
| gym env | Python (+ bindings) | Gymnasium environments | TBD |
| training | Python | RL training with PyTorch/CUDA | TBD |

## Prototype (v0.1)

- `engine` is generic: physics (avian3d, 60 Hz, 12 substeps), `ArenaLayout::generate(seed)`,
  `WheelMotor`, and `ShapeVisual` + `ViewerPlugin` so rendering is optional.
- `framework` builds a differential-drive robot from engine primitives and exposes
  `DriveCommand { left, right }` as its only control input. Keyboard driving uses it; a policy will too.
- Run it: `go-task --dir modules/framework drive -- --seed 7`.
- Not yet simulated: heat, wind, dust, materials, electricity.

## Boundaries

- The engine must run headless (for training) and with rendering (for humans).
- Simulation must be steppable deterministically with a seed, so training is reproducible.
- Anything a user's robot needs must be reachable through the framework API, not the engine internals.
