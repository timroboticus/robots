# Humanoid: arenas, skills and a conductor

A humanoid with hands in arenas of many kinds, in Rust only. A conductor chooses the network for what lies
ahead; number keys switch networks by hand, so that you can compare them or try one that you just trained.

## Run it

```sh
python -m robots_gym.get humanoid                         # once: its body
cargo run --release -- --tour                                               # every arena in turn, by itself
cargo run --release -- --network conductor --arena playground --course 7    # ten stations in a row
cargo run --release -- --network walk --arena warehouse                     # it carries a parcel to another table
cargo run --release -- --network conductor --arena bars,tunnel              # crouch
cargo run --release -- --network conductor --arena hurdles,gaps --level 1   # hard hurdles and gaps
cargo run --release -- --network conductor --arena beam,zigzag              # narrow beams
cargo run --release -- --network conductor --arena leap                     # one gap with a run-up
cargo run --release -- --network agility --arena ice                        # one network alone, to compare
```

A tour runs with the conductor; elsewhere `--network` chooses, `agility` if you don't. The conductor takes the
skills' networks from `networks/` (`--networks FOLDER` for another). `--level` goes from 0 (easy) to 1,
`--course` is the seed, `--speed` the speed asked for (0.8 m/s).
From a checkout of the whole project, `go-task room:humanoid -- ...` runs it on the modules as they are there.

| Key | |
| --- | --- |
| 1 to 9 | `own` (walks, and climbs where it sees steps), `walk`, `stairs`, `agility`, `lookout` (walks with its head up where it is flat, `agility` for the rest), `conductor`, then yours |
| WASD or arrows, Q, E | Steer. Otherwise it follows the lane |
| I, J, K, L | Turn the head while it walks; `agility` and `stairs` keep it down |
| C | The view of the robot's camera: in the corner, over the whole window or away. V hides the panels |
| O | The lane from the side (as in a tour) or from behind the robot |
| R, N | This course again, the next one (in a tour: the next arena) |

## The arenas

`src/arenas/` builds a lane of stations from a seed and a level. `--arena` takes names in the order that they
should stand in; `a+b` in an exam is a lane of both. From easy to hard:

| Arena | What it is | Conductor, level 0.5 / 0.75 / 1 | `agility` |
| --- | --- | --- | --- |
| `sprint` | 5 m of flat floor |  |  |
| `hurdles` | bars to step over, 7 to 12 cm |  |  |
| `slabs` | tilted slabs, up to 6 cm and 8° |  |  |
| `boxes` | platforms to step onto and off, 10 to 16 cm |  |  |
| `gaps` | gaps between platforms, 17 to 30 cm |  |  |
| `ramps` | up and down, 9 to 15° |  |  |
| `beam` | a beam, 36 to 22 cm wide |  |  |
| `stones` | stepping stones left and right in turn, the floor between is out of bounds |  |  |
| `stairs` | three treads up, a landing, and down; rise 4 to 15 cm |  |  |
| `kerbs` | long steps up and down, then one alone, 3 to 14 cm |  |  |
| `rubble` | low blocks, each at its own height, up to 8 cm |  |  |
| `sideslope` | a bank to walk along, 3 to 14° |  |  |
| `zigzag` | a beam that turns, 50 to 24 cm wide |  |  |
| `bars` | bars to crouch under, clear 1.05 to 0.94 m (the robot is 1.00 m) |  |  |
| `tunnel` | a low and narrow roof, 1 to 2.2 m long |  |  |
| `leap` | one gap of 15 to 45 cm, with a run-up |  |  |
| `slalom` | walls from the left and the right in turn |  |  |
| `corridor` | between two walls, 1.0 to 0.6 m apart, not in the middle |  |  |
| `seesaw` | a plank on a pivot |  |  |
| `planks` | loose planks across two sleepers |  |  |
| `bags` | bags of 3 to 9 kg that swing across the lane |  |  |
| `carpet` | thick mats that the feet sink into |  |  |
| `ice` | the whole floor is ice, with mats that grip |  |  |
| `wind` | wind from the side with gusts, 3 to 14 m/s |  |  |
| `dust` | dust in the air and on the floor: the depth camera sees 25 to 5 m |  |  |
| `playground` | ten of these in a row, drawn anew for each course |  |  |
| `warehouse` | a parcel from a low table, past mats and a pallet, onto another table | see below | see below |
| `pickup`, `dropoff` | the two tables on their own, with any stations between: `pickup+carpet+dropoff` | see below | see below |

Passed of 50 tries each, at 0.8 m/s, without a fall, on seeds that nothing was tuned on. TODO: the numbers of
the final exam (`artifacts/night/table.py` prints this table from its file).

