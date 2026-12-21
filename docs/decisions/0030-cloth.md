# 0030: Cloth of our own, beside MuJoCo

- Status: proposed
- Date: 2026-12-21

## Context

The humanoid is to tidy rooms: pick a T-shirt off the floor, carry it, drop it into a laundry basket; take a towel off a rail; find a
blanket crumpled on a bed. Clothes have to be cloth, not rigid heaps, and a furnished room with the humanoid and about five garments
has to run at least in real time on a personal computer (4 cores of a mid-range PC). Without cloth, every world has to stay as it
was to the last bit.

Two ways were open: MuJoCo's own cloth (`flex`, 3.17), or a cloth solver of our own that runs beside MuJoCo and trades forces with
it. We measured MuJoCo's flex with one 15 × 15 (225 points) sheet at our 960 Hz, `taskset -c 0-3`, release build, processor time
per simulated second:

| Flex setup | s per simulated s |
| --- | --- |
| edges as equality constraints, Newton | 3.0–5.2 |
| same, CG | 1.1–1.3 |
| same, PGS | 10.7–12 |
| 10 × 10 points, Newton | 0.68–0.83 |
| bending (`elasticity`), needs `integrator="discrete"` | 8.9–32 |

Flex edges join MuJoCo's constraint solver, which is solved for the whole world at once: one sheet already costs more than real time,
and bending isn't supported with our `implicitfast` integrator. Five garments would be 5 to 30 times too slow.

## Decision

- **Our own cloth, XPBD** (Macklin et al. 2016), in `engine::cloth`, one substep per MuJoCo step (960 Hz), 4 iterations of
  stretch (edge distances) and bending (isometric bending of Bergou et al. 2006, stiffness of Bender et al. 2014). In MuJoCo's
  frame, `f32`.
- **Coupled by forces.** Cloth points collide with MuJoCo's geoms (signed distances of planes, boxes, spheres, capsules, cylinders,
  convex meshes), and the impulses they take go back to the bodies as applied forces (`qfrc_applied`, through `mj_applyFT`),
  averaged over 4 steps so a stiff pressed stack doesn't ring. Bodies feel the cloth's weight, its drag and the friction of it.
  Cloth only pushes on bodies that are awake, and resting cloth pushes them with its whole weight (a scale under a dish towel
  reads 0.681 N of 0.680). When several contacts move one point, they share what moving it took, so a point touching a rail's
  face and two of its edges doesn't weigh three times.
- **Pressed cloth is soft, then hard.** Contacts give linearly between the two thicknesses KES-FB3 measures (at 50 Pa and 5 kPa),
  as a compliant XPBD constraint, and not beyond a third of the thickness. That is what lets two pads squeeze cloth with a steady
  force, and makes stacks of cloth as thick as they are.
- **Edges and thin things.** Besides the points against the geoms, the edges of boxes and the axes of capsules, cylinders and
  spheres (sampled every centimetre, only where the garment is) touch the cloth's triangles, each sample staying on the side of a
  triangle where it was at the start of the step. Without that, a towel on a 2 cm rail fell through it whenever no grid point lay
  on the rail (3 of 4 offsets, physics audit 10d); now it hangs at all four. A point that comes into a box during a step goes back
  out where it came in, and one fast enough to cross a thin box within a step is caught too; pushes from one side (a rug on a
  floor) don't average each other down. Crumpled garments no longer end under a 5 mm rug.
- **Fingers.** Geoms with `condim` 4 (grips and pads, ADR 0027) touch the triangles of the cloth, not only its points: one contact
  per triangle where its samples (about every 1.5 cm) touch. Where a finger touches, the cloth is held at that place of the finger
  (static friction), inside the stretch loop, until the pull exceeds friction × the normal force of the step before; then it slides.
  Without that, stiff cloth pulled itself out of a 10 N pinch every step. The normal force of a finger is what it takes to press
  the cloth in only while two fingers press it from opposite sides (and for 0.1 s after, as contacts flicker); otherwise it is
  what the push gives the patch of cloth it moves. Squeezing from compression alone, cloth wrapped around one open finger held
  itself there by friction and wasn't let go (audit 10e).
- **Cloth on cloth** by point–triangle contacts with the side remembered from the step before, compliant like above, with the
  fabric's friction. A grid of 5 cm cells (counting sort) finds them. Each contact moves its point and its triangle by as much
  momentum, scaled by the most contacts any of them has: averaging per point instead had let a heap push itself across the floor
  (a crumpled hand towel woken by a breath of wind wandered 0.3–0.7 m in 20 s, bath towels sank through the floor; audit 10i). Now
  hand towels, bath towels and blankets, seeds 1–3, move less than 3 cm in 10 s and stay above the floor.
