# 0018: Corrections of ours make the designers' walking faster and steadier

- Status: accepted
- Date: 2026-12-20

## Context

The designers' policy walks at up to 0.5 m/s, drifts ahead when it should turn on the spot, and often falls when it steps
to the right. Asked for 1 m/s, it falls. An agility course needs more.

## Decision

- A network (`legs.bin`) adds corrections to what the designers' policy does, as the teacher for stairs does. It walks from the
  first minute of practice, and a robot without the file walks as before.
- The designers' policy is never asked for more than the 0.5 m/s that it knows. The corrections add the rest.
- It uses only the robot's own senses, of the last 0.2 s, and the usual torques of walking: 4 and 6 N·m.
- Climbing and roaming by itself don't use it: their networks learned with the designers' policy alone.

## Consequences

Each wish given 50 times for 10 s, in our simulator:

| | Designers' policy | With corrections |
| --- | --- | --- |
| Ahead | 0.51 m/s | 0.89 m/s |
| Back | 0.22 m/s | 0.49 m/s |
| Turning on the spot, drift ahead | 0.23 to 0.25 m/s | 0.03 m/s |
| Stepping to the right | 21 falls | 0 falls |
| Stopping, turning, going again | 2 falls | 0 falls |

- Climbing and getting up are as good as before or slightly better. The roaming pilot doesn't use the corrections; its falls differ
  only by chance (144 in 100 rooms, 139 before).
- At 1 m/s the ankles are at their full torque 9 times out of 10, so walking faster needs more than practice.
- Extra speed has to be rewarded by itself. Without that, it stayed at the 0.5 m/s of the designers' policy.
- Asking for 1 now means 1 m/s instead of 0.5, for everyone who steers a robot with `legs.bin`.
