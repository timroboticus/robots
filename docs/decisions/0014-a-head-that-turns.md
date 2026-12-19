# 0014: The humanoid gets a head of ours, carried by bearings and guarded in a fall

- Status: accepted
- Date: 2026-12-19

## Context

The humanoid's camera sat on its trunk and only saw the floor from half a metre ahead. To climb stairs it has to
see its own feet, and to choose a way of getting up it has to look around. The head should be one that could be
built, not two motors with a camera on top.

## Decision

- The head turns 90° to both sides, and tilts from 60° down to 30° up. Two DYNAMIXEL XM430-W350 servos turn it, on
  12 V from the computer's supply and a U2D2 adapter on the USB hub.
- Servos only turn it. Two 6806 ball bearings 24 mm apart carry it, around a hollow tube for the cables, and an
  aluminium frame holds the tilting camera on both sides of its servo.
- A guard of 30 x 30 x 1.5 mm aluminium tube, bolted to the whole back of the trunk, takes the blow in a fall.
- A design can add links to a downloaded body (`additions`), made of materials and catalog parts whose mass counts.
  The designers' files stay untouched.
- The walking policy doesn't know about the head: its two joints come last and are kept apart.
- We first tried XC330 servos and a guard of 10 mm bars. Neither had twice the strength that falls ask for.

## Consequences

- In 200 tosses from 0.75 m and 200 topples, the head itself never hit anything. The worst loads:

  | What | Worst | Can take | Factor |
  | --- | --- | --- | --- |
  | Gears of the servos | 1.14 N·m | 4.1 N·m (stall) | 3.6 |
  | Guard, bending at the trunk | 412 N·m | 854 N·m (yield) | 2.1 |
  | Bearings | about 400 N | 3650 N | 9 |

- The inertia of the servos' rotors, and the size and mass of the FR12 frame, are estimates. The side rails of the
  guard, its bolts, the trunk that they hold on to and the printed housing were not calculated. There are no CAD files.
- The robot weighs 17.5 kg, 1.1 kg more. It gets up from an open floor as before (197 of 200) and walks ahead, turns
  and steps to the left without falling. Stepping to the right fails in 7 of 40 tries of 10 s; it was a weak spot before.
- The pilot of ADR 0013 doesn't know the view from the head: it visits 69% of the floor instead of 82%, and
  falls 45 times instead of 29. With the camera at its old height on the same robot it was 82% and 26 falls, so
  the pilot has to practise again.
- After that practice, with the head and stairs, it visits 72% of the floor in 50 other flat rooms and falls 57 times. That is
  still worse than the pilot with the fixed camera.
- Depth pictures are now 32 x 18, and actions 6 wide. Programs that use either have to change.