- **Garments are data** (`GarmentKind`, `Fabric`): sewing patterns on a square grid (T-shirt with sleeves and openings, trousers
  with two legs, sock, towels, blanket, pillowcase, a zipped jacket with long sleeves, a scarf), at most 300 points each. Masses
  as the interior review asks (bath towel 0.5, dish towel 0.08, trousers 0.45, blanket 0.8, jacket 0.8, scarf 0.15 kg). Fabric presets from published measurements where we
  found them; the others are marked estimates:

| Fabric | g/m² | T₀ / Tₘ mm | Stretch N/m | Bending N·m | μ | Sources |
| --- | --- | --- | --- | --- | --- | --- |
| Cotton jersey | 170 | 0.7 / 0.5 | 1500 | 2 × 10⁻⁶ | 0.6 | B within the range of knits, 0.002–0.05 gf·cm²/cm (US patent 5427156); weight typical; T, stretch, μ est. |
| Terry | 500 | 4 / 2.5 | 8000 | 3 × 10⁻⁵ | 0.7 | weight typical of bath towels; rest est. |
| Fleece | 410 | 3 / 1.8 | 1000 | 1.5 × 10⁻⁵ | 0.6 | heavy fleece: a 1.3 × 1.5 m throw of 0.8 kg (interior review); rest est. |
| Denim | 441 | 0.9 / 0.7 | 20000 | 4 × 10⁻⁵ | 0.6 | 13 oz/yd² denim, jeans of 0.45 kg; rest est. |
| Percale | 120 | 0.3 / 0.22 | 10000 | 1 × 10⁻⁵ | 0.5 | weight typical; rest est. |
| Sock knit | 450 | 2 / 1.2 | 800 | 1 × 10⁻⁵ | 0.7 | est. |
| Dish towel | 250 | 1.2 / 0.8 | 8000 | 1 × 10⁻⁵ | 0.6 | a 0.45 × 0.7 m towel of 0.08 kg; rest est. |
| Padded | 730 | 8 / 3 | 10000 | 2 × 10⁻⁴ | 0.4 | shell, fill and lining as one: a jacket of 0.8 kg; rest est. |
| Wool knit | 375 | 3 / 1.8 | 600 | 1 × 10⁻⁵ | 0.7 | a 0.25 × 1.6 m scarf of 0.15 kg; rest est. |

  KES definitions from the NCSU textile protocols (KES-FB1 tensile, FB2 bending, FB3 compression). The bending of the discrete
  model is 1.4 to 2.2 times the given B depending on direction (tested against a bent plate).
- **Laying down is simulated**, not drawn: `Lay::Flat`, `Folded(n)` (analytic folds, then settled), `Hung` (falls over what is
  below), `Crumpled` (held by one random point of the seed, lowered in circles, let go; the heap, which swings out on the way down by
  up to 0.16 m, then goes as a whole to where it was put, at most 2.2 mm off). It runs against the geoms around it at the
  first update, before the world's first step, and its result is cached by garment, pose, seed and nearby geoms. Same seed, same
  heap, the same to the bit.
