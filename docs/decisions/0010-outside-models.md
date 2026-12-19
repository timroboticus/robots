# 0010: Other people's models are read as ONNX files

- Status: accepted
- Date: 2026-12-19

## Context

Users want to plug in models that others made, YOLO first, and see what those see. Ultralytics' code and
models are AGPL-3.0; ours is MIT or Apache-2.0.

## Decision

- A module `perception` reads ONNX files with ONNX Runtime. `perception.get` runs Ultralytics' own tool in a
  separate environment to make one. We never import, ship or upload their code or models.
- Another detector needs at most one function that turns its output into boxes.
- A model's time on the robot is a measured number (67 ms for YOLO26n on a Pi 5, from
  [Ultralytics](https://docs.ultralytics.com/guides/raspberry-pi)), not our estimate from its size.
- Any policy can show pictures with marks in the viewer through one method, `panels()`.

## Consequences

- YOLO26n finds 11 of our 36 kinds of object in at least half of the pictures within 2 m. The objects were
  chosen with those same pictures, so expect less elsewhere.
- It learned from photos taken at eye height. From 5 cm above the floor it takes the floor for a bed and
  chairs for animals, which a robot program has to cope with.
- If a user passes a model on, its licence applies to them.
