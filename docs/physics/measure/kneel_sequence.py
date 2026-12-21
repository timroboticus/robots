"""Down onto the left knee, a reach to the floor with 0.5 kg, and up again: torques and balance along the way, still
and at given speeds, and how warm the motors get when it does that again and again. Poses come from kneel.py.

    python kneel_sequence.py humanoid_hands.xml humanoid_hands_joints.json   (needs mujoco==3.17, numpy, scipy)
"""

import json
import sys

import mujoco as mj
import numpy as np

import kneel as k

# From kneel.py: a kneel on the left knee and toes, and an arm that grips 2 cm above the floor from it.
KNEEL = ((-1.898, 2.44, -0.39), (1.72, 0.5, 0.0))
TOP = ((-0.4, 0.8, -0.3), (0.3, 0.5, 0.0))
REACH = (-0.39, 0.26, 0.0, -0.94)
STAND = ((-0.4, 0.3, -0.05), (0.3, -0.05, 0.0), -0.4)  # standing at least torque, hands folded


def toe_hip(b: k.Body, front, rear, guess: float | None) -> float | None:
    """The left hip angle nearest `guess` (or the most bent back) at which the left toes just touch the floor."""
    hips = np.linspace(-1.89, 0.98, 51) if guess is None else np.linspace(guess - 0.5, guess + 0.5, 51)
    vals = []
    for h in hips:
        b.pose(k.kneel_q(front, rear, hip_left=h))
        vals.append(b.lowest(b.sole["left"]))
    roots = [i for i in range(50) if (vals[i] > 0) != (vals[i + 1] > 0)]
    if not roots:
        return None
    i = roots[-1] if guess is None else min(roots, key=lambda i: abs(hips[i] - guess))
    lo, hi = hips[i], hips[i + 1]
    for _ in range(30):
        mid = (lo + hi) / 2
        b.pose(k.kneel_q(front, rear, hip_left=mid))
        if (b.lowest(b.sole["left"]) > 0) == (vals[i] > 0):
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


def path(b: k.Body, n: int = 120) -> list[dict]:
    """Joint angles from the top of a lunge on the left toes down to the kneel, the left hip keeping the toes on
    the floor, ending where the shin touches too."""
    qs, guess = [], None
    for s in np.linspace(0, 1, n):
        front = tuple(np.add(TOP[0], s * np.subtract(KNEEL[0], TOP[0])))
        rear = tuple(np.add(TOP[1], s * np.subtract(KNEEL[1], TOP[1])))
        h = toe_hip(b, front, rear, guess)
        if h is None:
            raise RuntimeError(f"no pose on the toes at {s:.2f}")
        guess = h
        b.pose(k.kneel_q(front, rear, hip_left=h))
        if b.lowest(b.shin) < 0:
            break
        qs.append(k.kneel_q(front, rear, hip_left=h))
    return qs


def qpos_of(b: k.Body, q: dict) -> np.ndarray:
    b.pose(q)
    return b.d.qpos.copy()


def timed(b: k.Body, qs: list[dict], seconds: float) -> list[tuple]:
    """Torques along a path walked in `seconds` with a minimum-jerk profile: share of continuous and peak torque,
    the joint, the centre of mass inside the support, and the knee's speed towards the floor."""
    poses = np.array([qpos_of(b, q) for q in qs])
    u = np.linspace(0, 1, len(qs))
    n = max(int(seconds * 200), 20)
    t = np.linspace(0, seconds, n)
    tau = t / seconds
    s = 10 * tau**3 - 15 * tau**4 + 6 * tau**5
    dt = t[1] - t[0]
    m = b.m
    seq = []
    for si in s:
        # Linear in the pose list between neighbours; quaternions are close enough to blend and normalise.
        j = min(np.searchsorted(u, si), len(u) - 1)
        i = max(j - 1, 0)
        w = 0 if j == i else (si - u[i]) / (u[j] - u[i])
        qp = (1 - w) * poses[i] + w * poses[j]
        qp[3:7] /= np.linalg.norm(qp[3:7])
        seq.append(qp)
    out = []
    for i in range(1, n - 1):
        v1, v2 = np.zeros(m.nv), np.zeros(m.nv)
        mj.mj_differentiatePos(m, v1, dt, seq[i - 1], seq[i])
        mj.mj_differentiatePos(m, v2, dt, seq[i], seq[i + 1])
        b.d.qpos[:] = seq[i]
        mj.mj_kinematics(m, b.d)
        r = b.statics((v1 + v2) / 2, (v2 - v1) / dt)
        knee = b.rims(b.shin)[:, 2].min()
        b.d.qpos[:] = seq[i + 1]
        mj.mj_kinematics(m, b.d)
        speed = (knee - b.rims(b.shin)[:, 2].min()) / dt
        if r is None:
            out.append((t[i], None, None, None, None, knee, speed, None))
            continue
        torques, cont, margin = r
        joint, peak = k.share(torques, True)
        out.append((t[i], cont, peak, joint, margin, knee, speed, torques))
    return out


