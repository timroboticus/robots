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
