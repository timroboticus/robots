# 0031: Kneeling to pick things up

- Status: proposed
- Date: 2026-12-21

## Context

With grippers and knee pads (ADR 0028) the humanoid didn't get up after a fall: 0 of 200, because its network
pushed on the bare ends of the forearms, where the grippers now are. And standing, its hands reach no lower than
11.7 cm above the floor for long (the physics audit, `docs/physics/cleaning-audit.md`), so most things in a room are out of
reach. It is to kneel for them. The user allowed 2 hours of the graphics card for both.

## Decision

**Getting up with hands** is a network of its own, `getup-hands.bin` beside `getup.bin`, loaded with `hands=True`;
the body without hands keeps its network and is unchanged.

- It drives the arms, as before. The grippers are shut while the robot lies and gets up, tips together without
  pressing: the hand is smallest so, and the operator has nothing to do with it until it stands.
- Practised as in ADR 0016 (`configs/humanoid-getup.toml`), on the body with grippers and knee pads, from
  `getup-8`'s model, for 30 minutes. Same observations and actions, so its first network fits.
- The card leaves out MuJoCo's no-slip solver, which the pads turn on: it made practice 7 times slower, and nothing
  is held there.

**Kneeling** is a network of its own too, `kneel.bin`, like getting up and climbing: from standing in front of a thing
to a hand at it, still, while a higher rule closes the gripper, and up again when told.

- The action with hands gets 4 more numbers (23 in all): whether to kneel (above 0), and where the hand should go
  from the trunk's origin, ahead and left as the trunk is turned and up. That is what perception and the
  higher rule know. The hand on the side of the thing goes. While kneeling (`mode` 4) the network drives legs and
  arms with the peak torques of getting up; the grippers stay the operator's. Told to stand, it stands and walks on
  with its arms back in their resting place, hanging, which the designers' walking policy bears best (ADR 0028);
  if it isn't up in 6 s or leans past 72°, getting up takes over.
- Its observations are those of getting up (the "open" way) and these 4 numbers, so that it could begin from the
  getting-up network.
- Practice (`gpu/kneel.py`, `configs/humanoid-kneel.toml`): standing, in a squat or already kneeling, with a target
  0.3 to 0.5 m ahead, up to 0.2 m aside and 2 to 8 cm high; told to stand after 4 to 6.5 s. Rewarded for bringing
  the hand nearer and holding it still there, for knee pads on the floor, for standing again afterwards; penalised
  for a knee that lands faster than 0.3 m/s (a guess until the physicist measures the pad), for torque, jerks,
  joint stops and falling.
- `true_hands_m` (where each gripper is) and `humanoid kneel` examine it in our simulator; `humanoid getup --hands`
  examines getting up and tells how often jaws and other parts broke, and whether before getting up.

## Consequences

Card time: 120 minutes allowed, 114 used: 13 for trials (falls built for 256 robots, speed with and without
no-slip, smoke tests), 31 for `getup-hands-1`, 30 for `kneel-4`, 16 for `kneel-6`, and 24 for kneeling runs that
were stopped early (`kneel-1`, `-2`, `-3`, `-5`, below).

**Getting up with hands**, in our simulator, standing within 10 s and still 3 s later (STS3215 grippers):

| Where it fell | Without hands, `getup.bin` | With hands, `getup-hands.bin` |
| --- | --- | --- |
| From its back | 50 of 50, 2.9 s | 50 of 50, 2.6 s |
| From its belly | 50 of 50, 1.5 s | 49 of 50, 1.4 s |
| From its left side | 50 of 50, 2.1 s | 46 of 50, 2.3 s |
| From its right side | 49 of 50, 1.9 s | 50 of 50, 2.0 s |
| Beside a wall | 49 of 50 (ADR 0016) | 37 of 50, 3.2 s |
| In a corner | 49 of 50 | 35 of 50, 3.2 s |
| On steps | 40 to 44 of 50 | 43 of 50, 4.0 s |
| Under a table | 7 of 50 | 6 of 50 |
| Between two objects | 2 of 50 | 2 of 50 |

