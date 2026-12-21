# 0032: Cleaning on spoken tasks

- Status: proposed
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

## What we measured

On this computer, without the graphics card.

- Its hands reach table height only 0.38 to 0.53 m ahead of its middle. Its fingers stick out
  5 cm more. So it stands 0.56 m from the edge, raises the hand in front of the edge, and steps
  in. Stepping in is coarse: the smallest push of its walk moves it 2 to 16 cm.
- Standing with one arm raised ahead and held there for 10 s, slowly, it fell in 0 of 32
  trials (4 poses, 8 rooms). Raised sideways, then with the forearm up near the body, it fell in
  6 of 6: that way is gone.
- Exam: 20 rooms from recipes (living, kitchen, bedroom, child, office; mess 2), scripted
  operator, at most 900 s each. 89 tasks, none done. Score 0.42 (tidy, dirt and doors
  as the operator wants them; most of it was so at the start). No falls, no damage. 474 s
  simulated in all.

  | Kind | Tasks | How they ended |
  | --- | --- | --- |
  | put, put away, pick up, tidy | 56 | 47 need help, 9 can't reach |
  | close | 10 | 4 need help, 4 can't reach, 2 can't find |
  | vacuum, wipe | 23 | need help (not done yet) |

- Picking alone, simple rooms with 2 to 5 things on tables, 15 seeds: 51 tasks, none done. 41
  ended in "can't reach" (no pose found after stepping in, or the thing on the floor), 10 in
  "can't hold". It fell in 3 of 13 rooms. Once the hand got above a mug and closed on it, but the
  mug had been pushed away when the robot stepped in.
- Doors and drawers: pushing a drawer shut, the hand stops 3 to 4 cm short of the front and
  doesn't move it; a step to lean in didn't help.
- Most tasks never start: the gripper opens 10 cm and holds 3.5 to 9.8 cm across. Plates, bowls,
  books, paper, cushions, forks and mugs with handles don't fit. Clothes need two hands.
- Speed, `taskset -c 0-3`, humanoid with hands:

  | Room | × real time |
  | --- | --- |
  | simple room, 10^5 specks, walking | 6.7 |
  | simple room, 10^5 specks, the rule working | 5.7 |
  | living room from its recipe, mess 2 | 4.0 |
  | kitchen from its recipe, mess 3 | 7.4 |

- Every world without `clean` is bit-identical: rover, rover in a storm, humanoid, humanoid with
  hands, duck, arm, LeKiwi and a furnished humanoid room, 60 steps, seeds 3, 17 and 101.

## Consequences

- The conversation, the room and the rule work together in `go-task room:clean`. Without a
  window, `examples/clean_room.py --exam 20` gives the numbers above.
- The rule is a baseline, not a solution. What it needs next:
  - A trained standing policy that holds the body still to a few centimetres while the arms
    work, and steps in by a set distance. The walking policy can't do that.
  - Kneeling (ADR 0031): floor picks call it through the 4 kneel numbers of the action. Until
    then the rule answers "can't reach" for the floor.
  - A wider gripper, or a two-handed grasp, for plates, books and clothes.
  - Wiping and vacuuming: the tools are in the room, but picking a tool off the bench has the
    same trouble as any pick. The rule says it needs help.
- The room generator gives the rule all it uses: furniture with `top_m`, homes with a spot, doors
  and drawers with handles, opening forces and limits. Handles must stay 0.12 to 0.90 m high.
  Things must be 3.5 to 9.8 cm across to be picked, and within 15 cm of an edge.
