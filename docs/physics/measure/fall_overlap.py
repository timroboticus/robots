"""Random fallen starts of the humanoid with hands (MuJoCo alone, humanoid_hands_fall.xml as in fall_start.py): how
many put a gripper into another link, by boxes around the shapes, and how many of those push it out with over 300 N."""
import mujoco, numpy as np, collections
m = mujoco.MjModel.from_xml_string(open("humanoid_hands_fall.xml").read())
robot = [g for g in range(m.ngeom) if m.geom_bodyid[g] != 0 and m.geom_contype[g] | m.geom_conaffinity[g]]
hand_bodies = {m.body(n).id for n in ("hand_left_palm", "hand_left_jaw", "hand_right_palm", "hand_right_jaw")}
def box(d, g):
    R = d.geom_xmat[g].reshape(3, 3); c = m.geom_aabb[g][:3]; h = m.geom_aabb[g][3:]
    return d.geom_xpos[g] + R @ c, R, h
def sat(a, b):
    (pa, Ra, ha), (pb, Rb, hb) = a, b
    axes = [Ra[:, i] for i in range(3)] + [Rb[:, i] for i in range(3)]
    axes += [np.cross(Ra[:, i], Rb[:, j]) for i in range(3) for j in range(3)]
    t = pb - pa
    for ax in axes:
        n = np.linalg.norm(ax)
        if n < 1e-4: continue
        ax = ax / n
        if abs(t @ ax) > np.abs(Ra.T @ ax) @ ha + np.abs(Rb.T @ ax) @ hb: return False
    return True
joined = lambda a, b: a == b or m.body_parentid[a] == b or m.body_parentid[b] == a
hinges = [j for j in range(m.njnt) if m.jnt_type[j] == mujoco.mjtJoint.mjJNT_HINGE]
tossed = [j for j in hinges if not m.joint(j).name.startswith(("head", "hand"))]
body = lambda g: m.geom_bodyid[g]
rng = np.random.default_rng(0); flagged = 0; hot = [0, 0]; n_hot = [0, 0]; who = collections.Counter()
for n in range(300):
    d = mujoco.MjData(m)
    q = rng.standard_normal(4); d.qpos[3:7] = q / np.linalg.norm(q); d.qpos[2] = 3.0
    for j in tossed:
        lo, hi = m.jnt_range[j]; d.qpos[m.jnt_qposadr[j]] = rng.uniform(lo, hi)
    mujoco.mj_forward(m, d)
    hits = [(a, b) for a in robot if body(a) in hand_bodies for b in robot
            if not joined(body(a), body(b)) and not (body(b) in hand_bodies and b < a) and sat(box(d, a), box(d, b))]
    f = int(bool(hits)); flagged += f
    for a, b in hits: who[(m.body(body(a)).name, m.body(body(b)).name)] += 1
    big = False; fc = np.zeros(6)
    for _ in range(48):
        mujoco.mj_step(m, d)
        for i, c in enumerate(d.contact[:d.ncon]):
            mujoco.mj_contactForce(m, d, i, fc)
            if fc[0] > 300 and (body(c.geom1) in hand_bodies or body(c.geom2) in hand_bodies): big = True
    n_hot[f] += 1; hot[f] += big
print(f"flagged {flagged}/300; hand contact > 300 N in flagged {hot[1]}/{n_hot[1]}, in others {hot[0]}/{n_hot[0]}")
print(who.most_common(10))
