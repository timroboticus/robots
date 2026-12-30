# Working with modules

Each module is its own git repo, mounted as a submodule in `modules/<name>`.

## Create a new module

```sh
go-task module:new NAME=engine LANG=rust      # or LANG=python
```

This copies `templates/<LANG>` and the root `.devcontainer/{cpu,gpu}` to `modules/<NAME>`, fills in the name, and makes an initial commit in a
new git repo. Then:

1. Create an empty remote repo (e.g. on GitHub) and push the module to it:
   `cd modules/engine && git remote add origin <URL> && git push -u origin main`
2. Register it as a submodule from the root: `go-task module:add NAME=engine URL=<URL>`
3. Commit `.gitmodules` and the pointer in the root.
4. Add the module to the table in `architecture.md`.

## Add an existing module

```sh
go-task module:add NAME=engine URL=<URL>
```

## Depending on another module

Use the published API, pinned:

- Rust: `engine = { git = "<URL>", tag = "v0.3.0" }` (or a crates.io version).
- Python: `robots-gym @ git+<URL>@v0.2.0`, or the URL of a wheel attached to its release.

Modules that share a dependency must pin the same tag of it: Cargo treats two tags of one git
repo as two crates, and their types don't mix (e.g. `parts` and `framework` both use `engine`).
Releasing `engine` therefore means releasing `parts` against it too.

To try an unreleased change from a consumer, use the quick loop below. It patches the dependency on
Cargo's command line; never do that in a committed file.

Never use a path dependency to a sibling under `modules/`. If you need something the other module
doesn't expose, change and release that module first.

## The quick loop

While you work, use these at the root. They build the modules as they are in this checkout, also
uncommitted, so a change in `engine` shows up in `robots-gym` without a release:

```sh
go-task quick                          # test the modules that changed since their last tag
go-task quick -- framework robots-gym  # test these against your changed engine
go-task room:setup                     # put your changes in the furnished room, then room:play
artifacts/venv/bin/python my_script.py # or use the simulator from Python
```

After the first build a change in `engine` takes seconds. They use Cargo's `dev` profile, which is
optimized but not linked as one program; measure speed with a release build. `quick` skips formatting,
lint and the released pins: `go-task check` in the module covers those before you commit.

`modules/perception/examples/evaluate.py` tells whether the rover finds things better or worse. See the
[perception README](../modules/perception/README.md).

## Releasing

Commit the change in its module, then run this at the root:

```sh
go-task release BUMP=minor DRY=1   # what would be released
go-task release BUMP=minor
```

`scripts/release.sh` goes through the modules in dependency order; those that don't use each other go
side by side. For each one that has commits since its last tag, or that pins an older sibling, it bumps
the version, updates the pins and lock files, runs `go-task check`, pushes `main`, waits for CI and
only then tags. For `robots-gym` and `exams` it also publishes what CI built, the wheel and the program. At the end it updates the
starter and commits the submodule pointers in the root, which you review and push.

If something fails, fix it and run the same command again: finished modules are skipped. When an API
change breaks a consumer, its check fails and the script stops there for you to adapt it.

## Devcontainer

Each module names the root's published image in `.devcontainer/{cpu,gpu}/devcontainer.json` and calls
the root's shared CI workflow in `.github/workflows/ci.yml`, both at a tag that `go-task release` pins.
Its git hooks and tool versions come from the image. Change them at the root; see `.devcontainer/README.md`.

## Daily commands

- `go-task modules:update`: move every submodule to the newest commit of its remote branch.
- `go-task status`: see which modules have uncommitted work or moved pointers.
- `go-task check`: run every check, root and modules.
