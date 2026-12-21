"""How a two-jaw grip holds: slip onset under a growing pull, creep at half of it, twisting, and how
far the jaws sink in. Two flat jaws of 20 x 20 mm on slides, squeezed by a known force, hold a thing
against gravity; a force on the thing grows by 1 N/s until it slips.

    python grasp.py   (needs mujoco==3.17)
"""

import mujoco as mj

from common import GRIP, HZ, friction, model, option

THINGS = {
    # name: (MuJoCo geom, mass kg)
    "mug (cylinder 8 cm, held across)": ('type="cylinder" size="0.04 0.0475"', 0.35),
    "apple (sphere 9 cm)": ('type="sphere" size="0.045"', 0.30),
    "baseball (sphere 7.3 cm)": ('type="sphere" size="0.0365"', 0.145),
    "book (box 3 x 15 x 21 cm)": ('type="box" size="0.015 0.075 0.105"', 0.40),
    "toy (box 6 cm)": ('type="box" size="0.03 0.03 0.03"', 0.10),
}


def rig(thing: str, mass: float, mu_jaw: float, mu_thing: float, half_width: float) -> str:
    jaw = f'type="box" size="0.0025 0.01 0.01" mass="0.05" {friction(mu_jaw)} {GRIP}'
    gap = half_width + 0.0025
    return f"""<mujoco>{option(True)}
  <worldbody>
    <body name="left" pos="{-gap - 0.002} 0 0.3"><joint name="l" type="slide" axis="1 0 0" damping="20"/>
      <geom {jaw}/></body>
    <body name="right" pos="{gap + 0.002} 0 0.3"><joint name="r" type="slide" axis="-1 0 0" damping="20"/>
      <geom {jaw}/></body>
    <body name="thing" pos="0 0 0.3"><freejoint name="thing"/>
      <geom {thing} mass="{mass}" {friction(mu_thing)}/></body>
  </worldbody>
  <actuator><motor joint="l" ctrlrange="0 100"/><motor joint="r" ctrlrange="0 100"/></actuator>
</mujoco>"""


def half_width(thing: str) -> float:
    size = [float(v) for v in thing.split('size="')[1].split('"')[0].split()]
    return size[0]


def run(thing: str, mass: float, squeeze: float, mu: float, load: str) -> dict:
    """`load` is "pull" (down, along the jaw faces) or "twist" (about the axis through both jaws)."""
    m, d = model(rig(thing, mass, mu, mu, half_width(thing)))
    body = m.body("thing").id
    d.ctrl[:] = squeeze
    for _ in range(int(1.0 * HZ)):  # settle with gravity only
        mj.mj_step(m, d)
    start = d.xpos[body].copy()
    for i in range(int(60 * HZ)):
        t = i / HZ
        if load == "pull":
            d.xfrc_applied[body, 2] = -1.0 * t
        else:
            d.xfrc_applied[body, 3] = 0.01 * t
        mj.mj_step(m, d)
        if load == "pull" and abs(d.qvel[m.joint("thing").dofadr[0] + 2]) > 0.002:
            return {"onset_N": 1.0 * t + mass * 9.81, "slip_before_mm": 1e3 * (start[2] - d.xpos[body][2])}
        if load == "twist" and abs(d.qvel[m.joint("thing").dofadr[0] + 3]) > 0.02:
            return {"onset_Nm": 0.01 * t}
    return {}


def creep(thing: str, mass: float, squeeze: float, mu: float, share: float, seconds: float = 10.0) -> float:
    m, d = model(rig(thing, mass, mu, mu, half_width(thing)))
    body = m.body("thing").id
    d.ctrl[:] = squeeze
    for _ in range(int(1.0 * HZ)):
        mj.mj_step(m, d)
    extra = share * 2 * mu * squeeze - mass * 9.81
    d.xfrc_applied[body, 2] = -max(extra, 0.0)
    for _ in range(int(0.5 * HZ)):
        mj.mj_step(m, d)
    start = d.xpos[body][2]
    for _ in range(int(seconds * HZ)):
        mj.mj_step(m, d)
    return 1e3 * (start - d.xpos[body][2])


def sink(thing: str, mass: float, squeeze: float, mu: float) -> float:
    m, d = model(rig(thing, mass, mu, mu, half_width(thing)))
    d.ctrl[:] = squeeze
    for _ in range(int(1.0 * HZ)):
        mj.mj_step(m, d)
    return 1e3 * -min(c.dist for c in d.contact[: d.ncon])


if __name__ == "__main__":
    print("Slip onset: total downward load on the thing when it starts to slide, against 2 * mu * squeeze")
    for squeeze in (5.0, 10.0, 20.0):
        for mu in (0.3, 0.5, 0.9):
            for name, (geom, mass) in THINGS.items():
                r = run(geom, mass, squeeze, mu, "pull")
                print(
                    f"  F={squeeze:4.0f} N mu={mu} {name:34s} onset {r.get('onset_N', float('nan')):6.2f} N"
                    f" (Coulomb {2 * mu * squeeze:5.2f}), moved {r.get('slip_before_mm', float('nan')):.3f} mm before"
                )
    print("Creep in 10 s at a share of the Coulomb limit (mm)")
    for share in (0.5, 0.8, 0.95):
        for name, (geom, mass) in THINGS.items():
            print(f"  {share:.2f} {name:34s} {creep(geom, mass, 10.0, 0.5, share):8.4f}")
    print("Twist about the axis through both jaws: onset torque, against MuJoCo's 2 * 0.005 m * squeeze")
    for squeeze in (5.0, 10.0, 20.0):
        for name, (geom, mass) in THINGS.items():
            r = run(geom, mass, squeeze, 0.5, "twist")
            print(
                f"  F={squeeze:4.0f} N {name:34s} {r.get('onset_Nm', float('nan')):.4f} N m (2*0.005*F = {0.01 * squeeze:.3f})"
            )
    print("How far the jaws sink in (mm)")
    for squeeze in (5.0, 20.0, 50.0):
        for name, (geom, mass) in list(THINGS.items())[:1] + list(THINGS.items())[3:4]:
            print(f"  F={squeeze:4.0f} N {name:34s} {sink(geom, mass, squeeze, 0.5):.3f}")
