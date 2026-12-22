# 0047: Nothing starts inside anything else

- Status: accepted
- Date: 2026-12-22

## Context

`go-task worlds:audit` builds every kind of world with every robot, 100 seeds each, and lists the solids that are
inside each other by more than 1 mm right after the start. With engine 0.13.0 ... robots-gym 0.9.0 it found:

- A fallen humanoid 1–3.4 mm in the floor or a block (17 of 100 seeds). It is tossed from 0.6 m and is measured
  0.2 s later, as it lands. A link that hits the floor at 2 m/s goes about 0.37 × speed × time constant into it
  (4 steps, 4.2 ms) before the contact stops it. At rest it lies 0.05 mm deep. The meshes are not the cause: a
  link collides as the hulls of its shapes, the same shapes that set the height it stands at.
- Furnished rooms (6–9 of 100 seeds per robot): chairs tucked into the legs of kitchen tables, a radiator in
  desk legs, a mirror hung over a door, a door leaf in a static object, an open cabinet door in a chair, drawer
  handles in a wall, a remote in a sofa, books 1.2 mm in a mattress. Furnishing works with footprints and
  heights, which are only near the collision shapes, and each way of placing something checks other things.
- objects' `nothing_starts_inside_anything_else` failed with the real objects (bedroom 1: the mirror over the
  door, 10–12 mm into the leaf).
- A robot could start in the swing of an open door leaf.

## Decision

- A furnished room is checked as MuJoCo sees it. Once a room passes its rules, `furnish` spawns it into a `World`
  of its own and asks the engine's new `start_penetrations(world, tolerance)` for solids inside each other by
  more than 0.5 mm. This costs a few milliseconds per check.
  - A thing that is in something is lifted out by the depth, with what lies on it, and the room is checked
    again. Most were 2–30 mm deep in a sofa's seat, a bed, a shelf or a coffee table on a rug (the rug lifts the
    table, not what is on it). Before, the contacts threw them out in the first steps.
  - Anything else, or a thing still in something after 4 cm, throws the room away like one that breaks a rule,
    and the next is tried: mostly chairs in table legs, open doors and drawers in each other, furniture over
    radiators and the mirror over a door.
  - Of 600 rooms (100 of each type, default settings), 149 had a thing lifted and 113 needed another try.
- Two walls overlapped by their thickness in the inner corner of an L. A wall now ends there, where the next
  one turns away from the room and already fills the corner.
- A robot starts on top of a rug that is within its radius (`RoomLayout::floor_height`), not in it (77 of the
  600 rooms).
- The robot's start keeps clear of the door leaves as they stand at the start
  (`Interior::clear_of_leaves`). The start is drawn again only when the first draw is not clear (17 of the 600
  rooms), so other rooms keep their start.
- An episode that starts fallen lets the robot land first: after the usual settling, the simulation runs until
  every body of the robot moves slower than 0.15 m/s for 0.1 s, at most 2 s more. That is before the firmware
  starts to get up (it waits for 0.3 s of calm), so getting up is unchanged; the episode starts with the robot
  lying.
- objects' trousers weigh 0.45 kg, as the engine's cloth does (it said 0.31 kg).

## Consequences

- The audit finds no overlaps.
- Rooms where something was inside something else, and every fallen episode, start differently. Everything else
  gives the same signals as before.
- `go-task worlds:audit` before → after, seeds of 100 with overlaps over 1 mm: rover rooms 9 → 0, duck rooms 9 → 0,
  humanoid fallen 17 → 0, humanoid rooms 6 → 0, lekiwi rooms 6 → 0; every other world 0 before and after.
- Signals of 20 steps, same seeds before and after: identical in every arena, terrain, stairs, course and
  table world and in rooms without a recipe. Changed: every fallen seed (it starts landed), and 35–44 of 100
  recipe rooms per robot (things lifted, rooms tried again, starts on rugs or away from doors).
- A shipped get-up firmware still gets up in the same 19 of 30 fallen seeds, 0.4–1 s sooner after the start.
- Humanoid, `taskset -c 0-3`, one environment, local build: living room 3.1× real time (2.6× before), kitchen
  11.9× (5.5×). A reset of a living room takes 0.96 s (0.65 s): some rooms are checked more than once.
  The bedroom with clothes runs at 0.7× real time, before and after: its cloth, not this change.
- Contacts still give a few millimetres for a step or two when something hits at 2 m/s or more, as when a robot
  falls during an episode (deepest 3.5 mm in 30 fallen episodes of 15 s; 4.3 mm before). Fixing that needs a shorter time step, which costs real time on personal computers.
