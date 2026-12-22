# 0036: Simulators behind one interface

- Status: accepted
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
  - `mujoco`: plain MuJoCo on the processor's threads. It is the default without an NVIDIA card (see Results).
  - Later, a simulator for AMD and Intel cards, such as AMD's build of Warp or MuJoCo on JAX, if one proves itself.
- A test runs each simulator and plain MuJoCo side by side and requires the same motion.
- Checkpoints load on any device (`map_location`).

## Consequences

- A computer without an NVIDIA card can run every practice, for now slowly in MuJoCo Warp on the processor.
- A new simulator implements one class and passes the comparison test; the practices don't change.
- What a simulator must provide is fixed by MuJoCo's names. One that isn't built on MuJoCo would translate them.
- Policies trained in one simulator are examined in robots-gym's own, as before (ADR 0013), so differences between
  the training simulators can't hide.
- Writing `mujoco` is the next step toward training on any computer.

## Results (amended 2026-12-22)

`mujoco` is written. MuJoCo's `rollout` steps the state of every robot, one row each, across a pool of
`robots_gym.capacity.cpu_threads()` threads. After a decision, `forward()` sets each robot's state into one `MjData`
per thread and runs `mj_forward`, for frames, forces, sensors and contacts, only for the robots that changed. A robot
gets its own `MjModel` once it owns a field. Plain MuJoCo takes the geoms of the world from the model, so a box placed
through `geom_xpos` goes into that robot's `geom_pos`. On the processor, `make()` now takes `mujoco` unless
`$ROBOTS_PHYSICS` says otherwise. The duck follows plain `mj_step` to 0.005 m over 50 decisions, and the humanoid in
furnished rooms follows MuJoCo Warp to 0.5 mm over 60.

`go-task gpu:bench` measured random actions with `taskset -c 0-3`, one case at a time, while other jobs ran on the
computer (load 8 to 12 on 16 threads). The numbers vary by up to 2 times between cases. A second run, at load 24,
was up to 10 times slower; the table is from the first. Decisions per second of all
robots together, at 4096 robots, with peak memory:

| Practice | plain MuJoCo, 4 threads | plain MuJoCo, 2 threads | MuJoCo Warp, 4 threads | MuJoCo Warp, RTX 4070 Ti, 1024 robots |
| --- | --- | --- | --- | --- |
| duck walking (50 a second) | 6,477 (1.7 GB) | 8,242 | 1,245 | 76,669 |
| arm picking (20 a second) | 8,356 (1.5 GB) | 11,771 | 1,945 | 64,240 |
| humanoid in furnished rooms (5 a second) | 827 (2.7 GB) | 442 | 85 | 9,350 |

- 2 threads is `$ROBOTS_CPU=50` on a computer with 4. `cpu_threads()` is never more than the process may use, so
  `taskset -c 0-1` is the same. On 2 threads the duck and the arm were faster than on 4 here, because other jobs
  shared those 4 cores.
- Plain MuJoCo is 5 to 10 times as fast as MuJoCo Warp on the processor. 4 threads simulate about 130 ducks,
  400 arms or 165 humanoids in furnished rooms in real time.
- For the duck and the arm, 70 to 95% of the time is in the simulator. For the humanoid it is 41%: the rest is the
  rays of its camera and its walking network, in PyTorch, which share the same 4 threads.
- The duck's servos change their force range in every substep. That makes its `rollout` take one substep at a time,
  with a loop in Python over the robots. This is the first thing to make faster.
- `rollout` starts each call without the solver's warm start from before, except what `forward()` found. The motion
  still agrees.
- Same seed, same rollout, for any number of threads (amended 2026-12-22). `forward()` gave the solver the warm
  start of whichever robot its thread's `MjData` held last, and `rollout` hands rows to threads in no fixed order,
  so contact forces and touch sensors differed in their last bits from run to run. `forward()` now starts each
  robot's solver from that robot's own `qacc_warmstart`. `rollout` called without a warm start starts from zero, so
  it was never affected. A test steps ducks on 1 and 4 threads and requires the same bits.

`num_envs = "auto"` in a config measures more and more robots, a few seconds each, and takes the fastest number that
fits in 80% of the free memory (`robots_gym.capacity.probe()`). The run folder's `num_envs.json` keeps what it
measured. No shipped config uses it.
