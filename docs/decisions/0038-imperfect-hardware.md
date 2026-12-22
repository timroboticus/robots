# 0038: Imperfect hardware

- Status: proposed
- Date: 2026-12-22

## Context

A policy that only ever saw perfect hardware fails on a real robot. Its things bounce, its IMU has a bias that
moves with heat, its servos answer over a slow bus and now and then not at all, its gears have play, and its lenses
get dusty. The engine had none of this: contacts barely bounced, sensors had only white noise, commands reached
the drives in the same step, and gears were stiff. Items 5, 6 and 15 of the plan.

Every existing world must stay as it is, to the last bit, unless someone asks for these.

## Decision

- One resource, `engine::imperfect::Imperfections { bounce, sensor_bias, bus, gear_play, lens_dust }`. Each is off by
  default. `SimPlugin` inserts it; circuits copy it before each compile and step, as they do `DamageEffects`.
- Random numbers come from streams of their own, `ImperfectRng`: the seed `^ 0xB1A5` for biases, `^ 0xB05` for the
  bus, `^ 0xD057` for dust. The sensor noise stream (`^ 0x5EED`) is never drawn from by them. `reseed` restarts them.
- robots-gym: `WorldConfig.bounce`, `sensor_bias`, `bus_drop_rate: float | None`, `gear_play`, `lens_dust`, inserted
  as `Imperfections` with `DamageEffects`, before the first step.

### 5. Bounce by material

- A MuJoCo contact is a damped spring that only pushes: it lets go when spring and damper together stop pushing,
  before the spring is back to its length. Things then leave faster than the damped oscillation alone says
  (e^(−ζπ/√(1−ζ²))). `restitution(ζ)` works this out exactly, and `damping_ratio(e)` turns it around by bisection.
  With the formula of the oscillation alone, concrete came back from 15 % of its drop instead of 4 %.
- ζ = 1, the hard contact of today, already gives e = 0.135.
- Time constant τ = max(HARD_S, 3 steps / ζ): stiffness 1/(τζ)² is never below today's. The plan said 2 steps. At 2
  steps the step itself added to the bounce: steel came back from 22.3 % of its drop instead of 16 % (+39 %), concrete
  +20 %, rubber +22 %. At 3 steps all four test cases are within 25 % of e².
- Mixing. The plan said MuJoCo's average of τ and ζ. An average can make a pair softer than either shape: a dead
  floor (τ = 4 steps, ζ = 1) and rubber (τ = 12 steps) mix to τζ of about 5 steps, two thirds of today's stiffness. So
  each shape gets its stiffness and damping in MuJoCo's direct form (negative `solref`), for which MuJoCo takes the
  larger stiffness and the larger damping of the two. No pair is softer than either shape, and two bouncy materials
  bounce about as the lower of the two. The test of steel on concrete checks that MuJoCo mixes so.
- With bounce, every shape is in the direct form, also those that don't bounce and grip pads (as ζ = 1): MuJoCo takes
  the element-wise least of a positive and a negative `solref`, which would mean nothing. Without bounce, nothing changes.
- A rubber ball dropped from 1 m goes less than 5 mm into concrete as it lands, and at rest no deeper than without
  bounce. Sampled 60 times a second, the peak during a landing varied between runs by more than the difference, so the
  test checks the resting depth and the 5 mm bound that a dropped ball without bounce has.

### 6. Sensor errors

- `Model::Imu`: `gyro_bias_dps`, `accel_bias_g` (when it is switched on), `gyro_bias_dps_per_k`, `accel_bias_g_per_k`
  (each axis gets a sign of its own), `gyro_instability_dps`, `accel_instability_g`. `RangeSensor.offset_m`,
  `Encoder.zero_offset_counts`. All 0 when omitted.
- A datasheet's typical ± value is taken as one standard deviation, drawn once per part. A temperature range of ±x
  over a span is x divided by the largest distance from 25 °C in it.
- The temperature is the part's own, from `Health`.
- The wandering bias is a first-order Gauss-Markov process. Its Allan deviation has its floor at 0.6174 σ, at 1.89
  times the correlation time: σ = instability / 0.6174. Correlation time 20 s, an estimate, which puts the floor at
  38 s; Rudyk et al. (Sensors 20(17) 4841, 2020) found the MPU-6050's floor at 20 to 150 s.
- Test: 2000 s of a still gyro (100 Hz, 0.01 dps/√Hz, instability 0.01 dps) give the white noise at τ = 1 s within
  20 % and the floor within 30 %. 20 K warmer moves the bias by exactly 20 × `per_k`.
- Parts: MPU-6050 (product specification rev. 3.4): 20 dps, 50 mg, 0.32 dps/K, 1 mg/K, instability 0.0024 dps
  (Rudyk et al.). BNO055 (Bosch datasheet): 1 dps, 80 mg, 0.015 dps/K, 1 mg/K; its own calibration is not modelled.
  IM10A: 1 dps, the manual's "up to". VL53L0X: 10 mm, an estimate from two uncalibrated breakouts on Pololu's forum.
  No catalog encoder has a zero offset: an incremental one starts wherever it is, and that depends on the robot.
