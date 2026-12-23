# 0057: One network may move the whole body

- Status: proposed
- Date: 2026-12-23

## Context

The humanoid carried with a script: a network for the legs, and code that moved the arms and jaws (ADR 0056). We want it
to carry as a human does, with one network that moves legs, arms, jaws and head together, and nothing scripted while it
runs. The engine side must run such a network and examine it, before one is trained.

## Decision

- **`Legs::Whole(file)` in robots-gym** gives every joint to one network. Its inputs and what its outputs mean are in
  the contract (`whole_row`, `whole_inputs`, the `whole_*` numbers), so that practice and engine build them from one
  source. It runs at 25 Hz as the other networks, with the computer's own latency.
- **An action moves what a joint is told,** by at most 0.2 rad a decision, from where the joint was when the network
  took over. With absolute targets a network that knows nothing drops what it holds at once. A jaw may be told 0.3 rad
  past its end, to press.
- **The robot is told where the thing is and where it should end,** from its trunk, and reckons both from then on with
  its legs and gyroscope. That drifted 8 to 23 cm over 4 m. So the exam can also tell it at every step, from the truth
  with an error of up to 10 cm that stays the same for a try (`--goal always`). That is more than the robot can know
  with its own senses, and the README says so.
- **It sees two depth pictures, each twice:** all of it at 32x18 and its middle at three times the detail, from the
  camera at 96x54. A camera at 32x18 can't show a thing of 5 cm at arm's length.
- **The exam tells what happened to each thing** (lifted, gripped, dropped, how far from its mark), whoever carries, and
  passes a try when every thing rests in its place, let go of, and the robot never fell. Arenas `box` and `floor` join
  the warehouse; their layouts are in `--export` for the practice.
- Parts are found by their roles (ADR 0035): the feet for the reckoning, the hands' pads for the grip.

## Consequences

- A whole-body network needs the finer camera format; `humanoid::choose` sets it. Before the first fine picture the
  network is not asked.
- The arms are soft (10 Nm/rad): a hand hangs 12 to 25 cm below where its joints are told, more with a load. A network
  must tell the joints further than it wants them, which moving targets allow.
- After a fall the reckoning is wrong until the robot is told again; the exam does that when it stands.
- The scripts stay, for the networks of the legs alone and as what to compare with.
