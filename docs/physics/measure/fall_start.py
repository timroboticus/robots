"""Random fallen starts of the humanoid with hands, as robots-gym tosses them: how many start in the floor, and what
MuJoCo does in the first 50 ms, with and without lifting the robot clear. Needs humanoid_hands_fall.xml, exported
with WorldConfig(robot=HUMANOID, fallen=True, hands=True).build().practice()["mjcf"]."""
import mujoco, numpy as np, itertools, collections, sys
m = mujoco.MjModel.from_xml_string(open("humanoid_hands_fall.xml").read())
signs = np.array(list(itertools.product([-1, 1], repeat=3)))
robot = [g for g in range(m.ngeom) if m.geom_bodyid[g] != 0 and m.geom_contype[g] | m.geom_conaffinity[g]]
def low(d):
    out = []
    for g in robot:
        R = d.geom_xmat[g].reshape(3, 3); s = m.geom_size[g]
        if m.geom_type[g] == mujoco.mjtGeom.mjGEOM_BOX:
            out.append((d.geom_xpos[g] + (signs * s) @ R.T)[:, 2].min())
        else:
            out.append(d.geom_xpos[g][2] - m.geom_rbound[g])
    return min(out)
body = lambda g: m.body(m.geom_bodyid[g]).name
hinges = [j for j in range(m.njnt) if m.jnt_type[j] == mujoco.mjtJoint.mjJNT_HINGE]
tossed = [j for j in hinges if not m.joint(j).name.startswith(("head", "hand"))]
for lift in (False, True):
    rng = np.random.default_rng(0)
    floor_start = 0; hot = collections.Counter()
    for n in range(300):
        d = mujoco.MjData(m)
        q = rng.standard_normal(4); d.qpos[3:7] = q / np.linalg.norm(q); d.qpos[2] = 0.6
        for j in tossed:
            lo, hi = m.jnt_range[j]; d.qpos[m.jnt_qposadr[j]] = rng.uniform(lo, hi)
        if lift:
            mujoco.mj_kinematics(m, d); d.qpos[2] += max(0.0, 0.01 - low(d))
        mujoco.mj_forward(m, d)
        floor_start += any(c.dist < -0.005 and 0 in (m.geom_bodyid[c.geom1], m.geom_bodyid[c.geom2]) for c in d.contact[:d.ncon])
        f = np.zeros(6); robots_hot = set()
        for _ in range(48):
            mujoco.mj_step(m, d)
            for i, c in enumerate(d.contact[:d.ncon]):
                mujoco.mj_contactForce(m, d, i, f)
                if f[0] > 300:
                    robots_hot.add(tuple(sorted((body(c.geom1), body(c.geom2)))))
        for p in robots_hot: hot[p] += 1
    print(f"lift {lift}: {floor_start} of 300 start in the floor; tosses with a contact > 300 N in the first 50 ms, by pair: {hot.most_common(8)}")
