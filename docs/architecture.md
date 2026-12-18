# Architecture

Status: draft. Module names and boundaries below are a starting proposal; update this file as modules are created.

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
| engine | Rust/Bevy | Core simulation and rendering | TBD |
| framework | Rust | Robot/world definition API for users | TBD |
| gym env | Python (+ bindings) | Gymnasium environments | TBD |
| training | Python | RL training with PyTorch/CUDA | TBD |

## Boundaries

- The engine must run headless (for training) and with rendering (for humans).
- Simulation must be steppable deterministically with a seed, so training is reproducible.
- Anything a user's robot needs must be reachable through the framework API, not the engine internals.
