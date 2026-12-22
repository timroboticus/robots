# 0032: Cleaning on spoken tasks

- Status: accepted
- Date: 2026-12-21

## Context

An operator tells the humanoid what to clean (`robots_gym.operator`). The rooms come from recipes
(ADR 0029). The humanoid has jaw grippers and knee pads (ADR 0028). Kneeling is still being
trained (ADR 0031). We wanted cleaning to work end to end before any of its skills are trained.

## Decision

- `WorldConfig(clean=True)` makes a room to clean. It adds a bench by a wall with two tools:
  - a cordless stick vacuum: 1.5 kg, 50 air watts, 54 Wh for 20 minutes, a 0.2 l bin, and a
    0.6 m wand with the engine's `Nozzle` (10 l/s at 120 W). It glides on its head (μ 0.25).
    The robot would push it while standing, in overlapping strokes.
  - a microfibre cloth: a 10 × 7.5 cm pad of 36 g with the engine's `Wiper`. It holds 5 g.
    It is clipped under a printed ABS holder (20 g) with a rib on top, 6 × 4 × 2.5 cm, that a
    jaw closes across. Held by its edge instead, one jaw sits between the cloth and the table.
- A rule does the tasks, with no training. It is `robots_gym.clean.CleanRule`.
  - It reads the truth from `signals["true_room"]`: things, furniture, handles and its own
    trunk. A real robot would need its camera and a map of the room for the same.
  - It checks every grip with what the gripper measures: `hand_width_m` above 2.5 cm and
    `hand_load_nm` above 0.05. It tries three times, then reports.
  - It answers the operator: done, can't find, can't reach, too heavy, or need help.
- The arms' kinematics run in Python (`robots_gym.reach`). It uses damped least squares on the
  arm's forward model from the simulator. One solve takes about 15 ms.
  - The arms sag under gravity: the shoulder sits 0.13 to 0.2 rad below its command. An integral
    term adds up to 0.4 rad. In an open room the hand then lands within 2 to 3 cm.
- Moving about: A* on a 5 cm grid of free floor, kept 0.42 m clear. The hands hang 0.35 m to
  each side. The robot walks on while it turns, because its walk hardly turns on the spot.
- In a room to clean, the walker doesn't climb. Edges of furniture looked like steps to it.
- Grasps by shape (`robots_gym.grasp`), from the thing's size, turn and kind:
  - plates: under the lip at the edge nearest the robot, the fixed jaw below, closing up and
    down;
  - bowls: by the rim at one side, one jaw inside;
  - cups: by the body when the handle points away, by the handle when it points at the robot;
  - the rest: across a level side of 1 to 9.3 cm, the fingers within 60° of ahead;
  - light things (under 1.5 kg, up to 45 cm wide): squeezed between both hands.
  - Where a table is high, the fingers tilt up (up to 25°) and the grip rises so the palm
    clears the top.
- In a room to clean the arms may use their peak torque while told (the shoulder sits at its
  4 N·m limit holding the arm out at table height).
- `WorldConfig(rig=...)` bolts the trunk where it would stand before a table with one thing,
  the tools, an open door or an open drawer. Then grasps are measured without the walk.
- Doors and drawers are pushed shut with the closed hand from in front of the face, outside the
  wedge a door's leaf sweeps. When one arm can't get further, the other takes over.
- Floor things: it kneels (ADR 0031, `kneel.bin`) beside them, the hand on their side. The
  standing program's reach with the hand pointing down (mode 5) is wired in as a last try for
  tables, but off (`CleanRule.from_above`): it fell in 3 of 20 rooms and got nothing.

## What we measured

On this computer, without the graphics card.

- Its hands reach table height only 0.38 to 0.53 m ahead of its middle. Its fingers stick out
  5 cm more. So it stands 0.56 m from the edge and steps in to 0.31 m. With its walk that was
  coarse (the smallest push moves it 2 to 16 cm); now it steps with `step.bin`.
- Standing with one arm raised ahead and held there for 10 s, slowly, it fell in 0 of 32
  trials (4 poses, 8 rooms). Raised sideways, then with the forearm up near the body, it fell in
  6 of 6: that way is gone.
- Grasps in the rig (trunk bolted, the thing 10 to 20 cm in from the edge of a table 0.5 to
  0.78 m high, 6 tables, each grasp that fits tried once):

  | Thing | Held | How |
  | --- | --- | --- |
  | side plate | 0 of 6 | lip out of reach (3), missed (2), slipped (1) |
  | cereal bowl | 1 of 6 | by the rim, the 0.5 m table |
  | book | 1 of 6 | across its 5 cm, the 0.5 m table |
  | mug | 2 of 6 | by the handle, tables of 0.5 and 0.66 m |
  | knife | 0 of 6 | 1.6 cm high: the pads can't get low enough |
  | mouse, apple | 0 of 12 | wider than 9.3 cm the way it faces |
  | teddy bear | 3 of 6 | two hands |
  | dish towel | 0 of 6 | two hands slip |

  Tables above about 0.62 m are near shoulder height for this 0.8 m robot: the fingers must
  tilt up and the joints sit at their limits. Nearly all that it holds, it holds from the 0.5 m
  table. Reaching from above while standing still (mode 5, trunk bolted) got none of these.
