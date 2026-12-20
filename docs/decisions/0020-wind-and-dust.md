# 0020: Wind pushes every body, and dust is one number

- Status: accepted
- Date: 2026-12-20

## Context

Robots work outdoors and in dusty halls. Wind pushes and cools them, and dust blinds some sensors and makes
floors slippery. In calm, clean air everything has to stay the same to the last bit and cost nothing.

## Decision

- **Drag is ours**, put into MuJoCo's `xfrc_applied` before every physics step, not MuJoCo's own wind. That
  one skips sleeping things, so a paper cup would lie still in a storm; its shapes are ellipsoids or boxes
  around the inertia, which gave 2.83 and 3.60 N on a box that should feel 3.78 N; gusts would mean changing
  the shared model; and it costs more (29 to 90 µs per step for a robot of 25 bodies, against 9 without wind
  and 10 with ours before its own arithmetic; measured with MuJoCo 4.2 on a loaded computer).
- `F = ½·ρ·Cd·A·|v|·v` along each axis of a body, at the middle of the area it shows along that axis, so that
  wind tips things over. `Cd` is 1.05 (a cube), or 0.47 for spheres (Hoerner).
- Any force would keep a resting thing awake. So things that aren't robots are left alone while they rest and the
  wind is too weak to slide them or tip them over, judged by their friction and what they stand on, less a margin
  of 30%. A limit of 2% of the weight, our first try, kept even a sofa awake at 5 m/s.
- **Gusts** are an Ornstein-Uhlenbeck process, which has the spectrum of Dryden's longitudinal gusts
  ([MIL-F-8785C](https://www.mathworks.com/help/aeroblks/drydenwindturbulencemodelcontinuous.html)). About
  a metre above the ground that model gives a length of 8 m and a strength of 0.2 of the wind.
- **Cooling** is that of a flat plate as large as the computer's two largest sides (Incropera), combined
  with the resistance it has anyway by adding cubes of conductances, as for mixed convection.
- **Dust in the air** is the distance one sees, as in weather reports: `σ = 3.912 / visibility` (Koschmieder).
  The echo of an optical sensor weakens with `exp(−2σd)/d²`, which shortens its range. Ultrasonic sensors
  don't notice: we found no measurement of it. In pictures, what is far away fades, and the dust scatters
  light once, equally in all directions, with the albedo of
  [desert dust](https://acp.copernicus.org/articles/11/10733/2011/acp-11-10733-2011.pdf).
- **A dusty floor** is a friction that counts alone, through MuJoCo's contact priority. Otherwise the higher
  friction of two surfaces counts, and rubber would grip as ever.

## Consequences

- Calm worlds give the same signals as before, to the last bit: 60 steps of both rovers and the humanoid, in arenas
  and furnished rooms. Pictures were not compared.
- Walking straight ahead for 10 s, 20 runs each, wind from a random side with gusts:

  | Wind | Humanoid falls | on a dusty floor | Rover gets ahead (median) | on a dusty floor |
  | --- | --- | --- | --- | --- |
  | calm | 0 of 20 | 0 of 20 | 4.9 m | 4.9 m |
  | 5 m/s | 0 of 20 | 0 of 20 | 4.7 m | 4.7 m |
  | 7.5 m/s | 3 of 20 | 6 of 20 | 3.9 m | 3.8 m |
  | 10 m/s | 18 of 20 | 19 of 20 | 2.4 m | 1.5 m |
  | 15 m/s | 20 of 20 | 20 of 20 | −0.3 m | −3.5 m, blown up to 25 m away |

- Processor time per simulated second, one rover on one thread without pictures: 12.2 ms in an empty arena and
  13.4 ms in wind. In a furnished room 28 ms when calm, 85 ms at 5 m/s and 156 ms at 12 m/s, because light things
  that the wind moves, or holds against a wall, can't sleep.
- Programs that were trained in calm air meet something new in wind.
- Estimates: gusts below the height that the model is for, the same process for sideways gusts, the margin
  of 30%, the range of infrared depth cameras in dust, cooling of closed cases, the blue albedo, and the
  suggested friction of 0.3 to 0.5. A [paper from 2025](https://link.springer.com/article/10.1007/s11249-025-02046-4)
  confirms that particles make floors slippery for shoes, but we haven't read its numbers.
- Bodies don't shelter each other, so an arm in front of a trunk counts twice. Balls that are meshes get
  the drag of a cube.
- Not modelled: shelter behind walls, less wind near the ground, vertical gusts, lift, drag in calm air, dust
  on lenses, fans and heat sinks (about 0.1 g/m² per minute at 10 m of visibility, an estimate: an episode
  wouldn't show it), false echoes, lamps dimmed by dust, hidden tags, and dust that is stirred up.
- In the window, dust has one colour, so it looks too bright in a dark room. The robot's pictures are right.
