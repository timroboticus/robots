# 0041: Variants of objects

- Status: accepted
- Date: 2026-12-22

## Context

Every room draws from the same 170 objects in the same size, colour and weight, all with friction 0.5. A
policy can learn one mug instead of mugs. Real homes have cups of many sizes, heavier and lighter
books, slippery plates and grippy shoes.

The engine keeps every mesh it has seen, by id, for the cameras and the viewer, and never lets one
go. A new mesh per room would fill the graphics card.

## Decision

- engine: `MeshAsset::varied(scale, tint)` makes a stretched, recoloured copy: vertices and convex
  pieces scaled per axis, normals by the inverse, the tree for rays built again, a new id.
- objects: `Objects::varied(seed, &Variation)` is a copy in the same order. Every footprint,
  `Top`, `Balance` and rule then sees the varied shape, and nothing in furnishing changes.
- Each object has 8 variants (`VARIANTS`), drawn from its id and kept in the loaded `Objects`. A
  room picks one per object from its own salted seed. So the cameras keep at most 8 meshes per
  object.
- A variant scales the whole object by up to ±12 % and each side by ±4 % more. Sizes stay within
  the real sizes of the class where we know them (a cup 7 to 14 cm across). Furniture changes by
  ±5 % and ±2 % at most. `Top` and `Balance` are scaled exactly, not computed again.
- Colours: each surface's colour is multiplied per channel, as much as its material allows
  (plastic and fabric ±17 %, wood ±6 %, metal ±2.5 %). Textures stay.
- Density (±20 %) and friction are drawn fresh for every room. Mass is density times the scaled
  volume. Friction comes from a range per material (wood 0.35 to 0.6, ceramic 0.4 to 0.7, plastic
  0.3 to 0.5, metal 0.3 to 0.6, fabric 0.5 to 0.8, food 0.4 to 0.7, paper 0.35 to 0.55, rubber 0.7
  to 1.0). Unknown classes are plastic. `Spec` has an optional `friction`, 0.5 if `None`.
- `RoomConfig.variation` and `FurnishConfig.variation`, `None` by default. A room keeps the varied
  copy; `spawn`, `entries`, `distance_to_target` and `check` use it, and `layout.objects(&objects)`
  gives it to those that index pieces and things themselves.
- robots-gym: `WorldConfig.object_variety`, off by default.

## Consequences

Off, the room draws nothing more from its random numbers and spawns the same objects with friction
0.5. But varied rooms found three old ways for a thing to start inside something, now fixed for every
room, so some rooms differ from before:
- `Floor::holds` let points inside the missing corner of an L pass at radius 0: a hat started in a
  wall.
- A thing on the floor could lie across a rug's edge, its side inside the rug.
- `pose_on` let a thing wider than a shelf stand in its middle, through a bookcase's sides.
The inner corner of an L is also kept out of a thing's footprint.

Measured on this computer, shared with seven other teams (load 5 to 20).

Generation, release build, real objects, 200 rooms per type at mess 2: every room keeps every "must"
rule, with and without variety. Average time to make a room, ms:

| Room | Off | Varied |
| --- | --- | --- |
| living | 89 | 177 |
| kitchen | 65 | 69 |
| bedroom | 43 | 55 |
| child | 103 | 102 |
| hall | 13 | 12 |
| office | 42 | 61 |

The first rooms with variety also make each object's variant once (a mesh, its ray tree).
Presence of pieces and things is as before: the same items fall short of 0.7 of the recipe as at
`d3781f0`.

Spawn: `nothing_starts_inside_anything_else` runs every room type with and without variety (stand-in
boxes, 10 seeds, nothing inside anything else by more than 2 mm). In robots-gym with the humanoid,
`VecSim.overlaps(0.002)` after the first step and after 5 s was empty for every varied room below
but one, where the robot's hand started 12 mm inside the kitchen's door (see open points).

Simulation: the humanoid standing, mess 2, `taskset -c 0-3`, gym seeds 1 to 3, the first 5 s, CPU
seconds (`process_time`) per simulated second, mean (worst):

| Room | Off | Varied |
| --- | --- | --- |
| living | 0.28 (0.48) | 0.45 (0.49) |
| kitchen | 0.23 (0.25) | 0.19 (0.27) |
| bedroom | 1.58 (2.46) | 1.12 (2.07) |
| child | 0.41 (0.68) | 0.50 (1.10) |
| hall | 0.41 (0.66) | 0.33 (0.61) |
| office | 0.14 (0.17) | 0.12 (0.14) |

Variety costs about nothing here; the load moves numbers more than it does (an earlier run gave
bedroom 1.15 off, 1.17 varied). The bedroom is above real time with and without variety, far from
the 0.35 of ADR 0029: that is not from this change, and needs a look on a quiet machine.

Still open:
- In one varied kitchen (gym seed 3) the humanoid's hand starts 12 mm inside the room's door. The
  start is drawn near the door; the robot's arms are not part of `robot_radius_m`.
- With the real objects (not in CI), two older tests fail at `d3781f0` already: a bedroom door leaf
  starts 13 mm inside its frame, and a bedroom's cloth weighs 0.90 kg against 0.62 said.
- Class sizes and materials are a table in code, by COCO class. A class that the table lacks gets
  plastic and no size limit.
- Textured surfaces change only in how much of each colour they reflect, not in pattern.
- Furniture built from panels (cabinets, beds, doors) does not vary here.