Without hands the same as with the released simulator, fall by fall. The grippers then got the
STS3250 (17.82 kg) and the engine its pads that take blows; on that body, not trained again: 189 of 200 in the
open (50, 48, 45 and 46), 38 beside a wall, 32 in a corner, 40 on steps, 7 under a table, 1 between two objects. A
small drop, and the card's time was spent.

- **The jaws break in falls.** In those 200 falls the left jaw broke in 84 robots and the right in 62, the gripper
  servos in 31 and 22: 68 and 62 of the jaws, and all of the servos, before the robot began to get up. Getting up broke
  16 more left jaws, the right ones never. Loads reach 160 times what a jaw bears. On the STS3250 body the jaws broke
  in 178 and 176 of 200 falls, 108 and 120 of them before getting up. Printed jaws of 2 to 6 mm don't
  survive the robot falling on its hand; the hands team should look at the jaw (thicker, or a breakaway), and getting
  up could be practised with a price on loading them.
- Beside walls and in corners it gets up less often than without hands (37 and 35 of 50 against 49): practised
  for 30 minutes, those were still improving.

**Kneeling** is not done. No `kneel.bin` is shipped, so the 4 kneeling numbers do nothing yet; the networks are in
training's `runs/kneel-4` and `runs/kneel-6`.

What was learned on the way:

- Begun from the getting-up network (`kneel-1`, `kneel-2`), it kept standing: that network stands, and the new
  inputs start at 0. From scratch with the same rewards (`kneel-3`) it learned to stand even from kneeling starts,
  because standing later was worth more than kneeling now. With being down worth twice as much and standing half as
  much (`kneel-4`, 30 minutes) it learned to reach: in practice 19% of tries held the hand within 3 cm for 0.5 s,
  and in our simulator 13 of 50, with none falling and all 50 standing again for 3 s; nearest 3.6 cm (median).
- But `kneel-4` bows instead of kneeling: its trunk goes down from 50 to 46 cm at most (median). The hands hang at
  19 cm when it stands, so targets 2 to 8 cm high are within a bow, which the audit says the hips can hold only for
  seconds at peak torque, and not with a load. `kneel-6` continued it for 16 minutes with a precise hand only
  counting with a knee pad on the floor: in practice 3% of tries, mostly those that began kneeling; in our simulator
  2 of 50, still bowing (trunk down to 46 cm), none fell, all stood again.

Next:

- Targets lower and further (0 to 4 cm, up to 0.6 m) where bowing can't reach, a price on the hips' heat, and the
  physicist's safe landing speed for the pad. A movement search for kneeling, as was done for getting up (ADR 0013),
  would give practice states along the way down.
- A higher rule that walks to the thing, kneels, closes the gripper when `true_hands_m`-like perception says the
  hand is there, and stands; then carrying with arms hanging.
- The viewer has no key for kneeling yet.

## Programs for kneeling, standing and stepping (2026-12-21, morning)

The user lifted the card's limit; the processor must stay under 70 °C, so programs ran under a watchdog that caps
their share. Times below are processor time per simulated robot-second.

**A program for kneeling** (`rust/src/kneel.rs` in robots-gym), the physicist's kneel: shift onto the front foot,
step the other back, lower onto its knee pad along his path (front hip -1.9, knee 2.44, ankle -0.39; rear knee 1.72,
ankle 0.5), reach with the arm by inverse kinematics, and stand up again, each part a minimum-jerk move. It runs for
`mode` 4 when there is no `kneel.bin`. It doesn't work: it falls in the step back, every time. Standing on one foot
the stance hip's roll reaches its stop (0.17 rad of adduction) and needs about 11 N·m of the 12 N·m peak, the hip's
yaw 7 to 9 N·m, and the trunk spins. A scripted step needs a better single-support balance than gravity feed-forward
and feedback on the ankles and hips, which is all these programs have; that is what the card is for.

