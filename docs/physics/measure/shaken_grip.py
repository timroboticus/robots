"""Why a held mug slides down a walking humanoid's fingers, on a pair of jaws alone.

`data/left_palm.xml` is the left palm and jaw of the humanoid with the hands team's grippers, as the engine exports them.
`data/walking_palm.npz` is that palm's pose at every physics step (960 Hz) over 9.6 s of walking at 0.4 m/s with a 0.3 kg
mug in it, logged from the engine. Here the palm (made heavy) follows that motion exactly, with the jaw closing at 0.98 N·m
on a 0.3 kg mug started where it was held. Then: a block shoved at 1 cm/s across a pad, against Coulomb's stopping
distance.
"""

from pathlib import Path

import mujoco as mj
import numpy as np

HERE = Path(__file__).parent
WALK = np.load(HERE / "data/walking_palm.npz")
DT = 1 / 960
JAW_NM = 0.98


def pads(model: mj.MjModel, solref) -> None:
    for g in range(model.ngeom):
        if model.geom_priority[g] == 2:
            model.geom_solref[g] = solref


def build(mass: float, solref, noslip: int, shape: str) -> tuple[mj.MjModel, mj.MjData]:
    spec = mj.MjSpec.from_file(str(HERE / "data/left_palm.xml"))
    spec.option.noslip_iterations = noslip
    palm = spec.body("hand_left_palm")
    palm.explicitinertial = True
    palm.mass, palm.inertia, palm.gravcomp = 100.0, [10.0, 10.0, 10.0], 1.0
    mug = spec.worldbody.add_body(name="mug", pos=WALK["mug"][:3], quat=WALK["mug"][3:])
    mug.add_freejoint()
    kind, size = {
        "cylinder": (mj.mjtGeom.mjGEOM_CYLINDER, [0.04, 0.05, 0]),
        "box": (mj.mjtGeom.mjGEOM_BOX, [0.04, 0.04, 0.05]),
    }[shape]
    mug.add_geom(type=kind, size=size, mass=mass, friction=[0.4, 0.005, 0.0001])
    model = spec.compile()
    pads(model, solref)
    return model, mj.MjData(model)


def slide_mm(mass=0.3, solref=(0.02, 1.0), noslip=5, shape="cylinder", still=False) -> float:
    """How far the mug slides along the fingers (palm z) while the palm walks, or holds still."""
    model, data = build(mass, solref, noslip, shape)
    palm = model.body("hand_left_palm").id
    mug = model.body("mug").id
    jaw = model.joint("hand_left_jaw").dofadr[0]
    poses = WALK["palm"][:1].repeat(len(WALK["palm"]), 0) if still else WALK["palm"]

    def qpos(i: int) -> np.ndarray:
        q = data.qpos.copy()
        q[:7] = poses[i]
        return q

    def speed(i: int) -> np.ndarray:
        v = np.zeros(model.nv)
        mj.mj_differentiatePos(model, v, DT, qpos(i), qpos(i + 1))
        return v[:6]

    data.qpos[:7] = poses[0]
    data.qpos[model.joint("hand_left_jaw").qposadr[0]] = -0.03
    for _ in range(960):
        data.qpos[:7], data.qvel[:6] = poses[0], 0.0
        data.qfrc_applied[jaw] = -JAW_NM
        mj.mj_step(model, data)
    inside = lambda: data.xmat[palm].reshape(3, 3).T @ (data.xpos[mug] - data.xpos[palm])  # noqa: E731
    start = inside()
    data.qvel[:6] = speed(0)
    spin = data.xmat[palm].reshape(3, 3) @ data.qvel[3:6]
    at = model.jnt_dofadr[model.body_jntadr[mug]]
    data.qvel[at : at + 3] = data.qvel[:3] + np.cross(spin, data.xpos[mug] - data.xpos[palm])
    data.qvel[at + 3 : at + 6] = data.xmat[mug].reshape(3, 3).T @ spin
    for i in range(len(poses) - 1):
        # Push the heavy palm along the logged motion, and correct what drifts.
        error = np.zeros(model.nv)
        mj.mj_differentiatePos(model, error, 1.0, data.qpos, qpos(i))
        want = speed(i)
        push = (want - speed(max(i - 1, 0))) / DT + 4e4 * error[:6] + 4e2 * (want - data.qvel[:6])
        data.qfrc_applied[:3] = model.body_mass[palm] * push[:3]
        data.qfrc_applied[3:6] = model.body_inertia[palm] * push[3:6]
        data.qfrc_applied[jaw] = -JAW_NM
        mj.mj_step(model, data)
        if np.linalg.norm(inside() - start) > 0.05:
            return float("inf")
    return float((inside() - start)[2] * 1e3)


def shoved_mm(v_mps: float, solref) -> float:
    """A 0.2 kg block shoved across a pad of friction 0.6: how far it slides."""
    sr = " ".join(map(str, solref))
    xml = f"""<mujoco><option timestep="{DT}" impratio="10" integrator="implicitfast" cone="elliptic" noslip_iterations="5"/>
<worldbody><geom type="box" size="0.5 0.5 0.05" pos="0 0 -0.05" condim="4" priority="2" friction="0.6 0.0033 0.0001"
  solmix="1000" solimp="0.998 0.998 0.001 0.5 2" solref="{sr}"/>
<body pos="0 0 0.025"><freejoint/><geom type="box" size="0.025 0.025 0.025" mass="0.2" friction="0.5"/></body>
</worldbody></mujoco>"""
    model = mj.MjModel.from_xml_string(xml)
    data = mj.MjData(model)
    for _ in range(480):
        mj.mj_step(model, data)
    x = data.qpos[0]
    data.qvel[0] += v_mps
    for _ in range(960):
        mj.mj_step(model, data)
    return (data.qpos[0] - x) * 1e3


if __name__ == "__main__":
    old, new = (0.02, 1.0), (2 * DT, 0.02 / (2 * DT))
    print("Mug sliding along the fingers in 9.6 s of walking (mm, negative is down):")
    for name, kw in [
        ("pads as before (solref 0.02, 1)", dict(solref=old)),
        ("  without no-slip", dict(solref=old, noslip=0)),
        ("  with 50 no-slip iterations", dict(solref=old, noslip=50)),
        ("  a box, not a cylinder", dict(solref=old, shape="box")),
        ("  softer push (solref 0.05)", dict(solref=(0.05, 1.0))),
        ("  hand still", dict(solref=old, still=True)),
        (f"pads now (solref {new[0]:.5f}, {new[1]:.1f})", dict(solref=new)),
        ("  without no-slip", dict(solref=new, noslip=0)),
        ("  hand still", dict(solref=new, still=True)),
        ("  0.5 kg", dict(solref=new, mass=0.5)),
    ]:
        print(f"  {name:40s} {slide_mm(**kw):8.3f}")
    print("A block shoved across a pad, slid (mm):")
    for v in (0.01, 0.05, 0.2):
        coulomb = v**2 / (2 * 0.6 * 9.81) * 1e3
        print(f"  at {v} m/s: Coulomb {coulomb:.4f}, before {shoved_mm(v, old):.4f}, now {shoved_mm(v, new):.4f}")