Which network does what, with the conductor:

| Where | Network | Speed, of the one asked for |
| --- | --- | --- |
| even floor, and between walls (slalom) | `human.bin` | all; 0.6 between walls |
| steps, edges, slopes, stones, the corridor | `terrain.bin` | all |
| beam and zigzag | `terrain.bin` | 0.625 |
| bars and tunnel | `crouch.bin` | 0.5 |
| leap | `jump.bin`, the whole station | 1.25 |
| ice | `agility` | 0.5 |
| bags | `terrain.bin` | 1.75 |
| at the tables | `walk`, the whole station | all |

Two things about these numbers:

- Bags pass when they are the first station: at 1.4 m/s the robot is through before they swing far (40 of 40
  alone). Behind another station they are in full swing and it passes 6 to 11 of 20, with any network at any
  speed.
- The wall around the floor stood 0.5 m behind the goal until the last morning. A network that looks saw it:
  `terrain.bin` fell at the hurdles' last bar, which is 2 cm before the station's end (11 of 20 passed, 20
  with the wall 2 m off). Numbers from before are with the near wall.

## What it can't do

- Stairs at level 1 (15 cm a tread): none of 20. At level 0.5 `terrain.bin` passes 20 of 20.
- Hurdles, boxes, stones, zigzag at level 1: half or fewer.
- A side wind of 14 m/s blows it off the lane; 8 m/s is fine.
- Swinging bags knock it over unless it is through before they swing.
- It doesn't see where to go. The conductor and the follower read the arena as a map (see below).
- The ankle pitch motors are the weak part: 1.6 breaks per 100 m of going, and about one break in two falls.
  Damage has no effect on the robot here; a real one would stop at the first.
- At the warehouse only `walk` can carry, and a script moves the arm, not a network.

## The conductor

`--network conductor` chooses the network and the speed for what lies ahead (`src/conductor.rs`). Each station
asks for a skill: walk, weave between walls, terrain, crouch, leap or balance. To add a skill or a network,
change a line of the table `WAYS`. It has for each skill:

- the files to look for in the folder of networks (`--networks FOLDER`, by default `networks/`);
- its share of the speed asked for;
- how early to switch, counted from the station's first edge or bar: a crouch 2 s before the bar, a network that
  looks down 2 m before the first edge. A network keeps its whole station: switching inside one went worse.

While a file is missing, `agility` stands in at the speed at which it does best, so that the conductor is never
worse than `agility` alone. `PACES` has that speed for the zigzag, from a sweep. `BETTER` names the stations
that go better with another network than their skill's: the ice with `agility` at half speed, the corridor with
`terrain`, and the bags with `terrain` at 1.4 m/s, which is through before they swing far.

`walk` gives the legs to another network at a stand of 0.8 s, and takes them at one (`Handover`): taking over
in its stride, either fell soon after. `human.bin` and `terrain.bin` change in their stride. A station keeps its network until 0.4 m behind its end, but walls end with their station. On
lanes of a corridor or a slalom and then hurdles, boxes or kerbs, 15 of 64 tries passed before these two rules
and 52 with them (level 0.5, seeds from 2 000 000); the arenas alone went as before.

Stuck: a robot that is asked to go and doesn't get on for 2 s steps back and tries again. After two tries it
stands, so that no motor burns.

Fallen: the robot's own program lies still, gets up with `getup-hands.bin` and stands. The conductor waits and
goes on from where the robot is, at most three times a course; in a tour the next arena comes after that. It
stood again in 160 of 170 tries with a fall, and then finished at the hurdles in 18 of 19, kerbs 13 of 24, gaps 12
of 27, boxes 9 of 16.

The conductor doesn't see. It reads from the arena, as a map that someone gave it, and from where the robot
truly is:

- where the robot is along the lane, how far beside the path, and which way it faces;
- which station is ahead and how far, its kind, whether it has walls or uneven ground;
- the path through the station, such as the middle of the beam or the gates of the slalom;
- where the goal is, to stop there;
- how far the robot got in the last seconds, to notice that it is stuck.

The networks get only the robot's senses: joints, gyro, and for `agility` and its kind the depth pictures. A
robot outside an arena would need the rest from its camera and a map of its own.

## The exam and its tools

```sh
cargo run --release -- --exam exam.json --arena all --levels 0.5,1 --seeds 1000000..1000020 --network agility,conductor
cargo run --release -- --replay fall.png --arena hurdles --level 1 --seeds 1000000 --network agility
cargo run --release -- --picture arena.png --arena stairs --level 1
cargo run --release -- --export layouts.json --seeds 0..1000
python -m practice.compare exam.json --old agility --new conductor
```

