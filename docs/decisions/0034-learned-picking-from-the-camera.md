# 0034: Learned picking, from the camera

- Status: accepted
- Date: 2026-12-21

## Context

`CleanRule` (ADR 0032) does every cleaning task by rules: it reads the room as it truly is, stands at fixed
distances (0.56 m from an edge, then a step in), works out the arms' angles and gives up after a fixed time. It was
meant to make cleaning work end to end before its skills were trained. In 20 rooms it picked up nothing: it stands
too far away and reaches into the air, the same way every time. The user wants the robot to do these things itself:
learned, from what it can see, not from fixed numbers.

## Decision

Picking a thing up from a table is the first skill to learn, as most tasks start with it. It is learned in two steps,
as robots that use their whole body to grip are usually trained:

1. **A teacher** practises on the graphics card (`training.gpu.table`, task `table`) with what the simulator knows: where the
   thing and the table are, their sizes and turns. Each of 4096 robots stands 0.25 to 2 m from a table of its own, within reach at first and further as it gets better (a
   box 0.45 to 0.85 m high) with a block on it, 5 to 25 cm from its near edge. Every decision (25 a second) it says
   what an operator of the humanoid says: how to walk (`legs.bin` does the walking, frozen), the 10 angles of the
   arms (turned there at 2 rad/s, as `walker.rs` does) and how wide each gripper is. So the result drives the robot
   in robots-gym unchanged. It is rewarded for a hand near the thing, both pads on it, and the thing lifted off the
   table and held; it pays for falling, for knocking the thing off, and for its body against the table. Where to
   stand and how to reach come out of the practice.
2. **A student** learns to do what the teacher does from the robot's own senses only: depth and colour from the head
   camera, its joints, IMU and grippers, and where the operator said the thing is, roughly. Then it runs in
   robots-gym's rooms, where it is examined, and replaces `CleanRule`'s picking.

Then putting down, doors and drawers, and wiping, the same way. The words stay as they are: they choose the task and
the thing.

## Consequences

- The GPU practice gets loose things (free bodies) and grippers that hold them, which it didn't have.
- Tables in practice are boxes: the feet can't go under them. Tables with legs, and real rooms, come with the student.
- `CleanRule` stays only as the baseline that the learned skills must beat in `clean_room.py --exam`.
