"""Berkeley Humanoid Lite on one knee: which poses it can hold, how low and how far its hand reaches, and what its
joints and its balance have to give on the way down and up. The body is the one our engine exports with the hands
team's grippers (`WorldConfig(robot=HUMANOID, hands=True).build().practice()["mjcf"]`), with the right foot flat on
the floor, the left shin on it, and perhaps the left toes.

Contact forces are the best that the contacts allow (friction 0.5, each corner of a sole a point): a linear program
finds the ones that need the smallest share of any motor's limit. A careful controller comes close to that.

    python kneel.py humanoid_hands.xml humanoid_hands_joints.json   (needs mujoco==3.17, numpy, scipy)
"""

import itertools
import json
import sys
from multiprocessing import Pool

import mujoco as mj
import numpy as np
from scipy.optimize import linprog

XML, JOINTS = sys.argv[1], sys.argv[2]
MU = 0.5
TOUCH_M = 0.003
LIMITS = {j["name"]: (j["torque_limit_nm"], j["peak_torque_nm"]) for j in json.load(open(JOINTS))}
SOLE, SHIN = "leg_{}_ankle_roll/leg_{}_ankle_roll shape 0", "leg_{}_knee_pitch/leg_{}_knee_pitch shape 0"
ARM = ("arm_right_shoulder_pitch", "arm_right_shoulder_roll", "arm_right_shoulder_yaw", "arm_right_elbow_pitch")


def build(load_kg: float = 0.0, pad: bool = False) -> tuple[mj.MjModel, mj.MjData]:
    spec = mj.MjSpec.from_string(open(XML).read())
    palm = spec.body("hand_right_palm")
    # Between the middles of the two pads, with the jaw at 0.
    palm.add_site(name="grip", pos=[0, 0.0195, -0.085])
    if load_kg:
        b = palm.add_body(name="load", pos=[0, 0.0195, -0.085])
        b.add_geom(type=mj.mjtGeom.mjGEOM_SPHERE, size=[0.01, 0, 0], mass=load_kg, contype=0, conaffinity=0)
    m = spec.compile()
    return m, mj.MjData(m)


