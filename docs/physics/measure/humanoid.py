"""What Berkeley Humanoid Lite can hold and how low it can reach, standing still: torques at every joint
and its centre of mass over its feet, for poses that keep both feet flat on the floor. The body is the
one our engine exports (`robots_gym.WorldConfig(robot=HUMANOID).build().practice()`), plus an
estimated jaw gripper on each wrist and a load in one or both of them.

    python humanoid.py humanoid.xml humanoid_joints.json   (needs mujoco==3.17, numpy)
"""

import itertools
import json
import sys

import mujoco as mj
import numpy as np

XML, JOINTS = sys.argv[1], sys.argv[2]
GRIPPER_KG = 0.15  # estimate: two jaws, a servo, screws
# Grip point in the hand link (MuJoCo frame): its block reaches 13.3 cm from the wrist.
GRIP_AT = np.array([-0.015, 0.0, -0.15])
LIMITS = {j["name"]: (j["torque_limit_nm"], j["peak_torque_nm"]) for j in json.load(open(JOINTS))}


def build(load_kg: float, both: bool) -> tuple[mj.MjModel, mj.MjData]:
    """With the hands team's grippers if the body has them (`hands=True`), else with an estimated one."""
    spec = mj.MjSpec.from_string(open(XML).read())
    for side in ("left", "right"):
        if spec.body(f"hand_{side}_palm"):
            hand = spec.body(f"hand_{side}_palm")
            at = [0, 0.0195 if side == "right" else -0.0195, -0.085]  # between the pads
        else:
            hand = spec.body(f"arm_{side}_hand_link")
            at = GRIP_AT
            g = hand.add_body(name=f"{side}_gripper", pos=[-0.015, 0, -0.10])
            g.add_geom(type=mj.mjtGeom.mjGEOM_SPHERE, size=[0.01, 0, 0], mass=GRIPPER_KG, contype=0, conaffinity=0)
        hand.add_site(name=f"{side}_grip", pos=at)
        if load_kg and (both or side == "right"):
            p = hand.add_body(name=f"{side}_load", pos=at)
            p.add_geom(type=mj.mjtGeom.mjGEOM_SPHERE, size=[0.01, 0, 0], mass=load_kg, contype=0, conaffinity=0)
    m = spec.compile()
    return m, mj.MjData(m)


def feet(m: mj.MjModel) -> list[int]:
    return [m.geom(f"leg_{s}_ankle_roll/leg_{s}_ankle_roll shape 0").id for s in ("left", "right")]


def corners(m: mj.MjModel, d: mj.MjData, g: int) -> np.ndarray:
    s = m.geom_size[g]
    if m.geom_type[g] == mj.mjtGeom.mjGEOM_CYLINDER:
        s = np.array([s[0], s[0], s[1]])
    local = np.array(list(itertools.product(*[(-v, v) for v in s])))
    return d.geom_xpos[g] + local @ d.geom_xmat[g].reshape(3, 3).T


def set_pose(m, d, q: dict, flat: np.ndarray | None) -> np.ndarray:
    """Joint angles, then the base turned so that the soles are as flat as they are when it stands, on z=0."""
    d.qpos[:] = 0
    d.qpos[3] = 1
    for name, v in q.items():
        d.qpos[m.joint(name).qposadr[0]] = v
    mj.mj_kinematics(m, d)
    sole = d.geom_xmat[feet(m)[0]].reshape(3, 3)
    if flat is None:
        return sole
    turn = flat @ sole.T
    quat = np.zeros(4)
    mj.mju_mat2Quat(quat, turn.ravel())
    d.qpos[3:7] = quat
    mj.mj_kinematics(m, d)
    low = min(corners(m, d, g)[:, 2].min() for g in feet(m))
    d.qpos[2] -= low
    mj.mj_forward(m, d)
    return sole


def statics(m, d) -> tuple[dict, float, np.ndarray]:
    """Joint torques that hold the pose, with the weight on both soles, and how far the centre of mass is
    inside the outline of the feet (negative: outside)."""
    pts, jac = [], []
    for g in feet(m):
        c = corners(m, d, g)
        p = c[c[:, 2] < 1e-4].mean(0)
        jp, jr = np.zeros((3, m.nv)), np.zeros((3, m.nv))
        mj.mj_jac(m, d, jp, jr, p, m.geom_bodyid[g])
        pts.append(p)
        jac.append(np.vstack([jp, jr]))
    jt = np.hstack([j.T for j in jac])  # nv x 12
    bias = d.qfrc_bias.copy()
    f = np.linalg.lstsq(jt[:6], bias[:6], rcond=None)[0]
    tau = bias - jt @ f
    torques = {m.joint(j).name: tau[m.jnt_dofadr[j]] for j in range(1, m.njnt)}
    outline = np.vstack([corners(m, d, g) for g in feet(m)])[:, :2]
    com = d.subtree_com[1][:2]
    return torques, inside(outline, com), f


def inside(points: np.ndarray, p: np.ndarray) -> float:
    from scipy.spatial import ConvexHull

    hull = ConvexHull(points)
    return -max((eq[:2] @ p + eq[2]) for eq in hull.equations)


