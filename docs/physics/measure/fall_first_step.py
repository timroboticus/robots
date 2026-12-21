"""The first 50 ms of fallen starts: which robots have damage before they reach the floor.

    python fall_first_step.py FIRST COUNT 1 1
"""
import sys, numpy as np
exec(open("fall_drops.py").read().split("for start in range")[0])
seeds = list(range(first, first + count))
env = RobotVectorEnv(len(seeds), world, Endless())
signals = env.reset(options={"episode_seeds": seeds})[1]["signals"]
still = np.zeros(env.action_space.shape or (), np.float32)
signals = env.step(still)[4]["signals"]
load, dmg = signals["true_load"], signals["true_damage"]
for k, s in enumerate(seeds):
    bad = [(names[i], round(float(load[k, i]), 2)) for i in range(len(names)) if dmg[k, i] > 1e-3]
    if bad:
        print(s, bad)
print("checked", len(seeds))
