# 0028: Hands for the humanoid

- Status: accepted
- Date: 2026-12-21

## Context

The humanoid is to tidy a room: pick up cups, balls, apples, books and toys, hold a cloth or a small vacuum,
and pull handles. Berkeley Humanoid Lite's arms end in a fixed block without fingers. Its designers' policy
moves the arms as walking wants, so nothing else could move them. The body from its designers must not be
edited, and old worlds and networks must not change.

## Decision

A jaw gripper on each forearm, added in our robot file as `hands`, used only with `WorldConfig(hands=True)`.

- **Servo:** Feetech STS3250, 12 V (4.9 N·m stalled, rated 1.57 N·m, 74.5 g, aluminium case), in the frame of
  the STS3215 that the SO-101 uses. It squeezes with its rated torque: 18 N at the middle of the pads. The
  STS3215 (rated 0.98 N·m) lets a mug of 0.5 kg slide 3.4 cm in 10 s, see below. It is on the head's servo bus:
  the U2D2 with the neck's XM430s, set to protocol 1.0, which Feetech speaks. IDs 3 and 4.
- **Power:** a Pololu D42V110F12 (up to 60 V in, 12 V, 9 A) from the battery. Two stalled servos draw 8.4 A,
  so the 4.5 A D36V50F12 was too small. A regulator of their own keeps their peaks away from the computer's.
- **Jaws:** the housing and the fixed jaw printed in ABS, not PLA: PLA softens at 55 °C, near a servo that runs
  at 40 to 60 °C. The moving jaw is milled from 7075-T6: a yoke of two 6 mm plates around the housing, on an SKF
  626-2Z bearing (6 x 19 x 6 mm, 950 N at rest) on each side, so that what presses on the finger goes into the
  bearings and the servo only turns it. The servo's horn turns it through a slip clutch, Dynatect's Slip-Ease
  EFS16 (25.4 mm across, 30 mm long, 8 mm bore, set by the factory to 1.8 N·m; about 47 g, our estimate, as the
  maker gives none), on a hub on the horn; the yoke's plate on that side lies beyond the clutch, on a shoulder
  screw in an aluminium outrigger screwed to the housing. That makes the hand 3.9 cm wider on the horn's side.
  At 0 the pads are parallel and 8.1 cm apart; the jaw opens to 10 cm, and its tip stops on a TPU cap, as high as
  the pad, on the fixed jaw's tip, which is 2.5 cm longer than at first so that they meet before the joint's limit. The
  engine's shapes got `touches_parent` for that stop (see "Falls").
  The fingers are flat, 2 cm wide. We tried a groove of 90° along each, 2 cm wide and 1 cm deep: an 8 cm mug
  lies on its rims, and as the jaw closes they squeeze it out sideways. A groove that takes a mug would be 6 cm
  wide, beyond the jaws that the getting-up network is being trained with.
- **Pads:** 2 mm neoprene glued on, as the engine's finger pads (friction 0.5, from the physics audit). A mug lies along a pad, so it twists as a patch of 3/8 of the pad's 6 cm: `pad_m: 0.0225`. The
  framework's shapes got `pad_m` for that.
- **Cables:** PVC cables, 3 mm, from the trunk along each upper arm to the hand.
- **Knee pads**, to kneel on to reach the floor, also with `hands=True`: a sleeve of TPU 95A over the upper 6 cm
  of each shin, 4.5 cm in radius, from 4 cm below the knee's axis. Walls of 5 mm at about a quarter density, 25 g.
  It is printed open along its back and closed by two nylon cable ties of 4.8 x 300 mm (2 g each) in grooves.
  They come with the hands, because the getting-up network must be trained again with both anyway.
- **Mass:** 304 g per arm with servo, clutch, bearings, jaws, pads and cable, 29 g per knee pad, and 3 g of cable
  on the trunk: 18.11 kg in all, from 17.45. The regulator (15 g) has no place on a body, so its mass is not counted.
- **Action:** 19 numbers instead of 6. After the 6 of walking: the width of each gripper (-1 squeezes, 1 is
  10 cm), whether the arms do as told (above 0), and 10 arm angles (-1 to 1 spans each joint). A program on the
  onboard computer turns the arms at up to 2 rad/s, and eases them back to the legs' network when told to stop.
  Arms and grippers are the operator's whatever network drives the legs, so a kneeling skill can move the
  legs while a higher policy moves the hands. Only after a fall and while getting up does the legs' network
  own the arms.
