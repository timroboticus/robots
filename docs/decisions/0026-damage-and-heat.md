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
