# 0006: Onboard computers cost weight, power, heat and time

- Status: accepted
- Date: 2026-12-18

## Context

A robot carries a computer that runs its trained model. We don't simulate the computing, only what
it costs the robot. The heat has to come from the model that runs, by assumption.

## Decision

A `Model::Computer` part and a `Workload { macs }`, where the training code counts the
multiply-accumulates of the real network. All electrical power becomes heat.

| Quantity | Model |
| --- | --- |
| Inference time | `overhead + 2·MACs / (GFLOPS · efficiency · speed)` |
| Utilisation | share of time spent computing; the newest request waits, older ones are dropped |
| Current | idle + utilisation · (full − idle), through the regulator and battery |
| Temperature | one lump: `C·dT/dt = P − (T − T_ambient)/R`; a fan lowers `R` |
| Too hot | slows down linearly between two temperatures, then shuts off until power-cycled |

Commands travel over a wired UART to the microcontroller, whose firmware (`PolicyDrive`) stops the
motors when they stop coming.

### Raspberry Pi 5 with Active Cooler

| Value | Source |
| --- | --- |
| 2.8 W idle, 9.7 W busy, 37.9 GFLOPS | [sbc-reviews](https://github.com/geerlingguy/sbc-reviews/issues/21), measured at the wall |
| 45 °C idle, 62 °C busy with the fan, about 200 s to throttle without it | [Raspberry Pi](https://www.raspberrypi.com/news/heating-and-cooling-raspberry-pi-5/) |
| → 7 K/W, 3.8 K/W with the fan, 22 J/K | derived from those, assuming a 25 °C room |
| Fan from 50 °C, shutdown at 110 °C | [device tree](https://github.com/raspberrypi/linux/tree/rpi-6.12.y/arch/arm64/boot/dts/broadcom) |
| Throttling from 80 to 85 °C | Raspberry Pi documentation |
| 30% inference efficiency | one MobileNetV2 benchmark (300 M MACs in 52 ms); rough |
| 46 g board, 0.5 ms overhead | estimates; not published in what we found |

## Consequences

The trained goal policy on 200 unseen arenas (15–35 °C air), pretending its network is larger:

| MACs per decision | Delay | Hottest Pi | Reached the goal |
| --- | --- | --- | --- |
| 7 thousand (the real one) | 0.5 ms | 50 °C | 98.0% |
| 100 million | 18 ms | 55 °C | 98.0% |
| 300 million | 53 ms | 72 °C | 94.0% |
| 1 billion | 176 ms | 72 °C | 77.0% |
| 1 billion, 55 °C air | 251 ms (throttled) | 84 °C | 58.5% |
| 3 billion | 528 ms | 72 °C | 5.5% |

- A small control network costs nothing noticeable: the Pi idles.
- Matching the source temperatures confirms the fit; it is not independent proof.
- With its fan, this Pi stays below 80 °C up to about 43 °C air even at full load
  (80 − 9.7 · 3.8). Throttling needs hotter air or a failed fan. An oversized model hurts mostly by
  being slow.
- Not modelled: boot time, memory limits, heat from neighbouring parts, accelerators.
