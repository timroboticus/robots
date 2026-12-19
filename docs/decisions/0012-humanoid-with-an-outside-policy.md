# 0012: A humanoid that walks with its designers' policy

- Status: accepted
- Date: 2026-12-19

## Context

We want a humanoid that walks without training it ourselves. We found no downloadable policy that moves any
body: research on it (URMA, H-Zero) came without weights we could find. Published walking policies fit the
one robot they were trained on.

## Decision

- Berkeley Humanoid Lite: open design, buyable parts, and a policy for the whole body under MIT.
- Its body (CC-BY-SA-4.0) and policy are downloaded and converted on the user's computer, pinned by commit
  and SHA-256, as in [ADR 0009](0009-real-objects.md). Only our wiring of its parts is in a repository.
- Links use the designers' masses and inertias, which include the parts inside.
- The policy is a `Program` on the simulated computer. It sees only the IMU and the joint drives.
- Motors follow their makers' values. Torque per ampere comes from the KV rating, so that electrical and
  mechanical power agree; the designers' own configuration has about 1.6 times as much.
- The network is four plain layers, so we run it ourselves instead of adding an ONNX runtime to the simulator.

## Consequences

- In plain MuJoCo with the designers' model and in our engine it walks alike: 4.3 and 4.0 m in 10 s at 0.4 m/s,
  3.1 steps per second in both.
- It only knows flat floors, can't get up, and hardly turns on the spot, so we let it step ahead while it turns.
- Stepping to the right at 0.5 m/s is its weak spot: it falls in 2 or 3 of 10 tries, also in plain MuJoCo.
- Changing the body means training a new policy.
- Estimated: values of the 5010 motor, rotor inertias (doubling them made no difference in walking), battery
  resistance, heat of the computer. Which joint has which motor is inferred from the designers' configuration.
- Not modelled: backlash, time on the CAN bus, motor heat.
