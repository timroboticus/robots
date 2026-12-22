# 0036: Simulators behind one interface

- Status: proposed
- Date: 2026-12-22

## Context

The GPU practices in training (humanoid, duck, arm) simulated in MuJoCo Warp and wrote `"cuda"` into their code.
Without an NVIDIA card they could not start. Robots are to be trained on personal computers, with any card or none.

Training does two jobs. Learning, the network, is small, and PyTorch already runs it on NVIDIA, AMD, Intel and Apple
cards and on the processor. Simulating thousands of robots is the slow job, and MuJoCo Warp is fast only on NVIDIA.
On 4 processor cores MuJoCo Warp simulated 1,064 duck decisions per second and plain MuJoCo 27,620 (training PR 1).
That PR let the network learn on an Intel card while the robots were simulated on the processor. That gains little,
because the simulation is the slow part. This decision takes its place.

Warp was spread through three classes (`Robots`, `Ducks`, `Arms`): its model and data, graph capture, contacts and
the kernels of the drives.

## Decision

- `training.gpu.physics.Physics` is what a practice needs of a simulator, in MuJoCo's own terms. Every simulator
  behind it takes the same `mj.MjModel`:
  - `state(name)`: a field of `mjData`, one row per robot, as a torch tensor that writes through.
  - `own(name)`: a field of `mjModel` (`opt.gravity` too) that each robot gets its own of, for spread and for rooms.
    Fields are owned before the first step.
  - `contacts()`: geom pairs, distances and whose they are.
  - `step()`: one decision of `substeps`. The drives go for `target` after each robot's own `delay`. With a `Servo`
    they pull no more than their voltage and speed allow (the duck's STS3215).
  - `forward()` and `restart(mask)`.
- Rewards, senses, mirroring and the rest of a practice are torch code above the interface, written once.
- `$ROBOTS_PHYSICS` chooses the simulator and `$ROBOTS_SIM_DEVICE` the device. The default is MuJoCo Warp, on the NVIDIA
  card if there is one. The network learns where the robots are.
  - `warp`: MuJoCo Warp, as before. On `cuda` it records a decision once and replays it.
  - `mujoco`: plain MuJoCo on the processor's threads, one `MjData` per robot. Its interface and plan are in place;
    the code is not written yet. Once it is, it becomes the default without an NVIDIA card.
  - Later, a simulator for AMD and Intel cards, such as AMD's build of Warp or MuJoCo on JAX, if one proves itself.
- A test runs each simulator and plain MuJoCo side by side and requires the same motion. A simulator that is not
  written yet is skipped.
- Checkpoints load on any device (`map_location`).

## Consequences

- A computer without an NVIDIA card can run every practice, for now slowly in MuJoCo Warp on the processor.
- A new simulator implements one class and passes the comparison test; the practices don't change.
- What a simulator must provide is fixed by MuJoCo's names. One that isn't built on MuJoCo would translate them.
- Policies trained in one simulator are examined in robots-gym's own, as before (ADR 0013), so differences between
  the training simulators can't hide.
- Writing `mujoco` is the next step toward training on any computer.
