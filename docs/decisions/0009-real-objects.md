# 0009: Real objects are prepared on the user's computer

- Status: accepted
- Date: 2026-12-19

## Context

Vision models made by others need real things to recognise, in real sizes. Meshes are large, and their
licences differ from ours.

## Decision

- A module `objects` lists what each object is, and pins the originals by URL and SHA-256. Each user's
  computer downloads and prepares them: a few thousand triangles, one 1024-pixel texture per material,
  convex pieces for physics. No pack is published and nothing is committed.
- Only Poly Haven (CC0) and Google's scanned objects (CC-BY 4.0). `CREDITS.txt` is written beside them.
- Robot cameras trace meshes with an acceleration structure per mesh. Light for curved shapes is stored
  in a coarse grid through the room.
- Furniture stands still; small things have mass and can be pushed.
- The old arenas stay as they are, so trained policies see the same world.

## Consequences

- Setup takes about two minutes on a Ryzen 7 7800X3D, plus compiling, and needs the two sites to be up.
- On an RTX 4070 Ti a 640×360 picture of a furnished room takes 2–8 ms, and 15 ms in the dark with the
  headlight on.
- Masses are estimates. No glass, people or moving furniture.
- Surfaces in direct sunlight show grain.
