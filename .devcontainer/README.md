# Devcontainer

One image with every tool at a pinned version: Rust (with rustfmt and clippy, Bevy's system libraries, Vulkan,
sccache and mold), Python 3.12 and uv, go-task (also as `task`), pre-commit with the modules' git hooks. It is
published as `ghcr.io/timroboticus/robots-dev:<version>-cpu` and `-gpu` (ADR 0048).

The tool versions live in the image only. Modules have no `rust-toolchain.toml`, `.python-version` or
`.pre-commit-config.yaml`: their `go-task check` and CI run in this image. Working on the host still builds, but
with whatever versions the host has; that is not supported. The one exception is CI's optional job on macOS, for
which there is no image (ADR 0061): `macos: true` in a module's `ci.yml` runs its Rust tests there as well.

## What is where

| File | What |
| --- | --- |
| `Dockerfile` | The image. Target `cpu`, and `gpu`, which only adds the NVIDIA variables. Its `devcontainer.metadata` label holds the user, the cache volumes, the setup commands and the VS Code extensions |
| `pre-commit.yaml` | The git hooks of every module, in the image at `$ROBOTS_HOOKS` |
| `tasks/rust.yml`, `python.yml` | The go-task tasks that modules of one language share (`setup`, `check`, `fmt`, ...), in the image at `$ROBOTS_TASKS`. A module's Taskfile includes one and adds its own |
| `uv` | A wrapper that puts each project's environment on the container's own disk |
| `cpu/`, `gpu/devcontainer.json` | Which image to start, at a pinned tag. Every module and `examples/starter` have the same two files |

`.github/workflows/image.yml` builds and pushes the image when the root is tagged `vX.Y.Z`. `go-task release`
makes that tag when anything here or in the shared CI workflows changed, waits for the image, and then pins the
new tag in every module, the templates and the starter, like it pins module versions. Never edit a tag by hand.

The package is public, so the modules' CI, the devcontainers and outside users pull it without a login. GitHub
makes a new package private, whatever its repository, and has no API or `gh` command to change that. Once, after
the first `v*` tag has pushed the image: on github.com, the timroboticus organization, Packages, `robots-dev`, Package settings,
Danger Zone, Change visibility, Public, type `robots-dev` and confirm. The label
`org.opencontainers.image.source` in the Dockerfile links the package to this repository.

To try a change of the image before a release: `scripts/dev.sh image` builds it here under the tag the configs
name, and `scripts/dev.sh up` then starts that build instead of the published one.

## Start

1. `scripts/install-host.sh` (at the root) installs git, Docker and the devcontainer CLI where they are
   missing, and the NVIDIA Container Toolkit where there is an NVIDIA card. It asks before each sudo
   step; `--dry-run` only shows what it would do.
2. Start the container and work in it:

```sh
scripts/dev.sh up              # cpu by default; scripts/dev.sh up gpu
scripts/dev.sh shell
scripts/dev.sh check           # go-task check for the root, every module and the example
```

With go-task on the host, `go-task dev:up`, `dev:shell`, `dev:check` and `dev:image` (`VARIANT=gpu`) do the same.
In VS Code: "Reopen in Container" and pick a variant.

A module cloned on its own opens the same way, with the devcontainer CLI:

```sh
devcontainer up --workspace-folder . --config .devcontainer/cpu/devcontainer.json
devcontainer exec --workspace-folder . --config .devcontainer/cpu/devcontainer.json go-task check
```

A module inside the root's checkout keeps its git folder in the root's, so open the root there, not the module.

## Variants

| Config | Use for | Needs |
| --- | --- | --- |
| `cpu/` | Editing, checks, CI, headless sim, the cameras (Vulkan on the processor), CPU training | Any Docker/Podman (incl. Rancher Desktop) |
| `gpu/` | CUDA training, Bevy windows | Native Docker/Podman on Linux + NVIDIA Container Toolkit, a Wayland or X11 session |

## Notes

- Rancher Desktop, and Docker Desktop on Linux and macOS, run containers in a virtual machine that has no graphics
  card: `--gpus` fails there with "no known GPU vendor found". Use `cpu/`. Give that machine room: compiling the
  simulator needs about 4 GB besides whatever else runs in it (a Kubernetes cluster takes 5).
- In `cpu/` the cameras render with Mesa's llvmpipe: right, but slow.
- The GPU variant mounts the host's X11 and Wayland sockets. For X11 you may need `xhost +si:localuser:$USER` on the host.
- PyTorch and Warp wheels bring their own CUDA runtime; the container only needs the host driver (injected by the toolkit).
- Caches live in volumes shared by all the containers: `robots-cargo-registry`, `robots-cargo-target` (Cargo's
  `target`), `robots-sccache` and `robots-uv-cache`.
- Editor tools of your own, such as an AI assistant, are not part of the image. Add them for yourself with VS Code's
  `dev.containers.defaultFeatures` user setting.
- The container keeps its Python environments on its own disk, in `~/.venvs`, not in each module's `.venv`:
  Rancher Desktop's mount can't follow a venv's links, and the host keeps its own `.venv` in the same checkout.
  The root's `artifacts/venv` is `~/.venvs/artifacts` there. A new container makes them again, from the
  `robots-uv-cache` volume.
- Rust links with mold and compiles through sccache, set by environment variables in the image only.
- CI runs in the cpu image as root, with `RUSTC_WRAPPER` cleared: it caches `target` with rust-cache instead.
