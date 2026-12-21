"""A slip clutch as a MuJoCo tendon with dry friction between a servo horn (with the motor's reflected inertia) and a jaw."""
import mujoco, numpy as np
def make(noslip, slip=0.5, solref="0.00208 1"):
    xml=f"""<mujoco><option timestep="{1/960}" integrator="implicitfast" cone="elliptic" noslip_iterations="{noslip}" gravity="0 0 0"/>
    <worldbody>
      <body name="horn"><joint name="horn" type="hinge" axis="0 0 1" armature="0.05" frictionloss="0.1"/>
        <inertial pos="0 0 0" mass="0.005" diaginertia="1e-7 1e-7 1e-7"/></body>
      <body name="jaw"><joint name="jaw" type="hinge" axis="0 0 1"/>
        <geom type="box" size="0.05 0.01 0.01" pos="0.05 0 0" mass="0.05" contype="0" conaffinity="0"/></body>
    </worldbody>
    <tendon><fixed name="clutch" frictionloss="{slip}" solreffriction="{solref}" solimpfriction="0.9999 0.9999 0.001 0.5 2"><joint joint="jaw" coef="1"/><joint joint="horn" coef="-1"/></fixed></tendon>
    <actuator><motor name="m" joint="horn"/></actuator></mujoco>"""
    m=mujoco.MjModel.from_xml_string(xml); return m, mujoco.MjData(m)
for noslip in [0,5]:
  for tq in [0.3,0.45,0.6,1.0]:
    m,d=make(noslip)
    # servo holds horn at 0 with PD; external torque on jaw
    for i in range(960):
        d.ctrl[0]= -50*d.qpos[0]-1*d.qvel[0]
        d.qfrc_applied[1]=tq
        mujoco.mj_step(m,d)
    print(f"noslip {noslip} torque {tq}: jaw {d.qpos[1]:.4f} horn {d.qpos[0]:.4f} rad, clutch torque on horn {d.qfrc_constraint[0]:.3f}")
