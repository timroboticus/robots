"""Rolling friction in MuJoCo: a baseball on carpet (1 mm), soft versus with the no-slip projection."""
import mujoco, numpy as np, sys
def run(roll, noslip=0, impratio=1, solref="0.02 1", cone="elliptic", ang=0.858):
    xml=f"""<mujoco><option timestep="{1/960}" integrator="implicitfast" cone="{cone}" impratio="{impratio}" noslip_iterations="{noslip}"/>
    <worldbody><geom type="box" size="1 1 0.05" euler="0 {ang} 0" friction="0.8 0.005 {roll}" condim="6" solref="{solref}"/>
    <body pos="0 0 0.0875"><freejoint/><geom type="sphere" size="0.037" mass="0.145" friction="0.5 0.005 0.0001"/></body></worldbody></mujoco>"""
    m=mujoco.MjModel.from_xml_string(xml); d=mujoco.MjData(m)
    mujoco.mj_forward(m,d); p0=d.qpos[:3].copy()
    for _ in range(1920): mujoco.mj_step(m,d)
    return np.linalg.norm(d.qpos[:3]-p0)
for kw in [dict(roll=0.0001),dict(roll=0.001),dict(roll=0.001,impratio=10),dict(roll=0.001,noslip=5),dict(roll=0.001,cone="pyramidal"),dict(roll=0.001,solref="0.004 1"),dict(roll=0.003)]:
    print(kw, run(**kw))
import math
for t in [0.005,0.01,0.015]:
    a=math.degrees(math.atan(t))
    print(t, run(0.0001,ang=a), run(0.001,ang=a))

def run_flat(roll, noslip=0, impratio=1):
    xml=f"""<mujoco><option timestep="{1/960}" integrator="implicitfast" cone="elliptic" impratio="{impratio}" noslip_iterations="{noslip}"/>
    <worldbody><geom type="box" size="5 5 0.05" friction="0.8 0.005 {roll}" condim="6"/>
    <body pos="-3 0 0.0875"><freejoint/><geom type="sphere" size="0.037" mass="0.145" friction="0.5 0.005 0.0001"/></body></worldbody></mujoco>"""
    m=mujoco.MjModel.from_xml_string(xml); d=mujoco.MjData(m)
    d.qvel[0]=1.0; d.qvel[4]=1.0/0.037
    p0=d.qpos[:3].copy()
    for i in range(960*20):
        mujoco.mj_step(m,d)
        if np.linalg.norm(d.qvel[:3])<1e-3: break
    return np.linalg.norm(d.qpos[:2]-p0[:2]), i/960
for kw in [dict(roll=0.001),dict(roll=0.001,impratio=10,noslip=5)]:
    print("flat from 1 m/s:", kw, run_flat(**kw))
