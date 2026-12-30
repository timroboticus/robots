# Humanoid: arenas, skills and a conductor

A humanoid with hands in arenas of many kinds, in Rust only. A conductor chooses the network for what lies
ahead; number keys switch networks by hand, so that you can compare them or try one that you just trained.

## Run it

```sh
python -m robots_gym.get humanoid                         # once: its body
go-task networks                                          # once: the skills' networks, into networks/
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
| F5 | Read every network's file again now |
| WASD or arrows, Q, E | Steer. Otherwise it follows the lane |
| I, J, K, L | Turn the head while it walks; `agility` and `stairs` keep it down |
| C | The view of the robot's camera: in the corner, over the whole window or away. V hides the panels |
| O | The lane from the side (as in a tour) or from behind the robot |
| R, N | This course again, the next one (in a tour: the next arena) |

## Arenas, the conductor, the exam

This example is the window. The arenas, what the robot can and cannot do in them, the conductor, the network for
the whole body, the warehouse, the detector and the exam with its tools are the module
[exams](https://github.com/timroboticus/exams) and are described in its README. Everything its program `exam`
takes (`--exam`, `--export`, `--picture`, `--replay`, `--clip`, `--dump`, `--tiny`), this example passes on.

## Watching a network while it trains

Every network that the robot runs is read again by itself when its file changes: its own, the skills' in
`networks/`, `whole.bin` and any `--network FILE`. The robot, the arena and the window stay as they are; it decides
with the new network from its next decision on, and keeps what it remembers. So point a window at the file that a
training writes every few minutes, and watch it get better:

```sh
cargo run --release -- --arena warehouse --network whole:../../modules/training/runs/NAME/policy.bin --again 60
cargo run --release -- --arena hurdles --network ../../modules/training/runs/NAME/policy.bin --reload 30
```

- `--reload SECONDS` is how often it looks at the files, 1 if you don't say. A file is read once nothing has written
  to it for half a second. `F5` reads all of them at once.
- `--again SECONDS` starts the course again that often, so that a robot that fell or arrived shows what the newest
  network does from the start. `R` does it by hand.
- A file that is cut off, is for another robot or has numbers that are not finite is refused; the robot keeps the
  network it had. What was read or refused is printed, and the last of it stands in the window above the keys.
- A `.bin` file that you put into `networks/` while it runs gets the next number, and the conductor takes it if a
  skill asks for its name. Copy a file over one that is there, and it is read like any that changed.
- An exam (`--exam`, `--replay`, `--dump`) never looks: its numbers must not depend on what happens on the disk.
- Everything that needs no window (`--exam`, `--export`, `--picture`, `--replay`, `--clip`, `--dump`, `--tiny`) is
  the module `exams` and its program `exam`; this example passes those arguments on to it.

`robots_gym::Networks` does this (its README, under "The humanoid from Rust"); `Fresh` in `src/lib.rs` is all that
the example adds.

## Practice: walking as a human does

The practices for the graphics card are in the training module, `training.gpu.practice`, as classes on
`training.gpu.agility.Agility` (run from `modules/training`; a config names its class as
`task = "training.gpu.practice.human:Human"`, and the configs are `configs/humanoid-NAME.toml` there):

- `gait.py`: how a human's hip, knee and ankle bend over a stride, walking and running, typed in from published
  averages (Winter; Perry & Burnfield; Novacheck) and good to a few degrees. Speed, stride length and step rate
  are scaled to the robot's leg by the Froude number. `python -m training.gpu.practice.gait ROBOT.json` prints which way each
  joint of the robot bends, worked out from its model, and checks it by posing the leg.
- `human.py`, `configs/humanoid-human.toml`: the agility course with a clock for the stride that only the teacher knows, and
  rewards for joints near the curves, a straight knee under the trunk, heels that land first, arms that swing
  against the legs, even steps, no hops, soft landings on a nearly straight knee and ankles that rest, away
  from their stops. `fast` sets how many practise at 1.0 to 1.8 m/s.
- `terrain.py`, `configs/humanoid-terrain.toml`: the same on the stations that `--export` writes, without bars and tunnel. A foot
  that swings towards an edge has to clear it. A student that copies it learns the moments near an edge three
  times as hard (`matters`).
- `motions.py`, `mocap.py`: recorded human motion (walking, turning, standing, picking up, carrying, squatting,
  rough ground) from the CMU Graphics Lab Motion Capture Database, fitted to a robot's body for a motion prior or
  for tracking: `python -m training.gpu.practice.motions --robot ROBOT.json --out DIR` downloads the clips, solves trunk and
  joints at 50 Hz, moves the hips until the planted feet can hold the robot, drops what the motors can't do by
  inverse dynamics, and writes `NAME.npz` (25 Hz), `hz50/`, mirrored copies, `index.json`, `CREDITS.md` (the
  terms: free to use and to pass on, not to be sold as data) and a strip of pictures per clip.
- `look.py`: measures a network's walk on level ground at 0.4 to 1.6 m/s (distance to the curves,
  knee under the trunk, heel-first landings, arm against leg, left against right, step length and rate, energy,
  flight) and draws a strip of pictures from the side.

```sh
python -m training.gpu.train configs/humanoid-human.toml --robot ROBOT.json --name human-1 \
    --resume runs/agility-2/model.pt
python -m training.gpu.practice.look runs/human-1/policy.bin --robot ROBOT.json \
    --config configs/humanoid-human.toml --pictures pictures/
python -m training.gpu.copy_stairs configs/humanoid-terrain.toml --robot ROBOT.json \
    --teacher runs/terrain-1/policy.bin --name terrain-student-1 --minutes 55 --picture-hz 15 --led 0.05 \
    --epochs 4 --batches 32
```

## Your own networks

`go-task networks` gets this project's own (`human`, `terrain`, `crouch`, `jump`) from the GitHub release
`humanoid-networks-2`, and leaves files that are there alone. Without them the conductor uses `agility`.

Put yours into `networks/` as `NAME.bin`. They are the `policy.bin` of a **student** (`copy_stairs.py` in the training
module), with the same inputs as `stairs.bin` and `agility.bin`. A teacher's `policy.bin` doesn't fit, and it tells you
so. The file is read again each time you press its number, so you can overwrite it while the program runs.

`src/lib.rs` builds the world and loads the robot; `src/main.rs` is the window, the keys and the steering.
