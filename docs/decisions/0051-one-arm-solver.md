# 0051: One solver for every arm

- Status: accepted
- Date: 2026-12-22

## Context

The arms' inverse kinematics existed twice. Rust's `Arm::reach` (robots-gym) put the place first and moved the
SO-101, LeKiwi's arm, the viewer and the humanoid's standing reach. Python's `robots_gym.reach.Arms.solve` moved the
humanoid's hands for the cleaning rule. It weighed place against direction, kept the joints off their ends, let the jaw
close either way and tried several start poses. The humanoid's start poses were also written twice, in `stance.rs` and
in Python.

## Decision

- One solver, in Rust: `Arm::reach_with(angles, goal, &Reach)`, for every arm as the robot's roles describe it.
  The place counts first, then the direction.
- `Reach` holds the settings that only the Python solver had. `margin_rad` keeps the joints that far from their ends,
  as long as the hand still gets to the place. `either_way` lets the jaw close against `across` too. `starts` are more
  poses to start the search from. The search stops at the first start that gets within 1 mm. Otherwise it keeps the
  result that is within 1 cm and points best, or else the nearest one.
- The default `Reach` is the old `Arm::reach`, bit for bit.
- A robot's arm carries its own start poses (`Arm::starts`). The humanoid's are one list of left arms held out,
  mirrored for the right. Its standing reach and the cleaning rule both start from them.
- Python: `SimConfig.reach(..., side=, margin_rad=, either_way=, starts=)` returns the angles and how far from the
  place the hand stays. `SimConfig.hand_starts_rad` gives the humanoid's start poses. `arm_reach` and `reach.Arms`
  are gone.

## Consequences

- The arm, LeKiwi, the viewer and the humanoid's standing reach behave as before. The cleaning rule's moves change a
  little: the place now counts strictly first, and it starts from the standing reach's poses.
- Solving takes about a tenth of the time of the Python solver (0.3 against 3 ms), which computed every derivative
  through a call into Rust.
- The humanoid's kneeling solver (`kneel.rs`) stays apart. It brings the hand to a thing in the frame of a foot,
  through the whole skeleton, with the body kneeling, so it is not an arm on a base.
- Known issue, the cleaning reach is alpha. Over 200 rooms of the cleaning exam (seeds 0 to 199, scripted operator),
  it falls while reaching as often as before (13 against 13), but those falls break a part more often: 10 against 3
  rooms (5.0 % [2.8, 9.0] against 1.5 % [0.5, 4.3], Wilson 95 %). Rooms with a broken part: 63 against 53. Falls overall:
  88 against 91, tasks done 17 against 17, mean score 0.376 against 0.375. At such falls the reaching arm often has
  joints at their ends. The rule now treats a place that needs a joint at its end as out of reach, which didn't change
  this much.
