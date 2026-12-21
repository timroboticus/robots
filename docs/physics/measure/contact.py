"""Things dropped or put down on a table, as our engine has them: bounce, settling, sliding and rolling,
and a cup put on a plate. Real objects are their convex pieces from the prepared pack, weighed as the
engine weighs them (each piece by the box around it).

    python contact.py OBJECTS_FOLDER   (needs mujoco==3.17, numpy, pygltflib)
"""

import sys

import mujoco as mj
import numpy as np
import pygltflib

from common import HZ, friction, model, option

FOLDER = sys.argv[1] if len(sys.argv) > 1 else "artifacts/objects"
MASS = {
    "mug": 0.35,
    "mug_white": 0.35,
    "bowl_serving": 0.6,
    "apple": 0.18,
    "baseball": 0.145,
    "football": 0.43,
    "books": 4.0,
    "clock_alarm": 0.4,
}


def pieces(name: str) -> list[np.ndarray]:
    g = pygltflib.GLTF2().load(f"{FOLDER}/{name}.glb")
    blob = g.binary_blob()
    out = []
    for p in g.meshes[1].primitives:
        a = g.accessors[p.attributes.POSITION]
        v = g.bufferViews[a.bufferView]
        xyz = np.frombuffer(blob, np.float32, a.count * 3, (v.byteOffset or 0) + (a.byteOffset or 0))
        out.append(xyz.reshape(-1, 3)[:, [0, 2, 1]] * [1, -1, 1])  # Y-up to Z-up, as engine/src/mj.rs
    return out


def thing(name: str, pos: str, extra: str = "") -> tuple[str, str]:
    hulls = pieces(name)
    boxes = np.array([max(np.prod(h.max(0) - h.min(0)), 1e-12) for h in hulls])
    assets = "".join(f'<mesh name="{name}{i}" vertex="{" ".join(map(str, h.ravel()))}"/>' for i, h in enumerate(hulls))
    geoms = "".join(
        f'<geom type="mesh" mesh="{name}{i}" mass="{MASS[name] * b / boxes.sum()}" {friction(0.5)} {extra}/>'
        for i, b in enumerate(boxes)
    )
    return assets, f'<body name="{name}" pos="{pos}"><freejoint/>{geoms}</body>'


def world(assets: str, bodies: str, sleep: bool = True) -> str:
    flags = '<flag sleep="enable"/>' if sleep else ""
    table = f'<geom type="box" size="0.6 0.4 0.02" pos="0 0 0.73" {friction(0.5)}/>'
    return f"<mujoco>{option(False).replace('/>', '>' + flags + '</option>')}<asset>{assets}</asset><worldbody>{table}{bodies}</worldbody></mujoco>"


def drop(name: str, height: float) -> dict:
    """Rebound: how far its centre of mass rises after the first touch, above where it comes to rest."""
    assets, body = thing(name, f"0 0 {0.75 + height}")
    m, d = model(world(assets, body))
    b = m.body(name).id
    start = d.xpos[b].copy()
    touched, settled, heights = None, None, []
    for i in range(int(3 * HZ)):
        mj.mj_step(m, d)
        if touched is None and d.ncon:
            touched = i
        if touched is not None:
            heights.append(d.subtree_com[b][2])
            if settled is None and np.linalg.norm(d.cvel[b]) < 1e-3:
                settled = (i - touched) / HZ
    first_low = int(np.argmin(heights[: int(0.05 * HZ)]))
    rise = max(heights[first_low:]) - heights[-1]
    return {
        "rebound_mm": round(1e3 * rise, 2),
        "rest_s": settled,
        "moved_mm": round(1e3 * float(np.linalg.norm(d.xpos[b][:2] - start[:2])), 2),
        "asleep": bool(d.body_awake[b] == 0),
    }


def ball(radius: float, mass: float, shell: bool, height: float) -> float:
    inertia = (2 / 3 if shell else 2 / 5) * mass * radius**2
    xml = f"""<mujoco>{option(False)}<worldbody><geom type="plane" size="5 5 .1" {friction(0.5)}/>
      <body name="b" pos="0 0 {height + radius}"><freejoint/>
      <geom type="sphere" size="{radius}" {friction(0.5)} mass="0"/>
      <inertial pos="0 0 0" mass="{mass}" diaginertia="{inertia} {inertia} {inertia}"/></body></worldbody></mujoco>"""
    m, d = model(xml)
    hit, top = False, 0.0
    for _ in range(int(3 * HZ)):
        mj.mj_step(m, d)
        if d.ncon:
            hit = True
        if hit and not d.ncon:
            top = max(top, d.qpos[2] - radius)
    return top / height


def roll(radius: float, mass: float, shell: bool, speed: float) -> tuple[float, float]:
    inertia = (2 / 3 if shell else 2 / 5) * mass * radius**2
    xml = f"""<mujoco>{option(False)}<worldbody><geom type="plane" size="50 50 .1" {friction(0.5)}/>
      <body name="b" pos="0 0 {radius}"><freejoint/>
      <geom type="sphere" size="{radius}" {friction(0.5)} mass="0"/>
      <inertial pos="0 0 0" mass="{mass}" diaginertia="{inertia} {inertia} {inertia}"/></body></worldbody></mujoco>"""
    m, d = model(xml)
    d.qvel[0] = speed
    for _ in range(int(10 * HZ)):
        mj.mj_step(m, d)
    return d.qpos[0], d.qvel[0]


def stack() -> dict:
    a1, plate = thing("bowl_serving", "0 0 0.76")
    a2, cup = thing("mug_white", "0 0 0.80")
    m, d = model(world(a1 + a2, plate + cup))
    c = m.body("mug_white").id
    track = []
    for i in range(int(5 * HZ)):
        mj.mj_step(m, d)
        if i > 2 * HZ:
            track.append(d.xpos[c].copy())
    track = np.array(track)
    return {
        "cup_wander_mm": 1e3 * np.ptp(track, 0).max(),
        "cup_height_m": track[-1][2],
        "awake_bodies": int(sum(d.body_awake[1:])) if hasattr(d, "body_awake") else None,
    }


if __name__ == "__main__":
    print("Dropped onto a wooden table (rebound height, time to rest, how far it went)")
    for name in ("mug", "mug_white", "bowl_serving", "apple", "baseball", "books", "clock_alarm"):
        for h in (0.02, 0.10, 0.30):
            print(f"  {name:12s} from {h:.2f} m: {drop(name, h)}")
    print("Balls dropped 1 m on a floor: rebound height / drop height (FIFA: 0.6-0.83 from 2 m)")
    for label, args in (("football as engine (solid)", (0.11, 0.43, False)), ("baseball", (0.0365, 0.145, False))):
        print(f"  {label:28s} {ball(*args, 1.0):.3f}")
    print("Ball rolling from 1 m/s on a floor for 10 s: distance, speed left")
    for label, args in (
        ("football solid (engine)", (0.11, 0.43, False)),
        ("football shell (real)", (0.11, 0.43, True)),
        ("baseball", (0.0365, 0.145, False)),
    ):
        print(f"  {label:26s} {roll(*args, 1.0)}")
    print("Cup put on a plate on a table:", stack())