- **Sleep.** A garment none of whose points has gone further than 2 mm in 0.5 s sleeps and costs nothing (a heap whose points
  only tremble sleeps; one that slides doesn't); bodies or garments that move near it, wind, or a pin wake it. Laying down goes on
  for up to 3 s until the garment sleeps; one still moving then (a towel on a 36° slope) starts awake instead of frozen (audit
  10e).
- **Air.** Every triangle feels drag as a flat plate (Cd 1.17) in the relative wind, so cloth falls like cloth and moves in wind
  (`Weather::wind_mps`, ADR 0020).
- **The viewer** draws each garment as a mesh that follows its points.

## Consequences

- Cost, processor time per simulated second, `taskset -c 0-3`, release build, on a machine shared with other builds (load
  40–60 on 16 cores, so processor time rather than the clock). Cloth: `examples/cloth` (a bedroom of boxes, the garments of
  the list in its order: T-shirt, blanket, bath towel, trousers, sock, ...). Humanoid: robots-gym, `HUMANOID` in a furnished
  room, one world, seeds 1–3.

| | 0 garments | 1 | 5 | 10 |
| --- | --- | --- | --- | --- |
| Garments at rest (asleep) | 2 ms | 2 ms | 2 ms | 2 ms |
| Garments all awake (wind 3 m/s) | – | 190–350 ms | 1120–1320 ms | 2060 ms |
| Laying down, once per seed | – | 0.8–1.0 s | 4.4–5.7 s | 8.9 s |
| Memory (whole process) | 39 MB | 40 MB | 41 MB | 42 MB |
| Humanoid in a furnished room, no cloth | 150–180 ms | | | |

  2 ms is the resolution of the measurement: sleeping cloth costs nothing to see. In a tidying task only the garment in the hand
  and what it touches are awake, so a furnished room with the humanoid and five garments takes about 0.2 s plus 0.35 s per awake
  garment: real time on one core with one garment moving, and with two. All five awake at once (in wind, or a heap being stirred)
  is about 1.3 s of processor time per simulated second. The second figure of each range is from the last build (21 Dec,
  processor capped at 70 °C). Garments wake their neighbours only when a point strays 2 mm, not on their top speed, which a
  resting fold trembling by tenths of a millimetre exceeds: two folded garments on a shelf had kept each other awake. With
  that, of 10 garments laid down still, 9 sleep 10 s later (7 before); the bath towel hanging on its rail with a corner
  against the wall keeps swaying by a few millimetres and costs about 0.9 s per simulated second on this loaded machine.
- Without garments nothing of it runs and `qfrc_applied` isn't touched: the signals of rover, humanoid, duck, arm and LeKiwi are
  the same to the last bit (60 steps, seeds 1–3).
- Tests (`cloth::tests`), most of them the checks of the physics audit (docs/physics/cleaning-audit.md, section 10): a parallel
  gripper (two printed fingers with rubber pads, μ 0.5, squeezed by 10 N) takes a hand towel off a rail, carries it 1.6 m high
  and drops it into a laundry basket; picks a T-shirt out of the middle of each of 10 crumpled heaps and carries it over the basket (7 of 10
  carried, 5 of them let go into the basket); a towel hangs on a 2 cm rail at four offsets of its grid; woken heaps lie still;
  heaps stay on a 5 mm rug; cloth on a board (μ 0.3) stays at 28° and slides at 34°; a garment laid on a 36° slope is still
  awake when the world starts; a scale under a dish towel reads 0.681 N of 0.680 N; a crumpled garment rests and sleeps;
  wind blows a hanging towel aside; garments move the same on any number of threads.
- **Robot cameras see cloth.** The GPU ray tracer (ADR 0008) uploads furniture and robot meshes once. Garments get triangle
  and node buffers of their own, rebuilt from the garments as they are whenever a picture is taken and something moved (a small
  bounding-volume tree per garment, area-weighted normals), and only when there are garments. A test puts a red sheet in front
  of a grey card: the camera sees red there, and nothing of it from behind. Extra time per picture with 5 garments (about 1400
  triangles, all of them moving, so the trees are rebuilt for every picture), RTX 4070 Ti, medians: with the card idle between
  training runs (21 Dec, 12:15), 64 × 36 pixels 0.26 → 1.9 ms, 320 × 180 0.41–0.46 → 2.0–2.2 ms, so about 1.7 ms more; with
  the card busy with training at 81 %, 2.5 → 5.2 ms and 2.1 → 7.6 ms. Most of it is
  building and uploading the trees on the processor, every picture while a garment moves.
- **Garments run in parallel** on Bevy's compute threads when more than one is awake: prediction and stretch, then finding
  cloth-on-cloth contacts (read-only, each garment its own list), then applying them in the order of the garments, then contacts
  with bodies. The results are the same to the bit on any number of threads (a test runs three garments in wind both ways). On
  this shared machine it didn't pay yet: with 5 garments awake, a step takes 0.34 ms to solve one after the other and 0.43 ms
  spread over threads, and finding contacts 0.39 against 0.55 ms. Each garment's work per step (about 0.1 ms) is too small
  against waking the threads 960 times a second; it should pay with whole steps of a garment per task.

## Open

- **Letting go.** A T-shirt picked from the middle of its heap is carried in 7 of 10 seeds, but stays on the open fingers in 2:
  pressed in 4 cm to feel the heap, the fingers end up inside folds, and the shirt's own tension around them holds it by
  friction. The humanoid's gripper (ADR 0028), one fixed jaw and one moving, is worse at it: the towel from the rail stayed on
  its fixed finger after the hand had opened and backed off 5 cm; with two moving jaws it drops. A robot will have to shake or
  wipe the cloth off; whether real cloth sticks as much is not measured.
- **Static friction against fingers and cloth.** Points resist only the slip of the step, so cloth creeps where it should stick:
  on a rubber pad (μ 0.5) at 22° 3.9 mm in 4 s (40.6 mm before the pinch change), towel on towel at 28° 36 mm (should hold below
  35°). On a board (μ 0.3) it holds at 28° and slides at 34°, as it should.
- The test gripper's jaws stop 0.5 mm before the middle, as real parallel grippers do. When the pads could close until they
  touched, they met through the towel and the hold rested on MuJoCo's pad-on-pad contact; once pads stopped slipping within
  two steps (sim.rs, pads), the towel was squeezed out. The limit is soft: a jaw goes a little past it (the audit measured
  2 mm).
- Awake garments run on the compute threads but, with about 0.1 ms of work per garment and step, don't gain yet on a loaded
  machine; whole steps of a garment per task should.
