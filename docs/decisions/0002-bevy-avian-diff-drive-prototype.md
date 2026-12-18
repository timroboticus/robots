# 0002: Prototype on Bevy 0.20 + avian3d 0.8 with a differential-drive robot

- Status: accepted; physics superseded by [0004](0004-mujoco-physics-core.md)
- Date: 2026-12-18

## Context

First playable prototype: a simple generated environment and a simple robot, no learning and no
environmental physics yet. It should already respect the engine/framework split.

## Decision

- 3D with Bevy 0.20 and avian3d 0.8 (ECS-native physics, joints with motors).
- `engine`: generic physics setup, seeded arena generation, `WheelMotor`, optional visuals.
- `framework`: a differential-drive robot (box chassis, two motored wheels on revolute joints,
  caster) controlled only through `DriveCommand`.
- Wheel colliders are spheres, wheels are heavy relative to the chassis, and the solver runs 12
  substeps. With cylinder colliders, light wheels or overlapping colliders, avian's XPBD joints
  made the robot creep and spin with no command.

## Consequences

- One control interface for humans and future policies.
- Wheel collision shape is approximate (sphere); revisit if wheel/side contacts matter.
- Joint-heavy robots need care with inertia ratios and substeps; documented in engine's CLAUDE.md.