**Standing** is `mode` 5, with 2 more numbers in the action (25 with hands): number 24 above 0 makes it stand still
on both feet, balanced by a program (`rust/src/stance.rs`). It knows the body's masses (`rust/src/skeleton.rs`):
each step it works out the torque gravity asks of each joint with the weight on the soles, feeds it forward, and adds
feedback on the ankles (where the mass centre is against the plan) and the hips (the trunk's tilt), with a little
integral. Above 0.5 the hand goes to the place in the kneeling numbers, gripper pointing down: the arm is solved
every step from where the trunk is, starting from the last solution so it doesn't jump between ways of reaching, and
from three arms held out when a new place comes. At 1 it may also bend its knees (up to 6 cm), lean (up to 0.4 rad)
and turn its trunk (up to 0.2 rad) toward the place, choosing the posture whose legs' torques stay under 70% of
what their motors bear for long and whose hand misses least. Number 25 asks for a step (5 to 20 cm, or a turn): it
falls, as the kneel does.

`humanoid reach` in training: 40 places 0.3 to 0.7 m ahead of the trunk, 0.45 to 0.9 m high and 0.15 m to either
side, held 6 s, on the milled-jaw body (17.94 kg):

| | Within 2 cm | Within 5 cm | Fell | Trunk moved |
| --- | --- | --- | --- | --- |
| Upright (24 at 0.75) | 12 of 40 | 19 | 0 | 2 cm at most |
| Leaning (24 at 1) | 16 of 40 | 24 | 0 | 3 cm at most |

Best at 0.4 to 0.5 m ahead (1 cm at every height); 0.3 m is too near for a hand pointing down (5 to 16 cm), and at
0.7 m it falls short by 12 to 20 cm. Leaning gains most low and near (0.3 m ahead, 0.45 m high: 7/5 to 5/2 cm; 0.9 m
high: 10/10 to 4/1). It took 0.1 s of processor per simulated robot-second. Earlier versions leant up to 0.6 rad and
fell in 8 of 40; limiting the legs' steady torque and keeping the place fixed while the trunk moved (the operator
re-measures it every step) fixed that.

