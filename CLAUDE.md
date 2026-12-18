# robots — root

A platform for training simulated robots in generated environments. A Rust + Bevy simulation engine
models many interacting entities (temperature, dust, wind, materials, robots with moving parts and
electrical components). A framework lets people bring their own robots. Python exposes
Gymnasium-style environments and trains policies with PyTorch (CUDA).

Read `docs/vision.md` and `docs/architecture.md` before designing anything new.

## Repo map

- This root holds only shared rules, docs, templates, examples and tooling. No product code lives here.
- `examples/` are projects as an outside user would write them (git-tag dependencies only); copy
  one to start your own. When a module's API changes, update them with the tag bump.
- Each part is its own git repo, mounted as a submodule under `modules/<name>`.
- Every module has its own `CLAUDE.md`. Inside a module, its rules add to and override these.
- `templates/rust` and `templates/python` are the starting point for new modules.
- `.devcontainer/` is the one container definition (cpu and gpu variants). Modules get a copy;
  change it here, then `task dev:sync NAME=x`. See `.devcontainer/README.md`.

## Outside-in rule

Develop each module as if you were an outside user of the others.

- A module uses another only through its public API, pinned by version or git tag. Never import
  internals, never use path dependencies into a sibling submodule, never edit a sibling to make your
  change compile.
- If a module's API is missing something: change the owning module first (with its own tests and
  docs), tag a release, then bump the dependency in the consumer.
- Public APIs are documented in the module's README. If it isn't documented, it isn't public.

## Workflow

1. `cd modules/<name>` and read its `CLAUDE.md`.
2. Make the change, run `task check` in the module until it passes.
3. Commit inside the submodule, then commit the updated submodule pointer in the root.
4. Significant design choices get an ADR in `docs/decisions/` (copy `0000-template.md`).

## Commands (root)

`task` means go-task. Inside the devcontainer it is `task`. On the host, `/usr/bin/task` may be Taskwarrior: use `go-task` there.

| Command | What it does |
| --- | --- |
| `task setup` | Install pre-commit and hooks, Rust components; init submodules (needs uv) |
| `task check` | Root pre-commit, then `task check` in every module |
| `task module:new NAME=x LANG=rust\|python` | Scaffold `modules/x` from a template as a new git repo |
| `task module:add NAME=x URL=...` | Register `modules/x` as a submodule |
| `task sync` | Update all submodules to their remote branch |
| `task status` | Submodule pointers and dirty state |
| `task dev:up` / `task dev:shell` (`VARIANT=cpu\|gpu`) | Start / enter the devcontainer |
| `task dev:sync NAME=x` | Copy the root devcontainer definition into a module |

## Conventions

- Only comment code that is genuinely complicated. Don't narrate obvious code.
- Keep tests simple. No extra test jobs unless asked.
- Rust: edition 2024, `cargo fmt`, `cargo clippy -- -D warnings`. Hot simulation paths live in Bevy ECS.
- Python: 3.12 via uv, `ruff` (lint + format), `pyright`, `pytest`. Python wraps the engine and trains;
  it does not run per-entity simulation logic.
- Every module exposes `task check` (format, lint, types, tests) and CI runs the same.
