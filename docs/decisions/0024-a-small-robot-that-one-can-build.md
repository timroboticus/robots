# 0024: A small robot that one can build

- Status: accepted
- Date: 2026-12-20

## Context

The humanoid is large, with 22 printed gearboxes, and walks with its designers' policy. We want a robot with legs that people can print
and build at a table, and that walks with a network of ours from the first step.

## Decision

- Open Duck Mini v2 by Antoine Pirrone: Apache-2.0, about 400 EUR of parts by its designers' list, and its README shows ducks that others built. Its
  servos are nearly those of our arm, which others have measured.
- Its `body.ron` is in `robots-gym`, with credit, like the arm's ([0019](0019-a-robot-arm.md)): axes, limits and masses from the model in the licensed
  repository. The shapes are boxes of ours, its meshes stay out. The repository in which its designers train has no licence, so nothing is from there.
- It is a kind of its own, `duck.rs`, marked by `gait` in the robot's file. The humanoid's program has five networks, a camera and its
  designers' policy, and none of that is needed here. They share the code that runs a network.
- One network, 50 times per second, for the ten joints of the legs. Neck and head stay still. Without its file the robot stands.
- It learns from nothing. A rhythm of 1.8 steps of both feet per second, which it also gets as an input, says which foot should be in the
  air, so it needs no recorded movements. The designers let theirs imitate computed ones.
- Two additions to the engine: a `Switch` that feels how hard something presses, and sensors on a computer's own pins, since this robot has no microcontroller.
- Practice knows that a servo pulls less the faster it turns and the emptier the battery is. Our humanoid's practice has fixed limits, but here the
  servos are near theirs.
- Its neighbours in the parts list stand in where no data was found: a Pololu converter for the one for model planes.

## Consequences

- Robots that existed before are the same to the last bit: rover (arena and room), humanoid (walking, fallen, on a course), arm and LeKiwi, two seeds each for 5 s.
- It stands in our simulator and in MuJoCo, with 0.6 A in each knee. Networks that react to one kind of input each move it alike
  in both, within 0.04 rad over the first 0.4 s as long as it doesn't fall.
- After an hour of practice on the graphics card, from nothing, it walks. Each wish 50 times for 10 s in our simulator:

  | Wish | Does | Falls |
  | --- | --- | --- |
  | ahead, 0.25 m/s | 0.26 m/s | 1 |
  | back, 0.125 m/s | 0.13 m/s | 0 |
  | turning on the spot, 1 rad/s | 0.98 rad/s, without drifting | 0 |
  | to the side, 0.15 m/s | 0.15 m/s | 0 |
  | ahead in a curve | 0.26 m/s, 0.52 rad/s | 1 |
  | ahead, stop, turn, again | | 1 |

  That is 3 falls in 450 runs, but these runs were lucky. In 300 others at full speed it fell 26 times, each time with the battery
  below 56%, when the servos have less strength. Nothing shoved it.
- At first its hips and half of its neck were only masses without any material: the joints hung in the air (ADR 0025). They have
  their brackets and servos now, and it walks the same to the last bit.
- Two full cells give its servos 8.4 V, and their datasheet ends at 7.4 V. Its designers build it so; the catalogue notes it.
- Estimated: holder and protection board of the battery, error of the IMU's tilt, mass and thermal values of the Pi Zero 2 W, friction of the soles (0.6, from
  its designers' model). Its mass is that of the CAD model; we found no weighed robot.
- Not modelled: 0.5° of play in the gears, the servos' protection against overload, and time on their bus.