class Body:
    def __init__(self, load_kg: float = 0.0):
        self.m, self.d = build(load_kg)
        m = self.m
        self.sole = {s: m.geom(SOLE.format(s, s)).id for s in ("left", "right")}
        self.shin = m.geom(SHIN.format("left", "left")).id
        self.floor = [g for g in range(m.ngeom) if m.geom_bodyid[g] == 0]
        self.hand = {m.body(n).id for n in ("hand_right_palm", "hand_right_jaw", "arm_right_hand_link", "load")
                     if mj.mj_name2id(m, mj.mjtObj.mjOBJ_BODY, n) >= 0}
        self.actuated = [j for j in range(1, m.njnt) if m.joint(j).name in LIMITS]
        self.d.qpos[3] = 1
        mj.mj_kinematics(m, self.d)
        self.flat = self.d.geom_xmat[self.sole["right"]].reshape(3, 3).copy()

    def pose(self, q: dict) -> None:
        """Joint angles, and the base so that the right sole is flat on z=0 with its middle over the origin."""
        m, d = self.m, self.d
        d.qpos[:] = 0
        d.qpos[3] = 1
        for name, v in q.items():
            d.qpos[m.joint(name).qposadr[0]] = v
        mj.mj_kinematics(m, d)
        g = self.sole["right"]
        turn = self.flat @ d.geom_xmat[g].reshape(3, 3).T
        mj.mju_mat2Quat(d.qpos[3:7], turn.ravel())
        mj.mj_kinematics(m, d)
        d.qpos[:3] -= d.geom_xpos[g] - [0, 0, m.geom_size[g][2]]
        mj.mj_kinematics(m, d)

    def corners(self, g: int) -> np.ndarray:
        s = self.m.geom_size[g]
        return self.d.geom_xpos[g] + np.array(list(itertools.product(*[(-v, v) for v in s]))) @ self.d.geom_xmat[
            g
        ].reshape(3, 3).T

    def rims(self, g: int) -> np.ndarray:
        """Lowest point of each end of a cylinder."""
        r, h = self.m.geom_size[g][:2]
        x = self.d.geom_xmat[g].reshape(3, 3)
        axis = x[:, 2]
        down = np.array([0, 0, -1.0]) - axis * -axis[2]
        down = down / max(np.linalg.norm(down), 1e-9)
        c = self.d.geom_xpos[g]
        return np.array([c + axis * h + down * r, c - axis * h + down * r])

    def lowest(self, g: int) -> float:
        t = self.m.geom_type[g]
        if t == mj.mjtGeom.mjGEOM_CYLINDER:
            return self.rims(g)[:, 2].min()
        if t == mj.mjtGeom.mjGEOM_BOX:
            return self.corners(g)[:, 2].min()
        return self.d.geom_xpos[g][2] - self.m.geom_rbound[g]

    def contacts(self) -> list[tuple[np.ndarray, int]]:
        found = []
        for g, pts in ((self.sole["right"], self.corners(self.sole["right"])), (self.shin, self.rims(self.shin)),
                       (self.sole["left"], self.corners(self.sole["left"]))):
            found += [(p, self.m.geom_bodyid[g]) for p in pts if p[2] < TOUCH_M]
        return found

    def clear(self) -> bool:
        """Nothing but the right sole, the left shin and foot, and the hand below 5 mm; the hand not into the
        floor; no part deeper than 5 mm into another."""
        m, d = self.m, self.d
        allowed = {self.sole["right"], self.sole["left"], self.shin}
        for g in range(m.ngeom):
            if m.geom_bodyid[g] == 0 or m.geom_contype[g] == 0 or g in allowed:
                continue
            low = self.lowest(g)
            if low < (-0.001 if m.geom_bodyid[g] in self.hand else 0.005):
                return False
        mj.mj_collision(m, d)
        for c in d.contact[: d.ncon]:
            if c.dist < -0.005 and m.geom_bodyid[c.geom1] != 0 and m.geom_bodyid[c.geom2] != 0:
                return False
        return True

    def statics(self, qvel: np.ndarray | None = None, qacc: np.ndarray | None = None) -> tuple[dict, float, float] | None:
        """Joint torques with the best contact forces, the largest share of continuous torque and the distance of
        the centre of mass inside the support (negative: outside). None if no contact forces can hold it. With
        `qvel` and `qacc`, for that motion."""
        m, d = self.m, self.d
        mj.mj_comPos(m, d)
        mj.mj_crb(m, d)
        touching = self.contacts()
        pts = np.array([p for p, _ in touching])
        if len(pts) < 3:
            return None
        bias = np.zeros(m.nv)
        d.qvel[:] = 0 if qvel is None else qvel
        mj.mj_comVel(m, d)
        if qacc is not None:
            d.qacc[:] = qacc
        mj.mj_rne(m, d, int(qacc is not None), bias)
        jt = []
        for p, body in touching:
            jp = np.zeros((3, m.nv))
            mj.mj_jac(m, d, jp, None, p, body)
            jt.append(jp.T)
        jt = np.hstack(jt)
        n = jt.shape[1]
        dof = [m.jnt_dofadr[j] for j in self.actuated]
        lim = np.array([LIMITS[m.joint(j).name][0] for j in self.actuated])
        # x = [f..., s, t...]: the base balances; |bias - J^T f| <= t * limit at every actuated joint, t <= s; inside
        # the cones. Smallest s first, then the smallest sum of t, so that no joint works for nothing.
        nj = len(dof)
        a_eq = np.hstack([jt[:6], np.zeros((6, 1 + nj))])
        rows, rhs = [], []
        for k, i in enumerate(dof):
            for sign in (1, -1):
                r = np.zeros(n + 1 + nj)
                r[:n] = sign * -jt[i]
                r[n + 1 + k] = -lim[k]
                rows.append(r)
                rhs.append(-sign * bias[i])
            r = np.zeros(n + 1 + nj)
            r[n + 1 + k], r[n] = 1, -1
            rows.append(r)
            rhs.append(0.0)
        for c in range(len(pts)):
            for axis in (0, 1):
                for sign in (1, -1):
                    r = np.zeros(n + 1 + nj)
                    r[3 * c + axis] = sign
                    r[3 * c + 2] = -MU / np.sqrt(2)
                    rows.append(r)
                    rhs.append(0.0)
        bounds = [(None, None) if k % 3 < 2 else (0, None) for k in range(n)] + [(0, None)] * (1 + nj)
        cost = np.concatenate([np.zeros(n), [1.0], np.full(nj, 0.01)])
        res = linprog(cost, np.array(rows), np.array(rhs), a_eq, bias[:6], bounds, method="highs")
        if res.status != 0:
            return None
        tau = bias - jt @ res.x[:n]
        torques = {m.joint(j).name: tau[m.jnt_dofadr[j]] for j in self.actuated}
        return torques, res.x[n], inside(pts[:, :2], d.subtree_com[1][:2])

    def lean(self) -> float:
        """How far the trunk leans forward from upright, degrees."""
        up = self.d.xmat[1].reshape(3, 3)[:, 2]
        return float(np.degrees(np.arctan2(up[1], up[2])))

    def grip(self) -> tuple[np.ndarray, float]:
        """Grip point, and how steeply the fingers point down (1: straight down)."""
        p = self.d.site_xpos[self.m.site("grip").id].copy()
        fingers = -self.d.xmat[self.m.body("hand_right_palm").id].reshape(3, 3)[:, 2]
        return p, -fingers[2]


