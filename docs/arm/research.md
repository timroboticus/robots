# A table-top arm: what it takes to add the SO-101

Marks: **D** maker's datasheet or page, **M** measured by others, **C** computed here from a cited source, **E** estimate.
Sources are cited by link. Nothing here was run in our simulator; what was built from it is [ADR 0019](../decisions/0019-a-robot-arm.md).

## 1. Recommendation

Build the **SO-101 follower with 12 V servos** (STS3215, 1:345, C018 or C047). Take the body from MuJoCo Menagerie, not from the designers' file.

| | SO-101 | Koch v1.1 | reBot B601-DM |
| --- | --- | --- | --- |
| Licence | Apache-2.0 | Apache-2.0 | CERN-OHL-W-2.0 |
| Cost of one arm | $121.94 (7.4 V, designers' list) | $278 (designers' list) | $1,499 assembled (shop, from a search result) |
| Servos | 6 equal STS3215 | 2 XL430 + 4 XL330, two voltages | CAN motors |
| Simulation model | good, primitive collisions | placeholders: armature 0.5, 87 N·m, "approximate joint limits" | not checked |
| Last push to repository | 2026-11 | 2024-09 | 2026-12 |
| For | cheap, sold in many shops, servo measured by others | servo family we already have | 767 mm reach, 1.5 kg (maker's claim) |

Koch has better documented servos, but costs twice as much and its model is a sketch. reBot is another class of robot. Neither is clearly better here.
The SO-100 is marked deprecated by its designers.

Why 12 V. Static torque, computed from the model's masses (C), worst pose on a grid of 5 to 10 degrees:

| Load at gripper | Shoulder lift | Elbow | Wrist flex |
| --- | --- | --- | --- |
| none | 0.86 N·m | 0.45 | 0.12 |
| 150 g | 1.47 | 0.89 | 0.35 |
| 300 g | 2.07 | 1.32 | 0.59 |
| 500 g | 2.88 | 1.90 | 0.90 |

- 12 V servo: stall 2.94 N·m, rated 0.98 N·m (D). It carries 150 g stretched out, for a while.
- 7.4 V servo on the usual 5 V supply: stall about 1.4 N·m (E, extrapolated from 1.62 at 6 V and 1.91 at 7.4 V). It can't hold 150 g stretched out.
- Payload claims disagree: 150 g (Robonine) and about 500 g (roboticscenter.ai). Both were seen in search results only.

## 2. Robot model

**Use:** https://github.com/google-deepmind/mujoco_menagerie/tree/c78175e250ba36b0c131b8886bdce64eb77bb22a/robotstudio_so101 (`so101.xml`)
Licence file read: Apache License 2.0. Derived from the designers' file at their commit aec17bb; adds box, sphere and capsule collision shapes and a wrist camera mount.

**Original:** https://github.com/TheRobotStudio/SO-ARM100/tree/141aea7bcac2744d92998e30268c413202a56f96/Simulation/SO101
(`so101_new_calib.xml`, `.urdf`). Licence file read: Apache License 2.0, for the whole repository.

All joints are hinges about the local z axis of their link. Angles in rad.

| Joint (servo id) | Moves link | Link mass kg | Limits in the model | Limits from meshes (M, PR 162) | Servo sits in |
| --- | --- | --- | --- | --- | --- |
| - | base | 0.147 | fixed | | |
| shoulder_pan (1) | shoulder | 0.100 | -1.920 .. 1.920 | -2.010 .. 2.152 | base |
| shoulder_lift (2) | upper_arm | 0.103 | -1.745 .. 1.745 | -1.827 .. 1.768 | shoulder |
| elbow_flex (3) | lower_arm | 0.104 | -1.69 .. 1.69 | -1.814 .. 1.573 | upper_arm |
| wrist_flex (4) | wrist | 0.079 | -1.658 .. 1.658 | -1.817 .. 1.779 | lower_arm |
| wrist_roll (5) | gripper | 0.087 | -2.744 .. 2.841 | -3.142 .. 3.142 | wrist |
| gripper (6) | moving_jaw_so101_v1 | 0.012 | -0.175 .. 1.745 | -0.200 .. 2.008 | gripper |

Sum 0.632 kg (C). Six servos are 0.330 kg of it, which leaves 0.302 kg of print; our own estimate from the STL files is 0.277 kg, so the masses are plausible.
A shop lists the follower at 704 g (Hiwonder at RobotShop, seen in a search result). The missing 70 g would be screws, horns, cables and the board (E).
Shoulder lift to gripper frame: 0.41 m stretched (C). The inertias satisfy the triangle inequality (C).

**Known errors**

1. **Position gain.** `kp=998` N·m/rad in both files assumes 16 V per degree of error. An oscilloscope measurement (BAM, below) gives about 18 N·m/rad at P=16 and 12 V, some 55 times softer. Robonine's loaded servo agrees: 2.6 degrees at 1.47 N·m is about 32 N·m/rad, against 36 from BAM at P=32 (their P setting isn't stated; 32 is assumed). The designers' own `joints_properties.xml` still says 17.8. Use about 18. The author of 998 does report a successful transfer to a real arm (PR 141).
2. **Torque.** The original has ±3.35 N·m on every actuator, more than either servo's stall torque; its URDF says 10 N·m and 10 rad/s. Menagerie uses 2.94, right for 12 V.
3. **Elbow zero** is 5 to 7 degrees off the middle of the range, and the limit of +1.69 lets the forearm go into the upper arm (issue 199, PR 162). From the zero pose the gripper already touches the shoulder at about 1.5 rad (comment in PR 162). LeRobot's angles need that offset.
4. **Collisions.** The original collides with whole meshes, whose convex hulls fill the gripper, and the base has none. Menagerie fixes the gripper; its base has no collision shape either.
5. Backlash is defined in both files but used by no joint.
6. URDF: the gripper frame is a link of 1e-9 kg.

