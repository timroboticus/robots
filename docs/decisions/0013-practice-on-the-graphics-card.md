# 0013: Robots with joints practise on the graphics card, and our simulator judges them

- Status: accepted
- Date: 2026-12-19

## Context

The humanoid should get up after a fall and find its way through rooms. Our simulator manages about 7,000
decisions per second for it on a Ryzen 7 7800X3D, too few to learn this within an hour or two.

## Decision

- Practice runs in MuJoCo Warp, MuJoCo's version for NVIDIA cards: 43,000 decisions per second at our own 960 Hz
  with 4096 lying robots on an RTX 4070 Ti, and 141,000 at 240 Hz. PPO comes from rsl-rl.
- Our engine exports the robot (`export_mjcf`), so there is one description of it. MuJoCo's own position servos
  stand in for our motors and drives.
- Robots there differ in friction, mass, strength and delays, because the result has to work elsewhere.
- What counts is the examination in our simulator, on falls and rooms that were never practised.
- The networks are three programs on one simulated computer: walking (the designers'), getting up, and a pilot.
  Each is small, can be trained alone, and the walking policy stays as it was.
- Getting up may use 12 and 8 N·m per motor. Holding a deep squat alone takes 5.9, and walking is limited to 4 and 6.
- Plain practice never found a way up. A direct search for movements did, which the network first copies and then
  improves. We chose this over lifting the robot with an invisible hand at first, which is common.

## Consequences

- In our simulator it stood within 10 s after 197 of 200 unseen falls, typically in 1.3 to 2.3 s. In 50 unseen
  furnished rooms it visited 80% of the floor, and 73% in 50 more; a simple rule managed 60% and 59%, with
  almost three times as many touches.
- It still falls about once in 5 minutes of roaming, and after 3 of 20 falls in rooms it wasn't up again by the end.
- A second simulator to keep alike. If the robot's file changes, export it and examine the networks again.
- Training needs an NVIDIA card; using the networks doesn't.
- The peak torques are short: per fall, the busiest joint (hip roll) is above its walking limit for 1.6 s, and for 2.9 s in the
  worst 5%, measured on the graphics card. The designers held the 6512 motor at 20 N·m; for the 5010, 8 N·m is an
  estimate. Motor heat is not simulated.
- Flat floors only. The depth camera is blind below 0.3 m and behind the robot.
- It shows what works in simulation, not on the real robot.
