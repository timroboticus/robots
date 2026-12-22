# 0019: A robot arm on a table

- Status: accepted
- Date: 2026-12-20

## Context

Our robots drive and walk, but none handles things. We want an arm that people can build, whose parts are known well enough
to simulate, and that can hold a thing without tricks.

## Decision

- SO-101 with 12 V servos: an open design (Apache-2.0), sold in many shops, with servos that others have measured. The 7.4 V
  version can't hold 150 g stretched out. Koch v1.1 costs twice as much, and its simulation model is a sketch.
- Its `body.ron` is in `robots-gym`, with credit, unlike the humanoid's: lengths, axes, limits and masses are facts from
  an Apache-2.0 model, so tests and users need no download. The shapes are boxes of ours. Its meshes stay out
  ([ADR 0010](0010-outside-models.md)).
- An arm is a jointed design with `bolted: true` and a `hand`. Servos, wiring and encoders work as for the humanoid's head.
- Servos hold with 18 N·m/rad and 1.2 N·m·s/rad, as measured on real ones at LeRobot's settings. The 998 N·m/rad in the
  published models is 55 times too stiff.
- An action is one absolute angle per joint. A program turns the joints there at a limited speed.
- The table and a 4 cm wooden block are ours, so nothing has to be downloaded.
- Shapes of fingers are marked `grips`: their contacts also resist twisting, and friction in such a world is stiffer.
  With MuJoCo's defaults, a held block creeps out at 0.2 mm/s. No glue, no hidden joint between finger and thing.
- Inverse kinematics in `robots-gym` (`Arm::reach`) puts the hand's place first and its direction second, since five joints can't
  have both everywhere.
- Wall adapters feed it: `PowerSource::Mains` holds its voltage and never runs out. A MEAN WELL GST60A12-P1J (12 V, 5 A) for the servos, as
  the designers ask for, and a second one that stands in for the mini PC's own.
- Its eye is a RealSense D435i on a 50 cm post at the edge of the table opposite the arm, looking down at 52°. Beside or above the arm
  it would be in its way, or nearer than the 0.3 m from which it can measure. Others use webcams, but we have no depth from pictures.
- The program finds the thing without a network: points above the table that aren't the arm, which it knows from its joints, grouped, over
  up to five pictures. The top gives the middle, since the far side of round things can't be seen. While the arm hides a part of the thing,
  it keeps the last place and says how old it is (`thing_seen_m`, `thing_seen_box`).
- The scripted rule uses nothing else, turns the arm aside if it hides the thing, and tries again if the thing ends up in the wrong place.

## Consequences

In our simulator, with the block's true place given to the script (before it had a camera):

| | |
| --- | --- |
| Block lifted 10 cm and held for 10 s, 20 tables: slip in the hand | 0.3 mm in the middle, 0.6 mm at most |
| The same: tilt in the hand | 1.7° at most |
| Picked up, brought within 3 cm of the goal and let go, 50 tables never used before | 50 |
| Time for it | 6.8 s in the middle, 8.4 s at most |

- A first exam had 36 of 50: the inverse kinematics wrongly held the first joint still while the hand pointed down. It was fixed on other
  tables, and the 50 above are new ones.

With its own camera only:

| What the camera sees, 50 tables, arm at rest | Place along the table: middle, worst | Height of its middle |
| --- | --- | --- |
| Block, 4 cm | 1.7 mm, 3.2 mm | 0.9 mm at most |
| Baseball, 7.3 cm | 6.6 mm, 10.2 mm | 2.1 mm at most |
| Alarm clock, 5.4 cm wide and 16 cm high | 2.1 mm, 8.7 mm | 20.6 mm at most |
| Clock, 6.2 cm wide and 17 cm high | 6.2 mm, 14.0 mm | 4.1 mm at most |

| Picked up, brought within 3 cm of the goal and let go, within 30 s, 50 tables never used before | | Time in the middle, at most |
| --- | --- | --- |
| Block | 50 | 7.6 s, 10.4 s |
| Baseball, 145 g | 48 | 8.5 s, 19.4 s |
| Alarm clock, 0.4 kg | 32 | 8.6 s, 27.9 s |
| Clock, 0.3 kg | 26 | 7.5 s, 13.3 s |

- In MuJoCo alone, at 240 Hz and with its own position servos, the same rule placed 20 of 20 blocks, 1.5 mm from the goal in the middle,
  with both fingers on the block all the way. 16 of these movements replayed in MuJoCo Warp (on the processor) ended within 0.3 mm of that.
- What the camera sees of round things is off towards the camera, because it can't see their far side.
- On 17 of the 18 tables where it failed, the alarm clock had fallen over, mostly before it was in the hand. Lying down it is too wide for
  the gripper. The hand can't point straight down above something this high.
- Things higher than 6 cm don't start within reach of where the hand starts, or the arm would knock them over before it moves.

- Worlds without `grips` and without bolted robots are the same to the last bit: rover in an arena and in a furnished room,
  humanoid walking and on a course, two seeds each.
- The hand can point straight down on the table from 8 to 28 cm from the first joint. Higher up, the wrist reaches its end
  and the hand tilts, about 12° at 13 cm, so things tilt when they are lifted.
- The arm gives way under its own weight. The rule aims further until its encoders say that it is there; a learned policy has
  to do the same.
- Estimated: the height of the bus adapter, 70 g of cables and screws that the arm doesn't weigh here, friction of the printed
  fingers (0.4, and 0.5 for wood, of which the higher counts) and how stiffly they grip. The stiffness was chosen so that nothing creeps, not measured.
- Not modelled: 0.5 to 0.9° of play in the gears (up to 6 mm at the hand), the servos' dead zone and their protection, which after 2 s
  above 80 % torque cuts a servo to 20 %, and time on the bus. An adapter that is asked for more than 5 A only
  gives a warning when the robot is built; a real one switches off and on again.
- A network that practised on the graphics card for under an hour (`gpu/pick.py` in `training`, shipped as `pick.bin`) does it from the
  same camera signals, on tables never used before:

  | | Network | Rule |
  | --- | --- | --- |
  | Block, placed | 99 of 100, 1.7 s in the middle | 50 of 50, 7.6 s |
  | Baseball, which it never practised with | 33 of 50, 4.7 s | 48 of 50, 8.5 s |

  It first learned to hold the block over the goal for ever. What it took: rewards that don't drop on the way from holding to
  letting go (lowering, opening the hand, taking it away), and less random movement.

The research behind this choice, with costs, torques and sources: [docs/arm/research.md](../arm/research.md).