- Tools in the rig: it takes the cloth by its holder's rib 3 of 3 and wipes the bench in rows
  for 2 minutes. It took 72 to 199 specks of 2000 to 3700 off the bench (2.7 to 6 %), 7 to 69
  mg. The contact force on the cloth reads 3 to 4 kPa, but that counts the jaws' squeeze too.
  The vacuum: 0 of 3. Its wand is held 0.9 m up; the open jaw pushes it along instead of
  closing on it.
- Doors and drawers in the rig, pushing shut with the closed hand: 4 of 6 doors (open 0.56 to
  1.32 rad), 3 of 6 drawers (out 0.13 to 0.22 m). The rest it pushes partly, or a drawer catches
  the hand and comes out again.
- Simple rooms (`clean=True` without a recipe): 60 of 60 build (4 sizes, 15 seeds), from 25 of
  60. The first table goes against a wall when it has no space all around.
- Kneeling for a book on the floor: the hand stops 6 to 7 cm above the floor, told the floor;
  it doesn't close on it.
- Exam: 20 rooms from recipes (living, kitchen, bedroom, child, office; mess 2), scripted
  operator, at most 900 s each. Score: tidy, dirt and doors as the operator wants them; most
  of it was so at the start.
  - Before grasps by shape: 89 tasks, none done, score 0.42, no falls, 474 s simulated.
  - Now, with kneeling, walking with `legs.bin` and stepping off: 87 tasks, 1 done (a
    cupboard shut), score 0.42, 2467 s simulated. It fell in 6 rooms: 4 walking (after kneeling
    or reaching), 1 kneeling, 1 reaching.

    | Kind | Tasks | How they ended |
    | --- | --- | --- |
    | put, put away, pick up, tidy | 54 | 34 need help, 20 can't reach |
    | close | 10 | 1 done, 5 can't reach, 2 need help, 2 can't find |
    | vacuum | 19 | need help (can't vacuum yet) |
    | wipe | 4 | can't reach the cloth |

    Most of the things to tidy are on the floor (kneeling doesn't get them) or clothes and
    cushions (two hands); those on tables are mostly out of reach or on counters.
  - With the network that walks with held arms (`legs-arms-1`), 9 rooms fell, 5 walking; it is
    used no more. With steps of `step.bin` to furniture (up to 20 cm, or 8 cm), it fell
    stepping in 4 of 11 rooms, and in 3 of 4: stepping is off (`CleanRule.stepping`).

- Picking alone, simple rooms with 2 to 5 things on tables, 15 seeds: 51 tasks, none done. 41
  ended in "can't reach" (no pose found after stepping in, or the thing on the floor), 10 in
  "can't hold". It fell in 3 of 13 rooms. Once the hand got above a mug and closed on it, but the
  mug had been pushed away when the robot stepped in.
- Doors and drawers: pushing a drawer shut, the hand stops 3 to 4 cm short of the front and
  doesn't move it; a step to lean in didn't help.
- Most tasks never start: the gripper opens 10 cm and holds 3.5 to 9.8 cm across. Plates, bowls,
  books, paper, cushions, forks and mugs with handles don't fit. Clothes need two hands.
- Speed of the exam, 4 rooms at once while the processor was held under 70 °C: 0.26 to 0.39 s
  of processor time per simulated second, all of the rule (its arm solves in Python) and the
  simulation together. Earlier, `taskset -c 0-3`, humanoid with hands:

  | Room | × real time |
  | --- | --- |
  | simple room, 10^5 specks, walking | 6.7 |
  | simple room, 10^5 specks, the rule working | 5.7 |
  | living room from its recipe, mess 2 | 4.0 |
  | kitchen from its recipe, mess 3 | 7.4 |

- Every world without `clean` is bit-identical: rover, rover in a storm, humanoid, humanoid with
  hands, duck, arm, LeKiwi and a furnished humanoid room, 60 steps, seeds 3, 17 and 101 (again
  after grasps, the rig and peak torque, against the kneeling and standing commit they build on).

## Consequences

- The robot and the vacuum's wand walked through a kitchen table (kitchen 3, user, 2026-12-21): contacts were too
  soft. Fixed with hard contacts and a walking network that practised on them; the exam now finds no solid shapes
  inside each other, and falls in 7 of 20 rooms. See [the cleaning audit, section 13](../physics/cleaning-audit.md).
- The conversation, the room and the rule work together in `go-task room:clean`. Without a
  window, `examples/clean_room.py --exam 20` gives the numbers above.
- The rule is a baseline, not a solution. What it needs next:
  - Standing still and stepping (ADR 0031) are in: it steps the last 25 cm to furniture and
    steps in to a table with `step.bin`. Reaching with the hand pointing down while standing
    still is off until it holds the body upright with the arm out.
  - Kneeling (ADR 0031) must bring the hand to the floor: it stops 6 to 7 cm above it, and
    most floor things are lower than that.
  - Tables above 0.62 m: the arms need the trunk higher, or a lean that holds.
  - Thin things (cutlery, phones, paper) need fingers that point down or a scoop; plates need
    a surer lip grasp; clothes and towels need two hands that pinch, not squeeze.
  - The vacuum needs its wand held lower, or a handle the jaw closes around; the rule says it
    can't vacuum yet.
- The room generator gives the rule all it uses: furniture with `top_m`, homes with a spot, doors
  and drawers with handles, opening forces and limits. Handles must stay 0.12 to 0.90 m high.
  Things are held best 10 to 20 cm in from an edge of a top 0.5 m or lower, with one level
  side of 1 to 9.3 cm, cups with handles, bowls with a rim. A bench for the tools must have
  free floor 0.65 m in front of it.