## 3. Parts list (one follower arm)

| Part | Number | Notes |
| --- | --- | --- |
| Feetech STS3215, 12 V, 1:345 (C018 / C047) | 6 | Same ratio in every joint of the follower. The 1:191 and 1:147 versions are only for the leader arm (LeRobot guide) |
| Waveshare Bus Servo Adapter (A) | 1 | USB-C to servo bus; power through a 5.5 x 2.1 mm jack or screw terminal |
| 12 V supply, 5 A or more | 1 | Designers: "12V 5A+". Six stalled servos would want 16.2 A. Example: MEAN WELL GST60A12-P1J |
| USB-C cable | 1 | |
| Servo cables, 3 pins (5264-3P) | 6 | 15 cm (C001) or 20 cm (C047) come with the servo (D) |
| Screws M3x6 / M2x6 | about 50 / 24 | Counted from the LeRobot assembly guide (C, its wording is ambiguous in places). The M2 ones come with the servos |
| Printed parts, PLA+, 15% infill | 11 | Table below |
| Table clamps | 2 | Hold the base; nothing else does |
| Wrist camera, 32 x 32 mm USB module | 0 or 1 | Optional but usual. Adapter: print, 2 M3x8, 2 nuts, 4 M2 |
| Computer | 1 | Anything with USB; LeRobot runs on it. A Pi 5 or the Beelink is enough to send positions; a large policy needs a GPU (E) |

Lists: https://github.com/TheRobotStudio/SO-ARM100/blob/141aea7bcac2744d92998e30268c413202a56f96/README.md and
https://github.com/huggingface/lerobot/blob/7b8becc3678ce997f3ed942d2f46db538642b266/docs/source/so101.mdx

