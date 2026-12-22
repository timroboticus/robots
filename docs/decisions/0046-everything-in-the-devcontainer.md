# 0046: Everything in the devcontainer

- Status: proposed
- Date: 2026-12-22

## Context

A newcomer had to install Rust, uv, Python, go-task and Bevy's system packages before anything ran. The
devcontainer was meant to spare that, but it did not get through a check:

- The volume for Cargo's registry was made by Docker owned by root, so Cargo could not download anything.
- `task setup` ran `git submodule update`, which moved every module that was on a branch back to the commit the
  root records.
- With Rancher Desktop the workspace is mounted through sshfs, which can't follow the links in a Python venv:
  `uv run` failed on its second call. Cargo's `target` there is slow too.
- A checkout used both on the host and in the container shares `.venv` and `artifacts/venv`, whose links point at
  a Python that exists on one side only. Each side would break the other's.
- go-task and uv were whatever was newest when the image was built.
- The image was Ubuntu 24.04, with glibc 2.39. The robots-gym wheel that training installs is built on GitHub's
  `ubuntu-latest`, now 26.04, and needs glibc 2.43: `import robots_gym` failed in the container.
- `go-task dev:up` needs go-task on the host, which is what the container should spare.

## Decision

- The image is Ubuntu 26.04, like the runners that build the wheel, with OpenCV's `libgl1` and `libglib2.0` for
  YOLO's export.
- The image pins go-task 3.55.0 and uv 0.13.16, and adds mold and sccache 0.22.0 (checksum checked). Cargo
  links with mold and compiles through sccache, set by environment variables in the image, so committed files
  don't change and host builds need neither.
- Caches are named volumes shared by all containers: `robots-cargo-registry`, `robots-cargo-target`,
  `robots-sccache` and `robots-uv-cache`. The image makes their folders, and `onCreateCommand` gives them to
  the user, since a volume that exists already keeps its owner.
- `uv` in the image is a wrapper that puts each project's environment in `~/.venvs/<project path>`, on the
  container's own disk. `$ROBOTS_VENV` replaces `artifacts/venv` in the root's tasks and scripts, and is
  `~/.venvs/artifacts` in the container. Nothing changes on the host.
- `go-task setup` initialises only the modules that are missing.
- `git config --system safe.directory '*'` in the image: the owner of the mount differs between hosts.
- `scripts/dev.sh up|shell|check|run [cpu|gpu]` drives the container with only the devcontainer CLI;
  `go-task dev:up`, `dev:shell` and `dev:check` call it.
- `scripts/install-host.sh` installs git, Docker and the devcontainer CLI, and the NVIDIA Container Toolkit
  where there is a card. It asks before each sudo step and has `--dry-run`, `--yes` and `--native`.

## Measured

In the cpu variant on Rancher Desktop (a VM of 4 threads and 8 GB on this computer, sshfs mount), `CARGO_BUILD_JOBS=3`:

| Step | Time | Result |
| --- | --- | --- |
| Build the image, nothing cached | 527 s | ok |
| Start a container from the built image | 11 to 24 s | ok |
| engine `go-task check` (registry and sccache partly warm) | 417 s | ok |
| parts | 188 s | ok |
| framework, the starter (target warm) | 9 s, 7 s | ok |
| perception (venv made from the uv cache: 46 s) | 3 s | ok |
| training, cpu torch | 9 s | ok after a fix to `test_physics` |
| objects, robots-gym | | fail on their released pins: they need engine's unreleased `overlaps` |
| `go-task quick` (every module against this checkout, the simulator compiled) | 583 s | ok after a fix to `test_roles` |
| `go-task room:setup` in a fresh clone: 162 objects, `local.sh install`, YOLO, the humanoid and the duck | 625 s | ok after OpenCV's libraries in the image and a fix to `robots_gym.get` |
| `go-task dev:check` from the host, image and target warm | 86 s to objects | stops at objects, as `go-task check` does on the host |

With 5.5 GB of the VM taken by a Kubernetes cluster, the builds swapped and stopped making progress.

## Consequences

- `scripts/install-host.sh`, then `scripts/dev.sh check`, is all a newcomer runs.
- `go-task dev:check` keeps the container tested.
- A new container builds its Python environments again, in a minute, from the uv cache.
- VS Code's Python extension doesn't find the interpreter by itself; point it at `~/.venvs/...`.
- The wheel still fails on any Linux older than glibc 2.43. robots-gym's CI should build a manylinux wheel.
  `scripts/local.sh` now asks for 2.43 before it uses the released wheel.
- Rancher Desktop can't pass the graphics card to a container. There, use the cpu variant; the
  cameras render with llvmpipe. CUDA training needs native Docker or Podman with the NVIDIA Container Toolkit.
