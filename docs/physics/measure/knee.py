"""The knee of Berkeley Humanoid Lite on the floor, as our engine has it: the shin is a PLA cylinder of 4 cm radius
(engine's settings, see common.py), here held at the angle it has when the robot kneels (by a large rotational inertia) and pressed down with the
load that the knee carries. How deep it sinks, when it creeps and slides, what a touchdown costs it by the engine's
rule for blows (ADR 0026), bare and with a TPU sleeve over its upper end; and, for comparison, what Hertz says
about the real contact.

    python knee.py   (needs mujoco==3.17, numpy)
"""

import mujoco as mj
import numpy as np

from common import HZ, friction, model

G = 9.81
TILT_DEG = 20.0  # of the shin from the floor, knee end down
# Engine's section of the shin link for blows: thin x wide x fill of its 8 x 8 x 15 cm cylinder, 0.654 kg of PLA.
SECTION_M2 = 0.08 * 0.08 * 0.654 / (1240 * 0.08 * 0.08 * 0.15)
PLA = {"impact_kj_m2": 13.0, "endurance": 0.1, "exponent": 5.5}


def option(impratio: float, noslip: int) -> str:
    return (f'<option timestep="{1 / HZ}" integrator="implicitfast" cone="elliptic" impratio="{impratio}" '
            f'noslip_iterations="{noslip}"/>')


def shin(load_n: float, floor_mu: float, pad: bool, z0: float, opt: str) -> str:
    tilt = np.radians(TILT_DEG)
    axis = np.array([np.cos(tilt), 0, np.sin(tilt)])
    down = np.array([np.sin(tilt), 0, -np.cos(tilt)])
    quat = np.zeros(4)
    mj.mju_quatZ2Vec(quat, axis)
    q = " ".join(map(str, quat))
    r = 0.045 if pad else 0.04
    # The lowest point of the knee end is at the origin.
    knee_end = -down * r
    centre = knee_end + axis * 0.075
    geoms = [f'<geom type="cylinder" size="0.04 0.075" pos="{" ".join(map(str, centre))}" quat="{q}" '
             f'{friction(0.4)}/>']
    if pad:
        # A sleeve of 5 mm TPU over the upper 6 cm of the shin.
        sleeve = knee_end + axis * 0.03
        geoms.append(f'<geom type="cylinder" size="0.045 0.03" pos="{" ".join(map(str, sleeve))}" quat="{q}" '
                     f'{friction(0.6)}/>')
    return f"""<mujoco>{opt}
      <worldbody>
        <geom type="box" size="3 3 0.1" pos="0 0 -0.1" {friction(floor_mu)}/>
        <body pos="0 0 {z0}">
          <freejoint/><inertial pos="0 0 0" mass="{load_n / G}" diaginertia="100 100 100"/>
          {"".join(geoms)}
        </body>
      </worldbody></mujoco>"""


def held(load_n, floor_mu, pad, opt):
    """How deep it sinks, how far it creeps in 10 s pushed sideways with half of what friction holds, and the push
    (share of the load) at which it slides at 1 cm/s."""
    m, d = model(shin(load_n, floor_mu, pad, 0.0, opt))
    for _ in range(int(HZ)):
        mj.mj_step(m, d)
    depth = -d.qpos[2]
    mu = max(floor_mu, 0.6 if pad else 0.4)
    x0 = d.qpos[0]
    d.qfrc_applied[0] = 0.5 * mu * load_n
    for _ in range(int(10 * HZ)):
        mj.mj_step(m, d)
    creep = d.qpos[0] - x0
    m, d = model(shin(load_n, floor_mu, pad, 0.0, opt))
    for i in range(int(20 * HZ)):
        d.qfrc_applied[0] = 0.1 * load_n * i / HZ
        mj.mj_step(m, d)
        if d.qvel[0] > 0.01:
            return depth, creep, d.qfrc_applied[0] / load_n
    return depth, creep, None


