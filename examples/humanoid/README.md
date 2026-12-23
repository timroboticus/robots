# Humanoid: switch its networks while it runs

The humanoid on a ninja course, in Rust only. Number keys switch the network that moves its legs, so that you can
compare them, or try one that you just trained.

```sh
python -m robots_gym.get humanoid                       # once: its body
cargo run --release                                     # the course, with agility.bin
cargo run --release -- --level 1 --station hurdles,gaps # harder, and only these stations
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
