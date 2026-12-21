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
  Low open storage stands free. Low storage with drawers or doors (bedside tables, TV benches,
  pedestals) stands free with `free_storage`, off by default: free, a living room ran at half speed.
- Drawer boxes have 3 mm hardboard bottoms and 8 mm backs: a drawer weighs about 3 kg, not 6.
- Runner friction stays fixed: MuJoCo's `frictionloss` can't follow the load in the drawer, and
  contacts between a drawer and its cabinet are excluded.

Clothes: at most 8 per room. Cloth at rest costs nothing, but laying it down costs about 0.6 s a
garment when the room is made, more among many things; 8 keeps a bedroom near 5 s. The spec's 12 to
20 garments in a messy bedroom need a faster lay-down in the engine. Jackets and scarves are a
T-shirt and a dish towel of heavier fabric (0.7 and 0.15 kg); towels are bath or dish towels.

- Tests: same seed same room; 200 rooms per recipe keep every must rule; doors and drawers open to
  their stops; cloth weighs what the room says; `generate` unchanged.
- Open: door handles (0.95 to 1.05 m) are above the reach band, so doors are pushed by the leaf.
  The fridge's seal needs more than 22 N, so food goes to the cupboard. Soft-close and self-closing
  hinges are not simulated. No sliding wardrobe doors. Kitchen counters hold too little mess:
  plates and cups don't stack yet. Halls have 2 to 3 doors, not 3 to 4.
