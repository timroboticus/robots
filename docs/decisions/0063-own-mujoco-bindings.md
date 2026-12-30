# 0063: Our own bindings to MuJoCo's C API

- Status: accepted
- Date: 2026-12-30
- Supersedes: the version and the linking of MuJoCo in 0004

## Context

The engine ran on MuJoCo 3.17 through the crate mujoco-rs. That held us back:

- MuJoCo 3.17 misplaces the bounding sphere of a turned body in `mj_multiRay`, so a depth camera missed things. It is fixed in
  4.0, for which mujoco-rs has no release.
- Its licence gives no permission for training or evaluating machine learning models since 7.1, though it calls use as a
  dependency unrestricted. The static library it links is its author's build of a fork.
- Training was already on MuJoCo 4.2 (`mujoco-warp`): what trained and what examined were different simulators.

## Decision

- A public module of its own, `mujoco-sys`, with two crates: `mujoco-sys`, raw bindings that `bindgen` makes from Google's headers, and
  `mujoco`, a small safe layer under the C API's names. Access to arrays and the setters of a spec are generated from the
  headers too, so a new MuJoCo needs hardly any code by hand. The generated files are committed: users need no clang.
- MuJoCo is linked statically. Google publishes shared libraries only, so a workflow builds its tagged source, unchanged but for the
  kind of library, and publishes it; the build script checks the SHA-256. On Linux it is one object with the C++ runtime hidden
  inside, so a program with another C++ runtime (robots-gym's wheel) can hold it.
- `MUJOCO_DYNAMIC_DIR` links Google's own library instead, for targets without a static one.
- The version stands in one place, `sys/Cargo.toml`. Renovate proposes a new one, and the workflow makes libraries and bindings for it.
- MuJoCo 4.2.0.

## Consequences

- The move was made in two steps: first the same 3.17 library through both bindings, which gave the same numbers to the last bit for
  rover, arm, duck and humanoid; then 4.2.
- `geom_solmix` is gone in 4.1: two surfaces always mix their stiffness evenly. The engine gave a finger with `grips` a
  weight of 1000, so that its firm values counted. Now the finger's own value is such that the average with any other surface of ours
  is the firm one (0.998): MuJoCo averages first and limits afterwards.
- What the engine copies between models (ADR 0059) is checked against MuJoCo's own list of arrays by a test, so an array that a new
  version adds can't be missed.
- What 4.2 changes for our robots is one thing: where a cylinder touches something with its edge, such as a shin on a step, 4.2 often gives
  two contact points where 3.17 gave one, a fault that MuJoCo corrected. In 800 single steps of the humanoid among steps, both versions
  agreed to 13 digits wherever the contacts were the same, and those of the feet always were.
- The released networks, which learned without that correction, do a little worse: 3121 of 4240 tries passed instead of 3165 (124
  better, 168 worse, p = 0.012). No single exam of the eight differs beyond chance.
- A step takes a fifth to a third less time, and in a pile of boxes about half. Our library is still 10 to 30 % slower than Google's,
  which is optimised at link time.
- We maintain bindings now. That is mostly generated code and one workflow.
