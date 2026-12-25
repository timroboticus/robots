# robots — root

A platform for training simulated robots in generated environments. A Rust + Bevy simulation engine
models robots with moving parts and electrical components, materials, wind, dust and the heat of
onboard computers. A framework lets people bring their own robots. Python exposes
Gymnasium-style environments and trains policies with PyTorch (CUDA).

Read `docs/vision.md` and `docs/architecture.md` before designing anything new.

## Repo map

- This root holds only shared rules, docs, templates, examples and tooling. No product code lives here.
- `examples/` are projects as an outside user would write them (git-tag dependencies only); copy
  one to start your own. When a module's API changes, update them with the tag bump.
- `tools/lab-mcp/` is an optional MCP server over `training.lab` (runs, exams, results) for any agent or
  person; it holds no project logic, and nothing in the image or the modules depends on it.
- Each part is its own git repo, mounted as a submodule under `modules/<name>`.
- Every module has its own `CLAUDE.md`. Inside a module, its rules add to and override these.
- `templates/rust` and `templates/python` are the starting point for new modules.
- `.devcontainer/` defines the one image with every tool at its pinned version (cpu and gpu variants),
  published as `ghcr.io/timroboticus/robots-dev`. Modules only name it at a tag; checks and CI run in it.
  Tool versions on the host are not supported. See `.devcontainer/README.md`.
- `.devcontainer/tasks/` holds the go-task tasks that modules of one language share (`check`, `lint`, `test`,
  ...), in the image at `$ROBOTS_TASKS`; a module's Taskfile includes them. Change them there, not in a module.
- `.github/workflows/module.yml` is every module's CI; a module's `ci.yml` calls it at a tag, with the go-task
  tasks to run side by side. `go-task release` tags the root when it or the image changes, and pins the tag.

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
2. Make the change, run `go-task check` in the module until it passes.
3. Commit inside the submodule. `go-task release` versions, tags and pins it everywhere and commits the
   new pointers in the root; don't bump versions or tags by hand.
4. Significant design choices get an ADR in `docs/decisions/` (copy `0000-template.md`).

## Commands (root)

Always write `go-task`: it works in the devcontainer and on the host, where plain `task` may be
Taskwarrior.

| Command | What it does |
| --- | --- |
| `go-task setup` | Install pre-commit and hooks, Rust components; init submodules (needs uv) |
| `go-task quick` | Inner loop: test changed modules (or `-- name...`) against this checkout's siblings, unreleased |
| `go-task check` | Root pre-commit, then `go-task check` in every module |
| `go-task module:new NAME=x LANG=rust\|python` | Scaffold `modules/x` from a template as a new git repo |
| `go-task module:add NAME=x URL=...` | Register `modules/x` as a submodule |
| `go-task modules:update` | Move all submodules to the newest commit of their remote branch |
| `go-task release BUMP=minor` | Release the shared image and CI if they changed, then changed modules and their dependents in order, each tagged only when its CI is green (`DRY=1` to preview) |
| `go-task status` | Submodule pointers and dirty state |
| `go-task dev:up` / `go-task dev:shell` (`VARIANT=cpu\|gpu`) | Start / enter the devcontainer |
| `go-task dev:image` (`VARIANT=cpu\|gpu`) | Build the image from `.devcontainer/` here, under the tag the configs name |
| `scripts/heavy.sh <cmd>` | Run a heavy build or test in one of four slots shared by all sessions, through sccache and mold |
| `scripts/team-clone.sh NAME` | A clone for one agent team at `artifacts/team/NAME`, every module on branch `team-NAME` |

## Conventions

- Only comment code that is genuinely complicated. Don't narrate obvious code.
- Keep tests simple. No extra test jobs unless asked.
- Rust: edition 2024, `cargo fmt`, `cargo clippy -- -D warnings`. Hot simulation paths live in Bevy ECS.
- Python: 3.12 via uv, `ruff` (lint + format), `pyright`, `pytest`. Python wraps the engine and trains;
  it does not run per-entity simulation logic.
- Every module exposes `go-task check` (format, lint, types, tests) and CI runs the same.
