"""MuJoCo settings as our engine compiles a world (modules/engine/src/sim.rs, MuJoCo 3.17): 960 Hz,
implicit-fast, elliptic cones, friction [mu, 0.005, 0.0001] on every geom, and for shapes marked
`grips` condim 4, solimp 0.998 and solmix 1000, with impratio 10 in the whole world."""

import mujoco as mj

HZ = 960.0


def option(grips: bool) -> str:
    impratio = ' impratio="10"' if grips else ""
    return f'<option timestep="{1 / HZ}" integrator="implicitfast" cone="elliptic"{impratio}/>'


def friction(mu: float) -> str:
    return f'friction="{mu} 0.005 0.0001"'


GRIP = 'condim="4" solimp="0.998 0.998 0.001 0.5 2" solmix="1000"'


def model(xml: str) -> tuple[mj.MjModel, mj.MjData]:
    m = mj.MjModel.from_xml_string(xml)
    return m, mj.MjData(m)
