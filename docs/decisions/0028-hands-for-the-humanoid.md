# 0028: Hands for the humanoid

- Status: proposed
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
- **Jaws:** printed ABS, not PLA: PLA softens at 55 °C, near a servo that runs at 40 to 60 °C. A fixed jaw on
  the housing, a moving one on the servo's horn and on an SKF 623-2Z bearing (3 x 10 x 4 mm) on the other side.
  At 0 the pads are parallel and 8.1 cm apart; the jaw opens to 10 cm and its tips meet when closed.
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
- **Mass:** 157 g per arm with servo, bearing, jaws, pads and cable, 29 g per knee pad, and 3 g of cable on the
  trunk: 17.82 kg in all, from 17.45. The regulator (15 g) has no place on a body, so its mass is not counted.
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
| Hands, arms as walking wants | 0 | 3.91 m |
| Hands, arms told to hang | 0 | 3.53 m |
| Hands, elbows at 45° | 3 | 5.16 m |
| Hands, forearms straight ahead | 11 | 3.82 m |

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
`true_load`: engine 285b753 lets its TPU soles take the blows as pads, which is that change, not the hands. Pads turn on MuJoCo's no-slip solver: in a
furnished room on 4 threads, without a camera, a simulated second takes 89 ms without hands, 103 ms with
`grips` instead of pads and 134 ms with finger pads, still 7 times real time.

## Consequences

- Policies can hold light things and steer the arms; old networks and worlds are untouched.
- With hands it gets up with `getup-hands.bin`, trained with them and the knee pads: 195 of 200 falls in the open,
  with the jaws shut. Its jaws break in about a third of falls ([ADR 0031](0031-kneeling-to-pick-things-up.md)).
- The designers' policy falls when the forearms are held ahead, and in 3 of 20 walks with the elbows at 45°.
  Carrying in front needs a walking policy trained with arms that others move.
- With the elbows bent it must not stop; lower the arms first, or train a walking policy with arms that others
  move.
- Things on the floor are out of reach standing (11.7 cm); the humanoid is to learn to kneel.
- Not simulated: the servo's own protection (20 % torque after 2 s above 80 % of stall, off above 3.8 A for
  2 s or 70 °C), backlash, the bus's time.
