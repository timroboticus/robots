# Humanoid: switch its networks while it runs

The humanoid on a ninja course, in Rust only. Number keys switch the network that moves its legs, so that you can
compare them, or try one that you just trained.

```sh
python -m robots_gym.get humanoid                       # once: its body
cargo run --release                                     # the course, with agility.bin
cargo run --release -- --level 1 --arena hurdles,gaps   # harder, and only these stations
cargo run --release -- --arena playground --course 7    # a mix of ten stations, new for each seed
cargo run --release -- --network path/to/policy.bin     # a network of yours
cargo run --release -- --vision path/to/yolo26n.onnx    # things beside the lane, and a detector
cargo run --release -- --headless 20 --network walk     # no window: how far it gets, each second
```

From a checkout of the whole project, `go-task room:humanoid -- ...` runs it on the modules as they are there.

| Key | |
| --- | --- |
| 1 to 9 | `own` (walks, and climbs where it sees steps), `walk`, `stairs`, `agility`, `lookout` (walks with its head up where it is flat, `agility` for the rest), then yours |
| WASD or arrows, Q, E | Steer. Otherwise it follows the lane |
| I, J, K, L | Turn the head while it walks; `agility` and `stairs` keep it down |
| C | The view of the robot's camera: in the corner, over the whole window or away. V hides the panels |
| R, N | This course again, the next one |

## Arenas

`src/arenas/` builds a lane of stations from a seed (`--course`) and a level from 0 (easy) to 1. `--arena` takes
their names in the order that they should stand in, or `playground`.

| Stations | |
| --- | --- |
| Boxes that don't move | `sprint`, `hurdles`, `slabs`, `boxes`, `gaps`, `ramps`, `beam` (those of the ninja course), `stones`, `stairs`, `kerbs`, `rubble`, `sideslope`, `zigzag`, `bars`, `tunnel`, `leap`, `slalom`, `corridor` |
| Things that move | `seesaw`, `planks` (loose), `bags` (they swing and shove), `carpet` |
| Weather for the whole arena | `ice` (with mats that grip), `wind`, `dust` |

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
1 000 000 are for practice, those from there on for exams. It stepped off where the floor is out of bounds if its
body is as low as on the floor for a quarter of a second, so one foot down from a beam doesn't count.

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