def inside(points: np.ndarray, p: np.ndarray) -> float:
    from scipy.spatial import ConvexHull

    try:
        hull = ConvexHull(points)
    except Exception:
        return -1.0
    return -max((eq[:2] @ p + eq[2]) for eq in hull.equations)


def share(torques: dict, peak: bool) -> tuple[str, float]:
    s = {n: abs(t) / LIMITS[n][1 if peak else 0] for n, t in torques.items()}
    n = max(s, key=s.get)
    return n, s[n]


FOLDED = (0, 0, 0, -1.2)


def kneel_q(front: tuple, rear: tuple, arm: tuple = FOLDED, hip_left: float = 0.0) -> dict:
    """`front`: right hip pitch, knee and ankle; `rear`: left knee, ankle and hip roll (out to the side)."""
    q = dict(zip(("leg_right_hip_pitch", "leg_right_knee_pitch", "leg_right_ankle_pitch"), front))
    q.update(zip(("leg_left_knee_pitch", "leg_left_ankle_pitch", "leg_left_hip_roll"), rear))
    q["leg_left_hip_pitch"] = hip_left
    q.update(zip(ARM, arm))
    q["arm_left_shoulder_roll"] = 0.15
    q["arm_left_elbow_pitch"] = 1.2
    return q


def touching(b: Body, front, rear, arm=FOLDED) -> list[tuple[float, float]]:
    """Left hip angles at which the left shin just touches the floor, with the height of the lowest corner of the
    left sole there."""
    found = []
    prev = None
    for h in np.linspace(-1.89, 0.98, 116):
        b.pose(kneel_q(front, rear, arm, h))
        z = b.lowest(b.shin)
        if prev is not None and (prev[1] > 0) != (z > 0):
            lo, hi = prev[0], h
            for _ in range(25):
                mid = (lo + hi) / 2
                b.pose(kneel_q(front, rear, arm, mid))
                if (b.lowest(b.shin) > 0) == (prev[1] > 0):
                    lo = mid
                else:
                    hi = mid
            b.pose(kneel_q(front, rear, arm, hi))
            found.append((hi, b.lowest(b.sole["left"])))
        prev = (h, z)
    return found


def solve_rear(b: Body, front, rear, arm=FOLDED) -> list[float]:
    return [h for h, sole in touching(b, front, rear, arm) if sole > -0.0005]


def on_toes(b: Body, front, knee: float, roll: float) -> list[tuple[tuple, float]]:
    """Left ankle and hip angles at which both the left shin and the left toes touch the floor."""
    found = []
    prev = None
    for a in np.linspace(-0.785, 0.785, 17):
        now = touching(b, front, (knee, a, roll))
        for h0, s0 in prev[1] if prev else []:
            near = [t for t in now if abs(t[0] - h0) < 0.3]
            if not near:
                continue
            h1, s1 = min(near, key=lambda t: abs(t[0] - h0))
            if (s0 > 0) == (s1 > 0):
                continue
            lo, hi, h = prev[0], a, h0
            for _ in range(14):
                mid = (lo + hi) / 2
                cands = [t for t in touching(b, front, (knee, mid, roll)) if abs(t[0] - h) < 0.3]
                if not cands:
                    break
                h, sm = min(cands, key=lambda t: abs(t[0] - h))
                if (sm > 0) == (s0 > 0):
                    lo = mid
                else:
                    hi = mid
                if abs(sm) < 0.001:
                    found.append(((knee, mid, roll), h))
                    break
        prev = (a, now)
    return found


def kneels(front) -> list:
    b = Body()
    out = []
    candidates = []
    for knee, roll in itertools.product(np.linspace(1.0, 2.44, 7), (0.0, 0.3, 0.6)):
        for a in np.linspace(-0.785, 0.785, 5):
            candidates += [((knee, a, roll), h) for h in solve_rear(b, front, (knee, a, roll))]
        candidates += on_toes(b, front, knee, roll)
    for rear, h in candidates:
        b.pose(kneel_q(front, rear, hip_left=h))
        if not b.clear():
            continue
        s = b.statics()
        if s is None or s[1] > 1.0:
            continue
        out.append((front, rear, h, s[1], s[2], b.lean(), b.d.qpos[2], len(b.contacts())))
    return out