Printed parts. Volume computed from the STL files (C); mass for 0.8 mm walls and 15% infill of PLA at 1.24 g/cm3 (E, no maker's number):

| Part | cm3 | g | Part | cm3 | g |
| --- | --- | --- | --- | --- | --- |
| Base | 122.7 | 64 | Rotation_Pitch | 68.8 | 28 |
| Base_motor_holder | 23.7 | 16 | Wrist_Roll_Pitch | 32.3 | 21 |
| Motor_holder_Base | 13.3 | 11 | WaveShare plate | 9.1 | 6 |
| Motor_holder_Wrist | 13.9 | 11 | Wrist_Roll_Follower (fixed jaw) | 56.6 | 26 |
| Under_arm | 92.9 | 36 | Moving_Jaw | 20.7 | 11 |
| Upper_arm | 117.3 | 45 | **Total** | | **277** |

**Snag:** Waveshare rates its board for 9 to 12.6 V, yet the designers' standard list runs it on 5 V. With 12 V servos this is in range: another reason for 12 V.

## 4. Values for the RON files

### feetech-sts3215-12v (new)

Datasheet of the C047, opened: https://files.seeedstudio.com/products/Feetech/108090003_FEETECH_ST-3215-C047-Datasheet.pdf
No maker's datasheet of the C018 was found; shops give it the same numbers.

| Value | | Mark |
| --- | --- | --- |
| Size, mass | 45.2 x 24.7 x 35 mm, 55 ± 1 g | D |
| Case, gears | PA + glass fibre, copper | D |
| Voltage | 12 V, works from 4 to 14 V | D |
| Stall | 30 kg·cm = 2.94 N·m, 2.7 A (±10%) | D |
| Without load | 45 rpm, 0.18 A (±10%). Measured 45.6 rpm | D, M |
| Idle | 30 mA | D |
| Rated | 10 kg·cm, 0.9 A | D |
| Gear ratio | 1:345 | D |
| Gear efficiency | not published. About 0.5 from torque per ampere over volts per rad/s | C |
| Rotor inertia at the shaft | 0.023 to 0.028 kg·m2 | M (BAM) |
| Dry friction at the shaft | 0.20 N·m (BAM, simplest model). Our formula gives 0.21 from the datasheet | M, C |
| Viscous friction | 0.039 N·m·s/rad | M (BAM) |
| Encoder | 12 bit, 4096 per turn, on the output shaft | D |
| Backlash | at most 0.5° (D); 0.87° on one servo, 0.57° on another (M) | D, M |
| Dead zone | register default 1 count (D); commands under 10 counts did nothing (M) | D, M |
| Protection | over 80% torque for 2 s: falls to 20%. Over 2 A for 2 s, or over 70 °C: off | D |

Contradiction: the datasheet gives 1.0 ohm, but 12 V / 2.7 A is 4.4 ohm and BAM fitted 4.06 ohm. Ignore the 1.0.
BAM's numbers would give 6.4 N·m stalled. A bench test got about 3.5 N·m, so don't extrapolate from BAM: keep the datasheet's stall torque.

```ron
(
    id: "feetech-sts3215-12v",
    name: "STS3215 bus servo, 12 V, 1:345",
    manufacturer: "Feetech",
    datasheet: "https://files.seeedstudio.com/products/Feetech/108090003_FEETECH_ST-3215-C047-Datasheet.pdf",
    notes: "...",
    mass_kg: 0.055,
    size_m: (0.0247, 0.0452, 0.035),
    material: "abs", // really PA with glass fibre, which the catalogue lacks
    pins: { "VIN": PowerIn, "BUS": ServoBus },
    power: [(pin: "VIN", min_v: 4.0, max_v: 14.0, current_a: 0.03)],
    model: Servo(
        supply: "VIN", bus: "BUS", rated_v: 12.0, free_speed_rpm: 45.0,
        stall_torque_nm: 2.94, stall_current_a: 2.7, free_current_a: 0.18,
        counts_per_rev: 4096.0, inertia_kg_m2: 0.028,
    ),
)
```

**7.4 V version (C001)**, if wanted. Datasheet: https://files.seeedstudio.com/products/Feetech/108090023_STS3215-C001_Datasheet.pdf
At 7.4 V: 19.5 kg·cm = 1.91 N·m, 2.5 A, 52 rpm, 0.15 A; 21 mA idle; 4 to 7.4 V, protection above 8 V; 2.5 ohm; 55 g (all D). Inertia 0.026 kg·m2, dry friction 0.05 N·m (M, BAM).

### Control loop and bus

- **Loop.** P on position sets the duty cycle; there is no inner torque loop. Duty = P x 0.166 per rad of error, at most 0.97 (M, BAM, by oscilloscope). LeRobot writes P=16, I=0, D=32. The scale of P is 1/4 and of D 1/8 in unstated units (Waveshare's register table).
- **As a spring (C).** Stiffness at P=16: 18 N·m/rad at 12 V, 9.4 at 7.4 V, 6.3 at 5 V; double at P=32. Damping by the motor's own voltage: 1.2 N·m·s/rad (12 V), 0.56 (7.4 V). D adds an unknown amount.
- **Settings for our design file:** `stiffness_nm_per_rad: 18, damping_nm_s_per_rad: 1.2, torque_limit_nm: 2.94`, and 1.47 for the gripper, which LeRobot limits to 50%.
- **Profile.** The firmware moves its own target no faster than about 3400 counts/s (4.9 rad/s fitted), with acceleration in units of 100 counts/s2 (M, BAM). Delay 4 to 6 ms (M, BAM).
- **Bus.** Half duplex serial, one wire, 8N1, 38.4 kbps to 1 Mbps, 1 Mbps from the factory, ids 0 to 253 (D). Position updates at most every 1 ms (D, the 2020 edition for 7.4 V).
- **Time on the bus (C).** Reading six positions (62 bytes) and writing six targets (26 bytes) takes 0.9 ms at 1 Mbps, plus the servos' reply delays and USB latency. Enough for 60 Hz and far more.

Sources: https://github.com/Rhoban/bam/tree/a3d02daa3d97c0af5736bc9f47b3209537db7141 (`bam/params/feetech_sts3215_12V/m1.json`, `bam/feetech/actuator.py`; Apache-2.0),
https://docs.waveshare.com/Memory_Map_Explanation/ST_Servo_Memory_Map_Explanation,
https://robonine.com/testing-of-feetech-sts3215-servomotor-backlash-repeatability-and-torque/,
https://github.com/TheRobotStudio/SO-ARM100/issues/134,
https://github.com/huggingface/lerobot/blob/7b8becc3678ce997f3ed942d2f46db538642b266/src/lerobot/robots/so_follower/config_so_follower.py

### waveshare-bus-servo-adapter-a (new)

https://www.waveshare.com/bus-servo-adapter-a.htm: 42 x 33 mm, 9 to 12.6 V, USB-C, 5.5 x 2.1 mm jack (D); 16 g, the shop's weight, which may include packing (D).
Not published: height (E 12 mm), largest current, idle current. Fits `ServoAdapter(usb, bus)` as it is.

### mean-well-gst60a12 (new)

Opened: https://www.meanwellaustralia.com.au/sites/default/files/2024-12/MEAN%20WELL%20GST60A%20DATA%20SHEET.pdf
12 V ±3%, 5 A, 60 W, 89.5% efficient, 125 x 50 x 31.5 mm, 0.305 kg, shuts down and retries at 105 to 150% load (all D).
It stands beside the arm, so its mass doesn't count. Check the plug against the board's 5.5 x 2.1 mm jack before buying.

### Wrist camera (new, optional)

The designers name an InnoMaker 32 x 32 mm USB module. Only shop texts were found: 720p with 120° diagonal and 102° horizontal, or 1080p with 130°. Their "60 g" looks like a shipping weight.
Sensor, current, noise and distortion: **not found**. Estimate 10 g; Menagerie gives its mount 12 g. Cheaper now: use the RealSense D435i or Camera Module 3 that we have; the designers have a D435 mount.

### Catalogue changes to existing parts

- `raspberry-pi-5` has no USB pins, so no servo adapter can be plugged into it. The Beelink has four.
- Materials missing: PA with glass fibre (servo case), TPU (soft fingers, optional).

## 5. What our framework can't express, largest first

Line numbers are from the checkout of 2026-12-20, under `modules/`.

1. **A robot with a body is taken for a walker (large).** `robots-gym/rust/src/episode.rs:208-212` sends every design with a `body` to `walker::load`, which needs `policy.bin` (`walker.rs:319`, `:383`). `Machine` knows only Wheels and Legs (`episode.rs:94-107`), and the episode has a floor goal and odometry (`:222-238`). An arm needs its own kind: joint angles as actions, a task such as reach or pick, and a reward.
2. **Grasping (medium, uncertain).** The gripper is an ordinary hinge and needs nothing new to move. Holding things does:
   - `Solid` has only Box and Cylinder (`framework/src/jointed.rs:188`); Menagerie's fingers also use spheres, capsules and convex meshes.
   - Contacts get sliding friction per material and fixed torsional values, and nothing sets `condim` (`engine/src/sim.rs:696`, `:725`), so MuJoCo's default of 3 leaves out torsional friction. Menagerie uses 6 for the fingers.
   - Whether a grasp holds at our 960 Hz must be tried first.
3. **Fixed base (small).** `framework/src/jointed.rs:444` always sets the root to `JointDef::Free`, and `:644` stands it on the ground. The engine already allows `Fixed` roots (`engine/src/scene.rs:127`, `sim.rs:582`, `:634`). Needs a field in the design and a pose on a table. MuJoCo doesn't filter contacts between a base welded to the world and its first link, so give the base no shape there or exclude the pair.
4. **Body converter (small).** `robots-gym/src/robots_gym/get.py` is written for one robot: the link list, the `HIPS_M` shift, the shape kinds (`shape()` raises on anything but box and cylinder), and one friction value for all joints. Set the friction to 0 there: our `Servo` model adds the motor's own.
5. **Mains power (small).** `PowerSource` is Battery or Regulated from another pin (`engine/src/catalog.rs:97-110`), so a wall supply has nothing to feed it. Works today as a trick: a `Battery` with a flat 12 V curve and a huge capacity. Better: a `Mains` source with voltage and largest current. Too much current is only a warning (`engine/src/assembly.rs:613`), and a supply doesn't sag or shut down.
6. **Servo behaviour (small, matters for transfer).** `engine/src/circuit/joints.rs:227-238` is a spring with a damper at a fixed stiffness. Missing: stiffness that follows the voltage, the speed and acceleration profile, dead zone, backlash, overload protection, I term. Backlash of 0.9° in the shoulder is 6 mm at the gripper (C).
7. **Bus timing (small).** Readings and commands take no time on the bus. At about 1 ms per cycle this hardly matters.

**Already covered:** bus servos with their own position loop (`Model::Servo`, `catalog.rs:213`), the half duplex bus as a pin (`Pin::ServoBus`, `:66`), the USB adapter (`ServoAdapter`, `:227`), unique ids (`assembly.rs:880`; the field is called `can_id`), torque limited by voltage and current, encoder steps, programs at their own rate, and 6 joints of at most 31.

A sensible first step: both new parts, gap 3, gap 4 and the battery trick. That gives an arm that moves on a table; then try a grasp before building the task.

## 6. Not found or not checked

- Datasheet of the C018; gear efficiency; units of the D gain; the Waveshare board's height and current limit; data of the wrist camera.
- Price of the 12 V servo. The $121.94 is for 7.4 V servos.
- The model was not loaded in MuJoCo or in our engine; masses, torques and reach come from a script that read the original MJCF.
- The Koch and reBot rows rest on repository data and a search, not on a full study.
