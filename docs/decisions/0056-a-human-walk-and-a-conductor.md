# 0056: The humanoid walks like a human, and a conductor chooses among networks

- Status: proposed
- Date: 2026-12-23

## Context

The humanoid crossed seven kinds of station with one network (ADR 0054), with bent knees and quick small steps, and on a
body without hands. We wanted a human walk, many more arenas, crouching, leaping and picking up, in `examples/humanoid`,
with the real motors and few changes to the modules.

## Decision

- **Arenas** live in the example (`src/arenas/`), each from a seed and a level from 0 to 1. The practice reads the same
  layouts from a file (`--export`), so a station is written once. The end wall stands 2 m behind the course.
- **Several networks, all with the inputs of `agility.bin`,** on the body with hands: `human` (even floor), `terrain`,
  `crouch`, `jump`. A conductor picks one by the station ahead, never changes inside a station, and lets the robot stand
  0.8 s when `walk` hands over. It reads the arena as a map, which the robot doesn't have.
- **A human look by reward, without motion capture:** hip, knee and ankle near published curves for the speed, steps on a
  human's clock, a straight knee under the trunk, arms against the legs. The clock starts again when a foot lands,
  otherwise a student can't feel it and loses the rhythm.
- **Students learn eight times as many steps per round,** drive alone from 5 % of the time, and weigh moments near an edge
  three times. The old students lost most in the copying, not between the simulators.
- **Picking up is a script** that holds the forearm near the body and closes the jaw gently. The learned pickup leaned on
  the table, because the walk falls with an arm held out.
- **After a fall it gets up and goes on.** In the exam a fall still means not passed.
- Modules: `Legged::with_hands` and `Orders` (robots-gym); a practice may be a class outside `training`; new options of
  `copy_stairs`; boxes moved far are solid in plain MuJoCo (training).

## Consequences

In our simulator, 29 arenas, 50 seeds each that nothing was tuned on, at 0.8 m/s, passed without a fall:

| Difficulty | 0.5 | 0.75 | 1 | All |
| --- | --- | --- | --- | --- |
| `agility.bin` alone, of 1450 | 1129 | 896 | 685 | 2710 of 4350 |
| Conductor, of 1450 | 1408 | 1341 | 1111 | 3860 of 4350 |

The conductor won 1198 tries that `agility` lost, and lost 48 that it won. Where it differs most, of 50:

| | 0.5 | 0.75 | 1 |
| --- | --- | --- | --- |
| Stairs (up to 9.5, 12, 15 cm) | 0 → 49 | 0 → 17 | 0 → 0 |
| Kerbs | 40 → 50 | 15 → 50 | 4 → 44 |
| Gaps | 7 → 50 | 6 → 46 | 2 → 47 |
| One leap (up to 45 cm) | 7 → 48 | 3 → 47 | 0 → 44 |
| Hurdles | 46 → 47 | 28 → 47 | 8 → 27 |
| Low bars | 49 → 50 | 7 → 50 | 0 → 50 |
| Playground, ten stations | 6 → 21 | 0 → 11 | 0 → 0 |

All arenas are in the example's README. It fell in 327 tries, got up in 261 of them, and 97 then reached the end. Parts
broke 3.2 times per 100 m with falls (`agility` 4.0). The hottest motor had 56 °C (76).

The walk on flat floor, 24 robots at each of 0.4 / 0.7 / 1.0 m/s:

| | `agility.bin` | `human.bin` | A human of its size |
| --- | --- | --- | --- |
| Strides a second | 1.5 / 2.2 / 2.4 | 1.2 / 1.6 / 1.8 | 1.1 / 1.4 / 1.6 |
| Knee with the trunk over the leg | 27 / 23 / 32° | 5 / 4 / 5° | about 5° |
| Knee when the foot lands | 30 / 42 / 50° | 15 / 22 / 28° | about 5° |
| Knee, off the human curve | 18 / 23 / 28° | 7 / 11 / 13° | |
| Energy, J per kg and m | 4.6 / 4.1 / 4.1 | 2.5 / 3.0 / 3.2 | |
| Leans ahead | 4 / 4 / 2° | 9 / 8 / 6° | 3 to 5° |

At the warehouse it puts the parcel within 5 cm of its mark in 46, 47 and 41 of 50 tries.

What the motors allow, measured: the top at 0.93 m of 1.00 m in a walking crouch, and 1.5 cm for a hop on the spot. So it
leaps with a run-up, in the air for about 0.18 s, and does not hop.

What failed or is open:

- **It doesn't run.** At 1.6 m/s it is in the air 5 to 8 % of the time.
- Only `walk` bears an arm held out; `human`, `terrain` and `agility` fall. So it carries nothing over stairs or kerbs. A
  practice with the arms in random poses is next.
- Stairs of 15 cm: never. Stones, zigzag and strong side wind at difficulty 1: hardly ever.
- **Something breaks in 283 of 1450 tries at difficulty 1,** nearly always an ankle. In five breaks that we traced, the joint had just left its
  stop: the engine's 10 ms mean of the gear's load goes on filling while the stop carries the load. Whether the gear is
  spared there depends on where the stop is, in the bracket or in the servo, and the catalog doesn't say. The limit of
  16 N·m is an estimate too. Damage has no effect on the robot in the exam.
- The open jaw stands 0.10 rad past its end after a hard press, and a parcel slides out of the hand slowly on long ways
  (3 or 4 of 24). Neither cause is known.
- A wall right behind the last hurdle made `terrain` fall: it had never seen one there.
- Standing on one leg: not learnt. In 10 minutes it learnt to keep both feet down. Paying for the trunk over the standing
  foot, and starting some robots on one leg, is untried.