- `--exam` tries every arena alone, at each level, for each seed and network, on `--jobs` threads (6), without a
  window. Each try has a record: `passed` (behind the last station without a fall, on the lane), `fell`, `fell_m`, `fell_at` and `fell_in_m` (where), `off`,
  `stuck`, time, how far, the hottest motor, each broken part with its cause and station. For the conductor also
  `got_up` and `finished` (behind the last station, fall or not).
- Off the lane is a foot lower than 6 cm where the floor is out of bounds, or 1.1 m from the path.
- Seeds below 1 000 000 are for practice, from 1 000 000 for exams, from 2 000 000 for tuning the example.
- `--replay` runs one try again and draws its last 12 moments, 0.13 s apart, with the robot as it stands.
  `FILE.mp4` is the whole try as a film (needs ffmpeg); `FILE.jsonl` has the command and every joint's angle,
  speed and torque at each step.
- `--picture` draws an arena without a window or a graphics card: boxes, the path as dots, red where the floor is
  out of bounds.
- `--export` writes the stations of boxes that don't move for the practice on the graphics card, so that they
  exist once. `practice/layouts.py` reads the file and has its format.
- `practice.compare` (with the training module's Python) compares two networks try by try: passed with Wilson's
  95 % range, and the seeds won and lost.

## The warehouse

At a `warehouse` a script does the job (`src/carry.rs`), not a network: the left forearm is held ahead, the jaw
closes on the parcel, and the walking network carries it at 0.6 m/s. The script reads the places of the parcel,
the tables and its own hand from the simulator, not from the camera. Only `walk` bears the arm: with `agility` or
`stairs` it fell in all 24 tries, about 5 s in, when the arm came up; with `terrain` none of 24 reached the
parcel (16 fell, 8 left the lane) and with `human` 22 of 24 fell. So `walk` has the legs from the step to
the first table until the arm is back at its side, for which the robot stands 1 s; before and after, the network
is the one chosen, or the conductor's. With the conductor and hurdles behind the tables, `warehouse+hurdles`
passed 13 of 16 and `pickup+dropoff+hurdles` 12 (level 0.5, seeds from 2 000 000; hurdles alone 14). The exam passes if the parcel ends on the
second table within 5 cm of its mark; its record has `job`, the step at the end and how far the thing is from
its place. Parcels are 5 to 6 cm wide, 7.4 to 8.8 cm tall and 100 to 200 g: flatter ones slipped out of the
jaws, taller ones tipped over when let go.

| On their marks, `walk`, 51 exam seeds not seen before | Level 0 | 0.5 | 1 |
| --- | --- | --- | --- |
| One parcel (seeds from 1 100 100) | 50 | 48 | 47 |
| Two parcels, `warehouse+warehouse` (the same seeds) | 46 | 47 | 41 |

None fell with one parcel; with two, 2, 0 and 6 fell. At 0.4 m/s it tripped on the front edge of the 2.5 cm
mats of level 1 (30 of 51 passed, 13 fell, seeds from 1 100 000); at 0.6 m/s it steps over them. Told slower
than about 0.12 m/s, or only sideways, the walk does not move: the script turns into line.

`--arena warehouse+warehouse` is two parcels, one after the other: both on their marks in 22 of 24 tries (level
0.5, seeds from 2 000 000). It was 15 while the jaw was shut at full speed and pressed with all it has: the hand
has a slip clutch between the servo's horn and the jaw (1.8 N·m), and it slipped. When the jaw stops on the
parcel the horn runs on (0.14 rad at once), and under the full press it creeps on with every step of the walk
(0.22 rad in 3 s, about 15 mm at the pads). It does not come back, so the second parcel was held by a jaw that
closes 0.22 rad less far. Now the jaw closes at 0.05 m/s until its servo's reading stops, and is then told 1 cm
narrower than it reads (`carry::Grip`): 0.04 rad of slip in 4 s. `tests/jaw.rs` measures it. A press of 6 mm
slipped less but dropped half the parcels at a walk. Known limits: the clutch still creeps while it carries;
and after a hard press the open jaw stood at 0.40 rad, past its end of 0.3 rad (the servo pulls it there through
the clutch: measured, not looked into).

`--arena pickup+carpet+dropoff` carries the parcel through the stations between the two: a `pickup` goes with
the next `dropoff`. While a thing is in the hand the walking network has the legs, whatever the conductor would
take for the station. On their marks of 24 tries (level 0.5, seeds from 2 000 000):

| Between the tables | On its mark | Fell | |
| --- | --- | --- | --- |
| nothing | 23 | 0 | |
| `corridor` | 22 | 0 | |
| `slalom` | 20 | 0 | |
| `sideslope` | 20 | 0 | |
| `carpet` | 19 | 0 | |
| `ramps` | 19 | 1 | |
| `slabs` | 13 | 10 | the walk alone passes 11 of 24 |
| `zigzag`, `kerbs`, `planks` | 0 | 24 | the walk alone falls in all 24 too |

Known limit: what is lost on the longer ways is mostly the parcel, not the balance. In every try that was
looked at, the parcel slides down between the pads while the robot walks, 0.6 to 1.5 mm/s, and the jaw's servo
creeps shut 0.003 rad/s; after 12 to 15 s the fastest ones are out (3 or 4 of 24). A harder press (1.6, 2.2 and
3 cm) changes it by two tries at most. Why a 100 to 200 g parcel slides in a jaw that presses this hard is not
found. Two or three more are put down 6 cm from the mark, or so near the table's edge that they fall off.

`--arena warehouse:tumbler` puts an object of the objects module in place of the parcel. Of those tried only
the `tumbler` (7.4 cm, 120 g) works: on its mark in 19 of 24 tries, standing in 18 (level 0.5, seeds from
2 000 000). These fail:

| Thing | On its mark | Of those standing | Why |
| --- | --- | --- | --- |
| `mario` (toy figure, 50 g) | 21 | 1 | lies down when let go |
| `crayons` (box, 3 cm thick) | 12 | 6 | falls over and off its mark |
| `triceratops` (toy, 50 g) | 12 | 2 | falls over |
| `baseball` | 7 | 7 | rolls away from the open jaw |
| `block_red` (4 cm) | 7 | 7 | too low: the fingers meet the table |

The mugs weigh 350 g and are wider than the jaw with their handles: not tried.

## Practice: walking as a human does

`practice/` has the practices for the graphics card, as classes on `training.gpu.agility.Agility` (run from
`modules/training`, with this folder on `PYTHONPATH`; a config names its class as `task = "practice.human:Human"`):

- `gait.py`: how a human's hip, knee and ankle bend over a stride, walking and running, typed in from published
  averages (Winter; Perry & Burnfield; Novacheck) and good to a few degrees. Speed, stride length and step rate
  are scaled to the robot's leg by the Froude number. `python -m practice.gait ROBOT.json` prints which way each
  joint of the robot bends, worked out from its model, and checks it by posing the leg.
- `human.py`, `human.toml`: the agility course with a clock for the stride that only the teacher knows, and
  rewards for joints near the curves, a straight knee under the trunk, heels that land first, arms that swing
  against the legs, even steps, no hops, soft landings on a nearly straight knee and ankles that rest, away
  from their stops. `fast` sets how many practise at 1.0 to 1.8 m/s.
- `terrain.py`, `terrain.toml`: the same on the stations that `--export` writes, without bars and tunnel. A foot
  that swings towards an edge has to clear it. A student that copies it learns the moments near an edge three
  times as hard (`matters`).
- `look.py`: measures a network's walk on level ground at 0.4 to 1.6 m/s (distance to the curves,
  knee under the trunk, heel-first landings, arm against leg, left against right, step length and rate, energy,
  flight) and draws a strip of pictures from the side.

