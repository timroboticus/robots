# 0053: CI runs a job per task, and gets what is slow to make from a release

- Status: proposed
- Date: 2026-12-22

## Context

After ADR 0048 a CI run took up to 54 minutes (robots-gym), 24 (objects) and 15 (framework); a release waits for
each. The step times of those runs say where it went:

- **Three builds, one after another.** Clippy, the tests and robots-gym's extension each compile Bevy with other
  settings (about 5, 12 and 11 minutes on GitHub's 4 processors). Cargo cannot share them: a check build has no
  code, and a release build has other flags.
- **The objects were made in CI**, 14 minutes for 162 objects. What looked like an 11 minute download of the
  humanoid was `uv run` building the extension; the download is 6 seconds.
- **Caches were packed with gzip**, because the image has no zstd: 1.5 to 3 minutes to save one.
- A cache was only there on the second run of a module, and every release saves a new one.

What others do (Swatinem/rust-cache's and uv's documentation, GitHub's limits, Bevy's CI templates): keep the
`target` folder per job with rust-cache, save it only on the main branch, give lints and tests jobs of their own,
prune uv's cache before saving it. sccache with GitHub's cache as its store saves each crate on its own and can
share less than a kept `target` folder here, since GitHub keeps caches per repository; so no module's build can
serve another's. Larger runners cost money for public repositories too; the standard one has 4 processors.

## Decision

- **One workflow, a job per task.** `.github/workflows/module.yml` replaces `rust-module.yml` and
  `python-module.yml`. A module's `ci.yml` gives it a list of its go-task tasks, and each runs as its own job at
  the same time. Rust modules run `lint` and `test`; robots-gym runs `lint`, `test:rust`, `test:python` and
  `audit SEEDS=5 wheel`; training and perception run `check`. `go-task check` is those same tasks in a row, so
  CI and a developer run the same lines.
- **Shared tasks in the image.** `setup`, `check`, `lint`, `test` and `fmt` were the same lines in every module of
  a language. They are now `.devcontainer/tasks/rust.yml` and `python.yml`, in the image at `$ROBOTS_TASKS`, like
  the hooks at `$ROBOTS_HOOKS`. A module's Taskfile includes one and keeps only its own tasks; robots-gym takes
  only `setup` from it. `scripts/modules.sh` sets `$ROBOTS_TASKS` for the scripts on the host. Outside the image
  and those scripts a module has only its own tasks.
- **A build per job, kept.** Each job has its own rust-cache, named after its task, so each holds one kind of
  build. Only `main` saves; a branch reads main's.
- **The objects come from a release.** `scripts/release.sh` attaches `objects.tar.gz` to each release of objects,
  made by `go-task room:objects`, which only prepares them again when their sources changed. CI downloads it at
  the version robots-gym pins. The robots' bodies are still fetched by `robots_gym/get.py`, now as a script, so
  nothing is built for it.
- **What a task leaves in `dist/`** is kept as the artifact `dist`, and `release.sh` attaches it to the release.
  robots-gym's `wheel` task uses it.
- **zstd in the image**, for the caches. uv's cache is pruned before it is saved (`uv cache prune --ci`).
- **Not done:** sccache in CI (see above), cargo-nextest (the slow tests are single tests, not many), a faster
  profile only in CI (CI would test another build than a developer), larger runners (cost).

## Consequences

- A run is as long as its slowest job, not the sum of all.
- The first run after this change, after a new Rust or Bevy version, or after a week without runs, has no cache
  and compiles Bevy once per job. See the measurements below.
- objects must be released by `release.sh` before robots-gym's CI can pass at its new version; the stages do that.
- A module has more jobs, so more caches: about 1 GB per Rust job and release, of GitHub's 10 GB per repository.
  GitHub drops the ones used longest ago.
- Whoever adds a task to a module's CI adds it to the list in its `ci.yml`, and to `check` if developers should
  run it too.

## Measurements

Minutes of a whole run on GitHub, on a trial branch `ci-speed` (2026-12-22). Before: the runs of the release of
that day. No cache: the first run. Cache: the same commit again. The test counts are the same as before in every
module (cargo 137, 4, 32, 19, 5; pytest 153, 49, 8; the audit's 5 seeds).

| Module | Before, no cache | Before, cache | No cache | Cache |
| --- | --- | --- | --- | --- |
| engine | 20 | 4 | 13.3 | 2.5 |
| parts | 15 | 3 | 16.1 | 1.2 |
| framework | 15 | not run | 10.4 | 1.4 |
| objects | 24 | not run | 16.6 | 6.3 |
| robots-gym | 54 | not run | 16.3 | 4.1 |
| training | 3.3 | not run | 2.1 | 2.2 |
| perception | 1.2 | 1.2 | 1.0 | 1.1 |

With a version bump, as a release makes it, so that every job reads an older cache and saves a new one: objects
5.3, robots-gym 5.8. Saving a cache takes 8 to 15 seconds with zstd; it took 89 to 179 with gzip.

Without a cache a run is one Bevy build with optimised dependencies, 9 to 15 minutes on 4 processors, and that
is above 10 minutes for every Rust module. With one, objects is the longest: two of its tests take 5 minutes
(`every_room_keeps_every_must_rule`, `nothing_starts_inside_anything_else`).