def touchdown(mass_kg, speed, pad, opt):
    """Peak force, deepest point and the engine's energy of the blow (half of force times closing speed)."""
    m, d = model(shin(mass_kg * G, 0.5, pad, 0.0005, opt))
    m.opt.gravity[:] = 0  # the legs carry the weight; only the blow
    d.qvel[2] = -speed
    peak, deepest, took, best = 0.0, 0.0, 0.0, 0.0
    for _ in range(int(0.1 * HZ)):
        mj.mj_step(m, d)
        f = sum(d.efc_force[d.contact[i].efc_address] for i in range(d.ncon))
        took = max(took + 0.5 * f * -d.qvel[2] / HZ, 0.0)
        best = max(best, took)
        peak = max(peak, f)
        deepest = max(deepest, -d.qpos[2] - 0.0005)
    return peak, deepest, best


def kneels_to_break(energy_j):
    """By the engine's rule for blows on the shin link (health/mod.rs, damage.rs)."""
    load = np.sqrt(energy_j / (PLA["impact_kj_m2"] * 1000 * SECTION_M2))
    if load >= 1:
        return 1.0
    n = PLA["exponent"]
    if load <= PLA["endurance"]:
        n = 2 * n - 1
    return 2e6 / (load / PLA["endurance"]) ** n


def hertz(mass_kg, speed, e_floor_pa, nu_floor, radius_m=0.02):
    """Peak force and pressure of a rigid PLA knee, rounded to this radius, hitting a floor (elastic impact)."""
    e = 1 / ((1 - 0.36**2) / 3.5e9 + (1 - nu_floor**2) / e_floor_pa)
    depth = (15 * mass_kg * speed**2 / (16 * e * np.sqrt(radius_m))) ** 0.4
    force = 4 / 3 * e * np.sqrt(radius_m) * depth**1.5
    return force, 3 * force / (2 * np.pi * radius_m * depth)


def padded(mass_kg, speed, modulus_pa=20e6, area_m2=4e-4, thick_m=0.005):
    """Peak force and pressure through a TPU pad, as a spring of its modulus over the patch that it presses."""
    force = speed * np.sqrt(modulus_pa * area_m2 / thick_m * mass_kg)
    return force, force / area_m2


if __name__ == "__main__":
    settings = {"impratio 1 (robot without grippers)": option(1, 0), "impratio 10 (with grippers)": option(10, 0),
                "impratio 10, no-slip 5 (with pads)": option(10, 5)}
    for pad in (False, True):
        print(f"\n{'with a TPU sleeve' if pad else 'bare PLA shin'}")
        for name, opt in settings.items():
            for load in (40.0, 100.0):
                for mu in (0.3, 0.5, 0.8):
                    depth, creep, slide = held(load, mu, pad, opt)
                    print(f"  {name}, {load:.0f} N, floor friction {mu}: sinks {1e3 * depth:.2f} mm, creeps "
                          f"{1e3 * creep:.2f} mm in 10 s at half its hold, slides at {slide:.2f} of the load")
    opt = settings["impratio 10 (with grippers)"]
    print("\nTouchdown (engine), and a rigid knee by Hertz on tile (50 GPa) and oak across its grain (1 GPa)")
    for mass in (2.0, 5.0):
        for v in (0.1, 0.2, 0.3, 0.5, 1.0):
            peak, deep, energy = touchdown(mass, v, False, opt)
            tile, oak, pad = hertz(mass, v, 50e9, 0.25), hertz(mass, v, 1e9, 0.3), padded(mass, v)
            print(f"  {mass:.0f} kg at {v} m/s: engine {peak:.0f} N, {1e3 * deep:.1f} mm deep, blow {energy:.3f} J, "
                  f"shin breaks after {kneels_to_break(energy):.2g}; Hertz on tile {tile[0]:.0f} N {tile[1] / 1e6:.0f} MPa, "
                  f"on oak {oak[0]:.0f} N {oak[1] / 1e6:.0f} MPa; through a 5 mm pad {pad[0]:.0f} N {pad[1] / 1e6:.1f} MPa")
