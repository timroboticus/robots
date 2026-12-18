# 0003: Real parts as data, power and wiring, firmware on the MCU

- Status: accepted; the engine-simulated wheels are superseded by [0004](0004-mujoco-physics-core.md)
- Date: 2026-12-18

## Context

Users bring their own robots, built from real components. The engine must understand what those
components do and what they need to work: supply voltage, logic levels, a driver for a motor, a
processing unit that reads sensors and commands actuators.

## Decision

- **Parts are data.** One RON file per part, transcribed from its datasheet: mass, size, material,
  pins (power, signals with logic levels, I2C, motor), power needs, and one of a fixed set of
  generic engine models with its parameters. A new kind of part means a new engine model; a new
  part of a known kind is only a file.
- **Real parts live in a `parts` module**, consumed through its API like any user's catalog.
- **Electrical: power budget and wiring.** An assembly of parts and wires is validated at build
  time (errors for what would not work, warnings for what is risky). At run time the battery
  (OCV curve, internal resistance) feeds regulators and parts; parts outside their supply range
  are off.
- **Processing: firmware on the MCU.** A `Controller` runs at the MCU's loop rate while it is
  powered, through an `McuIo` that only exposes wired, powered devices and the MCU's pins.
  Keyboard and (later) policies reach it the way a real robot is reached: a radio.
- **Physics from datasheets.** DC motors from stall/free values, including reflected rotor
  inertia. Wheels are simulated by the engine on the chassis body (slip and friction circle with
  the contact load from avian), because jointed light wheels are unstable in XPBD.

## Consequences

- Adding a robot needs no code: a design file plus parts files.
- Behaviour follows the real hardware, including its problems: an un-ramped geared motor flips a
  light chassis, a low-mounted range sensor sees the floor. Fixes go in the design or firmware.
- `parts` and `framework` must pin the same `engine` tag; each engine release also releases `parts`.
- Still open: joints beyond wheels, thermal effects of current, a Python-side controller.
