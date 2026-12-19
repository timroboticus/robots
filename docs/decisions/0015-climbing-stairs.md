# 0015: A network of its own climbs stairs, copied from a teacher that knows the ground

- Status: accepted
- Date: 2026-12-19

## Context

The designers' walking policy knows only flat floors. The humanoid should climb steps of up to 12 cm, steered by
a person or by itself. From hip to ankle it measures about 31 cm.

## Decision

- Climbing is a network of its own (`stairs.bin`), and `mode` 3. The designers' policy stays as it was and does all
  other walking.
- A teacher learns first, with corrections on top of the walking policy. It knows the height of the ground around its
  feet, which the robot can't. A student with only the robot's own senses then copies it.
- The student sees four depth pictures, 0.48 s apart, with the angles of the head in each. It has to remember the step
  under its feet: the camera is blind below 0.3 m. While climbing, the head looks 45° down; any lower, and its own
  chest is in the way.
- The robot begins to climb when the floor ahead in two pictures in a row is higher or lower than the floor close by.
  Comparing the two, and not with a known height, keeps its swaying from looking like a step. It stops 3.5 s after
  the last step that it saw.
- It may use the peak torques while climbing, as for getting up.

## Consequences

- In our simulator, steered straight ahead, on 50 unseen flights of 4 steps of each height, over a landing and down:

  | Steps | Up | Up and down again |
  | --- | --- | --- |
  | 4 cm | 50 of 50 | 50 of 50 |
  | 8 cm | 50 of 50 | 50 of 50 |
  | 10 cm | 50 of 50 | 49 of 50 |
  | 12 cm | 46 of 50 | 40 of 50 |
  | 15 cm | 3 of 50 | 1 of 50 |
  | 18 cm | 0 of 50 | 0 of 50 |

- We aimed for 90% at 12 cm. Up reaches that, the whole trip doesn't.

- By itself it hardly takes the stairs yet: the pilot got onto the platform in 9 of 50 furnished rooms, a simple rule
  that turns away from what is near in 6.
- A false alarm costs little, because this network walks on flat floors too, only slower. Furniture sets it off
  sometimes; an empty flat floor never did in our tests.
- The teacher itself manages 14 cm only half of the time and 18 cm never, so higher steps need a better teacher first.
- Practice has to look like the examination: a student from stairs 4 m wide failed on ours, which are narrower.
- It is the fourth network on the simulated computer, and by far the largest.
