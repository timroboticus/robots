# 0011: Resting things sleep, and dry friction holds

- Status: accepted
- Date: 2026-12-19

## Context

In a furnished room about 70% of the physics time went to contacts of things that lay still. And a
joint loaded to half of its dry friction sank by tens of degrees in ten seconds, because MuJoCo's
friction is a soft constraint by default. A limb could not have held a pose.

## Decision

- MuJoCo's sleeping is on in worlds that have things without a `Circuit`. Robots never sleep: the policy
  is set on every tree with a circuit, because MuJoCo only does so by itself for those with motors.
- Contacts of sleeping things are remembered, since MuJoCo leaves them out.
- Joint friction is as stiff as MuJoCo allows at `PHYSICS_HZ`.
- `physics_hz` must be a multiple of the 60 Hz update. Other rates ran time slow.

## Consequences

- Physics in a furnished room takes about a quarter of the time. Arenas without loose things are unchanged.
- Resting things no longer tremble, so a few pixels differ from earlier pictures.
- A joint at half of its friction creeps by about 0.006° in ten seconds.
- Rollouts differ from earlier releases, so trained policies need to be evaluated again.
