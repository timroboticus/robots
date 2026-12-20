# 0023: Fetching what is named, with its own senses

- Status: accepted
- Date: 2026-12-20

## Context

The script of [ADR 0022](0022-a-robot-that-drives-and-grabs.md) brings a block back, but it knows from the simulator where everything is.
We want LeKiwi to find a thing that a person names, grab it and bring it back with what a real one has: two cameras, the angles and
currents of its servos, and odometry from its wheels. It has no distance sensor and no IMU.

## Decision

- Nothing is trained. YOLO26n, which we already use, says what is in a picture, and geometry says where. So only things work that YOLO
  knows and that fit the gripper: of the objects that we have, a baseball (`sports ball`) and an apple.
- A thing is taken for a ball on the floor. Its middle, the edges of its box and the height of the camera give its place and size. The
  lowest 6% of a box is shadow.
- The camera near the floor sees small things farthest, in three enlarged parts of its picture. The one on the raised arm measures better,
  because it looks down from 0.3 m: an error of a pixel matters less. Each sighting says how far off it may be, and counts accordingly.
- The raised camera also sees how far the floor goes on, by its colour. From this the robot keeps a map in the frame of its odometry, drives
  only where it has seen free floor, and goes where it has not looked closely yet.
- It looks at the thing from 0.4 m before it grabs it, and drives the rest by odometry.
- It holds something if the gripper stays open and its motor pushes. If not, it backs off and looks again.
- Before it drives it pulls the thing in. With the arm stretched out and 145 g in the hand, the robot tips onto its front wheels, the back
  wheel loses the floor, and both steering and odometry fail: the heading was wrong by up to 130 degrees. It turns as little as it can, and
  its path leaves room for the hand too.
- In the end it looks whether the thing lies where it belongs, and tries again if not.
- `perception` makes places out of pictures and `robots-gym` has the rule, as neither may know the other. The example in `perception` connects
  them.
- In these rooms the thing is the only one of its class, so that its name says which one is meant.

## Consequences

Unseen rooms, 3 minutes each, chosen by the same rule for all (numbers 40000 to 40029, see the README of `perception`):

| Brought back | Own senses | Time in the middle, at most | Script that knows everything | Time in the middle, at most |
| --- | --- | --- | --- | --- |
| Ball | 19 of 30 | 61 s, 108 s | 29 of 30 | 21 s, 74 s |
| Apple | 1 of the first 9, not finished | 55 s | 29 of 30 | 52 s, 116 s |

| Where it fails with the ball | Rooms |
| --- | --- |
| Drove into something and tipped over (once while it still had to fetch a ball that it had lost) | 6 |
| Put it down, believed that it was right, but more than 10 cm off | 5 |
| Not found, not reached, not grabbed or lost until the time was up | 0 |

With the apple it tipped over in 6 of the 9 rooms, didn't get hold of it in 1 and didn't bring it back in 1. The computer had no time for the
other 21 rooms, so this is only a first impression.

In ten practice rooms, with nearly the same rule, 9 balls came back. The exam is the number to quote.

- How far it can see, in recorded pictures: a baseball, an apple or a cup is recognised up to about 1 m, rarely at 1.5 m. So it has to drive
  around to find things.
- The place of a ball 0.4 m away is right within 3 mm in the middle with the raised camera, and 19 mm off with the one near the floor before shadows
  were left out.
- About half of the grabs miss: 25 of 53 balls were held. A ball of 7.5 cm is near the largest that the hand can hold. The
  script misses too, and tries again without saying so.
- Avoiding is the weak part. The floor is told from other things by colour alone, in squares of a few centimetres; thin legs and things with
  the colour of the floor are probably what it misses (not checked). A distance sensor in front, for a few euros, would help most. The next
  step without one: notice that the robot doesn't move as its wheels say.
- Nothing corrects odometry, so an error stays in it until the end, and it can't notice this when it checks its work. That is probably why the
  5 balls lay in the wrong place. In 3 of these rooms it touched nothing, so pushes alone don't explain it.
- The base's frame is 36 mm above the floor as it stands in the simulator, and 33 mm in the CAD model. With 33 mm, everything seemed 2 cm nearer.
  A real robot has to be measured.
- `thing` of a world can now be a real object for LeKiwi too, and `picture_hz` takes fewer pictures. Rollouts of all robots and of LeKiwi's block
  are the same to the last bit as before, three seeds each, 60 steps.
- Estimated: the time of YOLO26n on the Raspberry Pi, 67 ms for each of four pictures, from Ultralytics' measurement of one. The time of the
  map and of planning isn't counted.
- Not tried: fetching several things one after another, dim light, rooms where two things have the same name, and training any of this.
