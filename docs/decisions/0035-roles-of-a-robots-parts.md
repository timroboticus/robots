# 0035: Roles of a robot's parts

- Status: accepted
- Date: 2026-12-21

## Context

Code found a robot's parts by its names. Training took the feet as any shape whose name has `ankle_roll`, the
arms as joints that start with `arm`, the head and hands as joints that start with `head_` and `hand_`, a
gripper's pads as `hand_left_palm shape 3` and a knee pad as `knee_left_pad shape 0`, and left and right by
swapping the words. robots-gym's humanoid program took its soles from `leg_left_ankle_roll`, its hands from
`arm_left_hand_link` and offsets typed in, and its head from the last two joints. A gripper was described three
ways: `hand` for an arm, `grippers` in the humanoid's hands, and names in training.

When the hand was redesigned its shapes were numbered anew, and `palm shape 3` became a part 7 cm beside the pad.
Nothing failed. Kneeling was trained toward the wrong point, and table picking (ADR 0034) lost five runs before a
measurement showed it. Many robots are to come, built and named by others; the humanoid is how we find what the
framework lacks.

## Decision

- A robot's file says what its parts are for, in `roles` (`framework::roles::Roles`):
  - `legs` and `arms`, left first: the joints of each, from the body out. A leg has its `foot`, the link whose
    shapes are the sole, and may have a `knee`, the link it kneels on. An arm may have a `hand`.
  - A `hand` is a gripper: the joint that opens it, toward its upper limit, its two `fingers` (links), the place
    and directions of a grip, and its `width`: how far apart the pads are at an angle of its joint. The pads are
    the shapes of the fingers, and of the links welded to them, that grip (`grips` or `pad_m`).
  - `head`: the joints that turn it (`pan`, `tilt`) and the `camera` it carries.
  - Limbs that come in pairs mirror each other joint by joint.
- The framework checks the roles whenever it builds a robot, and refuses one that fails:
  - every joint, link and camera named is there, each joint in one role at most, pairs as long as each other;
  - a foot and a knee have shapes, each finger at least one pad;
  - closed, a hand's pads touch or nearly (under 1 cm apart); open, they are as far apart as its `width` says
    (within 5 mm), and the width at both ends agrees with the body;
  - the joints of a pair turn about mirrored axes;
  - standing as it starts, a robot with legs stands on its feet: their shapes are the lowest.
- The top-level `hand` of an arm becomes `roles: (arms: [(..., hand: ...)])`. The humanoid's `grippers` and the
  palm's offsets in its program go into the roles that its hands add.
- `SimConfig.practice()` exports the roles with the names of the shapes in its MJCF. The GPU practices take feet,
  knees, pads, arms, head and mirrors from there, and robots-gym's programs from the roles.
- A test in training and robots-gym fails on names of a robot's parts written into the code.
- A practice checks its own tests of success (gripped, lifted, fallen) on states set by hand before it trains.

## Consequences

- A robot from elsewhere says once what its parts are for, and is told what is wrong if the body disagrees.
- A redesign that moves or renumbers shapes changes nothing that uses roles; one that breaks a role fails `go-task
  check` of robots-gym.
- Robot files change: those of the arm, LeKiwi, the humanoid and the duck, and those in `examples/`.
- Kneeling (`kneel.bin`) was trained with the wrong pad and is trained again.