def worst(torques: dict, peak: bool) -> tuple[str, float]:
    share = {n: abs(t) / LIMITS[n][1 if peak else 0] for n, t in torques.items() if n in LIMITS}
    name = max(share, key=share.get)
    return name, share[name]


def legs(h, k, a, s, e, roll=0.0):
    q = {}
    for side in ("left", "right"):
        q[f"leg_{side}_hip_pitch"], q[f"leg_{side}_knee_pitch"], q[f"leg_{side}_ankle_pitch"] = h, k, a
    q["arm_left_shoulder_pitch"], q["arm_right_shoulder_pitch"] = s, -s
    q["arm_left_elbow_pitch"], q["arm_right_elbow_pitch"] = e, -e
    q["arm_left_shoulder_roll"], q["arm_right_shoulder_roll"] = roll, -roll
    return q


def above_floor(m, d) -> bool:
    """Every shape but the soles at least 5 mm above the floor, the grippers' not below it."""
    soles = feet(m)
    for g in range(m.ngeom):
        if g in soles or m.geom_bodyid[g] == 0 or m.geom_contype[g] == 0:
            continue
        gripper = m.body(m.geom_bodyid[g]).name.startswith("hand_")
        if corners(m, d, g)[:, 2].min() < (-0.001 if gripper else 0.005):
            return False
    return True


def grip(m, d, side="right"):
    return d.site_xpos[m.site(f"{side}_grip").id].copy()


def search(load, h, flat, toes) -> dict:
    m, d = build(load, True)
    found = {}
    for k, a in itertools.product(np.linspace(0, 2.44, 25), np.linspace(-0.78, 0.78, 13)):
        for s, e in itertools.product(np.linspace(-1.57, 0.78, 12), np.linspace(0, 1.57, 5)):
            set_pose(m, d, legs(h, k, a, s, e), flat)
            g = grip(m, d)
            if g[1] < toes + 0.02 or g[2] < 0.0 or not above_floor(m, d):
                continue
            t, margin, f = statics(m, d)
            if margin < 0.01 or f[2] <= 0 or f[8] <= 0:
                continue
            for peak in (False, True):
                joint, share = worst(t, peak)
                if share <= 1 and (peak not in found or g[2] < found[peak][0]):
                    found[peak] = (g[2], g[1], (h, k, a, s, e), share, margin, joint)
    return found


if __name__ == "__main__":
    m, d = build(0.0, False)
    flat = set_pose(m, d, legs(-0.2, 0.4, -0.3, 0, 0), None)
    set_pose(m, d, legs(-0.2, 0.4, -0.3, 0, 0), flat)
    total = sum(m.body_mass)
    print(f"Mass with grippers: {total:.2f} kg; standing, grip point at {grip(m, d)}; base at {d.qpos[:3]}")
    toes = max(corners(m, d, g)[:, 1].max() for g in feet(m))
    print(f"Toes reach y={toes:.3f} m (ahead is +y)")

    print("\nHolding a load at arm's length ahead, standing (shoulder pitch turns the arm forward)")
    for load, both in ((0.0, False), (0.5, False), (0.5, True), (1.0, True)):
        m, d = build(load, both)
        best = None
        for s in np.linspace(-1.57, 1.57, 61):
            set_pose(m, d, legs(-0.2, 0.4, -0.3, s, 0), flat)
            g = grip(m, d)
            if best is None or g[1] > best[0]:
                best = (g[1], s, g[2])
        set_pose(m, d, legs(-0.2, 0.4, -0.3, best[1], 0), flat)
        t, margin, _ = statics(m, d)
        sh = max(abs(t["arm_right_shoulder_pitch"]), abs(t["arm_left_shoulder_pitch"]))
        print(
            f"  {load:.1f} kg {'both hands' if both else 'right hand'}: reach y={best[0]:.3f} at z={best[2]:.3f}, "
            f"shoulder pitch {sh:.2f} N m (limit {LIMITS['arm_right_shoulder_pitch'][0]} / peak "
            f"{LIMITS['arm_right_shoulder_pitch'][1]}), elbow {abs(t['arm_right_elbow_pitch']):.2f}, "
            f"CoM inside feet by {1e3 * margin:.0f} mm; worst share of continuous: {worst(t, False)}"
        )

    if len(sys.argv) > 3:
        sys.exit()
    print("\nLowest grip point ahead of the toes, feet flat, centre of mass at least 10 mm inside the feet")
    from multiprocessing import Pool

    for load in (0.0, 0.5):
        with Pool() as pool:
            parts = pool.starmap(search, [(load, h, flat, toes) for h in np.linspace(-1.89, 0.98, 24)])
        for peak in (False, True):
            options = [p[peak] for p in parts if peak in p]
            z, y, q, share, margin, joint = min(options)
            print(
                f"  {load:.1f} kg in both hands, within {'peak' if peak else 'continuous'} torque: grip at z={z:.3f} m, "
                f"y={y:.3f}; hip, knee, ankle, shoulder, elbow = {np.round(q, 2).tolist()}; "
                f"{joint} at {share:.0%}; CoM {1e3 * margin:.0f} mm inside"
            )
