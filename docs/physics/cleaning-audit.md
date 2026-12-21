# Physics audit for cleaning a room

2026-12-21. Does the simulation behave as a real room would when a humanoid picks things up, wipes, vacuums and
opens doors and drawers? Each finding has a measurement, a published number to compare with, how much it matters
for cleaning, and what was done.

The measuring scripts are in [`measure/`](measure/). They use MuJoCo 3.17, the version our engine links, with the
settings our engine compiles (`common.py`), or the models that the engine exports. Fixes are in `modules/engine`
(branch `clean`) with tests, and in `modules/objects`.

## Findings

| # | What | Simulation | Real | Matters for cleaning | Done |
| --- | --- | --- | --- | --- | --- |
| 1a | Slip onset of a two-jaw grip | within 1 % of 2·μ·F | Coulomb: 2·μ·F | yes | right, nothing to do |
| 1b | Which friction counts in a grip | the higher of jaw and thing: every room object is 0.5, so printed jaws grip at 0.5 | PLA on smooth things 0.12–0.4 | yes: up to 1.7× too much hold | `Pad`: the pad's friction counts alone |
| 1c | Creep of a held thing | 0.3–1.4 mm in 10 s at half of the hold (0.1 mm/s for round things) | none below the slip limit | yes: a carried mug sinks cm per minute | `Pad` turns on MuJoCo's no-slip solver: 0.0–0.012 mm in 10 s |
| 1d | Twisting in the grip | 0.07–0.35 N·m at 20 N (fixed 5 mm "patch") | hard jaws on round things ~0.005 N·m; a 20 mm flat pad ~0.12–0.15 N·m | yes: things held off their centre stay level in simulation and swing down in reality | `Pad { patch_radius_m }` |
| 1e | Jaws sinking into a thing | 0.05–0.5 mm at 5–50 N | microns (hard), 0.3–0.5 mm (rubber pad) | no | leave |
| 2a | Mass of the apple | 0.18 kg in 0.42 l, 0.43 kg/l | apples 0.80–0.85 kg/l, so 0.34 kg | yes (weight in the hand) | fixed in `objects` |
| 2b | Inertia of hollow things (mugs, bowls) | 0.85–1.0 of a thin shell | a shell | little | leave: the convex pieces already leave most of the inside out |
| 2c | Inertia of balls (football) | solid, 0.53–0.6 of a shell | a shell, 2/3·m·r² | little: a nudged football rolls 19 % faster | leave, see below |
| 2d | Size of the American football | 45 × 26 cm | 28 × 17 cm (NFL) | look only | for the objects team |
| 2e | Masses of the other 79 objects | within the published or plausible range | | | leave |
| 3a | Bounce | none: restitution 0 for everything | baseball on wood 0.5–0.58, football ≥ 0.77 | little: dropped things stay where they fall | leave, design below |
| 3b | Sinking in at impact | 30 mm for a baseball dropped from 1 m | < 1 mm | yes: legs went 2–3 cm into furniture | hard contacts: 3 mm as it lands, under 0.5 mm at rest (section 13) |
| 3c | Coming to rest after being put down | 0.18–0.23 s, < 0.3 mm from where it landed, then asleep | | | right |
| 3d | A cup put into a bowl on a table | stays, 0.0 mm wander, both asleep | | | right |
| 3e | Rolling | no rolling resistance: a ball at 1 m/s rolls 7 m in 10 s | C_rr 0.005 on hard floors, 0.01–0.03 on carpet | some: on rugs, balls and apples roll too far | carpet resists rolling (section 11) |
| 4 | Holding and reaching to the floor | numbers below | | yes | report |
| 5 | Doors and drawers | no slide joint existed | | yes | `JointDef::Slide` added; numbers below |
| 6 | Dirt | dust was only haze in the air | | yes | specks in the ECS, implemented |
| 7a | Kneeling | 91 poses hold, best at 62 % of continuous; down/up needs 150–165 % for 1–2 s | | yes | pose, sequence and reach below |
| 7b | Knee on the floor | bare PLA knee: engine says 3e9 kneels | Hertz: 51–255 MPa, dents oak, tile and PLA | yes | TPU knee pad; touch down ≤ 0.2–0.3 m/s |
| 7c | Cost of the no-slip solver | +16–27 % CPU in a furnished room, 4 threads (280 vs 240 ms per simulated s) | | yes | acceptable: well within real time |
| 8a | Mug twisting out of a walking grip | the mug's line contact on a pad becomes one point | rubber pad: a 6 cm strip | yes | `patch_radius_m` from the pad's length; see section 8 |
| 8b | Held things sliding while walking | 2.5–6 mm/s: friction stops a slide only at b·v, 10 ms | stops with μ·N at once | yes | pads' friction stops a slide within two steps: 1.2 mm in 10 s |
| 9 | Blows on a pad | judged by the link's section; a pad did nothing | a pad spreads the blow | yes | cushions in engine health |
| 10a | Bending of cloth | right where the grid resolves it (Peirce: 0.89–1.23 of B at 5 mm); garment grids of 5–10 cm are coarser than the bending length (1–2 cm) | | little | leave |
| 10b | Stretch of cloth | a hanging 1 m strip stretches 1.4–4× too much on garment grids, 6–28× at 2 cm (4 XPBD iterations) | 0.1–0.6 mm | little: millimetres | leave |
| 10c | Drape | fine grids: drape coefficient jersey 0.16 < terry 0.36 < denim 0.43; garment grids: negative, the cloth sinks around the table's rim | | some | for the cloth engineer |
| 10d | Cloth on a rail or edge | a hand towel falls through a 2 cm rail unless a grid line lies on it (3 offsets of 4) | it hangs | yes | for the cloth engineer |
| 10e | Lay-down | every garment starts asleep after 1.5 s, also while still sliding | | some | for the cloth engineer |
| 10f | Friction cloth on pad and on cloth | cloth on a hard slope: right (slides from 31°); on a pad of 0.5: creeps 10 mm/s at 22–31°; on cloth (0.7): slides at 28° | sticks below 26.6° and 35° | yes: towels slip off towels and out of pads | for the cloth engineer |
| 10g | Weight of resting cloth on bodies that may sleep | 13 % of its weight | all of it | some: scales, baskets on drawers | for the cloth engineer |
| 10h | Pinch | the solver's normals on the two pads 4–8 and 12–14 N under a 10 N squeeze; a thin grasp squeezes out in 2 s | equal, 10 N | yes | for the cloth engineer |
| 10i | Woken heaps | crumpled hand towels wander 0.25–0.7 m, blankets 0.1–0.4 m; crumpled bath towels lie under the floor (2 seeds of 3) or sink through it | still | yes | for the cloth engineer (self-contact) |
| 11a | Built furniture | masses plausible (chest 52–68 kg, wardrobe 93–96 kg); drawers 6 kg of solid chipboard | | little | leave |
| 11b | Catches, fridge seal, soft close | written down (`force_n`), not simulated: a fridge door opens with 0.08 N·m | 20–60 N | yes | for the room engineers |
| 11c | Tipping | all built furniture is welded to the floor | free-standing chests tip with 15–22 kg on an open drawer, a bedside table with 3 kg | some | for the room engineers |
| 11d | Things in a drawer that is shut hard | slide as Coulomb friction says | | | right |
| 11e | Rugs | no rolling resistance; edges 0.5–1.5 cm | | yes | carpet rolls at 1 mm (C_rr 0.027 for a baseball); feet cross 1.5 and 2.5 cm edges |
| 12a | Blows that turn a gripper's jaw | reach the gears through the motor's inertia: about 1 fall in 8 breaks them | a slip clutch passes only its slip torque | yes | `Clutch` in engine (opt-in) |
| 12b | A bearing at a hinge | judged as a beam of steel 6 × 19 mm | passes the load into the link | yes | `carried` shapes and parts (opt-in); the humanoid's bearings have it |
| 12c | MuJoCo's warnings, broken palms and gears at the start | 12 % of fallen starts put a gripper up to 0.2 m into the floor, 5 % into its own legs | | yes | robots-gym draws again while a gripper is inside the robot, and lifts the start clear of the floor |
| 12d | A clutch in the exam's falls | gears: 10 of 256 broken | none; 1–2 jaws in 128 break at their stop instead | partly | a stronger finger or a stop that gives (hands engineer) |

Every existing world is the same to the last bit with the changes of sections 1–6: all 343 signals of seven worlds (rover in an
arena, in a furnished room and in a storm, humanoid, duck, arm, LeKiwi in a furnished room), 60 steps, three seeds,
recorded with the released v0.7.0 simulator and with one built from this engine (`measure/record.py`). The apple's
new mass applies once the objects are prepared again (`go-task objects:get`); rooms with an apple then differ.

## 1. Grasping

