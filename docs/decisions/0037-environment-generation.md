# 0037: Environment generation approach

- Status: proposed
- Date: 2026-12-22

## Context

`docs/vision.md` left the environment generation approach open. By now worlds come from several places: the engine's
arena (walls and obstacles), stairs, the course and the places where a robot has fallen (robots-gym), furnished rooms
and rooms from recipes (objects, ADR 0029), and an arm's table. Each was written on its own, with its own seed.

Nothing checked what they built. An audit of every kind of world with every robot found, right after the start:
- the arena's walls inside each other at all four corners, by 0.3 m;
- arena obstacles inside each other, in about a third of the arenas of 25 obstacles and in every crowded one;
- walls of rooms from recipes inside each other at the corners, by 10 cm;
- furniture up to 16 mm in the floor and in walls, because its convex pieces reach past what one sees;
- furniture legs in rugs, and a fallen robot's walls inside the arena's obstacles.

The floor was also always flat, so a policy never met a slope, a kerb or gravel.

## Decision

A world is made by generators that are combined, each a plain function of a seed:
- **Each generator has its own seed stream.** A new one draws from the episode seed with its own salt, so turning it
  on or off leaves every other draw the same. With a new feature off, a seed gives the same world, bit for bit.
- **Each generator checks itself.** It knows what it built (`Block::overlaps`, the heights of the ground) and refuses
  or levels what would pass through something. Tests run it over many seeds.
- **One audit checks them all.** `Physics::penetrations(tolerance_m)` lists any two solid shapes inside each other,
  fixed ones included; static geoms are named `static/<name>/<number>`. `go-task worlds:audit` builds every kind of
  world with every robot, 100 seeds each, on 4 threads, and reports the seeds where something overlaps and the
  processor time per simulated second.
- **A level knob.** Generators take a size or a roughness from 0 to 1, drawn per episode from a range in
  `WorldConfig`, so that a curriculum can turn them up (planned: `WorldConfig.at(level)`).
- **What one stands on is a `Ground`.** `height_at(point)` is what robots, things and goals are placed on. Stairs,
  terrain and the arena are grounds.

The first new generator is uneven ground (`TerrainConfig`, robots-gym's `terrain=(low, high)`):
- A MuJoCo heightfield (`Shape::Heightfield`), in tiles of 16 × 16 cells, with points 0.1 m apart and at most 256
  along a side. Hills, rolling ground, rough patches and ramps are heights; kerbs and gravel are fixed boxes on it that
  count as floor.
- The ground fades to flat at the walls. It is level under each wall, obstacle, kerb, stone and flight of stairs, and
  around the start. A point under something fixed stays as it is, and the next thing stands at least that high, so
  nothing fixed is ever inside the ground.
- `height_at` uses the same two triangles per cell as MuJoCo; a test casts rays at 200 points and finds MuJoCo's
  surface within 0.1 mm.

## Consequences

- `go-task worlds:audit`, 100 seeds of each, seeds with anything inside anything by more than 1 mm right after the
  start:

  | robot | arena | terrain | stairs | terrain + stairs | course | fallen | rooms | table |
  | --- | --- | --- | --- | --- | --- | --- | --- | --- |
  | rover | 0 | 0 | | | | | 6 | |
  | duck | 0 | 0 | 0 | 0 | | | 15 * | |
  | humanoid | 0 | 0 | 0 | 0 | 0 | 17 | 8 | |
  | SO101 | | | | | | | | 0 |
  | LeKiwi | 0 | 0 | | | | | 16 * | |

  \* before the last fix to rugs, which brought the rover from 15 to 6 and the humanoid from 16 to 8.
- Left over, in furnishing (objects): a radiator in a desk's legs, a chair in a kitchen table's legs, an object in a
  door frame, one room corner of two walls, and small things that land 1–4 mm into the floor. The fallen humanoid
  lands 1–3 mm into the floor in 17 seeds, within what hard contacts allow at an impact (5 mm).
- Fixed in the same change: the arena's walls meet at the corners without overlapping, and its obstacles never
  overlap; a room's convex corner is closed by one wall; convex pieces of real objects are cut to what one sees (they
  reached 16 mm past it); furniture and objects stand on a rug under them; a fallen robot's corner meets its wall, and
  arena obstacles in its way are left out; a slalom's poles stay out of the walls of its lane.
- Signals that changed, only where something overlapped: 5 of 16 default rover arenas and every crowded one (8 m, 40
  obstacles); rooms with objects whose pieces reached into the floor; courses with a pole in a wall. Stairs, the arm's
  table and arenas without overlaps are the same, bit for bit.
- Costs, processor seconds per simulated second on one thread, under `taskset -c 0-3`, 10 s of random actions, 4
  seeds, interleaved:

  | robot | arena 12 m, flat | arena 12 m, terrain 1.0 | ratio |
  | --- | --- | --- | --- |
  | rover | 0.020 | 0.028 | 1.45 |
  | duck | 0.028 | 0.037 | 1.29 |

  In the default arena of 4 m the terrain is the flat band along the walls and costs the same as the floor. A flat
  heightfield already costs as much as a rough one: MuJoCo collides a heightfield prism by prism with its general
  convex test, and a ray tests every cell in the rectangle it crosses. Tiles of 16 × 16 cells were the cheapest of 8,
  16, 32 and one piece; points 0.2 m apart were no cheaper than 0.1 m. Both are far inside real time, but above the
  1.2 times that was the aim.
- Not yet: terrain in furnished rooms, courses and fallen places; loose gravel; the `at(level)` knob; dust deposits
  on terrain (they need a box floor).
