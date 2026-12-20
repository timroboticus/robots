# 0025: Something has to hold every joint

- Status: accepted
- Date: 2026-12-20

## Context

In a simulator, a joint is a rule between two bodies. Nothing needs to be there: a leg could turn about a hip ten meters away. The Open
Duck Mini was built like that by mistake. Its hips and half of its neck had a mass, friction and a motor, but no material, and nobody
noticed until somebody looked at it and saw that nothing held its legs. Nobody could build that robot.

## Decision

- The framework refuses a body in which nothing holds a joint. Both links need material within 60 mm of it, and the two may be at most 8 mm
  apart, where a bearing, a shaft or a servo's horn joins them. Shapes, catalog parts and looks count.
- What is inside a cover is a shape with `collides: false`, instead of being left out.
- The duck got the brackets and servos of its designers, as shapes and as looks (`python -m robots_gym.get open-duck-mini`).

## Consequences

- All our robots pass: the arm and LeKiwi did before, and the humanoid by the real parts that it looks like. Our own test robot
  didn't: its arm floated 5 cm above its foot.
- The duck walks the same as before to the last bit, because the physics already had the masses, friction and limits of these links.
- Is it the legs that move it? With rigid legs it stays where it is, and in MuJoCo alone, without our engine, it gets 1.9 m far in 10 s,
  but 8 mm on a floor without friction.
- While it walks, up to 98 N go through a joint of its legs, five times its weight, and up to 6 N·m try to bend one (MuJoCo alone,
  10 s). These are peaks at touchdown between rigid parts; real parts give and have lower ones.
- Not checked: whether the material is strong enough. Joints never break or wear, have no play, and their dry friction doesn't grow with the
  load. The check only knows that something is there.
