# 0021: The humanoid goes to what a detector sees, with the pilot for courses

- Status: accepted
- Date: 2026-12-20

## Context

The pilot of the agility course (ADR 0017) goes to a point that the robot believes in, and avoids what is in the way. On a course
that point comes from printed tags. "Go to the chair" needs the same, with another way to find the point.

## Decision

- Anybody can tell the walker a place: when the fourth action asks it to go to a place, the first three say in which
  direction, how far and how long ago that was seen. It keeps count of where the place is from then on, as it does for a post.
  No new network and no new practice.
- `perception.GoTo` finds the object with YOLO in the colour picture, and takes the distance from the depth picture inside the
  box. What is farther than the depth camera reaches counts as 3 m away, and it looks again on the way.
- It believes what it recognises twice in a row.
- Until then the pilot looks around by itself, as it does for a post.

## Consequences

20 unseen rooms each, with the nearest such object at least 2 m away, at most 40 s:

| To a | Got there | Without a fall or touch | Falls |
| --- | --- | --- | --- |
| chair | 19 | 15 | 0 |
| potted plant | 19 | 14 | 0 |
| couch | 14 | 11 | 2 |

Got there means within 0.7 m of the nearest one. Where a room has only one, what it tells the robot is typically 4° and 8 cm off.

- YOLO confuses things: it calls our bench a chair. The robot then goes to the wrong thing and stays there.
- The pilot learned with a post of 20 cm. It stops half a metre before the surface that it saw, whatever the thing's size.
- Where it goes doesn't have to be an object: a person's finger, a place on a map or another robot can use the same three numbers.
