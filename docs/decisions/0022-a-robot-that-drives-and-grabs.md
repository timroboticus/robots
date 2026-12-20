# 0022: A robot that drives and grabs

- Status: accepted
- Date: 2026-12-20

## Context

One robot of ours drives and another one grabs. We want one that does both, that people can build, and that can stand anywhere in a
furnished room.

## Decision

- LeKiwi, the 12 V version: an open design (Apache-2.0) of a base with three omni wheels, made for the SO-101 arm that we have
  ([ADR 0019](0019-a-robot-arm.md)), and supported by LeRobot. Places and sizes are from its CAD model. The masses there are those of solid
  steel, 17 kg in all, so we use those of the parts.
- The back wheel is 142 mm from the middle in the CAD model and 125 mm in LeRobot's program, like the others there. We take the CAD model.
- A roller is a body on a free hinge, made of three spheres that touch the wheel's outline from inside. A part says how many
  rollers there are and how large (`OmniWheel`), and the engine builds them.
- The servos of the wheels are those of the arm in their wheel mode: `by_speed` in the engine's `JointControl`. Their gains there aren't
  published, so they have the arm's.
- An action is three speeds and the six angles of the arm. At most 0.2 m/s and 60 degrees/s, LeRobot's middle setting: at its fast one the
  wheels would have to turn faster than the servos can.
- Odometry comes from the wheels alone, since LeKiwi has no IMU.
- The errand is a script that knows where everything is. It shows that driving and grasping work, not that the robot finds anything.

## Consequences

On a flat floor, 5 s each, after 1 s to get going:

| | Told | Does |
| --- | --- | --- |
| Ahead | 0.200 m/s | 0.199 m/s, no turning |
| Sideways | 0.200 m/s | 0.199 m/s, turns 0.04 degrees/s |
| Turning | 1.050 rad/s | 1.050 rad/s, moves 0.1 mm/s |
| Odometry after 1 m | | off by 4 mm and 0.2 degrees |

Ways to model a roller, in plain MuJoCo 4.2 with the same base. The wheels have a simple speed control there, which costs them 2% of
their speed:

| Roller | Sideways, told 0.200 m/s | Base bobs by | Time per simulated second |
| --- | --- | --- | --- |
| cylinder | 0.053 m/s, turns 13 degrees/s | 1.8 mm | 95 ms |
| capsule | 0.197 m/s, 0.4 degrees/s | 0.4 mm | 18 ms |
| 1 sphere | 0.194 m/s, 0.3 degrees/s | 1.4 mm | 16 ms |
| **3 spheres** | 0.196 m/s, 0.3 degrees/s | 0.2 mm | 22 ms |
| 5 spheres | 0.196 m/s, 0.3 degrees/s | 0.3 mm | 34 ms |

Capsules would do too, but the engine has none. Their ends are also narrower than those of the real rollers.

Processor time per simulated second, one thread, without pictures:

| | Empty arena | Furnished room |
| --- | --- | --- |
| Rover | 11 ms | 30 ms |
| Arm on its table | 6 ms | |
| LeKiwi | 64 ms | 92 ms |

So it runs 11 times faster than real time in a room, on one thread. Its 36 rollers are most of what it costs more than the arm.

- The script brought the block back in 20 of 20 rooms that it had never been in, without touching anything else: 19 s in the middle, 30 s at
  most. These rooms are easy on purpose: the block lies 0.8 to 3 m away, with a straight way to it 0.6 m wide.
- The simulation is too kind to odometry: the real wheels slip more, their rollers have friction, and floors aren't flat.
- Worlds with the other robots are the same to the last bit: both rovers, in wind and in a furnished room, humanoid and arm, three seeds
  each, 60 steps.
- Estimated: mass of the wheels (190 g) and of prints, cables and screws, largest current and resistance of the battery, gains of the
  wheel mode, mass and colours of the cameras, friction of the rollers.
- Not modelled: friction in the rollers' bearings, the 0.5 s after which LeRobot stops the wheels without a command, the power that the
  cameras take, and what ADR 0019 lists for the arm.
- Not tried: rugs, sills and slopes, training, and the errand with cameras.