```sh
python -m training.gpu.train ../../examples/humanoid/practice/human.toml --robot ROBOT.json --name human-1 \
    --resume runs/agility-2/model.pt
python -m practice.look runs/human-1/policy.bin --robot ROBOT.json \
    --config ../../examples/humanoid/practice/human.toml --pictures pictures/
python -m training.gpu.copy_stairs ../../examples/humanoid/practice/terrain.toml --robot ROBOT.json \
    --teacher runs/terrain-1/policy.bin --name terrain-student-1 --minutes 55 --picture-hz 15 --led 0.05 \
    --epochs 4 --batches 32
```

## What a detector sees

`--vision` puts real things beside the lane and runs a YOLO model (an ONNX file from Ultralytics, by default
`artifacts/models/yolo26n.onnx`) on the pictures of the robot's own camera. The view shows exactly the picture that the
model got last, with its boxes. `src/vision.rs` runs it with ONNX Runtime, which the build downloads. The things come
from `$ROBOTS_OBJECTS`; `go-task room:setup` in the project gets them and the model. The robot doesn't act on what the
model finds, and its simulated computer isn't charged for it.

## Your own networks

Put them into `networks/` as `NAME.bin`. They are the `policy.bin` of a **student** (`copy_stairs.py` in the training
module), with the same inputs as `stairs.bin` and `agility.bin`. A teacher's `policy.bin` doesn't fit, and it tells you
so. The file is read again each time you press its number, so you can overwrite it while the program runs.

`src/lib.rs` builds the world and loads the robot; `src/main.rs` is the window, the keys and the steering.
