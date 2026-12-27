# 0061: A module's Rust tests can run on macOS too

- Status: proposed
- Date: 2026-12-27

## Context

Projects on the engine are to run on macOS (Apple silicon) as well as Linux, and the engine is developed on both.
CI only runs in the Linux image (ADR 0048), so nothing notices when a change breaks the build or a test on macOS.
There is no image for macOS: a container there is Linux again.

A workflow of its own in the engine was tried first. It was a second copy of how a module is tested, with other
settings than `go-task test` (release profile, no `--locked`), no fixed Rust version, and `scripts/release.sh`
took the newest run of any workflow as the module's CI.

## Decision

- The shared workflow (`module.yml`) has an input `macos`, off by default. With it, one more job runs
  `cargo test --locked --all-features`, the command of `go-task test`, on a macOS runner.
- That job is the one place where tools are not the image's. Its Rust version is written in the workflow and has
  to follow the Dockerfile's.
- Lint, format and Python stay in the image only.
- `scripts/release.sh` asks for the run of `ci.yml` by name.

## Consequences

- A module opts in with one line, and every module gets the same job.
- The Rust version is in two places in this repository.
- A release waits for the macOS job as well, since it is part of `ci.yml`: a test that only fails there has to be
  fixed, or marked as not run on macOS with the reason, before the module can be released.
- Runners for macOS cost nothing for public repositories; a private one would pay ten times a Linux minute.