- The zero offset of servos belongs to team "builds" (item 7), and so does that of joint drives' encoders.

### 15a. Bus time and lost messages

- `Servo.baud` (1 Mbit/s if omitted), `Servo.bus_bytes: (command, reading)` ((13, 16) if omitted),
  `ServoAdapter.baud` (the most it carries), `CanAdapter.bitrate` (1 Mbit/s). A UART byte is 10 bits. A CAN frame of 8
  bytes is about 130 bits with its stuff bits and gap (ISO 11898-1); a drive gets one and answers with one.
- `DriveLink.adapter` says whose bus a drive is on. For each new command the computer writes every drive on that
  bus its share, one after the other, then reads every drive's angle. A command that comes while the bus is busy waits.
  A lost message, with the share `bus` gives, leaves the last command or reading in place.
- `CircuitState.command_age_s[drive]`: how old the command was when it got there.
- Test: six servos on one 57 600 bit/s bus with 13-byte commands. The first gets its command 2.26 ms after it was
  made, the last 13.54 ms, each within a physics step (1.04 ms).
- Parts: STS3215 and STS3250 1 Mbit/s with (19, 16) bytes, a 13-byte write with its 6-byte answer and an 8-byte read
  with its 8-byte answer; XM430 57 600 bit/s with (27, 29), protocol 2.0 with status packets; USB-CAN-A 1 Mbit/s.
- I2C is left out: a burst read of an IMU at 400 kHz takes under half a millisecond, less than a physics step.

### 15b. Gear play that grows with wear

- With `gear_play`, a servo without a clutch turns a horn of its own, as a clutched one does. A tendon joint − horn
  has a range of ± half the play, as hard as contacts ([HARD_S, 1]). No spring: inside the play the joint is free but
  for its own friction. The motor's armature, friction and damping go to the horn. The servo's encoder reads the horn.
- `Servo.backlash_deg`, 1° if omitted (an estimate). STS3215 0.7° (the middle of 0.5 to 0.9 that shops give),
  STS3250 0.5°, XM430 0.25°.
- The play is b0 × (1 + 3 × the servo's `Wear` damage), in tenths, written into the model's `tendon_range` as worn
  friction is. It grows whether or not `DamageEffects` is on: it is part of `gear_play`.
- Clutched servos have no play: the clutch already has the horn. Brushless joint drives and DC gear motors have none
  yet: their gearboxes have no backlash figure in the catalog.
- Test: an arm hanging on a servo with 2° of play sags 1° further than the servo reads (within 10 %), 2.5 times that
  with wear 0.5, and without play by less than 0.002 rad.

### 15c. Dust on lenses and range windows

- With `lens_dust`, each camera and optical range sensor starts with a smudge drawn from the dust stream: middle at
  0.2 to 0.8 of the width and 0.1 to 0.45 down, radius 0.1 to 0.3 of the width, cover up to 0.05 (an estimate).
- Cover grows as dc/dt = 0.001 × |wind| × haze_per_m × (1 − c). 0.001 is an estimated share of the dust that sticks:
  in 5 m/s of wind with 100 m to see, a lens is a tenth covered in about 9 minutes.
- Cameras: `Shot.dirt` (x, y, radius, cover) goes to the shader. Where the dust lies, the cover times a gaussian adds to
  the glare (light scattered over the picture) and half of it is absorbed (an estimate). With cover 0 the arithmetic
  is today's.
- Range sensors and depth cameras reach (1 − c) as far. A range sensor reads its `min_range_m` with probability c / 2,
  from light that the window throws back (crosstalk, as ST's VL53L0X notes warn of cover glass).
- Test: a smudge of 0.8 on a half white, half dark card makes the middle darker and its contrast at least 20 % lower;
  a corner of the picture changes by less than 1 %.

## Consequences

- Policies can be trained on hardware as it is, one imperfection at a time, and compared with the same seeds.
- The defaults change nothing: with all off, no imperfection draws a random number or touches a value, and every
  existing test, the weather and damage tests of ADR 0020 and 0026 among them, passes unchanged.
- Real time, `taskset -c 0-3`, one humanoid in a furnished room, wind 3 to 5 m/s and 50 to 100 m to see, 10 s of
  random actions: 3.65 to 3.82 × real time with all off, 3.64 × with all on, 4.1 × with bounce alone (it falls
  differently). Run to run the same setting varied by about 5 %.
- Overlaps in that room, deepest of 4 seeds over 10 s, all off against bounce: standing 1.18 mm against 1.09 mm,
  random actions 3.33 mm against 3.02 mm. One seed alone is no measure: its fall changes with bounce (1.29 against
  2.37 mm). The millimetres without bounce are the humanoid's ankle meshes on the floor, as before this change.
- Left to do: play for brushless and DC gearboxes, I2C time, a zero offset for joint drives (team "builds"), the
  BNO055's own gyro calibration, the accelerometers' instabilities, and dust on lamps and fans.
