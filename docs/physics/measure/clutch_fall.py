"""python clutch_fall.py TOSSES SLIP_NM. Falls of the humanoid with hands in MuJoCo alone (humanoid_hands_fall.xml as in
fall_start.py): the torque on the gripper servo's gears, with the motor's inertia on
the jaw's joint as now, and with a slip clutch between them."""
import mujoco, numpy as np, itertools, sys, xml.etree.ElementTree as ET
SLIP = float(sys.argv[2]) if len(sys.argv) > 2 else 1.5
N = int(sys.argv[1])
def model(clutch):
    root = ET.fromstring(open("humanoid_hands_fall.xml").read())
    if clutch:
        tendon = ET.SubElement(root, "tendon")
        for parent in root.iter("body"):
            for jaw in list(parent.findall("body")):
                if not jaw.get("name", "").endswith("_jaw"):
                    continue
                j = jaw.find("joint")
                horn = ET.SubElement(parent, "body", name=jaw.get("name") + " horn", pos=jaw.get("pos", "0 0 0"))
                if jaw.get("quat"): horn.set("quat", jaw.get("quat"))
                ET.SubElement(horn, "inertial", pos="0 0 0", mass="1e-4", diaginertia="1e-9 1e-9 1e-9")
                ET.SubElement(horn, "joint", name=j.get("name") + " horn", axis=j.get("axis"), armature=j.get("armature"),
                              frictionloss=j.get("frictionloss"), solreffriction=j.get("solreffriction"), solimpfriction=j.get("solimpfriction"))
                j.set("armature", "0"); j.set("frictionloss", "0.01")
                t = ET.SubElement(tendon, "fixed", name=j.get("name") + " clutch", frictionloss=str(SLIP),
                                  solreffriction="0.00208333 1", solimpfriction="0.9999 0.9999 0.001 0.5 2")
                ET.SubElement(t, "joint", joint=j.get("name"), coef="1")
                ET.SubElement(t, "joint", joint=j.get("name") + " horn", coef="-1")
    return mujoco.MjModel.from_xml_string(ET.tostring(root, encoding="unicode"))
for clutch in (False, True):
    m = model(clutch)
    signs = np.array(list(itertools.product([-1, 1], repeat=3)))
    robot = [g for g in range(m.ngeom) if m.geom_bodyid[g] != 0 and m.geom_contype[g] | m.geom_conaffinity[g]]
    def low(d):
        out = []
        for g in robot:
            R = d.geom_xmat[g].reshape(3, 3); s = m.geom_size[g]
            if m.geom_type[g] == mujoco.mjtGeom.mjGEOM_BOX: out.append((d.geom_xpos[g] + (signs * s) @ R.T)[:, 2].min())
            else: out.append(d.geom_xpos[g][2] - m.geom_rbound[g])
        return min(out)
    hinges = [j for j in range(m.njnt) if m.jnt_type[j] == mujoco.mjtJoint.mjJNT_HINGE]
    tossed = [j for j in hinges if not m.joint(j).name.startswith(("head", "hand"))]
    jaws = [m.joint(n).id for n in ("hand_left_jaw", "hand_right_jaw")]
    gear = [m.joint(n + (" horn" if clutch else "")).id for n in ("hand_left_jaw", "hand_right_jaw")]
    tendons = [m.tendon(n + " clutch").id for n in ("hand_left_jaw", "hand_right_jaw")] if clutch else []
    rng = np.random.default_rng(0); peaks = []
    for n in range(N):
        d = mujoco.MjData(m)
        q = rng.standard_normal(4); d.qpos[3:7] = q / np.linalg.norm(q); d.qpos[2] = 0.6
        for j in tossed:
            lo, hi = m.jnt_range[j]; d.qpos[m.jnt_qposadr[j]] = rng.uniform(lo, hi)
        mujoco.mj_kinematics(m, d); d.qpos[2] += max(0.0, 0.01 - low(d))
        peak = 0.0
        for step in range(960):
            mujoco.mj_step(m, d)
            if clutch:
                for t in tendons:
                    adr = d.tendon_efcadr[t]
                    if adr >= 0: peak = max(peak, abs(d.efc_force[adr]))
            else:
                for j in gear:
                    v = m.jnt_dofadr[j]
                    peak = max(peak, abs(m.dof_armature[v] * d.qacc[v]))
        peaks.append(peak)
    p = np.array(peaks)
    # The engine smooths loads over 10 ms; this is the raw peak.
    print(f"clutch {clutch} ({SLIP} N·m): gear torque peak median {np.median(p):.2f}, 90 % {np.percentile(p, 90):.2f}, max {p.max():.1f} N·m; above 9.8 N·m in {(p > 9.8).sum()} of {N}")
