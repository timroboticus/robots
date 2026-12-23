# 0058: Networks are replaced while the robots run

- Status: proposed
- Date: 2026-12-23

## Context

A training writes a new `policy.bin` every few minutes. To see it, one had to close the window and start again, or
press a number key in `examples/humanoid`, which only worked for the network of the legs chosen from a file. The other
networks of a robot (walking, getting up, kneeling, the pilot, the duck's `walk.bin`) were read once when the robot was
loaded, each copied into every robot. Python had no way at all.

## Decision

- **A network of a program is a `Live`** (`rust/src/network.rs` in robots-gym): a place that all robots made from one
  loaded robot share. A decision takes the network that is in the place then and keeps it to its end, so a network is
  replaced between two decisions and never in one. That costs one lock without contention per decision.
- **`Networks` holds every such place that came from a file,** on the loaded robot: `Legged::networks()`,
  `Brain::networks()`, and for any kind of robot `Machine::networks()`, which Python reaches as
  `SimConfig.reload_networks()` and `replace_network()`. A file chosen with `Legs::File` or `Legs::Whole` gets a place
  there when it is first chosen. `reload()` reads all again, `poll()` those that changed, `replace()` takes bytes.
- **Looking is asking the file's time and length** (`poll`), on a thread if one wants (`watch(every)`). It is not on
  by itself: a run with a seed must give the same rollout whatever happens on the disk. `examples/humanoid` turns it
  on for its window and `--headless`, and its exams don't.
- **A bad file is refused and the old network stays.** A file must have the sizes of its place, nothing cut off,
  nothing left over and only finite numbers. One that changed is read once it has been quiet for half a second, and
  not taken if it changed while it was read. `save_network` in training writes beside the file and moves it over, so
  there is never half a file under the name.
- **The robot keeps what it remembers** over a replacement: its frames, its last action, where it told its joints.
  The new network has the same inputs, and is mostly the same network a little further trained. Forgetting fills the
  frames with the present one, which is a jolt in the middle of a stride. `Brain::choose` still starts afresh.

We rejected:

- **The `notify` crate.** Events of the system are immediate, but a watch on a file is lost when the file is replaced
  by a rename, which is how it should be written; one watches the folder instead and filters. It still needs the wait
  for quiet, is one more dependency with a backend per system, and tells nothing on some network disks. Ten `stat`
  calls a second cost nothing.
- **Always watching.** Cheap enough, but it makes a rollout depend on the disk and starts a thread per loaded robot
  in training.
- **Respawning the robot with a newly loaded one.** No change to the programs, but the robot loses where it is and
  what it holds, which is what one wants to keep looking at.
- **Forgetting the frames on a replacement,** see above.
- **A lock-free swap (`arc-swap`).** One decision 25 times a second doesn't need it.

## Consequences

- Any program that runs a network of ours gets this by holding a `Live` and listing it in its `Networks`: the humanoid
  and the duck do. The arm's `pick.bin` and the rovers' models run in Python, where making the policy anew is the
  swap.
- A file that wasn't there when the robot was loaded (a `kneel.bin` added later) is not found: whether it is there
  decides what the program does elsewhere. Restart for that.
- The time that the robot's computer needs is set when it is spawned. A replacement of another depth or width runs,
  but is charged as the old one.
- Robots of one loaded robot always share their networks. Two networks side by side need two loaded robots.
- A writer that stops for more than half a second in the middle of a file of unchanged length would be read half
  new. Moving the file over rules that out; the wait is for writers that don't.
