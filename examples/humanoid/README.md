# Humanoid: switch its networks while it runs

The humanoid on a ninja course, in Rust only. Number keys switch the network that moves its legs, so that you can
compare them, or try one that you just trained.

```sh
python -m robots_gym.get humanoid                       # once: its body
cargo run --release                                     # the course, with agility.bin
cargo run --release -- --level 1 --arena hurdles,gaps   # harder, and only these stations
cargo run --release -- --arena playground --course 7    # a mix of ten stations, new for each seed
cargo run --release -- --tour                           # every arena in turn, about 15 s each, with the conductor
cargo run --release -- --network path/to/policy.bin     # a network of yours
cargo run --release -- --vision path/to/yolo26n.onnx    # things beside the lane, and a detector
cargo run --release -- --headless 20 --network walk     # no window: how far it gets, each second
```

From a checkout of the whole project, `go-task room:humanoid -- ...` runs it on the modules as they are there.

| Key | |
| --- | --- |
| 1 to 9 | `own` (walks, and climbs where it sees steps), `walk`, `stairs`, `agility`, `lookout` (walks with its head up where it is flat, `agility` for the rest), `conductor` (see below), then yours |
| WASD or arrows, Q, E | Steer. Otherwise it follows the lane |
| I, J, K, L | Turn the head while it walks; `agility` and `stairs` keep it down |
| C | The view of the robot's camera: in the corner, over the whole window or away. V hides the panels |
| O | The lane from the side (as in a tour) or from behind the robot |
| R, N | This course again, the next one (in a tour: the next arena) |

## Arenas

`src/arenas/` builds a lane of stations from a seed (`--course`) and a level from 0 (easy) to 1. `--arena` takes
their names in the order that they should stand in, or `playground`.

| Stations | |
| --- | --- |
| Boxes that don't move | `sprint`, `hurdles`, `slabs`, `boxes`, `gaps`, `ramps`, `beam` (those of the ninja course), `stones`, `stairs`, `kerbs`, `rubble`, `sideslope`, `zigzag`, `bars`, `tunnel`, `leap`, `slalom`, `corridor` |
| Things that move | `seesaw`, `planks` (loose), `bags` (they swing and shove), `carpet` |
| Weather for the whole arena | `ice` (with mats that grip), `wind`, `dust` |
| A job for the hands | `warehouse`: a parcel from a low table, past mats and a pallet, onto another table |

At a `warehouse` a script does the job (`src/carry.rs`), not a network: the left forearm is held ahead, the jaw
closes on the parcel, and the walking network carries it at 0.6 m/s. The script reads the places of the parcel,
the tables and its own hand from the simulator, not from the camera. Only `walk` bears the arm: with `agility` or
`stairs` it fell in all 24 tries, about 5 s in, when the arm came up. The exam passes if the parcel ends on the
second table within 5 cm of its mark; its record has `job`, the step at the end and how far the thing is from
its place. Parcels are 5 to 6 cm wide, 7.4 to 8.8 cm tall and 100 to 200 g: flatter ones slipped out of the
jaws, taller ones tipped over when let go.

| Parcel on its mark, `walk` | Level 0 | 0.5 | 1 |
| --- | --- | --- | --- |
| 24 seeds from 2 000 000 (tuned on these) | 19 | 23 | 20 |
| 51 exam seeds from 1 100 000 (not seen before) | 47 | 45 | 47 |

One fell at each level of the 51. At 0.4 m/s it tripped on the front edge of the 2.5 cm mats of level 1 (30 of
51 passed, 13 fell); at 0.6 m/s it steps over them. Told slower than about 0.12 m/s, or only sideways, the walk
does not move: the script turns into line.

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

Each station says how long it is, where the bare floor is out of bounds (between stones, beside a beam), which path
to follow, and how to move there: walk, crouch, leap or balance (`Arena::gait_at`). Without keys the robot follows
the path.

```sh
cargo run --release -- --export layouts.json --seeds 0..1000
cargo run --release -- --exam exam.json --arena all --levels 0.5,1 --seeds 1000000..1000020 --network agility,own
```

`--export` writes the stations of the first kind for the practice on the graphics card, so that they exist once:
`practice/layouts.py` reads the file and has its format. `--exam` tries every arena alone (`a+b` is a lane of
both), at each level, for each seed and network, on `--jobs` threads (6), without a window. It writes a record for
each try (passed, fell, left the lane, time, how far, the hottest motor, broken parts) and a summary. Seeds below
1 000 000 are for practice, those from there on for exams. It stepped off if a foot is lower than 6 cm where the
floor is out of bounds, as in the practice.

`--picture FILE.png` draws the arena of `--arena`, `--course` and `--level` without a window or a graphics card:
its boxes, the path as dots, red where the floor is out of bounds, and something of the robot's size at the start.

`--replay FILE.png --arena hurdles --level 1 --seeds 1000000 --network agility` runs that one try of the exam again
and draws its last 12 moments, 0.13 s apart, with the robot as it really stands; `FILE.mp4` is the whole try as a
film (needs ffmpeg), `FILE.jsonl` what every joint does at each step: the command, angles, speeds and torques.
`python -m practice.compare EXAM.json --old agility --new NAME` (with the training module's
Python) compares two networks try by try: passed with Wilson's 95 % range, and the seeds won and lost.

## The conductor

`--network conductor` chooses the network and the speed for what lies ahead (`src/conductor.rs`). Each station asks
for a skill: walk on a flat floor, weave between walls, terrain, crouch, leap or balance. The table `WAYS` has for
each skill the files to look for in the folder of networks (`--networks FOLDER`, by default `networks/`), its share
of the speed asked for, and how early to switch, counted from the station's first edge or bar: a crouch 2 s before
the bar, a network that looks down 2 m before the first edge, a leap 1 m before its gap (terrain until then). While a file is missing, `agility` stands in at the speed at which
it does best (`without`), so that the conductor is never worse than `agility` alone. A robot that is asked to go and
doesn't get on for 2 s steps back and tries again; after two tries it stands, so that no motor burns. For the zigzag
and the ice, `PACES` has the speed at which `agility` got through most often in a sweep.

After a fall the robot's own program lies still, gets up with `getup-hands.bin` and stands; the conductor waits for
that and goes on from where the robot is, at most three times a course. In the exam a fall still isn't `passed`: a try
of the conductor also tells `got_up` (how often it stood again) and `finished` (behind the last station, fall or not).
In a tour the next arena comes once it can't get up any more. Measured on 40 courses each: it stood again in 160 of
170 tries with a fall and then finished at the hurdles in 18 of 19, kerbs 13 of 24, gaps 12 of 27, boxes 9 of 16, and
never on the stairs. Falls break parts: 199 breaks in 185 tries with a fall, 32 in 175 without.

The conductor doesn't see. It reads from the arena itself, as a map that someone gave it, and from where the robot
truly is, not from the camera or the robot's own senses:

- where the robot is along the lane and how far beside the path, and which way it faces (the follower steers by it);
- which station is ahead and how far, its kind, whether it has walls or uneven ground: that chooses the network;
- the path through the station, such as the middle of the beam or the gates of the slalom;
- where the goal is, to stop there;
- how far the robot got in the last seconds, to notice that it is stuck.

The networks themselves get only the robot's senses: joints, gyro, and for `agility` and its kind the depth
pictures. A robot outside an arena would need the same from its camera and a map of its own.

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