def heat(profile: list[tuple[float, dict]], hours: float = 0.5) -> dict:
    """Winding temperatures when the profile (seconds, torques) repeats: the engine's two lumps per motor (winding
    and the rest, health/mod.rs) with its rules for how well heat leaves them, without the link they sit on."""
    motors = {"mad-m6c12-150kv": (0.257, 0.0551, 0.045, (0.072, 0.0334, 0.072)),
              "mad-5010-110kv": (0.162, 0.0752, 0.175, (0.056, 0.0327, 0.056))}
    joints = {j["name"]: j for j in json.load(open(k.JOINTS))}
    temps = {}
    for name, j in joints.items():
        if j["motor"] not in motors:
            continue
        mass, kt, r, size = motors[j["motor"]]
        amps = lambda tau: abs(tau) / (15 * 0.9 * kt)  # noqa: E731
        a, bb, c = size
        to_air = 10.0 * 2 * (a * bb + bb * c + c * a)
        loss = 1.5 * amps(j["torque_limit_nm"]) ** 2 * r * (1 + 0.00393 * 95)
        total = 95 / loss
        to_case = 1 / max(total - 1 / to_air, 0.2 * total)
        cw, cc = 0.15 * mass * 385, 0.85 * mass * 490
        tw = tc = 25.0
        hottest, elapsed, dt = 25.0, 0.0, 0.05
        while elapsed < hours * 3600:
            for seconds, torques in profile:
                p = 1.5 * amps(torques.get(name, 0.0)) ** 2 * r * (1 + 0.00393 * (tw - 25))
                for _ in range(max(int(seconds / dt), 1)):
                    flow = (tw - tc) * to_case
                    tw += (p - flow) / cw * dt
                    tc += (flow - (tc - 25) * to_air) / cc * dt
                    hottest = max(hottest, tw)
                elapsed += seconds
        temps[name] = hottest
    return temps


def still(b: k.Body, q: dict):
    b.pose(q)
    return b.statics()


if __name__ == "__main__":
    b = k.Body()
    qs = path(b)
    print(f"{len(qs)} poses from the top of the lunge until the left shin touches; still, at worst:")
    for q in qs[:: len(qs) // 6] + [qs[-1]]:
        r = still(b, q)
        print(f"  left hip {q['leg_left_hip_pitch']:5.2f}, base {b.d.qpos[2]:.2f} m: {r[1]:.0%} of continuous "
              f"({k.share(r[0], False)[0]}), centre of mass {1e3 * r[2]:.0f} mm inside")
    for seconds in (0.7, 1.0, 1.5, 2.0):
        for name, seq in (("down", qs), ("up", qs[::-1])):
            run = timed(b, seq, seconds)
            ok = [x for x in run if x[1] is not None]
            peak = max(ok, key=lambda x: x[2])
            touch = [x[6] for x in run if 0 < x[5] < 0.01]
            print(f"  {name} in {seconds} s: worst {max(x[1] for x in ok):.0%} of continuous, {peak[2]:.0%} of peak "
                  f"({peak[3]}); centre of mass at least {1e3 * min(x[4] for x in ok):.0f} mm inside; "
                  + (f"knee's speed in its last centimetre up to {max(touch, default=0):.2f} m/s; " if name == "down" else "")
                  + f"{len(run) - len(ok)} instants that nothing holds")

    # Once every 30 s for half an hour: down in 1.5 s, reach and grip, hold 8 s, back, up in 1.5 s, stand with 0.5 kg.
    kneel = k.kneel_q(*KNEEL, hip_left=qs[-1]["leg_left_hip_pitch"])
    reach = k.kneel_q(*KNEEL, arm=REACH, hip_left=qs[-1]["leg_left_hip_pitch"])
    stand = k.kneel_q(*STAND[:2], hip_left=STAND[2])
    loaded = k.Body(0.5)
    profile = [(0.005, x[7]) for x in timed(b, qs, 1.5) if x[7]]
    profile += [(1.5, still(b, reach)[0]), (8.0, still(loaded, reach)[0]), (1.5, still(loaded, kneel)[0])]
    profile += [(0.005, x[7]) for x in timed(loaded, qs[::-1], 1.5) if x[7]]
    profile += [(30 - sum(p[0] for p in profile), still(loaded, stand)[0])]
    r = still(loaded, reach)
    print(f"\nReaching to {100 * loaded.grip()[0][2]:.1f} cm above the floor with 0.5 kg: {r[1]:.0%} of continuous "
          f"({k.share(r[0], False)[0]}), centre of mass {1e3 * r[2]:.0f} mm inside")
    temps = heat(profile)
    print("Hottest windings over half an hour of picking things up every 30 s (limit 120 C):")
    for name, t in sorted(temps.items(), key=lambda t: -t[1])[:5]:
        print(f"  {name}: {t:.0f} C")
    temps = heat([(30.0, still(loaded, kneel)[0])])
    name, t = max(temps.items(), key=lambda t: t[1])
    print(f"Kneeling still with 0.5 kg for half an hour: hottest {name} at {t:.0f} C")
