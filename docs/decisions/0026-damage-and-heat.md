# 0026: Everything gets warm, wears and breaks

- Status: accepted; wear of casters changed by [ADR 0027](0027-generations-of-robots.md), measurements here are from after that
- Date: 2026-12-20

## Context

Robots couldn't hurt themselves: a motor could stall forever, an arm could hit its table all day. So a policy had no reason to be
careful, and nothing told which of two designs lasts longer. Only onboard computers had a temperature ([ADR 0006](0006-onboard-computer.md)).

## Decision

- Every part and every link of a robot has a temperature, and damage from 0 (new) to 1 (broken) by five causes: load at joints and gears,
  blows, shocks, wear by turning, and heat. The engine's README has the formulas. They come from datasheets and known rules: Basquin
  and Miner for repeated loads, half the life per 10 K, heat that flows from real losses.
- Both are always worked out. They change what a robot does only with `damage=True`, so old networks and results stay as they were.
- Damage first makes things worse (hot motors are weaker, worn gears rub), then it breaks them: a dead part, or a limp joint.
- An episode starts with a new robot, a worn one (`wear`), one that lacks parts (`broken`), or the one from before (`keep_wear`).
- `LifeMeter` adds up damage and tells how many hours each part would last, weakest first.
- Materials have heat and strength in the catalog. Parts have limits only where we found a published one; for the rest the engine assumes
  something by the kind of part, which its README lists.

## Consequences

- **The hours are estimates.** Use them to compare designs. Prints vary, and most makers publish no life.
- Nothing breaks in normal use, and the weakest parts are believable. 20 s each, 4 robots:

| | Weakest part | Its life |
| --- | --- | --- |
| Rover driving | the housing of its ball caster | about 3000 h |
| Humanoid walking | feet | about 25 h |
| Open Duck Mini walking | feet, then knee servos | about 15 h, 35 h |
| SO-101 waving into its table | lower arm | about 3 h |

- Walking robots load their joints in peaks at touchdown, which are too high between rigid parts ([ADR 0025](0025-something-holds-every-joint.md)).
  Smoothing helps, but their lives are probably still too short.
- Four first guesses made healthy robots break, and were replaced by others with a reason: impact strength is that of prints without a
  notch; a welded body is as strong as the stronger side of its seam; a link is at least a fifth solid;
  loads take 10 ms to get through printed limbs and gears, not 5. Before that last one, 7 of 48 ducks broke a knee within 20 s of walking, and then
  none, as the real ones walk for hours.
- With the effects off, all 258 signals of six worlds (rover, rover in a storm, humanoid, duck, arm, LeKiwi) are the same to the last bit as before.
- Simulation is 3 to 5 % slower.
- A slow rover is hard to hurt. Its wheels slip before its motors stall, so they stay cool against a wall, and blows at its speed barely count.
- Two rovers trained alike, one with a price on damage (`goal-careful.toml`), on 1000 unseen arenas: the priced one takes 26 % less damage
  when new and 46 % less when worn, and reaches the goal as often (92 % and 82 %). It doesn't touch things less. With two parts broken it
  is worse (43 % against 52 %). One training each, so this is a first sign and no proof.
- Being careful should matter more for robots that can hurt themselves, such as the humanoid, the duck and the arm. Nobody has trained them for it yet.
- Not modelled: limbs that come off, play in gears, worn tyres, fire, damage to what a robot hits, heat from link to link, and layers of a print
  that come apart. Practice on the graphics card doesn't know damage.
- What is broken reads as NaN. Only the rover's task copes with that so far.

## Amendment 2026-12-21: soft shapes take their own blows

A shape made of a softer (lower tensile strength) and tougher (higher impact strength) material than its link, such as
a TPU pad on a printed shin, now takes the blows that strike it: they count against its own impact strength over its
face (its two longest sides), not against the link's section. Before, a pad changed nothing, while a bare PLA knee on
oak sees 51–79 MPa by Hertz and a padded one 0.7–2.1 MPa (`docs/physics/cleaning-audit.md`, sections 7 and 9).

Every motion of every existing world is the same to the last bit. Of 343 signals of seven worlds (60 steps, three
seeds), four changed, all health signals of robots that have such shapes:

| World | Signal | Largest change |
| --- | --- | --- |
| Rover in a furnished room (rubber wheels) | load | 0.023 → 0.0024 |
| Open Duck Mini (TPU soles) | load | 0.19 → 0.028 |
| Open Duck Mini | damage | 5.9e-5 → 6.3e-9 |
| Open Duck Mini | harm | 2.0e-5 → 1.4e-9 |

The duck's PLA foot took loads above PLA's endurance at each step while its TPU soles did the stepping, so the
"feet, about 15 h" above was too short for the duck. The old numbers were wrong, so the change stays. A bare hard link
on a hard floor is still judged by its section, not by contact pressure: that needs a stiffness for every material.

## Amendment 2026-12-21: clutches, and parts that a link carries

From the hands engineer's fall study (ADR 0028) and `docs/physics/cleaning-audit.md`, section 12.

- **Clutch.** A drive may have a slip clutch between its gears and its joint (`JointControl.clutch`, framework
  `clutch` on a joint): the motor turns a horn of its own, which turns the joint through dry friction up to
  `slip_nm`. Its gears are loaded with what the clutch passes on, not with the motor's inertia times what a blow
  does to the joint. Slipping warms the motor by torque × slip speed and wears it by the turns slipped over
  `life_turns`, a figure that makers give (a Polyclutch: 20–30 million turns at its rated heat). The encoder is on
  the horn, so a slip shifts the joint against its command.
- **Carried parts.** The section rule judged a link by the shape nearest its joint, which could be a part that it
  carries: the gripper's jaw was judged as a beam of steel, its bearing. A shape may now be `carried` (framework:
  `carried: true` on a link's part), and the rule takes the link's other solid shapes. Not the default, since a
  servo's case is often what holds a printed arm together.

- **Starts that are not falls.** Broken palms and jaws in the getting-up exam with grippers came from the start, not
  the fall: a random posture put a gripper into the floor or into the robot's own legs, and MuJoCo pushed it out
  with hundreds of newtons. Those starts are drawn again or lifted now (robots-gym). Damage needs a world that
  begins at rest, without shapes inside each other.

Both rules are opt-in: every signal of the seven worlds is the same to the last bit (`measure/record.py`).
