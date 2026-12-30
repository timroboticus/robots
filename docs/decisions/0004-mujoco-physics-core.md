# 0004: MuJoCo as the physics core

- Status: accepted; how MuJoCo is linked, and its version, superseded by 0063
- Date: 2026-12-18
- Supersedes: the physics choice in 0002 (avian3d) and the engine-simulated wheels in 0003

## Context

The parts-built rover has both wheels at the back of its plate and its center of mass ahead of
them, so it must rest on its caster or tip onto its nose. In the avian3d build it stood level on
a caster ball welded to nothing, 3 cm under the plate. That was a hidden support. The wheels
were also a shortcut: the engine simulated their spin and grip on the chassis body, because
avian's XPBD joints crept and jittered with real mass ratios (9 g wheels on a 230 g body).

The platform will build humanoids: 20–30 jointed bodies, light feet and hands, stiff
motor-driven joints, many contacts. They have to run faster than real time on a personal
computer (Ryzen 7800X3D, RTX 4070 Ti). Shortcuts and hidden supports would not carry over.

Options: avian3d with workarounds (no fix for the mass ratio problem), Rapier multibody joints
(reduced coordinates, but less proven for articulated control), and MuJoCo (reduced coordinates,
soft contacts, the standard for robot learning, including humanoids).

## Decision

- Use MuJoCo 3.17 through mujoco-rs 7.2 (`download-static-mujoco`). It is downloaded at build
  time, pinned by SHA-256 hashes, and linked statically, so nothing has to be installed and no
  environment variables are needed in the devcontainer, on CI or on a laptop.
- Bevy stays the app, ECS, scheduler and renderer. Engine's `scene` describes what is simulated
  as trees of bodies (`BodyDef`) on real joints (fixed, free, hinge, ball) made of geoms with
  real masses and materials. The engine compiles every spawned tree and static geom into one
  MuJoCo model, and recompiles (keeping joint state) when more are spawned.
- MuJoCo is Z-up. Every public API stays Bevy's Y-up with forward −Z; the conversion lives in
  one engine module.
- Physics runs at 960 Hz: 16 steps per 60 Hz fixed update, with the implicit-fast integrator and
  elliptic friction cones. Circuits run inside each step: sensors, firmware, then DC-motor torque
  from the joint speed.
- A motor is a torque actuator on a hinge. Its rotor inertia times gear ratio² is the joint's
  armature and its friction torque is the joint's frictionloss, which is what those MuJoCo
  quantities model.
- IMUs are MuJoCo accelerometer and gyro sensors with our datasheet noise, rate and range on top.
  Range sensors are cones of MuJoCo ray casts that ignore the robot's own bodies.
- Robots are spawned slightly above the ground and settle; every support is a real part.

## Consequences

- The rover rests level on a real Pololu ball caster (standoff, housing, rolling steel ball).
  Without it, it tips onto its nose (-18.4°, the angle its geometry gives). Both are tests.
- About 26 µs per physics step for the rover in a release build, including Bevy and the
  circuit. That is about 40× faster than real time on one core, leaving headroom for humanoids.
- Contacts are soft: restitution is no longer modelled, and friction combines by taking the
  higher of the two materials (documented on `MaterialSpec`).
- Known open item: in fast pivots (above about 4 rad/s yaw), the rover's tires reach their
  traction limit and the inner wheel chatters. That gives IMU spikes up to the ±2 g range. It
  remains to check how much of this is physical and how much comes from MuJoCo's soft contacts
  (per-material contact stiffness, a tire model).
- The kinematic diff-drive robot (`DriveCommand`) is removed. Robots are only built from parts
  and controlled through firmware and `Radio`.
- Any new mechanism must be built from bodies, joints and geoms, never from forces applied by
  hand.
