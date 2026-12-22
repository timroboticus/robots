# 0050: A trait for each kind of robot

- Status: accepted
- Date: 2026-12-22

## Context

robots-gym knew its robots as one closed enum, `Machine`, with a variant each for wheels, legs, the duck, the arm
and the kiwi. About 74 match arms in `episode.rs`, `config.rs`, `viewer.rs` and `signals.rs` chose by variant, so
every new robot meant edits in four files. Settings were refused "for the humanoid" by type, not by what a robot can
do. Many robots are to come (humanoid-is-a-vehicle).

## Decision

`Machine` is a trait (`rust/src/machine.rs`) for a kind of robot. `Robot<B, P>` holds a build and its program, and
each kind implements the trait for its own `Robot` in its own file: `wheeled.rs`, `walker.rs`, `duck.rs`, `arm.rs`,
`kiwi.rs`. An episode holds an `Arc<dyn Machine>`.

- Required: netlist, report, action size, spawning and the viewer's camera distance. Everything else has a default
  for a kind that can't do it: a command that copies the action, `macs`, `rest_action`, `wheel_base`, `reckon`
  (odometry), `arm`, `arm_base`, `at_table`, `walks`, `gets_up`, `turns_head`, `fall`, `hands`, `hand_arms`, `soles`,
  and what practice elsewhere gets (`practice_build`, `spawn_for_practice`, `describe`).
- Settings, signals and the viewer ask for these abilities, not for a kind. `course` and `fallen` need `gets_up`,
  `clean` a robot with hands, `thing` an arm; an arm that is not `at_table` is carried and drives to its thing.
- A robot's file is loaded by the first kind in `machine::JOINTED` that knows it (`omni`, `gait`, `bolted`; legs
  take the rest), or as wheels without a body.
- Adding a kind is one file with its `Robot` impl and a loader, and one entry in `JOINTED`. No other code changes.

No plugin system: kinds are compiled in.

## Consequences

- Behaviour is unchanged, bit for bit, for every robot and world, except that a rover is now refused `fallen`, which
  it never did anything with.
- A new ability is a trait method with a default, so only the kinds that have it change.
- The walker lives in `walker.rs` with its parts in `walker/` (hands, head, pilot, sight, stairs, networks, load).
  Helpers for bodies that every kind reads are in `body.rs`, trained networks in `network.rs`.
