"""Every signal of the robots that exist, 60 steps, three seeds, to check that a change keeps them to the
last bit. ADR 0026 did the same.

    ROBOTS_BODIES=... ROBOTS_OBJECTS=... python record.py OUT.npz
    python record.py --compare A.npz B.npz
"""

import sys

import numpy as np


def record(out: str) -> None:
    from robots_gym._sim import VecSim
    from robots_gym.config import HUMANOID, LEKIWI, OPEN_DUCK_MINI, ROVER_PI, SO101, WorldConfig

    worlds = {
        "rover arena": WorldConfig(robot=ROVER_PI, picture_px=None),
        "rover room": WorldConfig(robot=ROVER_PI, picture_px=None, furnished=True),
        "rover storm": WorldConfig(robot=ROVER_PI, picture_px=None, wind_mps=(12.0, 12.0), visibility_m=(10.0, 10.0)),
        "humanoid": WorldConfig(robot=HUMANOID, picture_px=None, arena_size_m=12.0),
        "duck": WorldConfig(robot=OPEN_DUCK_MINI, picture_px=None),
        "arm": WorldConfig(robot=SO101, picture_px=None),
        "lekiwi room": WorldConfig(robot=LEKIWI, picture_px=None, furnished=True, robot_radius_m=0.3),
    }
    signals = {}
    for name, world in worlds.items():
        config = world.build()
        sim = VecSim(config, [1, 2, 3], 3)
        rng = np.random.default_rng(0)
        for i in range(60):
            if i % 10 == 0:
                action = rng.uniform(-1, 1, (3, config.action_size)).astype(np.float32)
            sim.step(action)
            for key, value in sim.signals().items():
                signals.setdefault(f"{name}/{key}", []).append(np.asarray(value))
    np.savez(out, **{k: np.stack(v) for k, v in signals.items()})
    print(len(signals), "signals")


def compare(a: str, b: str) -> None:
    first, second = np.load(a), np.load(b)
    differ = [k for k in first.files if k not in second.files or first[k].tobytes() != second[k].tobytes()]
    print(f"{len(first.files)} signals, {len(differ)} differ")
    for k in differ:
        print("  ", k)


if __name__ == "__main__":
    if sys.argv[1] == "--compare":
        compare(sys.argv[2], sys.argv[3])
    else:
        record(sys.argv[1])
