# 0040: Checking a robot as a whole, and families of designs

- Status: accepted
- Date: 2026-12-22

## Context

Whoever brings a robot learns what is wrong with it one error at a time, from `build_robot` or `build_jointed`, or
from training going badly. Nothing shows what it weighs, what its supplies must deliver, which parts are inside each
other or what holds each joint. The roles (ADR 0035) are checked, but not shown.

Every episode trains on the same robot. The `generations` search (ADR 0027) varies designs by replacing text in the
robot file, which breaks when a number is written another way and can't change a body. A real robot is built
slightly differently from its drawing, and a policy should not depend on one drawing.

## Decision

- `framework::check` reads a robot file with its body (`RobotFile`) and builds it as `build_robot` or
  `build_jointed` do. `check()` gives errors and warnings, the mass of each body, the power budget of each supply
  (typical, peak, limit: engine's new `Netlist::supplies`, which the peak warning now uses), shapes or parts inside
  each other by over 1 mm as the robot starts, what holds each joint (`holds`, which the floating-joint check now
  uses) and the roles. A robot passes without errors and without overlaps. It prints as text and as JSON.
- `cargo run --example check -- ROBOT.ron [--parts DIR] [--body DIR] [--carry DIR@X,Y,Z] [--json]` in framework, and
  `go-task check-robot` in the starter, print it and exit with 1 on failure.
- `framework::variants`: a typed `Variants` file of choices. A choice is named options (fields that change
  together) or a range (one number for some fields, set or as a factor). A path names a field of the robot file,
  or of its body after `body.`, by field names, list elements by name, part or kind, `links.NAME` anywhere in a
  body, and `x`/`y`/`z` in tuples. Edits are made in a tree of the RON text, so struct and enum names stay, and
  unknown paths are errors. The original is always one option.
- robots-gym: `WorldConfig(variants=FILE)` draws the file's `count` variants once. Each is checked with `check` and
  built with the robot's own loader; it is dropped, with the reason, if either fails or its signals differ from the
  robot's. Each episode draws one of the kept variants from its seed through a salted hash. `practice(variant=i)`
  exports one MJCF per kept variant.
- training's `generations` takes `variants = FILE` instead of `[choices]`; a range there gives `low` and `high`.
  The text form still works.

## Consequences

- Without `variants` nothing draws and nothing changes. A file whose variants equal the robot gives the same bits
  (test), and the typed `rover-variants.ron` gives the same bits as the text form for each of its 9 options.
- 50 variants of the Open Duck Mini: 34 kept, 16 dropped, all for shins of 1.43 to 1.58 times their length, which
  leave a gap of over 8 mm at the ankle. Each kept one exports an MJCF that MuJoCo 4.2 loads.
- 50 variants of the rover: 35 kept, 15 dropped, all because the pack moved into the Pi (by 1.0 to 4.5 mm).
- Variants are built when the world is built: 0.12 s for 50 rovers, 22 s for 50 ducks with their looks (the check
  of what holds each joint runs over the meshes), 4 s without looks. Stepping costs the same: 0.015 s per
  simulated second for 8 ducks and 0.008 s for 8 rovers on 4 threads (`taskset -c 0-3`), with or without variants.
  Off by default, the furnished room with the humanoid is unchanged.
- A variant may not change what the robot measures or does (its signals); a different number of joints is a
  different robot. Its body edits apply to the robot's own body, not to one it carries.
- Overlaps are exact for spheres against boxes, spheres and cylinders; otherwise boxes around the shapes are
  compared. Looks collide as the shapes, as in the simulator. Shapes of links welded together are not compared.
- The check found nothing wrong with the shipped robots. Box corners of LeKiwi's round plates first showed false
  overlaps with its rollers, which is why cylinders are exact against spheres.
- `go-task check-robot` in the starter needs the next framework release, and the starter's `Cargo.lock` gains
  `serde_json` when the pins are bumped.