**On the card** (one job at a time, logged in training's `runs/card-log.txt`), all on the milled-jaw body unless
said:

- `getup-hands-2` (45 min, STS3250 body): getting up again with a price on the grippers touching the floor. Not
  examined or shipped: the hands changed again since, and a slip clutch for the gripper servo is coming, so getting
  up with hands is trained last, on the final body.
- `kneel-low-1` (45 min, `configs/humanoid-kneel-low.toml`, from scratch): things 0 to 4 cm high, 0.15 to 0.4 m ahead
  and 0.15 to 0.3 m aside, knees landing at most 0.25 m/s, a price on the hips' heat. In our simulator, 100 things
  with damage on: the hand within 3 cm for 0.5 s for 45, nearest 3.2 cm (median), none fell, all stood again, hottest
  motor 37.8 °C (an elbow), no part broke. It still bows: the trunk goes down to 45.5 cm. Shipped as `kneel.bin`, as
  it beats the program, which falls every time.
- `legs-arms-1` (45 min): the walking corrections with arms that others move and loads; see ADR 0018. With the
  elbows at 45° or the forearms held in front, 0 of 20 fell instead of 3 and 14. Shipped as `legs.bin`, then
  taken back: it fell in the clean rooms with the arms hanging. `legs.bin` is the earlier network, always (ADR 0018).
- `step-1` (60 min, `configs/humanoid-step.toml`, `gpu/step.py`, from scratch): from standing, the middle of the feet
  to a place 5 to 20 cm away, turned by up to 0.5 rad, while the arms are moved by others with up to 0.5 kg in each
  hand; the operator gives the place every step, as for kneeling.
  Shipped as `step.bin`: while number 25 is above 0 it drives the legs and the program stands aside; then the
  program holds it again. In our simulator (`humanoid step`, 50 times, 4 s to step, 2 s to stand still, arms as
  walking wants): within 2 cm 50 of 50, within 1 cm 38, median 0.5 to 1.1 cm for 5 to 20 cm, turns of 0.3 rad
  0.02 rad off, none fell, 0.09 s of processor per simulated robot-second. In the first exam 12 of 50 fell within
  0.8 s of starting: the program had been told to stand while the robot was still settling after being put down, and
  held them leaning (trunk's up 0.93 to 0.99). Begun after 1 s of settling, none fell. Since then it only begins to
  stand still once the trunk is upright and still (up above 0.97, turning slower than 0.3 rad/s; with `legs.bin` it
  stands at about 0.99); asked at once after being put down, it then stepped within 2 cm 50 times of 50, within 1 cm
  38, turns 0.01 rad off, and none fell.
- `kneel-low-2` (45 min, `configs/humanoid-kneel-further.toml`, from `kneel-low-1`): things further away (0.15 to
  0.55 m ahead, 0.15 to 0.35 m aside). On the same 100 things as above, 34 instead of 45: not shipped.
- The card stood idle for 40 minutes after it, as the processor's heat held the other teams back; after every run
  since, 30 minutes.
  Driving it: the operator fixes the goal once on the floor plan (the soles' middle plus the step) and gives it
  every step from the trunk as it is then; a goal given once in the trunk's frame runs away as the trunk leans, and
  nothing else may write the numbers meanwhile (robots-gym's README has the steps). Exams so far are on a flat open
  floor; rugs and furniture are untried.
- `step-2` (30 min, `configs/humanoid-step-pushed.toml`, from `step-1`): beginning with the trunk moving. In practice
  as good as `step-1`, but in our simulator all 50 fell while stepping: not shipped, and not understood yet.
- `kneel-knee-1` (45 min, `configs/humanoid-kneel-knee.toml`, from `kneel-low-1`): bringing the hand nearer counts
  mostly with a knee pad down, and the hips' heat costs 1.0. In practice 35% of tries held the hand there on a knee,
  but most of those began kneeling; in our simulator, standing in front of 100 things, 11 reached, still bowing (45.2
  cm), none fell: not shipped. From standing it doesn't find the way down onto a knee.

- `kneel-lunge-1b` (45 min, `configs/humanoid-kneel-lunge.toml`, from `kneel-knee-1`): a third of the tries begin in
  the physicist's lunge. In our simulator it brings the hand within 3 cm of 73 of 100 things (2.6 cm median), but by
  lying down: the trunk goes to 6.4 cm and all 100 fell, none stood again. Not shipped.

Card time in all: about 476 minutes, 362 of them after the limit was lifted (logged per run in training's
`runs/card-log.txt`).

**Shipped on robots-gym's `clean` branch**: `kneel.bin` (`kneel-low-1`) and `step.bin` (`step-1`); the programs for
standing, reaching and kneeling; `true_feet_m`. `legs.bin` and `getup-hands.bin` are unchanged.

**In the integration engineer's clean rooms** (20 rooms, 87 tasks): 1 task done, 6 rooms fell (4 walking after
kneeling or reaching, 1 kneeling, 1 reaching). The kneeling hand stops 6 to 7 cm above the floor when told to go to
it (0 to 3 cm is needed); in the open, things 0 to 4 cm high, it came within 3.2 cm (median). Stepping as documented
fell in 4 of 11 rooms, with a goal given once in 4 of 4.

Open:

- Kneeling: none of the networks goes down onto a knee from standing; they bow, and the hand stays a few cm above
  the floor. Practice states along the physicist's way down (a movement search, ADR 0013) are the next try; the
  program falls in the step back, as single support isn't balanced.
- Stepping near furniture and on rugs: the exams are on an open, flat floor; practice needs furniture, rugs and
  what the clean rule does around a step (arms over an edge, the hand's place in the same numbers).
- Walking after kneeling or reaching: the hand-over back to walking should be examined (it fell in 4 rooms).
- `step-2` fell in our simulator although it practised well; why is open.
- Getting up with hands waits for the gripper's slip clutch on the humanoid (the engine has it).
- A carrying network must beat `legs.bin` in the clean rule's situations before it is chosen (ADR 0018).
