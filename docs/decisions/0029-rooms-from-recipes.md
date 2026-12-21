# 0029: Rooms from recipes

- Status: accepted
- Date: 2026-12-21

## Context

The humanoid has to tidy up and clean rooms that look lived in. `RoomLayout::generate` puts objects
along the walls of a box. It has no doors, drawers, kitchens or dirt, and nothing is out of place.
An interior expert wrote down what real rooms are like (`docs/rooms/rooms.md`, `mess.csv`,
`assets.csv`), with 45 rules in its section 9.

## Decision

- One recipe per room type, as RON in `modules/objects/rooms/`: living, kitchen, bedroom, child,
  hall and office. A recipe gives sizes, doors and windows, furniture with where it stands, decor,
  mess per level and dirt zones. One room per scene; a flat can join rooms by their doors later.
- `RoomLayout::furnish(seed, recipe, config, objects)` makes a room step by step, checks it with
  `check()` and tries again until no "must" rule fails and at most two "should" rules do.
  `generate` stays as it was, bit for bit.
- Cabinets, wardrobes, kitchen modules, beds and room doors are built from panels. Doors, flaps and
  lids turn on engine `Hinge` joints, drawers run on `Slide` joints, with the physicist's numbers:
  runners μ 0.06 of the drawer's weight, damping 3 N·s/m, stops at full travel, cabinet doors 0.08
  N·m and 110°, room doors 0.2 N·m, unlatched.
- What the robot must reach is within its reach band (0.12 to 0.90 m) and opens with at most 22 N.
  Homes out of reach get nothing.
- Dirt is a spawn list for the engine's specks: 10 cm squares per zone, up to 10^5 specks per room.
  A speck stands for more mass when the real dirt would need more.
- Clothes are plain data (`Garment`), spawned as the engine's cloth (ADR 0030). The engine has no
  jacket or scarf yet: they are a T-shirt and a dish towel.
- Things out of place keep their COCO names; things without one get our own.
- The operator reads the room through `entries`, `dirt_patches` and `support_at`. robots-gym turns
  them into its `RoomView` (`GeneratedRoom`), with live positions, open doors and specks left.

## Consequences

Measured on this computer. Generation: release build, 200 rooms per type at mess 2, every room keeps
every "must" rule. Simulation: the humanoid standing in a room of mess 2, 4 threads (`taskset -c
0-3`), 3 rooms of 10 s each; "make" is generating and spawning, with laying down the cloth. The
computer was shared with other jobs (load 17 to 23 on 16 cores), so the simulation's speeds are low
and noisy.

| Room | Make, mean (p95) | Tries | Furniture | Doors, drawers | Things | Clothes | Specks | Sim (worst) | Make in sim |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| living | 113 ms (348) | 2.3 | 7.3 | 1.9 | 13.1 | 0.6 | 16 700 | 4.5× (2.4×) | 1.9 s |
| kitchen | 29 ms (96) | 5.5 | 13.2 | 15.1 | 11.5 | 0.4 | 23 400 | 6.2× (2.4×) | 0.7 s |
| bedroom | 23 ms (69) | 2.1 | 5.0 | 4.5 | 4.3 | 5.3 | 10 600 | 3.6× (2.3×) | 5.1 s |
| child | 101 ms (252) | 1.4 | 6.0 | 2.8 | 27.8 | 2.2 | 29 500 | 3.2× (0.7×) | 2.8 s |
| hall | 6 ms (18) | 1.4 | 4.2 | 0.7 | 9.1 | 0.4 | 76 400 | 6.7× (3.5×) | 0.2 s |
| office | 21 ms (64) | 2.2 | 5.7 | 1.5 | 14.8 | 0.0 | 11 300 | 4.3× (3.4×) | 0.3 s |

`rules.txt` (`go-task room:make -- --many 200 --mess 2`) also gives, per piece and per mess item,
how often rooms hold it against the recipe; it should be at least 0.7 of it. After the interior
expert's review the pieces are there (TV 0.84 of 0.95, wardrobe 0.86 of 0.85, nightstand 0.64 of
0.85, kitchen table 0.52 of 0.70); what is short is mess on full surfaces (kitchen counters, the
office desk) and items whose home is rare (hall wardrobe, umbrella stand).

How the generator keeps rooms full:
- A sofa and its TV bench are placed as a pair; if no wall across fits, the bench goes on a wall and
  the sofa faces it, against the far wall or out in the room with a walkway behind.
- An eat-in kitchen is decided first: larger, with its counters on one wall or in an L, and its
  table against a wall. Counters run up to 5.5 m; gaps to a corner or wall are closed.
- Items may have a second place (`or`), mirrors hang (`hung_m`), the wardrobe comes before the bed.
- A piece is placed only where it leaves a person-wide path to every front and door (P1), where its
  doors swing free (D7), and either touching or with room for the robot beside it (P5), except on
  legs. Desks may stand over radiators.
- A thing on the floor is placed only where the robot still reaches every place, thing and home it
  reached before (P2), and not in front of what opens. A thing that doesn't fit is skipped, not the
  rest of its item. Dirt the robot can't get to is left out.

