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
  Cloth only pushes on bodies that are awake, and wakes sleeping ones only if it moves.
- **Pressed cloth is soft, then hard.** Contacts give linearly between the two thicknesses KES-FB3 measures (at 50 Pa and 5 kPa),
  as a compliant XPBD constraint, and not beyond a third of the thickness. That is what lets two pads squeeze cloth with a steady
  force, and makes stacks of cloth as thick as they are.
- **Fingers.** Geoms with `condim` 4 (grips and pads, ADR 0027) touch the triangles of the cloth, not only its points: one contact
  per triangle where its samples (about every 1.5 cm) touch. Where a finger touches, the cloth is held at that place of the finger
  (static friction), inside the stretch loop, until the pull exceeds friction × the normal force of the step before; then it slides.
  Without that, stiff cloth pulled itself out of a 10 N pinch every step.
- **Cloth on cloth** by point–triangle contacts with the side remembered from the step before, compliant like above, with the
  fabric's friction. A grid of 5 cm cells (counting sort) finds them.
- **Garments are data** (`GarmentKind`, `Fabric`): sewing patterns on a square grid (T-shirt with sleeves and openings, trousers
  with two legs, sock, towels, blanket, pillowcase), at most 300 points each. Fabric presets from published measurements where we
  found them; the others are marked estimates:

| Fabric | g/m² | T₀ / Tₘ mm | Stretch N/m | Bending N·m | μ | Sources |
| --- | --- | --- | --- | --- | --- | --- |
| Cotton jersey | 170 | 0.7 / 0.5 | 1500 | 2 × 10⁻⁶ | 0.6 | B within the range of knits, 0.002–0.05 gf·cm²/cm (US patent 5427156); weight typical; T, stretch, μ est. |
| Terry | 500 | 4 / 2.5 | 8000 | 3 × 10⁻⁵ | 0.7 | weight typical of bath towels; rest est. |
| Fleece | 250 | 3 / 1.8 | 1000 | 1.5 × 10⁻⁵ | 0.6 | weight typical of throws; rest est. |
| Denim | 407 | 0.9 / 0.7 | 20000 | 4 × 10⁻⁵ | 0.6 | 12 oz/yd² denim; rest est. |
| Percale | 120 | 0.3 / 0.22 | 10000 | 1 × 10⁻⁵ | 0.5 | weight typical; rest est. |
| Sock knit | 450 | 2 / 1.2 | 800 | 1 × 10⁻⁵ | 0.7 | est. |
| Dish towel | 220 | 1.2 / 0.8 | 8000 | 1 × 10⁻⁵ | 0.6 | est. |

  KES definitions from the NCSU textile protocols (KES-FB1 tensile, FB2 bending, FB3 compression). The bending of the discrete
  model is 1.4 to 2.2 times the given B depending on direction (tested against a bent plate).
- **Laying down is simulated**, not drawn: `Lay::Flat`, `Folded(n)` (analytic folds, then settled), `Hung` (falls over what is
  below), `Crumpled` (held by one random point of the seed, lowered in circles, let go). It runs against the geoms around it at the
  first update, before the world's first step, and its result is cached by garment, pose, seed and nearby geoms. Same seed, same
  heap, the same to the bit.
- **Sleep.** A garment that moved less than 1 cm/s for 0.5 s sleeps and costs nothing; bodies or garments that move near it, wind,
  or a pin wake it.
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
| Garments all awake (wind 3 m/s) | – | 350 ms | 1120 ms | 2060 ms |
| Laying down, once per seed | – | 1.0 s | 4.5 s | 8.9 s |
| Memory (whole process) | 39 MB | 40 MB | 41 MB | 42 MB |
| Humanoid in a furnished room, no cloth | 150–180 ms | | | |

  2 ms is the resolution of the measurement: sleeping cloth costs nothing to see. In a tidying task only the garment in the hand
  and what it touches are awake, so a furnished room with the humanoid and five garments takes about 0.2 s plus 0.35 s per awake
  garment: real time on one core with one garment moving, and with two. All five awake at once (in wind, or a heap being stirred)
  is about 1.3 s per simulated second, slower than real time, because garments are simulated one after the other on one thread.
- Without garments nothing of it runs and `qfrc_applied` isn't touched: the signals of rover, humanoid, duck, arm and LeKiwi are
  the same to the last bit (60 steps, seeds 1–3).
- Tests (`cloth::tests`): a hand of two 10 N rubber pads (μ 0.5, ADR 0027) takes a hand towel off a rail, carries it and drops it
  into a laundry basket; picks a T-shirt out of the middle of a crumpled heap, lifts it 0.6 m, carries it and drops it into the
  basket; a crumpled garment rests and sleeps; wind blows a hanging towel aside.
- Robot cameras (the GPU ray tracer, ADR 0008) don't see cloth yet. They upload meshes once and build their acceleration structure
  once; cloth needs a per-picture triangle buffer of its own.

## Open

- **Picking from a heap is not always right.** Picking the T-shirt from the middle of its heap, as the test does, works for 3 of 5
  seeds: in one the pads close on a 12 cm wad and one jaw ends at its stop, so it doesn't let go; in one the shirt slides out
  while carried sideways. Folded and hanging cloth is reliable.
- The pinch force is taken from the cloth's compression: with the jaw at its stop the cloth can be pressed harder than the 10 N of
  the jaw (it is then the stop that squeezes).
- Cameras: see above.
- Awake garments run one after the other. They are independent apart from cloth-on-cloth contacts, so running them on the other
  cores of a PC is the next step if many have to move at once.
