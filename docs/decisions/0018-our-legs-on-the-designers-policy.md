# 0018: Corrections of ours make the designers' walking faster and steadier

- Status: accepted
- Date: 2026-12-20

## Context

The designers' policy walks at up to 0.5 m/s, drifts ahead when it should turn on the spot, and often falls when it steps
to the right. Asked for 1 m/s, it falls. An agility course needs more.

## Decision

- A network (`legs.bin`) adds corrections to what the designers' policy does, as the teacher for stairs does. It walks from the
  first minute of practice, and a robot without the file walks as before.
- The designers' policy is never asked for more than the 0.5 m/s that it knows. The corrections add the rest.
- It uses only the robot's own senses, of the last 0.2 s, and the usual torques of walking: 4 and 6 N·m.
- Climbing and roaming by itself don't use it: their networks learned with the designers' policy alone.

## Consequences

Each wish given 50 times for 10 s, in our simulator:

| | Designers' policy | With corrections |
| --- | --- | --- |
| Ahead | 0.51 m/s | 0.89 m/s |
| Back | 0.22 m/s | 0.49 m/s |
| Turning on the spot, drift ahead | 0.23 to 0.25 m/s | 0.03 m/s |
| Stepping to the right | 21 falls | 0 falls |
| Stopping, turning, going again | 2 falls | 0 falls |

- Climbing and getting up are as good as before or slightly better. The roaming pilot doesn't use the corrections; its falls differ
  only by chance (144 in 100 rooms, 139 before).
- At 1 m/s the ankles are at their full torque 9 times out of 10, so walking faster needs more than practice.
- Extra speed has to be rewarded by itself. Without that, it stayed at the 0.5 m/s of the designers' policy.
- Asking for 1 now means 1 m/s instead of 0.5, for everyone who steers a robot with `legs.bin`.

## Later: arms that others move (2026-12-21)

With hands the operator moves the arms, and the designers' policy with these corrections fell with them held out
(ADR 0028). `configs/humanoid-legs-arms.toml` went on from this network for 45 minutes on the body with hands, with
the arms of 70% of the robots moved by someone else at 2 rad/s (hanging, held in front as far as the operator likes,
or anywhere), up to 0.5 kg pulling down on each hand; the network's own arm outputs are ignored there. It replaced
`legs.bin` for a morning; `legs.bin` is the earlier network again, always. For an hour it was `legs-carry.bin`, used
while the operator held the arms more than 0.3 rad from hanging, but the clean rule raises its arms while walking
(creeping up to furniture with a hand over an edge, backing off, pushing doors), and a kitchen fell as before. In our simulator, 10 s at 0.4 m/s and 5 s stopped, 20 times each, with hands:

| Arms | Before: falls walking, stopping | Now |
| --- | --- | --- |
| As walking wants | 0, 0 (3.99 m) | 0, 0 (4.10 m) |
| Elbows at 45° | 1, 2 (6.60 m) | 0, 0 (4.04 m) |
| Held in front | 9, 5 (3.32 m) | 0, 0 (3.92 m) |

Without hands it walks as in the table above (10 times each): 0.90 m/s ahead, 0.49 back, 0.03 m/s of drift turning on
the spot, no falls. Carrying a real thing in our simulator hasn't been tried with it yet.

As the only walking network it fell in the integration engineer's furnished clean rooms, with the arms hanging: 9 of
20 rooms had falls, 5 while walking, and rooms 1, 5, 7 and 9 fell only with it. On the open floor, 10 s of each wish
10 times with hands and the arms hanging, neither network fell (speeds within 0.06 m/s of each other), so what
breaks it there isn't in these exams yet: the rooms' slow, stop-and-go walking near furniture, or the pads' no-slip
solver, which the card leaves out. A carrying network would need to beat `legs.bin` in those situations (an arm raised forward over an edge while
walking slowly, backing off, pushing with a forearm, 0.5 kg carried in front, 50 runs each) and be chosen only while
a hand holds something. A legs network has to pass the old walking exams (10 s
walks, rooms, course) and the clean rooms before it replaces `legs.bin`.

## Amendment 2026-12-21: hard contacts

The engine's contacts became hard (a time constant of 4 steps instead of MuJoCo's 20 ms; cleaning audit, section 13),
and `legs.bin` fell in 10–20 % of fast or curved walks on them. It practised again: 45 minutes from `legs-4` on the body
without hands (run `legs-hard`), then 45 with `configs/humanoid-legs-arms.toml` (run `legs-arms-hard`), both on the
robot exported with hard contacts. That network is `legs.bin` now. In our simulator, with hands, 50 times each: 0 falls
in any of the 9 walking wishes, and 0 in 10 s at 0.4 m/s and 5 s stopped with the arms hanging, at 45° or held in front.
In the 20 rooms of the cleaning exam it fell in 7 (6 walking).

## Amendment 2026-12-21: short turns that stick, slow walks

Driven by its camera alone, the robot turned 60 to 75 % of a short turn and turned part of it back once stopped, and
walking at 0.1 m/s took it 0.12 m in 3 s instead of 0.3. The reward for the turn and the speed forgave that much. It
practised 45 minutes more (`configs/humanoid-legs-precise.toml`, run `legs-precise`, from `legs-arms-hard`, on the head of
ADR 0033): rewards for a narrower match, and a price on how far it is from where the wish since it was made would have
taken it, ahead, aside and turned; wishes that change 0.4 to 1.5 times a second; straight walks from 0.1 m/s. That
network is `legs.bin` now. On the spot, 16 robots each: asked 0.15 to 1.2 rad in 0.5 or 1 s it turns 87 to 97 % of it
and turns back no more than 0.06 rad; in 3 s at 0.1, 0.15, 0.25 and 0.4 m/s it goes 0.29, 0.43, 0.70 and 1.14 m. With
hands, 50 times each, 0 falls in any of the 9 walking wishes, at the same speeds, and in the three ways of carrying.