- **Signals:** `hand_width_m` (from the jaw's angle) and `hand_load_nm` (above 0 while it squeezes), 2 wide.
  The joint signals and `joint_temperatures_c` get the two grippers at their end.
- **Viewer:** Z and X close or open the left and right gripper, F holds the arms in front. The knee pads are
  drawn as their shapes.

What we measured, 10 s walks at 0.4 m/s, 20 seeds, in an arena, hands with knee pads:

| | Falls | Distance, median |
| --- | --- | --- |
| Without hands | 0 | 3.88 m |
| Hands, arms as walking wants | 0 | 3.93 m |
| Hands, arms told to hang | 0 | 3.55 m |
| Hands, elbows at 45° | 1 | 5.09 m |
| Hands, forearms straight ahead | 13 | 3.88 m |

Getting up, 50 falls from each side: 199 of 200 without hands, 0 of 200 with them. Its network was trained
pushing on the bare hand blocks. With the grippers' shapes not colliding, 5 of 8 got up, slower: mostly the
shapes are in the way, partly the weight.

Holding a mug, 8 cm wide, 10 cm high, upright: 10 s walking, then 3 minutes standing. Slip is how far it moved
in the hand while walking; "falls" means it fell out.

| | Arms hang, 0.3 kg | Arms hang, 0.5 kg | Elbows 45°, 0.3 kg | Elbows 45°, 0.5 kg |
| --- | --- | --- | --- | --- |
| STS3215, flat pads | 1.2 mm | 34 mm | falls | falls |
| STS3215, grooves | 1.2 mm, or falls | falls | 0.3 mm | falls |
| STS3250, flat pads (chosen) | 1.2 mm | 1.1 mm | 0.4 mm | the robot falls |

All with pads that twist as a patch of 22.5 mm and the engine's fix for friction on pads (engine 6751906).
Before that fix, and with a patch of 4 mm, the STS3215 let 0.3 kg slide 2.7 cm and dropped 0.4 kg. Standing
3 minutes with the arms hanging, the mug moves less than 0.1 mm; the STS3215's winding reaches 42 °C, the
STS3250's 48 °C. With the elbows at 45° the designers' policy falls with 0.5 kg in one hand, and within 5 s of
stopping even with an empty hand.

Without hands every signal of rover, rover in a storm, humanoid, duck, arm and LeKiwi is the same to the last
bit as in robots-gym 0.7.0 (60 steps, seeds 3, 17 and 101), except the duck's `true_damage`, `true_harm` and
`true_load`: engine 285b753 lets its TPU soles take the blows as pads, which is that change, not the hands.
Pads turn on MuJoCo's no-slip solver: in a
furnished room on 4 threads, without a camera, a simulated second takes 89 ms without hands, 103 ms with
`grips` instead of pads and 134 ms with finger pads, still 7 times real time.

### Falls

With a printed jaw on a 623 bearing, the getting-up exam (`training humanoid getup --hands`, 200 falls) broke the
left jaw in 178 and the right in 176, 108 and 120 of them while it fell. We looked at what the engine saw:

- In most, the robot lay on the side of its hand. The floor pushed on the jaw's finger with 150 to 320 N (one to
  two times the robot's weight), mostly along the hinge's axis, 9 cm from it: 15 to 30 N·m at the hinge, for
  seconds, not only at the blow. A hand that strikes the floor at 2.5 m/s with 1.5 kg behind it and stops in 8 ms
  pushes with about 470 N. So the forces are real. With two supports 48 mm apart, 27 N·m is 560 N on each: three
  times what a 623 bearing carries at rest, and a 3 mm ABS plate breaks at about a quarter of it.
- In others the floor pushed the jaw shut past the fixed jaw's tip, because the tips did not meet, and the
  joint's limit took up to 42 N·m. That was our error: a limit has no place to stop a jaw that has none. Now the
  fixed finger is 2 cm longer, its tip stops the jaw before the limit, and `touches_parent` lets the two touch.
- The pads were not the cause: as cushions they only take blows, and the jaws broke from what they bore.
- The engine judges a link by the shape nearest its hinge, here the bearing, as if it were a beam of steel
  4 x 10 mm. That is a rough stand-in for a bearing, but it pointed at the real weak spot.

What real hands do in falls: they are made to bear the robot, or they get out of its way. Getting out of the way
(a jaw that pops off on magnets, or a slip clutch) cannot be simulated yet, and a TPU cover does not help against
a load that lasts. So the jaw bears it, as milled jaws on bearings do in industrial grippers. With a printed ABS jaw
on the same bearings, 6 of 8 test falls still broke it; milled, the load stayed below 0.6 of what breaks it.

The exam again, on the processor, after the change: it stands up within 10 s in 96 % of 200 falls (94 % before).
The left jaw broke in 3 and the right in 5, against 178 and 176; the palms in 3 and 4, in falls in which MuJoCo
became unstable. Against a wall, 39 of 50 stand up, with 7 and 2 jaws broken. The servos' gears broke in 28 and
19 of 200 falls (48 and 31 before): a blow that turns the jaw must also turn the motor through gears of 1:345.
A slip clutch on the horn would save them; the engine had no clutch yet.

Then the physicist found (audit 12) that some of those falls began inside the floor or the robot, and the
engine got a slip clutch (`clutch` on a driven joint). With it:

- **Clutch:** Dynatect's Slip-Ease EFS16, set to 1.8 N·m, between a hub on the horn and the jaw. It passes every
  grasp (0.8 N·m for 10 N at the pads; the servo's rated 1.57 N·m) and slips when a blow turns the jaw.
  Polyclutch gives 20 to 30 million turns of slipping (`life_turns: 2e7`). Huco's Vari-Tork stops at 0.53 N·m
  and Dynatect's Size 12 at 0.96 N·m, too weak; Misumi lists no mass or bore for its miniature ones.
- **Where the jaw stops:** with the clutch slipping, a robot that lands on its hand pushes the jaw shut onto its
  stop. The tip landed 2 mm from the end of the fixed finger, and the joint's limit took the rest at the hinge.
  Now a TPU cap of 2 mm, as high as the pad, sits on the fixed tip, which is 5 mm longer, so the jaw stops on it
  0.025 rad before the limit. (A cap of 5 mm stood above the pad: a mug of 0.5 kg lay on it and slid 2.7 cm.)
  In MuJoCo the light jaw then still went 2 cm into the cap at 1 kN: its contacts are soft in proportion to the
  jaw's small mass. That is not how ABS and TPU behave, so the engine's touching shapes
  (`touches_parent`, only our grippers use it) are now nearly hard, as its dry friction is (engine `519d9dc`);
  the cap gives about 0.3 mm. Old worlds are unchanged.
- **A stronger jaw:** with the stop holding, a robot that lies on the side of its hand still bends the jaw's yoke
  sideways (40 to 45 N·m; the engine takes the plate nearest the hinge, bent the weak way, which is pessimistic
  for a yoke of two plates). 7075-T6 (570 MPa) instead of 6061 carries it. One blow of 11 J broke the jaw's arm,
  which was 40 % filled; 70 % filled it takes 17 J. 7075's toughness is our estimate (150 kJ/m², 6061 200).

Falls of the getting-up exam (open floor, its network, 17 s; 384 starts, seeds 20000 to 20383, not sorted by the
side it lands on), with the corrected starts:

| | Stood within 10 s | Gears broken (L, R) | Jaws broken | Palms broken |
| --- | --- | --- | --- | --- |
| As at the start of this section (no clutch) | 378 | 35, 26 | 0 | 1 |
| Now, without the clutch (cap of 5 mm) | 377 | 24, 18 | 0 | 1 |
| Now, with the clutch (chosen) | 376 | 0, 0 | 0 | 0 |

With the clutch the jaws reach at most 93 % of what breaks them, the palms 95 %; lying still after the same falls
(no network) nothing breaks either. The exam as `training humanoid getup --hands` runs it (200 falls, 50 from each
side): 98 % stand up within 10 s, and nothing of the hands or knees breaks; the jaws reach 81 %. The gears' load of up to 1.2 is the drive's current, not its teeth (audit
12d). The palm that broke without the clutch did so before the robot began to get up.

The clutch costs little time: four robots walking in furnished rooms on 4 threads, without a camera, take
0.16 CPU-s per simulated robot-second with it and 0.15 without (+6 %), 0.19 s of wall time per simulated
second, five times faster than real time. The mug test after all this: 0.3 and 0.5 kg slip 1 mm in 10 s of
walking with the arms hanging, 0.3 kg 0.2 mm with the elbows at 45°; standing 3 minutes, the servo reaches
48 °C. Walks of 10 s at 0.4 m/s, 20 seeds: arms as walking wants 0 falls, 3.94 m; told to hang 0, 3.55 m;
elbows at 45° 1, 4.98 m; forearms ahead 15, 4.08 m.

## Consequences

- Policies can hold light things and steer the arms; old networks and worlds are untouched.
- With hands it gets up with its own network, `getup-hands.bin` ([ADR 0031](0031-kneeling-to-pick-things-up.md)),
  trained with the knee pads on the printed jaw: 195 of 200 falls in the open, with the jaws shut. The hand with
  milled jaw and clutch weighs 147 g more.
- The designers' policy falls when the forearms are held ahead, and in 1 of 20 walks with the elbows at 45°
  (3 of 20 with the printed jaw).
  Carrying in front needs a walking policy trained with arms that others move.
- With the elbows bent it must not stop; lower the arms first, or train a walking policy with arms that others
  move.
- Things on the floor are out of reach standing (11.7 cm); the humanoid is to learn to kneel.
- With the clutch, nothing of the hands broke in 384 falls. The clutch makes the hand 3.9 cm wider on the horn's
  side, and each arm is 147 g heavier than with the printed jaw that `getup-hands.bin` was trained on; it still
  stands up in 98 %.
- The clutch's mass is our estimate; Dynatect gives none.
- Not simulated: the servo's own protection (20 % torque after 2 s above 80 % of stall, off above 3.8 A for
  2 s or 70 °C), backlash, the bus's time.
