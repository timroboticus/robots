# 0033: A steady head that looks at things

- Status: accepted
- Date: 2026-12-21

## Context

Driving the humanoid by its camera alone (2026-12-21, kitchen 3), the user and Claude found that the head was
hardly used: the cleaning rule never moved it, as it reads the room as it truly is. Looking down, the chest filled a
third of the picture at the tilt servo's lowest. The user asked for a stabilizer for the camera and for it to track
things.

## Decision

- **Head 4 cm further ahead.** The tilt servo sits on a longer holder, 4 cm ahead of the pan axis, and the guard's
  frame reaches 4.5 cm further forward to cover it. At every tilt nothing of the robot is in the picture (35 % before at
  60° down).
- **Stiffer head servos.** The XM430's gears hold about 0.27 N·m of friction: at the factory's Position P Gain (800,
  about 19 N·m/rad) and our 10 N·m/rad, a command under about 4° didn't move it. The P gain is now 2550 (60 N·m/rad,
  within its 16383), the torque limit still 1 N·m.
- **Steadying, in the program on the computer (`walker.rs`).** While the operator aims the head, it aims from level
  and from a heading without the trunk's sway, given the trunk's tilt from the IMU and predicted 40 ms ahead from the
  gyro (70 ms was worse). Walking straight at 0.4 m/s the camera sways 0.19° up and down and 0.45° sideways instead
  of 0.37° and 1.28°; at 0.8 m/s 0.45° and 0.56° instead of 0.73° and 1.44°.
- **Looking at a place.** Four more action numbers: keep the camera on a place given from the trunk, held in the
  robot's own reckoning (gyro and asked speed). The cleaning rule looks at what it works on.

Not chosen: a brushless gimbal with its own controller and an IMU on the camera, as camera stabilizers are built. It
would steady the fast jolts of each step and the roll too, but the engine lets only the computer's program command
joint drives, and the program runs at 25 Hz. That needs a change to the engine first.

## Consequences

- The picture still jolts at each step (about 11 mrad per frame sideways) and rolls with the trunk.
- Reckoning drifts with the walk: a place held for long slides off. Seeing it again in the picture would fix that;
  nothing does yet.
- The humanoid's action has 29 numbers with hands. The walking network practised on the new head (ADR 0018,
  amendment).
