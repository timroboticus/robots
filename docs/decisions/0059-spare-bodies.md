# 0059: Spare bodies, so a simple body joins the world without compiling it again

- Status: proposed
- Date: 2026-12-26

## Context

Every spawn or despawn of a `BodyTree` compiles the whole MuJoCo model again. MuJoCo's compile grows with the
square of the bodies: with 2000 boxes at rest, one more box costs about 680 ms, of which 530 ms are
`MjSpec::compile` itself. A world where simple things come and go all the time (packages in a warehouse, in the
game built on the engine) stutters at a few hundred bodies. A compiled `MjModel` has fixed sizes, so a body
can't be added to it.

## Decision

`SpareBodies(n)`, 0 by default. Every compiled world gets `n` spare bodies: a free body with one shape, asleep,
5 m below the middle of the world, touching nothing and skipped by rays.

A spawned tree that is one free body with one box, sphere or cylinder takes a spare. The tree is compiled alone
in a model of its own, and what MuJoCo worked out for it (mass, inertia, bounds, contact settings, the
constants of its degrees of freedom) is copied onto the spare's body, geom and joint. No formula of MuJoCo's is
repeated in the engine. Despawning such a tree gives its body back, and what rested on it is woken.

Everything else (trees with joints, several shapes, meshes, circuits; static geoms; more trees than spares)
compiles as before, with `n` new spares, and bodies in spares keep their motion.

Not chosen:

- Simple things outside MuJoCo (a second physics for packages): two sets of contacts that must agree where a
  robot's hand meets a box.
- A pool that the game manages itself with hidden bodies: needs the model's internals, which are not public.
- Changing MuJoCo's compiler.

## Consequences

- One more box among 2000 costs under 10 ms instead of 680 ms; the cost of a step at rest is unchanged.
- A body in a spare moves as a compiled one to 0.1 mm over 1.5 s of tumbling, but not to the last bit. Worlds
  with spares don't match worlds without, so `n` is part of what makes a run repeatable.
- In the model such a body has the spare's name (`spare/N`), which `overlaps` reports.
- The engine writes into a compiled model's arrays and swaps it without mujoco-rs's layout check. The list of
  copied fields must be looked over when MuJoCo is updated; `tests/spares.rs` compares a spare with a compiled
  body to catch a missed field.
- Spares must wait near the world: a kilometre away, every step took five times as long at 2000 bodies.
- Robots still compile the world. Spares for whole trees with joints would be the next step if that is needed.