def reach(args) -> list:
    (front, rear, h), load = args
    b = Body(load)
    out = []
    lo = [b.m.jnt_range[b.m.joint(n).id] for n in ARM]
    grid = [np.linspace(*lo[0], 13), np.linspace(*lo[1], 7), np.linspace(*lo[2], 5), np.linspace(*lo[3], 6)]
    for arm in itertools.product(*grid):
        b.pose(kneel_q(front, rear, arm, h))
        p, down = b.grip()
        if p[2] > 0.12 or b.lowest(b.shin) > TOUCH_M or not b.clear():
            continue
        s = b.statics()
        if s is None:
            continue
        torques, cont, margin = s
        _, peak = share(torques, True)
        out.append((p, down, cont, peak, margin, front, rear, h, arm))
    return out


if __name__ == "__main__":
    b = Body()
    print(f"Mass with the hands team's grippers: {b.m.body_subtreemass[1]:.2f} kg")
    fronts = list(itertools.product(np.linspace(-1.898, -0.6, 8), np.linspace(0.4, 2.44, 11), np.linspace(-0.785, 0.785, 9)))
    with Pool() as pool:
        poses = [p for part in pool.map(kneels, fronts) for p in part]
    print(f"\n{len(poses)} kneeling poses that hold with both arms down, within continuous torque")
    np.save("kneels.npy", np.array(poses, dtype=object), allow_pickle=True)
    for p in sorted(poses, key=lambda p: p[3])[:5]:
        print(f"  front {np.round(p[0], 2)}, rear knee/ankle {np.round(p[1], 2)}, rear hip {p[2]:.2f}: "
              f"{p[3]:.0%} of continuous, centre of mass {1e3 * p[4]:.0f} mm inside, leaning {p[5]:.0f} deg forward, base at {p[6]:.2f} m, {p[7]} points touch")

    knee = []
    for front, rear, h, *_ in poses:
        b.pose(kneel_q(front, rear, hip_left=h))
        knee.append(b.rims(b.shin)[np.argmin(b.rims(b.shin)[:, 2])][:2])
    knee = np.array(knee)
    print(f"  the left knee touches at x {knee[:, 0].min():.2f} to {knee[:, 0].max():.2f} m, y {knee[:, 1].min():.2f} to "
          f"{knee[:, 1].max():.2f} m from the middle of the right sole (x to the right, y ahead)")

    for load in (0.0, 0.5):
        with Pool() as pool:
            found = [r for part in pool.map(reach, [((p[0], p[1], p[2]), load) for p in poses]) for r in part]
        print(f"\nWith {load} kg in the right hand: {len(found)} poses of the arm that hold")
        for peak in (False, True):
            ok = [r for r in found if (r[3] if peak else r[2]) <= 1.0]
            low = min(ok, key=lambda r: r[0][2])
            print(f"  within {'peak' if peak else 'continuous'} torque: lowest grip point {100 * low[0][2]:.1f} cm at x "
                  f"{low[0][0]:.2f}, y {low[0][1]:.2f}; fingers {np.degrees(np.arcsin(min(1, low[1]))):.0f} deg down; "
                  f"front {np.round(low[5], 2)}, rear {np.round(low[6], 2)}, hip {low[7]:.2f}, arm {np.round(low[8], 2)}")
        # Lowest grip point within continuous torque, in cm, by where it is over the floor.
        ok = [r for r in found if r[2] <= 1.0 and r[1] >= 0.5]
        xs, ys = np.arange(-0.4, 0.45, 0.05), np.arange(0.45, -0.35, -0.05)
        print("  lowest grip point (cm) with the fingers at least 30 deg down, within continuous torque; rows y ahead, "
              "columns x to the right, m:")
        print("        " + "".join(f"{x:6.2f}" for x in xs))
        for y in ys:
            row = []
            for x in xs:
                z = [r[0][2] for r in ok if abs(r[0][0] - x) < 0.025 and abs(r[0][1] - y) < 0.025]
                row.append(f"{100 * min(z):6.1f}" if z else "     .")
            print(f"  {y:5.2f} " + "".join(row))
        np.save(f"reach_{load}.npy", np.array(found, dtype=object), allow_pickle=True)
