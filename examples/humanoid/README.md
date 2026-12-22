# Humanoid: switch its networks while it runs

The humanoid on a ninja course, in Rust only. Number keys switch the network that moves its legs, so that you can
compare them, or try one that you just trained.

```sh
python -m robots_gym.get humanoid                       # once: its body
cargo run --release                                     # the course, with agility.bin
cargo run --release -- --level 1 --station hurdles,gaps # harder, and only these stations
cargo run --release -- --network path/to/policy.bin     # a network of yours
cargo run --release -- --headless 20 --network walk     # no window: how far it gets, each second
```

From a checkout of the whole project, `go-task room:humanoid -- ...` runs it on the modules as they are there.

| Key | |
| --- | --- |
| 1 to 9 | `own` (walks, and climbs where it sees steps), `walk`, `stairs`, `agility`, then yours |
| WASD or arrows, Q, E | Steer. Otherwise it follows the lane |
| C | Through the robot's camera, or from outside. The corner always shows it; V hides the panels |
| R, N | This course again, the next one |

## Your own networks

Put them into `networks/` as `NAME.bin`. They are the `policy.bin` of a **student** (`copy_stairs.py` in the training
module), with the same inputs as `stairs.bin` and `agility.bin`. A teacher's `policy.bin` doesn't fit, and it tells you
so. The file is read again each time you press its number, so you can overwrite it while the program runs.

`src/lib.rs` builds the world and loads the robot; `src/main.rs` is the window, the keys and the steering.
