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

Measured on this computer. Generation: release build, 200 rooms per type, every room keeps every
"must" rule. Simulation: the humanoid standing in a room of mess 2, 4 threads (`taskset -c 0-3`),
3 rooms of 10 s each; "make" is generating and spawning, with laying down the cloth.

| Room | Make, mean (p95) | Tries | Furniture | Doors, drawers | Things | Clothes | Specks | Sim, no camera (worst) | Sim, camera 320×180 (worst) | Make in sim |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| living | 15 ms (57) | 1.8 | 5.2 | 0.7 | 6.6 | 0.4 | 15 700 | 10.1× (4.6×) | 3.0× (2.0×) | 0.3 s |
| kitchen | 17 ms (53) | 3.9 | 10.9 | 13.4 | 7.2 | 0.3 | 20 500 | 4.4× (3.2×) | 2.4× (2.1×) | 1.3 s |
| bedroom | 60 ms (175) | 20.3 | 3.5 | 3.1 | 2.3 | 2.2 | 11 100 | 4.3× (2.1×) | 3.6× (1.5×) | 4.7 s |
| child | 8 ms (24) | 4.6 | 5.0 | 1.2 | 8.4 | 0.4 | 28 000 | 7.3× (6.1×) | 3.0× (2.7×) | 0.3 s |
| hall | 1 ms (4) | 2.6 | 3.4 | 0.3 | 3.1 | 0.1 | 76 000 | 8.9× (8.1×) | 3.6× (3.1×) | 0.2 s |
| office | 9 ms (29) | 4.8 | 5.5 | 1.0 | 10.4 | 0.0 | 11 400 | 6.5× (6.2×) | 3.2× (3.0×) | 0.2 s |

Every room runs faster than real time at 4 threads. Cloth that moves costs about 0.35 s per
simulated second per garment (ADR 0030), so at most 5 garments per room by default.

- Tests: same seed same room; 200 rooms per recipe keep every must rule; doors and drawers open to
  their stops; `generate` unchanged.
- Open: door handles (0.95 to 1.05 m) are above the reach band, so doors are pushed by the leaf.
  The fridge's seal needs more than 22 N, so food goes to the cupboard. Soft-close and self-closing
  hinges are not simulated. No sliding wardrobe doors. Toy counts are lower than `mess.csv`, for
  speed. Halls have 2 to 3 doors, not 3 to 4: with more, nothing fits beside them.
