"""python clutch_drops.py ROBOT.ron FIRST_SEED COUNT SECONDS: the getting-up exam's falls with grippers (fallen_where=open,
still), for a copy of humanoid.ron in robots_gym/robots, such as one with `clutch: Some((slip_nm: 1.5, life_turns: 2e7))`
on the gripper joints, next to a link `ROBOT -> humanoid` to the folder of its policies, without which it doesn't
get up. Prints what broke, the gripper gears' peak loads and the CPU time per simulated robot-second."""
import sys, time, numpy as np
from pathlib import Path
import robots_gym
from robots_gym import RobotVectorEnv, StepResult, Task, WorldConfig
src = open("drop.py").read()
exec(src[src.index("class Endless"):src.index("HZ = 20")], globals())
HZ = 20
robot = Path(robots_gym.__file__).parent / "robots" / sys.argv[1]
first, count, seconds = (int(a) for a in sys.argv[2:5])
world = WorldConfig(robot=robot, control_hz=HZ, obstacles=0, arena_size_m=30.0, picture_px=None,
                    fallen=True, hands=True, fallen_where="open")
names = world.build().health_names
watch = [i for i, n in enumerate(names) if "hand_" in n]
seeds = list(range(first, first + count))
env = RobotVectorEnv(len(seeds), world, Endless())
signals = env.reset(options={"episode_seeds": seeds})[1]["signals"]
still = np.zeros(env.action_space.shape or (), np.float32)
peak = np.zeros_like(signals["true_load"])
t0 = time.process_time()
for _ in range(seconds * HZ):
    signals = env.step(still)[4]["signals"]
    peak = np.maximum(peak, signals["true_load"])
cpu = time.process_time() - t0
damage = signals["true_damage"]
broke = {names[i]: int((damage[:, i] >= 1).sum()) for i in watch}
print(sys.argv[1], "broken of", count, {k: v for k, v in broke.items() if v})
gears = [i for i in watch if "drive" in names[i]]
print("gripper gear peak load: median", np.round(np.median(peak[:, gears]), 3), "max", np.round(peak[:, gears].max(), 2))
wear = [i for i in watch if "drive" in names[i]]
print("gripper drive damage: max", damage[:, wear].max(), "mean", damage[:, wear].mean())
print(f"cpu {cpu:.0f} s for {count * seconds} robot-s: {cpu / (count * seconds):.3f} CPU-s per simulated robot-s")
for k, s in enumerate(seeds):
    bad = [(names[i], round(float(peak[k, i]), 2)) for i in watch if damage[k, i] >= 1]
    if bad:
        print("seed", s, bad)