Physics of the pieces (the physicist's audit, section 11):
- Magnet catches and the fridge's seal (20 to 40 N) are an engine `Catch` on the joint: it holds
  with the full force when shut and lets go some 6 mm open.
- Kitchen units and storage over 0.69 m are fixed, as if anchored to the wall as ASTM F2057 advises.
  Low open storage stands free, and so does low storage with drawers or doors (bedside tables, TV
  benches, pedestals; `free_storage`, on by default). It first halved the living room's speed: the TV
  bench stood on its front kick board only and tipped back 8.6° onto the wall, where its drawers ran
  past their stops under the catch. On a plinth the sides now reach the floor. A free piece starts
  with drawers and lids at most 0.4 open (wide open, a nightstand rocked on its front edge for good),
  and a toy box's lid stops at 85°, short of the wall behind it.
- Drawer boxes have 3 mm hardboard bottoms and 8 mm backs: a drawer weighs about 3 kg, not 6.
- Runner friction stays fixed: MuJoCo's `frictionloss` can't follow the load in the drawer, and
  contacts between a drawer and its cabinet are excluded.

Clothes: at most 8 per room. Cloth at rest costs nothing, but laying it down costs about 0.6 s a
garment when the room is made, more among many things; 8 keeps a bedroom near 5 s. The spec's 12 to
20 garments in a messy bedroom need a faster lay-down in the engine. Jackets and scarves are a
T-shirt and a dish towel of heavier fabric (0.7 and 0.15 kg); towels are bath or dish towels.

- Tests: same seed same room; 200 rooms per recipe keep every must rule; doors and drawers open to
  their stops; a free cabinet on a plinth stands level and sleeps; a box stands upright and on its
  side but not tilted; cloth weighs what the room says; `generate` unchanged.
- Open: door handles (0.95 to 1.05 m) are above the reach band, so doors are pushed by the leaf.
  The fridge's seal needs more than 22 N, so food goes to the cupboard. Soft-close and self-closing
  hinges are not simulated. No sliding wardrobe doors. Halls have 2 to 3 doors, not 3 to 4.

### At rest from the start (second round)

A room must run at least in real time on 4 threads: at most 1 s of CPU time (all threads of the
process, `time.process_time()`) per simulated second. Measured with the humanoid standing, mess 2,
`taskset -c 0-3`, gym seeds 1 to 3, the first 5 s of each room, so settling at the start counts.

| Room | Before: mean (worst) | After: mean (worst) |
| --- | --- | --- |
| living | 0.24 (0.34) | 0.24 (0.42) |
| kitchen | 0.15 (0.16) | 0.19 (0.21) |
| bedroom | 0.39 (0.50) | 0.35 (0.45) |
| child | 0.72 (1.59) | 0.73 (0.86) |
| hall | 0.20 (0.26) | 0.22 (0.26) |
| office | 0.14 (0.16) | 0.13 (0.15) |

"Before" ran under a CPU cap shared with other jobs (load 40 to 70), "after" on a quieter machine
(load 7 to 11, 66 to 67 °C, the session capped at 6 to 10 processors). CPU time is less sensitive
to load than wall time, but not immune: the robot alone takes 0.08 here, and 0.05 in a quieter hour
(load 5), when the worst child room took 0.67. The rooms differ from before, as generation changed.

What kept rooms awake, found by counting awake trees and contacts per second:
- Cloth touching what moves: a garment by a laundry basket or over a plush kept both awake (the worst
  child room, 1.59). Garments keep 12 cm from things and from free furniture, and off rug edges,
  where a heap never comes to rest. The hall bench, with its shelf, counted as free storage: a jacket
  on it kept both awake. Benches are fixed, as this record says.
- Things that don't stand as placed: books on their edge on a bed, a 37 cm teddy upright, a mug
  wedged against the TV's foot. `Balance` (the centre of mass of the convex pieces against the
  outline the thing stands on, with a 6° lean to spare) decides: what would fall over lies the other
  way, or down if it stands neither way. Things on a surface keep clear of furniture standing on it.
- Toys of 32 convex pieces each: solid things under 0.2 m that aren't hollow collide as one hull.
- Free storage, above.

Stacking: plates (half the time, up to 4) and bowls (up to 3) go on a same item on a surface,
smaller on bigger; a pile is one place for rule M4. Plates and bowls stow at 0.4 of their box, and
cups and pans go to the sink and dishwasher too. Kitchens now hold 2.8 plates, 2.8 cups, 0.7 bowls
(wanted 3.6, 3.15, 2.0; were 2.9, 2.1, 0.3).

Other shortfalls: a rug of up to 10 mm may lie under a door's sweep, as D2 allows (living rug 0.20 to
0.50 of 0.70); the hall wardrobe is narrower and shallower (0.17 to 0.26 of 0.50); the office
pedestal is 0.45 of 0.60 (was 0.37). More tries (80, not 40) filled rooms closer to the recipe, but a child's
room then held 59 things and two jittering heaps and ran at 0.97: tries stay at 40.

Still open: the umbrella (0.01 of 0.30) and the grocery bag (0.05 of 0.45) rarely find a spot in a
narrow hall: 0.6 m clear of every door, leaving the robot's way, and things on a surface are turned
at random, so a 0.9 m umbrella seldom fits a bench. A crumpled garment is lowered from one point and
swings out: its heap can land 0.7 m from where the room put it (a child's trousers ended over the
toy box), so the clearances above don't always hold. Some heaps never sleep on their own: their
points jitter 2 to 3 cm, faster than the cloth's sleep speed (0.01 m/s), and cost about 0.2 CPU
seconds per simulated second each. A rule "asleep when no point left a 2 cm ball for 1 s" fixed
them, but froze a slumping heap and broke the engine's pick-up test, so it is left to the cloth.
Raising MuJoCo's sleep tolerance tenfold did not put chattering toy animals to sleep; it was left
as is. Clothes in the child's room fell from 2.15 to about 1.5 a room (wanted 2.8) with the
clearances.
