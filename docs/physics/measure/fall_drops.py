"""Drops humanoids with hands, as the getting-up exam does, in batches; prints which batches made MuJoCo warn
(its warnings go to stderr, to be read alongside) and which robots broke a palm or a jaw."""
import sys, os, time
import numpy as np
from robots_gym import HUMANOID, RobotVectorEnv, Task, WorldConfig, StepResult

class Endless(Task):
    observation_size = 1
    def bind(self, config, num_envs): pass
    def reset(self, signals, mask): pass
    def observe(self, signals): return np.zeros((len(signals["time_s"]), 1), np.float32)
    def step(self, signals, actions):
        never = np.zeros(len(actions), np.bool_)
        return StepResult(np.zeros(len(actions), np.float32), never, never, {})

HZ = 20
first, count, batch, seconds = (int(a) for a in sys.argv[1:5])
world = WorldConfig(robot=HUMANOID, control_hz=HZ, obstacles=0, arena_size_m=30.0, picture_px=None,
                    fallen=True, hands=True, fallen_where="open")
names = world.build().health_names
watch = [i for i, n in enumerate(names) if "palm" in n or "jaw" in n or "gripper" in n]
for start in range(first, first + count, batch):
    seeds = list(range(start, start + batch))
    env = RobotVectorEnv(len(seeds), world, Endless())
    signals = env.reset(options={"episode_seeds": seeds})[1]["signals"]
    still = np.zeros(env.action_space.shape or (), np.float32)
    load = np.zeros_like(signals["true_load"])
    t0 = time.process_time()
    for _ in range(seconds * HZ):
        signals = env.step(still)[4]["signals"]
        load = np.maximum(load, signals["true_load"])
    cpu = time.process_time() - t0
    sys.stderr.flush()
    damage = signals["true_damage"]
    for k, s in enumerate(seeds):
        broke = [names[i] for i in watch if damage[k, i] >= 1]
        if broke:
            print(f"seed {s}: broke {broke}", flush=True)
    print(f"BATCH {start}-{start+batch-1} done, cpu {cpu:.0f} s for {len(seeds)*seconds} robot-s", flush=True)
    print(f"BATCH {start} END", file=sys.stderr, flush=True)
    np.save(f"load_{start}.npy", load)
