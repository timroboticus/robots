# Working with modules

Each module is its own git repo, mounted as a submodule in `modules/<name>`.

## Create a new module

```sh
task module:new NAME=engine LANG=rust      # or LANG=python
```

This copies `templates/<LANG>` and the root `.devcontainer/` to `modules/<NAME>`, fills in the name, and makes an initial commit in a
new git repo. Then:

1. Create an empty remote repo (e.g. on GitHub) and push the module to it:
   `cd modules/engine && git remote add origin <URL> && git push -u origin main`
2. Register it as a submodule from the root: `task module:add NAME=engine URL=<URL>`
3. Commit `.gitmodules` and the pointer in the root.
4. Add the module to the table in `architecture.md`.

## Add an existing module

```sh
task module:add NAME=engine URL=<URL>
```

## Depending on another module

Use the published API, pinned:

- Rust: `engine = { git = "<URL>", tag = "v0.3.0" }` (or a crates.io version).
- Python: `framework @ git+<URL>@v0.3.0` (or a PyPI version).

Modules that share a dependency must pin the same tag of it: Cargo treats two tags of one git
repo as two crates, and their types don't mix (e.g. `parts` and `framework` both use `engine`).
Releasing `engine` therefore means releasing `parts` against it too.

To try an unreleased change from a consumer, patch on the command line only, never in a committed
file: `cargo test --config 'patch."<URL>".engine.path="../engine"'`.

Never use a path dependency to a sibling under `modules/`. If you need something the other module
doesn't expose, change and release that module first.

## Releasing

Bump the version in `Cargo.toml`/`pyproject.toml` to match, tag the module repo
(`git tag v0.1.0 && git push origin main v0.1.0`), then bump the tag in consumers and the submodule pointer here.

## Devcontainer

Each module carries a copy of the root `.devcontainer/`, so it opens on its own like any outside
repo. Change the definition at the root and run `task dev:sync NAME=<module>` to update a module.

## Daily commands

- `task sync` — pull the latest of every submodule.
- `task status` — see which modules have uncommitted work or moved pointers.
- `task check` — run every check, root and modules.
