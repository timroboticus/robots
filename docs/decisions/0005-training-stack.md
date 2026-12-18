# 0005: Training stack

- Status: accepted
- Date: 2026-12-18

## Context

Robots could be built, wired and simulated, but nothing could learn. Training needs many
simulations at once, a standard interface, and a way to compare results fairly.

## Decision

- **Two modules.** `robots-gym` offers environments and tasks; `training` has algorithms, configs and
  runs. Someone with their own algorithm only needs the first.
- **PyO3 bindings, in-process.** A Rust `VecSim` steps N independent headless Bevy worlds on a
  thread pool with Python's GIL released, and returns NumPy arrays. No processes or serialisation.
  Parallelism is over worlds, so each world runs single-threaded.
- **Tasks are vectorised NumPy.** Rewards, observations and episode ends are Python, so new tasks
  need no Rust. Python never loops over environments or simulates anything.
- **Observations are honest.** A policy sees only wired, powered sensors and odometry that drifts.
  The true state is for rewards and evaluation.
- **Stable-Baselines3 PPO**, one TOML config per run, run folders with everything needed to repeat
  one. Results come from 200 fixed arenas not used in training, next to a scripted driver.
- A reset replaces the arena and robot inside the existing world instead of building a new app.

## Consequences

- Same seed gives the same rollout for any number of threads (tested). This exposed a sum in
  `HashMap` order in the circuit that changed the last bit between runs, fixed in engine v0.5.1.
- The trained rover reaches the goal in 97.9% of 1000 unseen arenas; the scripted driver in 92.6%.
- Simulation, not the network, is the bottleneck. On a Ryzen 7 7800X3D it runs about 8000 steps/s
  (20 Hz actions, 48 physics steps each) and PPO trains at 5900 steps/s on the CPU and 6200 with an
  RTX 4070 Ti. A GPU should matter more for larger networks, such as camera policies.
- If the CPU limits humanoid training, the options are MJX or MuJoCo Warp on the GPU, which would
  need the circuit model ported as well.
