# 0054: One network for hurdles, gaps, slabs, boxes, ramps, a beam and sprints

- Status: proposed
- Date: 2026-12-23

## Context

The humanoid walked at 0.9 m/s and climbed stairs. It should run, jump and cross uneven ground, with the motors that it has.

## Decision

- A lane of seven stations (`WorldConfig.ninja`, `ninja.rs` in robots-gym), whose difficulty goes from 0 to 1.
- One network (`agility.bin`) for all of them, with the inputs of `stairs.bin`: the robot's own senses and four depth pictures.
- A teacher that knows the ground goes on from the teacher for stairs, for 48 minutes. A student copies it for 26 minutes,
  and for 12 more with most robots on what it did worst (`[env.shares]`).
- Peak torques, as for climbing: 12 and 8 N·m.
- A rule steers it along the lane. It knows where the robot is, which the robot doesn't.

## Consequences

In our simulator, without a fall, 50 tries at each station and 20 whole courses of about 31 m. We chose between two students
on other courses:

| Difficulty | 0.5 | 0.75 | 1 |
| --- | --- | --- | --- |
| Sprint, asked for 1.5 m/s | 50 | 50 | 50 |
| Hurdles (7, 9.5, 12 cm) | 49 | 41 | 22 |
| Slabs (up to 3, 4.5, 6 cm; 4, 6, 8°) | 50 | 50 | 48 |
| Boxes (10, 13, 16 cm) | 50 | 45 | 24 |
| Gaps (17, 24, 30 cm) | 41 | 37 | 20 |
| Ramps (9, 12, 15°) | 50 | 50 | 50 |
| Beam (36, 29, 22 cm) | 50 | 50 | 50 |
| Whole course, of 20 | 18 | 11 | 1 |

- Before, with `legs.bin` and `stairs.bin`, none of 4 whole courses at 0.5 went well: it fell at the hurdles.
- It sprints at 1.5 m/s, but is in the air for only about 0.03 s at a time then: hardly a run. On boxes and gaps the longest
  flights are about 0.1 s, once 0.17 s at a hurdle. A rough estimate gives these motors 1 to 3 cm of jump from standing.
- Gaps on their own go worse than within a course: at 0.5 we saw the falls on the first step, 1 m from a standing start.
- Heat and damage at these torques haven't been examined, and gaps are crossed rather than jumped.
- The stations are written twice, in `ninja.rs` and in `agility.py` in training: change both.
- The slabs and ramps reach into the floor. The audit leaves out pairs of fixed parts there.
