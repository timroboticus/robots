# 0001: Separate repos as submodules, developed outside-in

- Status: accepted
- Date: 2026-12-18

## Context

The platform has a performance-critical engine (Rust + Bevy), a framework that outside users build
robots with, and Python environments and training. Users must be able to use the framework without
knowing engine internals, and an LLM working in one part should not quietly couple it to another.

## Decision

Each part is its own git repo, mounted in this root under `modules/` as a git submodule. Modules
depend on each other only through published, versioned APIs. The root holds shared rules, docs,
templates and tooling.

## Consequences

- Our own modules are consumers of each other's public API, so gaps in the API surface show up early.
- Cross-module changes take two steps: release the provider, then bump the consumer.
- Each module has its own CI, `CLAUDE.md` and `task check`.
