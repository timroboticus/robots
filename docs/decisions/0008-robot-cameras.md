# 0008: Robot cameras are our own small ray tracer

- Status: accepted
- Date: 2026-12-19

## Context

Robots need a camera that behaves like a real one, in light that disturbs it, dark arenas included.
Training steps 128 separate worlds without a renderer; the viewer must hold 60 fps on a personal
computer, with room for later features.

## Decision

A wgpu compute shader in the engine traces light paths against the boxes, cylinders and spheres that
the physics already uses. One job computes the pictures of all worlds. Bevy still draws the viewer.

- **Why not Bevy's renderer**: it is built around one world, with separate work per camera. Motion
  blur, rolling shutter, lamp flicker and bounced light would each be an approximation of their own;
  here they follow from giving every ray its own time.
- **Light** is in real units (lux, lumens, colour temperature). Light that bounces is computed once per
  arena and stored on the surfaces; direct light and shadows are traced in every picture.
- **The camera** goes from light to picture as the part does: lens, rolling shutter, photon and read
  noise, gain, automatic exposure and white balance, colour matrix, tone curve, delay.
- Worlds without a camera never touch the graphics card.

### Raspberry Pi Camera Module 3 Wide

| Value | Source |
| --- | --- |
| Noise, brightness at a known lux, colour matrices, corner darkening, tone curve | Raspberry Pi's calibration, `imx708_wide.json` in [libcamera](https://github.com/raspberrypi/libcamera) |
| Exposure and white balance control | the algorithms in the same repository, simplified |
| Row timing | the sensor's [Linux driver](https://github.com/raspberrypi/linux) |
| 4 g, 102° view | published specifications |
| Supply current, read noise, glare, processing delay | estimates; marked in the part file |

## Consequences

| Checked | Result |
| --- | --- |
| Grey card at 810 lux against Raspberry Pi's measurement | within 10% (test) |
| Light in a closed room against the analytic value | within 15% (test) |
| Noise against the calibration | within 12% (test) |
| Bounced sunlight against a reference with 64 times the rays | exposure within 1.5% |

On a Ryzen 7 7800X3D and RTX 4070 Ti:

| Use | Speed |
| --- | --- |
| 64×36 pictures of 128 worlds, rendering only (9 samples) | about 24,000 pictures/s |
| The camera rover in robots-gym, physics included, 128 robots | 3,100–5,200 steps/s (8,300 without a camera) |
| The same, 1 robot | about 700 steps/s |
| Viewer at 1080p with a 640×360 picture at 20 Hz | 60 fps; 2.7–5 ms for each picture |

- Pictures repeat exactly on one graphics card and driver, but may differ slightly on another.
- The viewer waits for each picture. If later features need that time, fetch it one frame later.
- Detailed meshes will need an acceleration structure.
- Pictures keep a little grain from the method itself, most in sunlight that a glossy floor reflects.
- Not modelled: autofocus, HDR, the raw colour mosaic, video compression, lens ghosts, glass, mirrors,
  smoke and dust that settles (dust in the air since [ADR 0020](0020-wind-and-dust.md)). Nothing is compared with a physical camera of our own.