`measure/grasp.py`: two flat jaws of 20 × 20 mm on slides, squeezed by a known force, hold a thing against gravity
while a pull on it grows by 1 N/s. Things: a mug (8 cm cylinder), an apple and a baseball (spheres), a book, a toy
block.

**Slip onset is right.** At 5, 10 and 20 N and μ of 0.3, 0.5 and 0.9 every thing starts to slide within 1 % of
2·μ·F (`grips`, as today). Exceptions are not the grip's fault: a 0.35 kg mug at 5 N and μ 0.3 is too heavy to be held
at all, and a sphere at 20 N, μ 0.9 slid off the 20 mm jaw before the limit, because it sagged 12 mm on the way.

**But which μ.** MuJoCo takes the higher friction of two surfaces. Every room object has 0.5, so a printed jaw (PLA
0.4 in the catalog) grips everything at 0.5, and a rubber pad (0.9) grips an apple at 0.9. Published:

| Pair | μ static | Source |
| --- | --- | --- |
| PLA on PLA, printed | 0.12–0.38 | inclined plane, by filament direction ([2020 study](https://api.crossref.org/works/10.1177/1464420720978997)) |
| Polystyrene on steel / on polystyrene | 0.3–0.35 / 0.5 | [Engineering ToolBox](https://www.engineeringtoolbox.com/friction-coefficients-d_778.html) |
| Leather on wood / on metal (a baseball) | 0.3–0.4 / 0.6 | Engineering ToolBox |
| Rubber on cardboard (a book cover) | 0.5–0.8 | Engineering ToolBox |
| Apple on galvanised steel / plywood / rubber | 0.36 / 0.50 / 0.48 | friction angles 20° and 26.8° (apple cv. Golab), 0.475 on rubber for fruit |
| Glass on glass (like a glazed mug) | 0.9–1.0 | Engineering ToolBox; for hard plastic on glaze expect PLA-like 0.3 |

So for printed PLA/PETG jaws the simulation holds up to 1.7× too much, and a rubber pad on an apple 1.9× too much.

**Creep.** Under a steady load at half of the hold, a held thing keeps sliding: 0.3 mm (book) to 1.4 mm (baseball)
in 10 s, about 0.1 mm/s for round things, growing with the load (2.7 mm at 95 %). Real static friction doesn't creep.
MuJoCo's soft friction always lets a little through. With MuJoCo's no-slip solver (5 iterations after each step) it is
0.000–0.012 mm in 10 s, slip onset unchanged, about 15–20 % more time in this small rig.

**Twisting.** Every geom has a torsional friction of 0.005 m. With `grips` (condim 4) a thing held between two jaws
resists twisting about the line between them with 0.07–0.08 N·m (spheres) to 0.34 N·m (flat book) at 20 N. Real:
for a contact patch of radius a under even pressure, τ = 2·(2/3)·μ·a·F. Hard printed jaws on a mug or apple touch in a
patch of about 0.5 mm (Hertz, PLA E ≈ 3.5 GPa, 20 N, r = 4 cm): 0.005 N·m, 15× less. A flat 20 × 20 mm pad on a book:
0.12–0.15 N·m, 2× less. A mug held at 0.14 N·m of gravity's twist stays level in simulation and swings down in
reality.

**Fix: `GeomDef.pad: Some(Pad { patch_radius_m })`** in the engine. A pad grips as `grips`, and also:
its own material's friction counts alone (MuJoCo's contact priority, as the dusty floor of ADR 0020 does), so the hands
team gives it the friction of pad against household things; it resists twisting as its patch does (2/3·μ·a); and a world
with a pad uses the no-slip solver. Worlds without pads are unchanged. Tests: `tests/pads.rs`.

What the hands team should use:

- **Material: a rubber or TPU pad** (TPU 95A printed, or 1–2 mm of silicone/neoprene glued on): `Pad { patch_radius_m:
  0.004 }` with friction **0.5** (the low end of rubber on household things: apple 0.48, cardboard 0.5). Bare PLA/PETG
  jaws: friction **0.3** and `patch_radius_m: 0.0005`; they drop round things and let them swing.
- **Grip force**: F ≥ SF·m·(g + a)/(2μ). For 0.5 kg, 3 m/s² of arm acceleration and a safety factor of 1.5: **10 N with
  rubber pads, 16 N with bare PLA**. Up to 20 N the jaws sink in less than 0.2 mm.
- Grip so that the line between the jaws passes over the centre of mass (a mug across its body, not by its rim).

## 2. Masses, centres of mass and inertia of objects

`measure/objects_inertia.py` reads every prepared object, weighs its convex pieces as the engine does (each by the
box around it, each solid), and compares with the mesh as a thin shell and, where it is closed, as a solid.

- The engine's rule is a fair one here: the convex decomposition (CoACD) leaves most of the inside of mugs and bowls
  out, so their inertia is 0.85–1.0 of a shell. A mug's centre of mass is within 4 mm of the shell's.
- **Apple: 0.18 kg is wrong.** Its mesh holds 0.42 l. Apples are 0.80–0.85 kg/l (they float; Mohsenin, Physical
  properties of plant and animal materials). 0.34 kg now, in `tools/objects.toml`.
- Balls are solid in the engine (2/5·m·r²); a football is a shell (2/3·m·r²). A nudged football rolls at 5/7 instead
  of 3/5 of the push, 19 % faster. The baseball is close to solid and right. Leave: rolling resistance (3e) matters more.
  A fix would be an `Inertial` from the objects module for things marked hollow.
- The American football is 1.6× too large (45 cm; NFL balls are 28 cm). Its mass, 0.4 kg, is right.
- The concrete cat is 9 kg in 3.3 l; concrete would give 7.7 kg. It stands still, so it doesn't matter.
- Furniture stands still, so its inertia doesn't count yet. If chairs become movable: their pieces give 0.8–1.1 of a
  shell's inertia and a centre of mass up to 6 cm off, acceptable for pushing a chair aside.
- Every object has friction 0.5 against anything (an estimate in `objects`); against the floor (0.7) the floor's counts.
  Ceramic or plastic on wood or vinyl is 0.3–0.6, so pushing things on a table is about right.

## 3. Contact: dropping, putting down, stacking, rolling

`measure/contact.py`: real objects (their convex pieces) dropped onto a wooden table from 2, 10 and 30 cm.

- **No bounce at all**, from any height: MuJoCo's default contact is critically damped. Real: a baseball off wood
  0.5–0.58 (the specification for league balls is 0.546 ± 0.032 at 58 mph); a football rebounds 60–83 % of the
  height (FIFA test from 2 m: 120–165 cm). Mugs, apples and books bounce little and may tip.
- **Things sink in at impact**: a baseball dropped from 1 m goes 30 mm into the floor before it stops (contact time
  constant 0.02 s). Resting, they sink about 0.2 mm, which is fine.
- Put down from 2 cm, things rest in 0.18–0.23 s within 0.3 mm of where they touched, and fall asleep. A cup placed
  in a bowl on the table stays (0.0 mm in 3 s).
- **No rolling resistance**: contacts have 3 dimensions, so the rolling friction is never used. A ball at 1 m/s still
  rolls at 0.71 m/s after 10 s. On hard floors (C_rr about 0.005) that is nearly right; on carpet (0.01–0.03, about
  three to six times a wooden floor's, classroom measurements) a ball stops after 1–2 m.

Leave for now, because they barely change cleaning, and every world would change. When it matters (rugs, balls):

- Bounce: per material, MuJoCo's `solref = (time constant, damping ratio)`. Measured with a baseball
  (`contact.py` style): at a time constant of 5 ms, damping ratios 1.0, 0.5, 0.3 give restitution 0.10, 0.34, 0.59 and
  4–5 mm of sinking at 4.4 m/s. Below 0.3 it gains energy at our step: don't. Map the catalog's `restitution` to a
  damping ratio by such a table, opt-in per world.
- Rolling: condim 6 for round things and rolling friction μ_r = C_rr·r per floor material (rugs 0.02·r).

## 4. What the humanoid can hold and reach

Superseded for the floor by section 7, which uses the hands team's real grippers: their grip point is 25 cm beyond
the wrist link, not 15, and standing reaches 4.9 cm within continuous torque.

`measure/humanoid.py` on the body the engine exports (17.75 kg with two estimated grippers of 0.15 kg), standing
still with both soles flat, centre of mass at least 10 mm inside the outline of the feet, nothing but the soles
below 5 mm, and every torque within its drive's limit: the continuous 4 N·m (arms) and 6 N·m (legs) of the
designers' policy, or the peaks of 12 N·m (6512 drives) and 8 N·m (5010 drives) that it uses to get up.

| | Joint that limits | |
| --- | --- | --- |
| Empty arm stretched ahead (grip 42 cm ahead, 72 cm high) | shoulder pitch 3.3 N·m | 83 % of continuous |
| 0.5 kg at arm's length | shoulder pitch 5.4 N·m | 135 % of continuous, 45 % of peak |
| 1.0 kg in each hand at arm's length | shoulder pitch 7.5 N·m | 62 % of peak |
| 0.5 kg in each hand, elbows at 90° (grip 27 cm ahead, 58 cm high) | shoulder 2.5, elbow 2.4 N·m | 62 % of continuous |
| 1.0 kg in each hand, elbows at 90° | | 95 % of continuous |

The 4 N·m is the policy's choice, not the motor's: 5.4 N·m on a 6512 drive is 7.3 A and 3.6 W of copper loss. Carry
with bent elbows, or raise the arm limit for this work (the engine's heat model then says how long it can).

**Picking from the floor**, the lowest grip point ahead of the toes:

| | Within continuous torques | Within peak torques (seconds) |
| --- | --- | --- |
| Empty hands | 11.7 cm, deep squat (hip −1.89, knee 2.34, ankle −0.78), knee at 97 % | 4.8 cm, straight legs and bent at the hips, hip at 94 % of peak |
| 0.5 kg in each hand | 11.7 cm, knee at 92 % | 10.1 cm, hip at 99 % of peak |

The ankles (±45°) stop a deeper squat, the hips (−109°) a deeper bow. So, standing on both feet:

- **Things lower than about 10 cm cannot be picked from the floor** while holding the pose, and things lower than
  about 5 cm not at all. That is most of a cleaning job: toys, a lying mug (its middle is 4–5 cm up), books, apples,
  balls (a baseball's middle is 3.7 cm up).
- Upright bottles, a standing mug's upper half, a backpack's handle and things on tables (72–75 cm) are in reach.
- What remains: **kneeling** (knees on the floor; its get-up policy already kneels) or a **longer gripper**. Every 5 cm
  of gripper beyond the wrist adds about 0.25 N·m at the shoulder with the arm ahead. A grabber stick, a dustpan
  and brush, or a vacuum wand that reaches the floor are the other way. Not analysed here: kneeling and one-legged poses.
- Pulling a drawer or door: the robot tips backwards when the pull times its height exceeds its weight times the distance
  of its centre of mass from the heels (about 9 cm): **about 39 N at 40 cm handle height, 22 N at 70 cm**, less in
  motion. The shoulder holds 20 N at 30 cm of reach only at peak torque.

## 5. Doors and drawers

The engine had no slide joint, so drawers could not be built. It now has `JointDef::Slide { axis, damping,
frictionloss, spring_n_per_m, limits_m, start_m }` and `Physics::slide`, with the same stiff dry friction as hinges
(ADR 0011). Test: `tests/pads.rs`.

| | Interior room door | Cabinet door | Drawer |
| --- | --- | --- | --- |
| Joint | `Hinge`, vertical axis at the hinge line | `Hinge` | `Slide` along its depth |
| Mass | hollow core 80 × 200 cm: 12–15 kg; solid wood 25–40 kg | MDF 18 mm, 45 × 70 cm: 4.3 kg | 2–4 kg box plus contents |
| `frictionloss` | 0.2 N·m (15 kg door: hinge pins of 3 mm and a washer of 6 mm, μ 0.15) | 0.05–0.1 N·m | μ·m·g: ball-bearing runners μ 0.05–0.08, plain roller runners 0.15–0.25 ([guide](https://www.firgelliauto.com/blogs/home-automation/how-to-size-an-actuator-for-automated-drawers-and-sliding-trays)); 6 kg: 3–5 N |
| `damping` | 0.2–0.5 N·m·s/rad (air, grease) | 0.05 N·m·s/rad | 2–5 N·s/m |
| `armature` | 0 (the door's own inertia, 3–4 kg·m², comes from its geoms) | 0 | 0 |
| Limits | 0 to 1.6–1.75 rad, at a door stop | 0 to 1.92 rad (110° hinges) | 0 to its depth (full extension) |
| Force to open | at most 22.2 N continuous at the handle ([ADA 404.2.9](https://www.access-board.gov/ada/guides/chapter-4-entrances-doors-and-gates/)); typical without a closer 2–10 N | 3–10 N at the knob (estimate) | breakaway about 1.3× running; self-closing runners 20–80 N in the last centimetres (heavy ones are sold with 75–85 N) |
| Handles | operable with at most 22.2 N, without grasping tightly (ADA 309.4) | | |

- **End stops** are joint limits. Drawer stops must hold at least 10 times the normal operating force (ANSI/BHMA
  A156.9, as quoted in test reports). MuJoCo's default limit lets a drawer that hits its stop at 0.5 m/s go about 1 mm
  past; leave it.
- **Self-closing**: `spring_n_per_m` pulls a drawer back over its whole travel; real ones pull only in the last 30–50 mm.
  For doors, the engine's `Hinge` has no spring yet. Leave self-closing out first.
- **Soft-close** is a damper that the drawer or door meets in its last 10–30 mm or 10–20°. Build it as it is: a small
  plunger body on a `Slide` in the cabinet (travel 20–30 mm, `damping` 50–100 N·s/m, `spring_n_per_m` 200–500 to push it
  back out) that the drawer's back hits. Closing then takes 1–2 s, as real ones do.
- **Latches**: leave room doors unlatched (ajar or open) first; a latch is a joint limit that a turned handle releases.
- EN 14749 (domestic storage) and ANSI/BIFMA X5.9 (office storage) test strength, durability and that drawers don't come
  out; their text is not free, and they set no opening forces that we could find.

## 6. Dirt

Implemented in `modules/engine/src/dirt.rs` (its own file; one line in `sim.rs` adds `sim/queries.rs`). Tests:
`tests/dirt.rs`. Cost: `examples/dirt_cost.rs`.

**Specks, not a grid of mass.** Each piece of dirt is an entity with a `Speck { kind, at, velocity, on }`, not a MuJoCo
body, so it never pushes on bodies and the robot moves exactly as without dirt. A resting speck sits on what was below it
(a static geom, the floor, or a body that moves, in whose frame it then rides) and is listed in a grid of 10 cm cells.
It costs nothing until something comes near.

**Kinds** (`DirtKind::presets()`), each with size, mass, fall speed, the air speed under a nozzle that lifts it, the wind
that blows it, and the share a nozzle or a cloth takes per pass:

| Kind | Size, mass | Falls at | Lifted by air at | Wind | Nozzle per pass | Cloth per pass |
| --- | --- | --- | --- | --- | --- | --- |
| sand | 0.3 mm quartz, 37 µg | 2.3 m/s | 4 m/s | 6 m/s | 0.9 | 0.7 |
| crumb | 2 mm bread, 1 mg | 3.5 m/s | 3 m/s | 5 m/s | 0.95 | 0.6 |
| dust | a parcel of 10 µm grains, 1 mg | 6 mm/s (Stokes) | 8 m/s | 15 m/s | 0.75 | 0.9 |
| hair | 60 mm, 0.3 mg | 0.3 m/s | 6 m/s | 4 m/s | 0.7 | 0.8 |
| fluff | a 20 mm dust bunny, 5 mg | 0.5 m/s | 2 m/s | 2 m/s | 0.95 | 0.8 |

Fall speeds are from the drag of spheres. The rest are estimates, scaled to these anchors: sand starts to move at a
friction velocity of about 0.25 m/s (Bagnold), which under a nozzle's lip is a gap speed about ten times higher; fine
dust sticks harder; a vacuum cleaner sold in the EU must pick up at least 98 % of the test dust from a hard floor with a
crevice and 75 % from carpet in five double strokes ([EU 666/2013, Annex I and II](https://legislation.gov.uk/eur/2013/666/annex/I/adopted/data.htm),
measured by IEC 62885-2), which is at least 32 % per pass out of a crevice and 13 % per pass from carpet.

**Tools**, components on a body entity, each a rectangle facing the body's local −Y:

- `Nozzle { airflow_m3_s, width_m, depth_m }`: the air enters through the gap under its lips, so its speed is
  airflow / (perimeter × gap), the gap being its height above the speck, at least 2 mm. A speck that this speed lifts is
  taken with the kind's share per pass, a pass being its depth at the standard's stroke speed of 0.5 m/s; on `Carpet`
  13 %. With 30 l/s (a household cleaner) and a 25 × 3 cm nozzle: 26 m/s at 2 mm, 5 m/s at 1 cm, 1.3 m/s at 4 cm, so
  it must be held within about 1 cm of the floor for sand, a few mm for dust. Test: it takes 83 % of the sand under its
  way in one pass at 3 mm, none at 4 cm.
- `Wiper::new(at, width, length, capacity_kg)`, on a body of its own: pressure is the push on that body over its area.
  Each speck under it is taken with the chance (distance moved / length) × share × (1 − e^(−p/1 kPa)) × room left
  (1 − held/capacity); the rest is pushed ahead. On carpet a tenth. The 1 kPa and the shares are estimates: we found no
  published single-pass removal against pressure for dry cloths. Test: a 2 kg pad (0.65 kPa) slid 17 cm, held 149 parcels of
  dust and pushed the rest of the 475 in the middle of its way ahead of it.
- `Plough::new(at, half_size)`: a foot or a wheel pushes what it meets ahead of it.
- Whatever an edge pushes is limited to a pile of 0.1 kg per metre of edge; the rest passes under it. Without that a
  cloth that is full pushes everything in the room in one pile, and costs as much.

**Air and wind.** In `Weather::visibility_m`, dust settles onto the floor and what stands on it: mass in the air is
σ / 0.6 m²/g (σ = 3.912 / visibility, as ADR 0020), falling at 6 mm/s. At 10 m of visibility that is 3.9 mg/m² per second,
63 parcels per second on 16 m² (test). Indoor air (PM10 about 30 µg/m³) settles far less than an episode would show;
the rate is right for dusty halls. Measured indoors: deposition loss rates of 0.1–0.3 h⁻¹ for 0.1–0.5 µm and 1–3 h⁻¹ for
3–6 µm ([Thatcher et al., LBNL-51631](https://eta-publications.lbl.gov/sites/default/files/lbnl-51631.pdf)), which our
fall speeds agree with for a room of 2.5 m height (6 mm/s ÷ 2.5 m ≈ 9 h⁻¹ at 10 µm, Stokes). Wind that lifts a kind blows
every speck of it: it flies, relaxing exactly to falling at its own speed through the wind, and lands where a ray down
meets something.

**Cost**, processor time per simulated second, one thread, `taskset -c 0-3`, a floor of 4 × 4 m with a nozzle, a cloth
and a plough sliding through it (the specks spread evenly):

| Specks | Without dirt | With dirt | Of which dirt | Spawning |
| --- | --- | --- | --- | --- |
| 10⁴ | 4.5 ms | 4.8 ms | 0.3 ms | 3 ms |
| 10⁵ | | 7.7 ms | 3.2 ms | 19 ms |
| 10⁶ | | 43 ms | 39 ms | 0.18 s |

Resting specks cost nothing: the cost is that of the specks under tools, so it grows with how densely the floor is
covered where they work. 10⁶ specks on 16 m² is 62 500 per m², far dirtier than a home. The humanoid in a furnished room,
without pictures, takes 285 ms per simulated second here (`taskset -c 0-3`), so 10⁵ specks add about 1 % and 10⁶ about
14 %; both stay well within real time. The viewer and the cameras were not measured with dirt, since cameras don't draw
specks yet. Suggested default:
**10⁵ specks per room**: hard floors in homes hold a geometric mean of 0.31 g/m² of dust (95 % between 0.04 and 2.3
g/m²; 488 homes in Syracuse, NY), carpets about 1.3 g/m² of loose fine dust and 66 g/m² deep in them (Roberts et al.,
1999); 20 m² at 1 g/m² is 20 000 parcels of 1 mg, plus crumbs, sand and hair.

**For the room engineers**: spawn lists of (kind, count, zone) go to `Dirt::scatter(kind, count, low_xz, high_xz)` after
the room is spawned; mark carpets and rugs with `Carpet`. **For rewards**: `Dirt::count_in(zone)`, `Nozzle::collected_kg`,
`Wiper::held_kg`.

**Not done** (a design for the engine engineers):

- **Cameras don't see specks yet.** In the ray tracer: specks larger than a pixel at their distance (crumbs, fluff, hair,
  sand near the camera) as instanced spheres or short cylinders in the acceleration structure, rebuilt only for cells
  that changed; smaller ones splatted: a surface hit looks up its cell's specks and darkens or tints its albedo by the
  covered fraction Σ(πd²/4)/cell area, per kind's colour. The grid is already the index both need.
- Specks on a thing that moves ride with it, but don't fall off when it tips.
- Feet: the humanoid's soles as `Plough`s push dirt; real feet step on it and carry some. Wet dirt, spills and stains.
- Specks pushed ahead of an edge land on what is ahead of its middle, so a pile pushed over a table's edge stays at the
  table's height until something moves it again.

## 7. Kneeling to pick things up

The humanoid kneels on its left knee with the right foot flat ahead, and picks up with the right hand (mirror it for
the left). Body as exported with the hands team's grippers (17.72 kg; the grip point between the pads is 25 cm
beyond the wrist link). `measure/kneel.py` searches the poses, `measure/kneel_sequence.py` the way down and up and
the heat, `measure/knee.py` the knee's contact. The torques come from a linear program that shares the weight among
the contacts so that the most loaded drive is as far as possible from its limit; continuous limits as in section 4.

**What touches.** The left shin's collision cylinder (r 4 cm, from 4 to 19 cm below the knee joint) touches with its
upper end, plus the toes of the left sole and the whole right sole. The left knee lands 11–18 cm to the left of the
middle of the right sole and 12–41 cm behind it. The joints that limit: the front knee at 2.44 rad and the front hip
at −1.898 rad hold the front leg folded; the rear ankle must be bent 0.5–0.8 rad to put the toes down.

**The pose.** 91 kneeling poses hold with both arms folded. The best: front leg hip −1.9, knee 2.44, ankle −0.39;
rear leg knee 1.72, ankle 0.5, hip 0.24. 62 % of continuous torque (right knee), centre of mass 39 mm inside the
outline of the three contacts, trunk leaning 9° back, base 0.28 m high.

**What the hand reaches** (lowest grip point, fingers at least 30° down, 0.5 kg in the hand, within continuous
torque; x to the right of the middle of the front sole, y ahead):

| y \ x (m) | 0.05 | 0.10 | 0.15 | 0.20 | 0.25 | 0.30 | 0.35 | 0.40 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| +0.20 | 9.0 | 8.4 | 10.0 | 7.6 | 9.6 | 10.5 | | |
| +0.10 | 8.4 | 5.5 | 4.2 | 4.8 | 4.1 | 6.2 | 6.0 | 8.6 |
| 0.00 | | 5.0 | 3.8 | 4.0 | 5.4 | 5.7 | 4.5 | 4.9 |
| −0.10 | 6.3 | 7.1 | 6.1 | 3.9 | 4.7 | | 5.2 | 4.3 |
| −0.20 | 4.2 | 4.0 | 4.5 | | 6.6 | | 5.8 | 5.7 |
| −0.30 | 4.4 | | | | | | | |

The lowest is 3.5 cm, empty or with 0.5 kg; the gripper's own shape stops it there (fingers about 50° down, the
palm's lower edge at the floor). So kneeling reaches **3.5–6 cm over a field of about 35 × 45 cm** beside and ahead
of the front foot, at 62–69 % of continuous torque. Nothing on the other hand's side: kneel on the other knee.

Standing, with the real gripper (it is longer than the 15 cm I estimated in section 4), a deep squat reaches **4.9 cm**
within continuous torque, but with a knee at 88 % (hip at 93 % with 0.5 kg), and only straight ahead of the toes.
Kneeling gains the field and the margin, not depth.

**Down and up.** Keyframes: stand, top of the lunge (front hip, knee, ankle −0.4, 0.8, −0.3; rear 0.3, 0.5, 0),
kneel (above); exact values in `kneel_sequence.py`. Joints interpolated, minimum-jerk in time:

| Time down (or up) | Worst share of continuous | of peak | Knee speed in its last cm |
| --- | --- | --- | --- |
| 0.7 s | 222 % | 167 %: cannot | 0.19 m/s |
| 1.0 s | 177 % | 97 % | 0.14 m/s |
| 1.5 s | 165 % | 83 % | 0.09 m/s |
| 2.0 s | 160 % | 80 % | 0.07 m/s |

Even slowly, the middle of the way (base 0.31–0.35 m) needs 150 % of continuous on the front knee: the peak torques
are needed for a second or two, as in getting up. The centre of mass stays at least 23 mm inside throughout. **Take
1.5 s down and 1.5 s up.**

**Heat** (two-lump winding model, `kneel_sequence.py`): picking something up every 30 s for half an hour heats the
rear hip to 97 °C, the front knee to 93 °C (limit 120 °C). Kneeling still with 0.5 kg for half an hour: 84 °C. A
pick every 60 s with the slower peaks of the old pose search reached 107–112 °C, so do not stay down for minutes
between picks while also going up and down fast.

**The knee's contact** (`knee.py`, a PLA shin on a free body):

- It sinks 0.37 mm whatever the load: MuJoCo's soft contact. Fine.
- It slides at the higher friction of shin and floor: 0.41/0.51/0.82 on floors of 0.3/0.5/0.8 (wood, laminate,
  carpet: carpets are rougher than hard floors, Budinski). With a TPU pad (0.6): 0.61/0.62.
- Creep at half the hold in 10 s: 18–26 mm with MuJoCo's default impratio 1 (the world of a robot without pads),
  1.8–2.7 mm at impratio 10, none with the no-slip solver. MuJoCo's no-slip does nothing for a body that cannot move
  in a contact's tangent directions (a body on slide joints only): test it on free bodies.

**Damage.** A bare knee: 5 kg landing at 0.1/0.3 m/s presses a rigid PLA shin of 2 cm radius (Hertz) onto oak with
51/79 MPa and onto tile with 164/255 MPa. Oak dents at about 35–40 MPa, PLA yields at 60–100 MPa, so a bare knee
dents the floor and itself. Through 5 mm of TPU (E about 20 MPa, 9–67 MPa by grade: Ultimaker, Bambu, Polymaker
datasheets) the pressure is 0.7–2.1 MPa at 0.1–0.3 m/s and 7 MPa at 1 m/s. The engine judges a blow by its energy
against the impact strength of the link's section (ADR 0026); a bare shin then breaks after 3e9 kneels at 0.3 m/s,
so it never punished kneeling, and did not know a pad. Changed: see section 9.

**Knee pad, buildable.** A TPU 95A sleeve, 5 mm thick, around the upper 6 cm of each shin (where it touches), printed,
about 25 g, held by two M3 screws into the shin shell or by a cable tie through two slots; in the body a
`Cylinder { radius: 0.045, length: 0.06 }` made of `tpu`, friction 0.6. Touch down at **at most 0.2–0.3 m/s**
(1.5 s down gives 0.09 m/s). With it, thousands of kneels a day leave both the shin and the floor unharmed.

## 8. Holding a mug while walking

The hands team's grippers (servo 0.98 N·m, about 11.5 N of squeeze, pads 2 × 6 cm, friction 0.5, `pad_m` 0.004) held
0.3 kg but dropped 0.5 kg while walking, and their mug crept 0.25 mm/s at rest, where my rig of section 1 crept
0–0.012 mm in 10 s. Reproduced with their `holds_a_mug_while_it_walks` and a copy of the engine that lists the
contacts:

- **The line contact becomes a point.** A mug's side lies along the pad, a line 6 cm long. MuJoCo gives one point
  per pad (twice, at the same place), at the pad's end nearest the finger tips, as soon as the mug tilts by a hair.
  In a still arm (`hmug.py`: the same robot with every joint but the jaw welded) there are two points per pad, at both
  ends of the pad, and nothing creeps (0.0001 mm/s). A single point resists twisting about the line between the jaws
  only by torsional friction, 2/3·μ·r·N = 0.015 N·m per pad with r = 4 mm. So the mug turns about that line, 10–12°
  in 5 s, and slides out. That is the twist they saw, and the creep at rest: the mug rocks on one point at every
  balance correction.
- **What a real pad does**: rubber flattens along the whole line under 11.5 N. Pressure spread over a strip of length
  L resists twisting with μ·N·L/4, 0.086 N·m per pad for L = 6 cm, which is torsional friction with r = 3L/8 =
  2.25 cm.
- Not the cause: more no-slip iterations (30: the same), softer contacts (worse), switching off multi-point contact
  (worse).

Their test, 0.5 kg unless said, walking 10 s then standing 3 minutes (slip of the mug in the palm):

| Servo | Mug radius | `patch_radius_m` | Walking 10 s | Standing, minutes 1/2/3 |
| --- | --- | --- | --- | --- |
| 0.98 N·m | 40 mm | 0.004 | twists 10°, falls out at 6 s | |
| 0.98 N·m | 40 mm | 0.01 / 0.0225 | falls out | |
| 0.98 N·m, 0.3 kg | 40 mm | 0.0225 | 27 mm | 1.6 / 0.2 / 0.2 mm |
| 0.98 N·m | 40.5 mm (two points per pad) | 0.004 | falls out | |
| 1.47 N·m | 40 mm | 0.004 | falls out (126 mm) | |
| 1.47 N·m | 40 mm | 0.01 | 32 mm | 0.4 / 0 / 0 mm |
| 1.47 N·m | 40.5 mm | 0.004 / 0.008 | 24–25 mm | 1.4–1.7 / 0.1 / 0.1 mm |

What is real and what is not:

- **Artefact: the twist.** One contact point per pad at the pad's end, and 4 mm of torsional radius for what is
  really a 6 cm strip. Set `patch_radius_m` for a jaw pad to about 3/8 of the pad's length that a round thing lies
  along (0.0225 for 6 cm), and at least 0.01. This is the pad's parameter, not an engine change.
- **Real: the squeeze is short.** 0.98 N·m gives about 11.5 N; with μ 0.5 on two pads that holds 2.3 g, and the
  walking hand uses it up: sampled contacts reach 0.49 of push in friction, at the cone. Even with the line contact
  right, 0.5 kg falls out at 0.98 N·m. With 1.47 N·m (17 N) it stays. So for 0.5 kg: **a servo of at least 1.5 N·m
  at the jaw**, or pads of μ ≥ 0.8 (silicone rubber on glazed ceramic), or **V-grooved jaws** (a 90° V wedges a
  cylinder with 1.41× the friction and holds it on four lines; it also centres the mug and stops the twist).
  Grip a mug with its middle at the middle of the pad, not at its tip end.
- **Artefact, fixed: the slide while walking.** A held thing slid down the fingers 2.5–6 mm/s while walking, for
  0.3 and 0.5 kg alike, and almost not at rest.

  The cause is MuJoCo's friction model. It does not stop a slide at once: it asks for a deceleration of b·v with
  b = 2 / time constant, about 100/s with the default solref of 20 ms, and the no-slip pass keeps that target. Real
  friction stops a slide with all of μ·N. So after every heel strike that makes the mug slip for a moment (the
  hand's specific force peaks at 4 g, 39 m/s²; the jaw's contacts are at the friction limit for some ms), the mug
  slides on for about 10 ms with friction well inside its limit. In the logged walk, three quarters of the slide
  happened in steps where no contact was at its limit.

  Shown on the jaws alone (`measure/shaken_grip.py`): the logged motion of the walking palm, 960 Hz, replayed on the
  palm and jaw with a 0.3 kg mug. With pads as before it slides 5.5 mm in 9.6 s; at rest, nothing.
  - Not the cause: the no-slip solver (0, 5 or 50 iterations give the same), the integrator (Euler, implicit or
    implicitfast give the same in the engine), the shape (a box slides 4.5 mm), or contact points jumping (a box
    face has four steady ones).
  - The slide grows with the time constant: 12 mm at 50 ms, 2.7 at 10 ms, 0.25 mm at 2 ms.
  - A block shoved across a pad at 1 cm/s slides 0.089 mm, ten times Coulomb's v²/2μg = 0.0085 mm.

  **Fix in the engine:** a pad's contacts get a time constant of two physics steps (2.1 ms), with a damping ratio of
  0.02 s / time constant (9.6), so that the push is as stiff as before: its stiffness goes as 1/(time constant ·
  damping ratio)². Results:
  - The shoved block now slides 0.003 mm.
  - The mug on the shaken jaws slides 0.25 mm.
  - In the engine's walking test, 0.3 kg slides **1.2 mm in 10 s, not 26**, and nothing in three minutes of standing.
  - New test: `a_thing_that_slides_on_a_pad_stops_as_friction_stops_it` (86 µm before, under 25 µm now).
  - Every existing world is the same to the last bit; none of them has pads.
  - The no-slip pass is still needed: without it, the walking robot drops the mug.

  Real vibration does make things slip when it takes the normal force away for moments (Hess and Soom, "Normal
  vibrations and friction under harmonic loads", J. Tribology 113, 1991). Here only the slips at the heel strikes
  remain, while demand is above μ·N.

With the fix, in the engine's walking test:

| Mug | Servo | `patch_radius_m` | Walking 10 s |
| --- | --- | --- | --- |
| 0.3 kg | 0.98 N·m | 0.004 | 1.2 mm, then 0.1 / 0 / 0 mm standing |
| 0.5 kg | 0.98 N·m | 0.004 | falls out (twist) |
| 0.5 kg | 0.98 N·m | 0.0225 | 26 mm: holds, slipping at heel strikes, which is real (4 g × 0.5 kg = 20 N against μ·N = 12 N) |
| 0.5 kg | 1.47 N·m | 0.0225 | 1.1 mm |

So for 0.5 kg while walking: `patch_radius_m` 0.0225, and a servo of 1.5 N·m (or μ ≥ 0.8 pads, or V-grooved jaws).

## 9. Blows on a pad

The engine (ADR 0026) adds up the energy of a blow at a contact, 1/2·F·v·dt, and compares it with the link's impact
strength times the section of its largest shape. A pad of TPU on a PLA shin did nothing.

Now, in `engine` health: a shape of a softer (lower tensile strength) and tougher (higher impact strength) material
than its link is a cushion. A blow that strikes it counts against the cushion's own impact strength over its face
(its two longest sides), where a blow on the link counts against a dent's worth of section. The test
`a_padded_knee_takes_its_blows_on_the_pad`: a 0.6 kg PLA shin kneeling on oak at 0.2 m/s takes a load of 0.016
bare and 0.0056 with 5 mm of TPU under it; its damage from blows is 6e-15 bare and 5e-21 padded per kneel.

This changes two of the seven worlds, health signals only (the rover's rubber wheels and the duck's TPU soles are
such cushions; every motion is the same to the bit): the duck's foot took loads up to 0.19, above PLA's endurance, and lost 6e-5 of its life in 60 control
steps, while its TPU soles took the steps. Now 0.028 and 6e-9. The old numbers were wrong, so the change stays.

What remains: a bare hard link that strikes a hard floor is still judged by its section, not by Hertz pressure, so
the engine still forgives a bare PLA knee that would dent oak. Judging by contact pressure needs a stiffness for
every material, which the catalog does not have yet.

## 10. Cloth

The cloth of ADR 0030 (cloth clone, engine `b07937c`): XPBD with one substep per MuJoCo step and 4 iterations,
stretch and isometric bending, points against colliders, triangle samples against pads, and forces back into MuJoCo.
Measured in a copy of that engine with `measure/rust/cloth_audit.rs` (sheets, strips, drape, slopes, a scale) and
`measure/rust/cloth_audit_grip.rs` (a towel in the test hand, heaps, rugs). Nothing was changed in the cloth
engineer's files: every finding below wants a design choice of theirs.

**Bending (10a).** Peirce's cantilever: a strip pushed over an edge until its tip dips 41.5° has an overhang of twice
its bending length c = (B/W)^⅓. On a 5 mm grid the solver gives B_sim/B = 0.94 (jersey), 1.23 (terry), 0.89 (denim).
The 1.4–2.2× stiffness that the ADR expects from the discrete hinge does not show where the grid resolves the bend.
But the bending lengths are 1.1 cm (jersey), 1.8 cm (terry) and 2.2 cm (denim), and garments are 5–10 cm grids, so a
garment bends at its grid lines and its own stiffness hardly matters: terry over 10 cm dips 71° on a 5 cm grid
against 80° fine. Leave it; it is the price of a garment that runs on a personal computer.

**Stretch (10b).** A 1 m strip hanging by its top edge should stretch 0.56 mm (jersey), 0.31 (terry), 0.10 (denim).
The solver: 0.81, 0.71, 0.43 mm on garment grids, 3.2, 3.0, 2.8 mm on a 2 cm grid. Four iterations do not converge a
long chain. Millimetres; leave.

**Drape (10c).** A square on a disk (Cusick; BS 5058, ISO 9073-9), DC = (shadow − disk)/(square − disk), 30 cm on an
18 cm disk. On a 1 cm grid: jersey 0.155, terry 0.36, denim 0.43 (36 cm: 0.125, 0.195, 0.19); 1.5 cm is the same. The
order is right (soft knit, then terry and denim). I found no published DC for these three fabrics to compare with, so
these are what the solver does, not a check of it. On garment grids DC is negative (jersey −0.20, terry −0.07,
denim −0.05): about four points lie on the disk and the cloth between them sags below its rim, because colliders
other than pads touch the cloth's points only, not its triangles.

**Rails and edges (10d).** The same cause: a hand towel (5 cm grid) laid across a 2 cm rail hangs when a grid line lies
on the rail; with the rail 1.25, 2.5 or 3.75 cm off a grid line it falls through to the floor. Towels on rails, clothes
over chair backs and anything on a thin edge need triangles (or edges) against colliders, as the pads already have.

**Lay-down (10e).** A garment laid `Flat`, `Hung` or `Crumpled` is simulated for 1.5 s and then starts asleep
(`sim.asleep = true` in `adopt`), whether or not it still moves. A towel laid on a 36° slope was still sliding
(1.28 m in 1.5 s) and stopped there. Start it asleep only when it is slower than the sleep threshold, or go on.

**Friction (10f).** A dish towel (fabric 0.6; on a board of 0.3 the higher counts), and a hand towel (terry, 0.7) on it,
laid on slopes and kept awake by a breath of wind (1e-4 m/s):

| Surface | 22° | 25° | 28° | 30–31° | 33–34° | 36–37° | Should slide from |
| --- | --- | --- | --- | --- | --- | --- | --- |
| board (0.6 counts) | | | 5 mm, stops | stops | slides 3.8 m | slides 8 m | 31° |
| pad 0.5 | 27 mm in 3 s | 35 | 37 | 42 | | | 26.6° |
| hand towel on the dish towel (0.7) | | | upper 131 mm | 159 | 193 | 242 | 35° |

On the board it is right. On a pad it creeps about 10 mm/s at every angle and lies jittering by 1–3 mm on a flat pad.
Cloth on cloth has no static friction: the point-against-triangle friction only resists this step's slip, capped by
how far the push moved the point. Towels slip off towels in a stack, and a garment draped on another slides.

**Forces back into MuJoCo (10g).** The force on a body is −normal · max(share · moved / h², squeezed) plus the
friction taken, smoothed over 4 steps; the smoothing keeps the impulse (it only drops forces below 1e-4 N). But
resting cloth (slower than 2 cm/s) pushes a body that may sleep only while it moves, and then the body sleeps: a
dish towel (0.68 N) on a 1 kg plate on a spring read 0.088 N at rest, 13 % of its weight; the impulse over 6 s was
0.54 N·s against 3.98. Robots never sleep and feel the whole weight; a basket on a drawer or a tray does not.

**Pinch (10h).** The ADR says that with a jaw at its stop the cloth can be squeezed harder than the jaw squeezes. In
the test hand (10 N a jaw) holding a hand towel still for 10 s, one jaw sits 2 mm past its stop and the solver's mean
normal on the two pads is 4–8 N and 12–14 N; all of it from the compliance (`squeezed`), none from momentum. The two
should be equal and 10 N each, since the towel is at rest; the friction cap of each pad is μ times its own number,
so one pad holds 30 % more than the jaw squeezes. In a second grasp, closed on fewer layers, the free jaw closed
from 27 mm to its stop in 1.5 s while the cloth was squeezed out from between the pads, and the towel fell, with
the hand still. Real cloth stops being thinner at its solid thickness and the grasp holds.

**Heaps that wake (10i).** A crumpled garment woken by a breath of wind (as a robot walking by wakes it) for 20 s:

| Garment | Seeds 1, 2, 3: how far its middle moved |
| --- | --- |
| T-shirt, trousers, sock, dish towel | 0–56 mm, then still |
| hand towel | 304, 250, 5 mm, wandering up to 683 mm |
| blanket | 217, 412, 99 mm |
| bath towel | lay-down ends under the floor (seeds 1, 2: lowest point −0.68 and −0.18 m); seed 3 sinks through it after 16 s |

Without self-contact every heap lies still, so the energy comes from the point-against-triangle contacts within a
garment. A crumpled bath towel that sinks through a 10 cm floor slab, and a few points of a crumpled T-shirt and
towel that end under the top of a 5 mm rug, show the second half: a point pushed past the middle of a box is pushed
out of its far side. Rooms use hand towels and blankets crumpled today, not bath towels.

## 11. Generated rooms

The rooms clone, objects `09c51b8`, ADR 0029. `measure/rust/tip.rs` builds the recipes' cabinets with
`objects::Cabinet::build` and computes their masses and centres of mass with each part open; `measure/rust/slam.rs`
shuts a drawer hard with something in it.

**Masses and joints (11a, 11b).** Built furniture is solid panels: chipboard 650 kg/m³, 18 mm. A chest of drawers
80 × 78–100 × 48 cm weighs 52–68 kg, a wardrobe 1.0–1.2 × 2.0–2.36 m 93–96 kg, a bedside table 11 kg, an office
pedestal 32 kg: plausible for chipboard furniture. A drawer is 6.0 kg because its bottom and back are 18 mm too
(real ones: 3 mm hardboard, 3–4 kg). Its runners: `frictionloss` = 0.2 · m · g, 11.8 N, the same full or empty;
opening it takes 18–22 N (`force_n`). Doors turn on 0.08 N·m and 0.05 N·m·s. Catches, magnets and the fridge's
seal (`catch_n`, 20–60 N for the fridge) only enter `force_n`, the number written down; in the simulation a fridge
door opens and swings shut as freely as any. Soft close (`closes_by_itself`) is not simulated either. A catch is a
force that holds within a few millimetres of shut; the engine has no such joint yet.

**Tipping (11c).** Every built piece is welded to the floor (`JointDef::Fixed`), so none tips. If it stood free:

| Piece | Mass | Centre behind the front edge, shut / all open | Pull at the top handle, open, that tips it | Load on an open drawer's front that tips it |
| --- | --- | --- | --- | --- |
| chest 80 × 78 cm, 4 drawers | 59 kg | 169 / 30 mm | 113 N | 19 kg |
| chest 80 × 100 cm, 4 drawers | 68 kg | 169 / 29 mm | 96 N | 22 kg |
| chest 80 × 78 cm, 3 drawers | 52 kg | 169 / 32 mm | 90 N | 15 kg |
| wardrobe 1.0 × 2.36 m | 93 kg | 174 / 100 mm | 115 N | |
| hall wardrobe 0.6 × 2.36 × 0.4 m | 50 kg | 98 / 50 mm | 45 N | |
| bedside table | 11 kg | 142 / 88 mm | 50 N | 3 kg |
| office pedestal | 32 kg | 228 / 84 mm | 102 N | 11 kg |
| TV bench with drawers | 32 kg | 130 / 5 mm | 66 N | 5.5 kg |
| sideboard | 40 kg | 142 / 37 mm | 73 N | 13 kg |

ASTM F2057 (clothing storage over 27 in high) asks a chest to stand with a drawer open and 50 lb (22.7 kg) on it, and
EN 14749 has a like test; most of these would fail free-standing, as many real ones do, which is why they are
anchored to the wall. The robot pulls with 20–40 N and weighs 16 kg: it cannot pull a chest over, but leaning on an
open drawer could, and a hand on an open bedside table's drawer would. Welding is right for anchored pieces. The
light ones (bedside table, TV bench, pedestal) would be better free, as the office chair is, so that a policy learns
not to lean on them.

**Things in drawers (11d).** A 0.3 kg box in the top drawer of the chest, the drawer shut by a spring at 0.55–1.41 m/s:
it slides 0–97 mm back in the drawer, less than v²/(2μg) because it already lags while the drawer speeds up. That is
Coulomb friction doing what it should. Things on tops of welded furniture never move unless touched.

**Rugs (11e).** Rugs are fixed boxes 5–15 mm thick, friction 0.8, marked `Carpet`. A ball rolled on them as on a hard
floor (finding 3e). Now, in `engine` (branch `clean`, `f16b47a`): a geom's `rolling_m`, which `Carpet` sets to
1 mm, gives its contacts MuJoCo's rolling friction (condim 6): a baseball (r 3.7 cm) rolls with C_rr 0.027 and stops
2.6 m after 1 m/s; a toy car's wheels (r 1 cm) get 0.1, which is about right for small hard wheels in pile. Soft
rolling friction is a damper that lets a ball creep down any slope at 0.6 of its free speed (`measure/carpet_roll.py`),
so a world with rolling friction turns on the no-slip projection, as pads do (a pad already turns it on in every
world with the robot). Test `a_ball_rolls_down_a_gentle_slope_but_not_on_carpet`: 0.21 m on a bare slope of 1.5 %,
0.4 mm on carpet. All 343 signals of the seven worlds are the same to the bit.

The humanoid walking with a mug (the hands' walker test) crossed the up and down edges of rugs 1.5 cm and 2.5 cm
thick and walked on (`measure/rust/rug_edge_walker_snippet.rs`): its feet do not catch. What the rugs do not do:
slide on the floor, curl at a corner or ruck up. A rug whose edge curls is the real trip hazard; that would need a
cloth rug.

## 12. Falls with hands: a clutch, bearings and the start in the air

The hands engineer's fall study (ADR 0028, "Falls"): with milled jaws on bearings the jaws survive, but the gripper
servos' gears broke in about one fall in eight, the palms broke in 3 and 4 of 200 falls, and MuJoCo warned in some.

**A slip clutch (12a).** A blow that turns the jaw must turn the servo's motor through its gears: the gears see the
reflected inertia of the motor (0.028 kg·m² at the STS3250's output) times the jaw's angular acceleration, 9.8 N·m
(twice stall, the engine's breaking torque) at 350 rad/s². Small friction clutches exist for this: Huco/Vari-Tork
friction clutches of 53 N·cm with 6 and 8 mm bores (RS 890-3036, 748-601), Dynatect's Polyclutch from 0.5 lb·in
(0.06 N·m) in a size of 3/4 in (19 mm) up, Misumi's MSC miniature slip clutches from 0.01 N·m, all adjustable; a
Polyclutch lasts 20–30 million turns slipping at its rated heat, and heat is what limits it (W = N·m × rad/s). A
clutch horn for a servo would be one of these between the horn and the jaw.

Now in `engine` (branch `clean`): `JointControl.clutch: Option<Clutch { slip_nm, life_turns }>`. The motor turns a
horn of its own, a body on the same axis that carries the motor's reflected inertia, friction and damping, and the
horn turns the joint through a MuJoCo tendon (joint minus horn) whose dry friction is `slip_nm`, as stiff as the
engine's other dry friction (`solreffriction` of two steps). The gears are loaded with what the tendon passes on,
never more than about the slip torque; while it slips, torque × slip speed warms the motor's case and the turns
slipped over `life_turns` wear the motor's item. The encoder sits on the horn, so a slip shifts the jaw against its
command, as on a real clutch. Test `a_servo_holds_a_load_until_it_is_too_heavy`: 0.49 N·m on a joint; a 1 N·m
clutch holds it as the gears did (the arm within 0.01 rad of the servo), a 0.2 N·m clutch lets the arm swing down
while the servo holds its horn at 0, its gears loaded to at most 0.067 of what breaks them, and it wears.
A clutch is opt-in: without one, the model is the same to the bit. In MuJoCo alone (`measure/clutch.py`) such a
tendon holds 0.3 and 0.45 N·m against a 0.5 N·m clutch (a creep of 0.0002 rad in 1 s) and slips above at 0.52–0.55 N·m.

For the gripper: the jaw needs 0.8 N·m for a 10 N squeeze at its 8 cm pad and the STS3250 is rated for 1.57 N·m; a
clutch above about 1.6 N·m passes every grasp. What it should be is in 12d.

**Bearings are not beams (12b).** The engine judged a link by the section of its shape nearest the hinge. Parts that a
link carries (`parts` in a design) become shapes with their mass, so the jaw was judged by its SKF 626 bearing as a
beam of steel 6 × 19 mm, half filled. That is wrong in kind: a bearing passes the load into the link and is rated by
its static load (950 N for a 626), and the link's own plates are what bend. Now `GeomDef.carried` marks such shapes,
and health judges a body by its other solid shapes (their section and material), unless it has nothing else. Test
`a_bearing_at_the_hinge_is_not_the_links_section`. In a design, a link's part with `carried: true` (framework) is such
a shape; the humanoid's four bearings have it. It is not the default, because a part can be structure: the SO-101's
links are bolted to its servos' cases, through which the load goes. A bearing's own static rating is not judged yet.

**MuJoCo's warnings and the broken palms (12c).** Not the floor in a fall: the start. The getting-up exam starts a
robot in the air (`fallen`), its trunk at 0.6 m turned any way and its legs and arms at any angle. With grippers the
arm reaches 0.75 m from the trunk, and in 12 % of 2000 random postures (MuJoCo alone, `measure/fall_start.py`) a
gripper starts below the floor, up to 0.2 m deep; MuJoCo pushes it out at once with more than 300 N. The same starts can put a gripper into the robot's own knee,
hip or ankle: in MuJoCo alone 14 of 300 tosses had a gripper's box reach into another link's
(`measure/fall_overlap.py`), and 8 of those 14 pushed it out with more than 300 N within 50 ms; of the other 286,
none did. In the hands clone's simulator, of 256 starts (seeds 10000–10255, `measure/fall_first_step.py`), 3 had a
broken jaw or palm after the first 50 ms (seed 10019: palm and jaw at once, the jaw at 4.4 times what breaks it;
10103 a jaw; 10112 a palm). That is most of the palms in the exam.

Now in `robots-gym` (branch `clean`): a fallen start with grippers draws its posture again (up to 50 times) while a
shape of a gripper reaches into a shape of another link (framework's new `JointedBuild::overlaps`, boxes around the
shapes, separating axes), and, if it would start in the floor, lifts it until its lowest point is 1 cm above
(`FALL_CLEAR_M`, framework's `JointedBuild::lowest`). Robots without grippers draw as before; of the plain humanoid's
starts, 0.2 % reached up to 1.5 cm into the floor and are now lifted, the others are as they were. In MuJoCo alone, 300 tosses lifted: none starts in the floor (36
did), no contact on the floor passes 300 N in the first 50 ms (7 did). In the simulator, the same 256 starts: no
broken jaw or palm at 50 ms (3 before).

Six of the 256 still break a gripper's gears in the first 50 ms (1.2–2.6 times what breaks them; five before, the same
kind). Those are real: in seed 10072 the gripper starts 6 cm above the floor, the arm's motors swing
it down, and the jaw hits the floor at 40 ms; its palm takes a third of what breaks it. Any blow on a jaw is a blow
on the servo's gears, as in a fall. In MuJoCo alone (`measure/clutch_fall.py`, 24 tosses, 1 s each), the peak of
the motor's inertia times the jaw's acceleration is 22 N·m in the median fall and above the 9.8 N·m that breaks the
gears in 15 of 24 (the engine smooths it over 10 ms, which is why it breaks less often); with a 1.5 N·m clutch the
gears never see more than 1.5 N·m. So the clutch is what is left to do.

**The clutch in the simulator (12d).** The getting-up exam's falls with grippers, 128 robots, seeds 20000–20127,
6 s each, lying still (`measure/clutch_drops.py`):

| gripper joint | gears broken | jaws broken | palms broken | gears' peak load (median) | CPU-s per simulated robot-s |
| --- | --- | --- | --- | --- | --- |
| as now | 10 of 256 | 0 | 0 | 0.60 | 0.134, 0.135 |
| clutch 1.5 N·m | 0 | 2 (20076, 20101) | 0 | 0.46 | 0.146, 0.152 |
| clutch 3 N·m | 0 | 2 (20101, 20113) | 0 | 0.46 | 0.146 |
| clutch 5 N·m | 0 | 1 (20113) | 0 | 0.51 | 0.151 |

(The gears' load of up to 1.04 with a clutch is not the gears: it is the same in every run with a clutch and leaves
0.04 damage, which is the drive's current, not its teeth.)
So the clutch does what it should for the gears, and moves the weak point to the jaw: when the robot lands on its
hand, a slipping clutch lets the jaw turn to its stop, and then the stop and the jaw's own aluminium carry the
robot's weight, where before the gears held the jaw. Seed 20076 at 1.5 N·m: the jaw's load is 1.5–2.6 times what
breaks it for 0.35 s while the robot lies on that hand; with a clutch of 100 N·m (no slip) the gears break instead,
with 5 N·m nothing breaks. In seeds 20101 and 20113 nothing broke without a clutch: the motor's inertia, through
the gears, kept the jaw from swinging into its stop, which a slipping clutch lets it do. The stop is a joint limit,
as hard as MuJoCo makes it. Judging the jaw by its bearings or not (12b) makes no difference here: the
same section of the jaw is the worst either way. A real clutch horn is the same: it saves the servo, and the finger
and its stop must then take what the hand is landed on. For the hands engineer: a 1.6–2 N·m clutch horn takes the gears out of
the exam's failures (10 of 256 to 0); the 1–2 jaws in 128 that then break want a stronger finger or a stop that
gives (a rubber face on the stop; the engine would need a softer limit for that, which it doesn't offer yet).

The clutch costs about a tenth more CPU time: 0.146–0.152 against 0.134–0.135 CPU-s per simulated robot-second,
measured one after the other on the same processor (two more degrees of freedom and two friction rows; in MuJoCo
alone 0.154 against 0.133). A first measurement said twice as much, but it was of copies of `humanoid.ron` under
other names: robots-gym finds a robot's policies in the folder of the same name (`humanoid/getup-hands.bin`), so
those robots had none, never got up and lay on the floor for 6 s, with twice the contacts (12 against 6 a step) and
2.5 times the solver iterations. The breaks above were measured again with the policies (a link of the folder
under each name) and are the same: they happen in the fall, before a robot tries to get up. Anyone comparing
robot files under new names: link or copy the folder too, or the robot stands still.

The exported model (`practice()["mjcf"]`) of a robot with a clutch did not load in MuJoCo, which leaves the explicit
mass of a body without shapes out of its XML; the horn now carries its 0.1 g in a shape that touches nothing
(engine `39e61d9`).

So the exam's numbers of ADR 0028 are worth measuring again: the gears' 28 and 19 of 200 and the palms' 3 and 4
include starts inside the floor.

## 13. The robot passed through a table: soft contacts (fixed)

Seen by the user on 2026-12-21 in `go-task room:clean -- kitchen 3 --operator human`, task "tidy up the room", at
t = 51.5 s while walking: the humanoid's legs and the vacuum's wand stood inside a low wooden table. Solid things
must never pass through each other, in any room, robot or task.

**Cause.** No contact was filtered out: `Physics::overlaps` (engine), which measures solid shapes inside each other
whatever the filters say, found a MuJoCo contact for every overlap. The contacts were too soft. MuJoCo's default
(time constant 20 ms, impedance 0.9–0.95) gives with the lighter body's mass, so a light link pushed hard sinks in:
in 10 rooms of the scripted operator, legs, knee pads, jaws and the neck went 2–3.3 cm into furniture and doors, and
cupboard doors into each other. Finding 3b (a baseball 30 mm into the floor) was the same thing.

**Fix (engine).** Every shape now has a time constant of 4 steps (4.2 ms) and impedance 0.95–0.99; grips and pads
too. A dropped baseball goes 3 mm in for a moment as it lands at 4.4 m/s and under 0.5 mm at rest. Two steps, MuJoCo's
least, threw a tumbling box into the air. Things sleep below 0.1 mm/s instead of 1 mm/s: with hard contacts a ball
let go on a 1.5 % slope fell asleep before it started to roll.

**Rooms (objects).** `overlaps` also found rooms that started with things inside each other: a desk's pedestal around
its legs, a knocked-over cushion (checked as 0.3 m tall) under a coffee table, things under tables in their legs, a
free basket in a rug. Fixed, with a test over every recipe. Rooms to clean also keep a wall free for the tool
bench (`FurnishConfig::wall_space`): without it 7 of 30 child rooms couldn't be made, so the exam couldn't run.

**Walking (training).** The walking network had learned on soft contacts: on hard ones it fell in 10–20 % of fast or
curved walks (the same build with soft contacts: none). It practised again on the graphics card, 45 minutes from
`legs-4` (run `legs-hard`) and 45 with the arms moved and loads in the hands (`humanoid-legs-arms.toml`, run
`legs-arms-hard`), and is the new `legs.bin`: 0 falls in 450 walks of every kind and in 150 walks carrying with the
arms hanging, at 45° or held in front (before, on soft contacts: 1 of 100, and 1 and 20 of 25 carrying), at the same
speeds.

**Exam** (20 rooms, scripted operator, at most 900 s): no solid shapes more than 5 mm inside each other. It fell in 7
rooms (6 walking, mostly in child rooms, 1 kneeling; ADR 0032 had 6), and with the old networks on hard contacts in
14. A part broke completely in 4 rooms: blows are harder now, as they are in reality.

## What the hands, room and skills teams must know

- **Hands**: a TPU sleeve on each shin, 5 mm, upper 6 cm (section 7). `patch_radius_m` as section 8 says.
  Use `GeomDef.pad` on the jaws' contact faces: rubber/TPU pads, friction 0.5, `patch_radius_m` 0.004; squeeze
  10 N for things up to 0.5 kg (16 N with bare PLA, friction 0.3, `patch_radius_m` 0.0005). Grip across the centre of
  mass. A pad turns on the no-slip solver for the whole world, which costs time: measure it in the furnished room.
- **Room**: drawers on `JointDef::Slide`, doors on `Hinge`, numbers in section 5. Dirt from spawn lists via
  `Dirt::scatter`, carpets marked `Carpet`. Things on the floor may be too low to pick up (section 4): put some on low
  tables, or let them be the skills team's hard cases.
- **Skills**: with the real grippers, standing reaches 4.9 cm above the floor (a knee at 88 %), straight ahead only.
  Kneeling on one knee reaches 3.5–6 cm over 35 × 45 cm beside the front foot at 62–69 % (section 7). Go down and
  up in 1.5 s each (150–165 % of continuous torque for those seconds), the knee touching at ≤ 0.2–0.3 m/s. Carry with elbows
  bent (62 % of continuous torque for 0.5 kg per hand); at arm's length 0.5 kg needs more than the policy's 4 N·m. Pull
  doors and drawers with at most 20–40 N, or it tips over. A vacuum nozzle must be within about 1 cm of the floor; a
  cloth must be pressed (about 1 kPa takes 63 % of what it can) and emptied when full.
- **Cloth** (section 10), in order of what it costs a cleaning policy: heaps that wake wander and bath towels sink
  through the floor (self-contact, and points pushed out of the far side of thin boxes); cloth falls through rails and
  edges between its points; a still pinch squeezes thin cloth out, and its two pads disagree on the pinch; no static
  friction cloth on cloth, creep on pads; garments start asleep while still moving; resting cloth loses its weight on
  bodies that may sleep. Bending, stretch and the impulse of the smoothing are fine.
- **Room** (section 11): catches and the fridge seal are not simulated (needs a catch in the engine's joints); drawer
  friction does not grow with what is in it; welded pieces never tip: free the light ones. Rugs roll now (engine
  `f16b47a`), and the humanoid steps over their edges.
- **Hands** (section 12): put a clutch on each gripper's joint, `clutch: Some((slip_nm: 1.8, life_turns: ...))`, 1.6–2 N·m,
  with the maker's life of the clutch you buy. Then 1–2 jaws in 128 falls break at their stop: make the finger
  stronger. Measure the exam's broken gears and palms again: starts inside the floor and the robot's legs were part
  of them, and the palms' share is gone.
