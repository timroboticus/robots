# 0055: The humanoid without Python

- Status: accepted
- Date: 2026-12-23

## Context

The humanoid's program, its networks and the ninja course are Rust, but only Python could start them: `robots-gym` was
an extension and nothing else.

## Decision

- Python is a default feature of the `robots-gym` crate. Without it the crate is a Rust library with a small public
  API: `Legged`, `Brain`, `Legs`, `Ninja`.
- The network that moves the legs can be chosen while the robot runs, also from a file.
- `examples/humanoid` uses only that API.

We didn't make a new module for the robots' programs: it would be a cleaner split, but moves far more code.

## Consequences

- A Rust user compiles all of `robots-gym`, also what the humanoid doesn't need.
- Only robots on two legs have this API so far. The duck, the arms and LeKiwi still need Python.
- Code used without Python must not be behind the feature; the example's check at a release finds that.
