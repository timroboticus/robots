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

- **Servo:** Feetech STS3215, 12 V (2.94 N·m stalled, rated 0.98 N·m), the one the SO-101 already uses. It
  squeezes with its rated torque. It is on the head's servo bus: the U2D2 with the neck's XM430s, set to
  protocol 1.0, which Feetech speaks. IDs 3 and 4.
- **Power:** a Pololu D42V110F12 (up to 60 V in, 12 V, 9 A) from the battery. Two stalled servos draw 5.4 A,
  so the 4.5 A D36V50F12 was too small. A regulator of their own keeps their peaks away from the computer's.
- **Jaws:** printed ABS, not PLA: PLA softens at 55 °C, near a servo that runs at 40 to 60 °C. A fixed jaw on
  the housing, a moving one on the servo's horn and on an SKF 623-2Z bearing (3 x 10 x 4 mm) on the other side.
  At 0 the pads are parallel and 8.1 cm apart; the jaw opens to 10 cm and its tips meet when closed.
- **Pads:** 2 mm neoprene glued on, as the engine's finger pads (`pad_m: 0.004`, friction 0.5, from the
  physics audit). The framework's shapes got `pad_m` for that.
- **Cables:** PVC cables, 3 mm, from the trunk along each upper arm to the hand.
- **Knee pads**, to kneel on to reach the floor, also with `hands=True`: a sleeve of TPU 95A over the upper 6 cm
  of each shin, 4.5 cm in radius, from 4 cm below the knee's axis. Walls of 5 mm at about a quarter density, 25 g.
  It is printed open along its back and closed by two nylon cable ties of 4.8 x 300 mm (2 g each) in grooves.
  They come with the hands, because the getting-up network must be trained again with both anyway.
- **Mass:** 138 g per arm with servo, bearing, jaws, pads and cable, 29 g per knee pad, and 3 g of cable on the
  trunk: 17.78 kg in all, from 17.45. The regulator (15 g) has no place on a body, so its mass is not counted.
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
| Hands, arms as walking wants | 0 | 3.90 m |
| Hands, arms told to hang | 0 | 3.54 m |
| Hands, elbows at 45° | 0 | 5.12 m |
| Hands, forearms straight ahead | 13 | 3.66 m |

Getting up, 50 falls from each side: 199 of 200 without hands, 0 of 200 with them. Its network was trained
pushing on the bare hand blocks. With the grippers' shapes not colliding, 5 of 8 got up, slower: mostly the
shapes are in the way, partly the weight.

Holding, the fingers pointing down: an empty mug (0.3 kg, 8 cm) stays in the hand for 10 s of walking and
slips 3 cm. With 0.1 l of water in it, or 0.5 kg in a box, it falls out. Standing still it stays for 3 minutes,
with the servo at 42 °C. At 1.47 N·m a 0.5 kg mug still falls out, and the servo reaches 65 °C in 3 minutes.

Without hands every signal of rover, rover in a storm, humanoid, duck, arm and LeKiwi is the same to the last
bit as in robots-gym 0.7.0 (60 steps, seeds 3, 17 and 101). Pads turn on MuJoCo's no-slip solver: in a
furnished room on 4 threads, without a camera, a simulated second takes 89 ms without hands, 103 ms with
`grips` instead of pads and 134 ms with finger pads, still 7 times real time.

## Consequences

- Policies can hold light things and steer the arms; old networks and worlds are untouched.
- With hands it can't get up after a fall until `getup.bin` is trained again with them
  and the knee pads.
- The designers' policy falls when the forearms are held ahead. Carrying in front needs the elbows at most
  about 45°, or a walking policy trained with arms that others move.
- The grip is weak for 0.5 kg while walking. A stronger servo (no STS3250 in the catalog yet) or a geared jaw
  would help; so would pads that touch in a line, which the engine models as a point of 4 mm.
- Things on the floor are out of reach standing (11.7 cm); the humanoid is to learn to kneel.
- Not simulated: the servo's own protection (20 % torque after 2 s above 80 %), backlash, the bus's time.
