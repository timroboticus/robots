# Vision

Build a framework where simulated robots learn in generated environments.

## What the simulation covers

- Large numbers of entities, so the engine is Rust + Bevy (ECS).
- Environmental physics: temperature of every part, wind and dust.
- Damage: robots that learn to be careful, that stay useful when something breaks, and designs that can be compared by how long they last.
- Materials, and how different materials interact with each other.
- Robots with moving parts and internal components that carry electricity.
- Procedurally generated environments to train in.

## Who uses it

- People bring their own robots into the simulation through the framework, as outside users.
- Researchers train policies through Gymnasium-style environments with PyTorch (CUDA).

## Principles

- Performance-critical simulation in Rust. Python for environment wrappers and learning.
- Each part is a separate repo with a public API; we consume our own modules the way outsiders would.

## Open questions

Fill in as decisions are made (and record them in `decisions/`).

- ~~Rigid-body physics backend~~: MuJoCo, statically linked, driven from Bevy (ADR 0004).
  Onboard computers have a simple heat model (ADR 0006), every other part and link an estimated one, with damage (ADR 0026);
  fluid/particle fidelity is still open.
- ~~How robots are described~~: real parts as RON data files interpreted by generic engine
  models, wired in a robot design, run by firmware on the MCU (ADR 0003). Mechanisms are
  body trees on real joints (ADR 0004).
- ~~Python ↔ Rust boundary~~: PyO3 bindings in-process, many worlds on a thread pool (ADR 0005).
- ~~Environment generation approach~~: generators that can be combined, each with its own seed, a check and the
  overlap audit, and one difficulty setting (ADR 0037, 0044).
