# 0039: Every robot built slightly differently

- Status: accepted
- Date: 2026-12-22

## Context

Two robots built from the same parts are not the same. Servos of one series differ by a tenth in their figures
(Feetech gives ± 10 % on its no-load ones), a horn sits on its spline a little off zero, cells of a batch differ
in resistance and capacity, and two prints of one file differ in mass and grip. The simulator built every robot
exactly as its datasheets say, so a policy could rely on details that no real robot has.

Training drew its own spread instead, in three `Spread` classes (robots, arm, duck) with numbers typed in: the same
friction for every shape, the same factor on every mass, no zero offsets for most robots. Nothing tied them to the
parts.

## Decision

- The catalog says how much a part or a material may differ:
  - `MaterialSpec.tolerance`: lowest and highest friction, and ± share of density. Without it ± 15 % friction and
    ± 3 % density.
  - `PartSpec.tolerance`: ± shares of a motor's torque constant, winding resistance and friction, of a joint
    drive's gear efficiency, a servo's or drive's zero offset (rad), a battery's internal resistance, and how much
    capacity it may lack. What is missing comes from the kind of part (`PartSpec::tolerance()`): servos and DC
    motors 10 % in torque constant and resistance, 20 % in friction, a servo's zero within 0.02 rad; brushless
    motors 5 % and 7 %; cells 20 % in resistance and up to 5 % less capacity. A servo's stall torque counts its
    own gears, so its gear efficiency doesn't vary.
  - The parts module gives them for its materials and the parts that robots move with: Feetech STS3215 (both),
    STS3250, XM430, MAD motors, the B-G431B drive and the batteries. Most are estimates and say so.
- engine draws them (`engine::spread`), only from a seed and `amount` (0 to 1), so that 0 changes nothing at all:
  - `Circuit::vary(amount, seed)` once per robot: every joint's motor (torque constant and with it the induced
    voltage, resistance, friction and drag), its drive's gear efficiency (at most 1) and zero, DC motors the same,
    and batteries in the circuit's own copy of the netlist. A drive's encoder reads its angle less the zero, so
    the joint holds off by it. Each part takes seven numbers in netlist order, whatever it is.
  - The `Spread { amount, seed }` resource: when the scene compiles, every shape of a robot with a circuit takes a
    friction in its material's range and a mass within its density tolerance, and every body with its own inertial
    a mass and inertia, each from a stream of its own keyed by its name. Recompiling gives the same robot.
- robots-gym: `WorldConfig(spread=0.0)` (0 to 1). Every episode draws a new robot from its seed; with `keep_wear`
  the same robot goes on with the same build. `practice()` exports the ranges at 1 as `spread`: per shape friction
  and mass, per body mass, per joint strength and friction factors and the zero offset, by the MJCF's names.
  framework's `JointedBuild::spread()` works them out.
- training: one `Spread` in `gpu/spread.py`, whose `None` fields aren't drawn. The presets `ROBOTS`, `ARM` and
  `DUCK` are the old classes' numbers and draw in the same order, so a seed gives what it gave. Contact softness,
  a sloped floor, volts and zero and tilt offsets are fields that every robot can use. With `parts=True` the
  robot's shapes, bodies and joints are drawn from the exported ranges instead, where there are any.

## Consequences

- A robot's spread comes from its parts. A new robot gets one without anyone typing numbers.
- At `spread=0` every signal is the same as before, bit for bit (tests in engine and robots-gym).
- A held joint now differs from what its servo reads by up to its zero offset. Programs that compare the two, such
  as getting up, see it only with `spread` above 0.
- Not drawn yet: sensors (noise and bias have their own models), backlash, the bearings' and the design's own
  joint friction, part masses beyond their material's density, and anything off the robot.
- Shapes are keyed by name, so two robots of one design in one world are built alike.
- Exported ranges are used in training only with `parts=True`; the presets stay as they were, so nothing trained
  so far needs to be trained again.

## Measurements

- engine: the same seed gives the same parts, bit for bit; amount 0 gives the factors 1 and offset 0 exactly; 10 000
  draws of each part and shape stay within their tolerances. A joint drive held its arm off by its drawn zero
  (within 1e-3 rad of what it read), and with `vary(0, ..)` every signal and the compiled masses are the same bits.
- Exported ranges: the duck's TPU sole has a friction of 0.45 to 0.8, the SO-101's aluminium camera post 0.4 to
  0.65. 8 ducks and 8 arms with `parts=True` had every shape's friction and every body's mass within them.
- The presets drew exactly what the old classes drew with the same torch seed: every model field that they touch,
  the volts and the duck's friction, zero and tilt offsets, for the duck, SO-101 and the humanoid.
- Cost: none that shows. The humanoid in a living room of mess 2, `taskset -c 0-3`, seeds 1 to 3, 5 s each,
  processor time per simulated second, development build, on a machine shared with other builds (load 20 to 30):
  spread 0: mean 0.35 (worst 0.41); spread 1: 0.39 (0.49), within what the load changes. A rover in the same rooms
  gave 0.29 (0.39) and 0.25 (0.32). Drawing happens once per episode, before compiling.
