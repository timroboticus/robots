# 0064: Exams are a module of their own

- Status: accepted
- Date: 2026-12-30

## Context

`examples/humanoid` began as an example of the humanoid in Rust (ADR 0055). It now holds the arenas, the tasks, the
conductor and the exam that judges networks (ADR 0060): about 6 000 lines of Rust, and the numbers that the project
reports come from it. Three things depend on it, none of them through a tag:

- `training` runs it as "the Rust exam". Its lab walks up from the working folder until it finds the root's
  `scripts/local.sh` and starts the example from there. A clone of `training` alone can examine nothing, and a
  result depends on whatever the root checkout holds at that moment.
- The networks it needs are a release `humanoid-networks-N` of the root, made by hand.
- Clankers downloads that release by name.

The root holds no product code, and a module uses another only through a published API at a tag (ADR 0001). The
exam breaks both.

Three places were considered:

- **In robots-gym.** No new repository. But robots-gym is the largest module already, the exam brings ONNX Runtime
  for the detector to everyone who installs the simulator, and the judge would be changed and released in the
  same step as what it judges.
- **In the root, with `training` pinning a tag of the root.** The root's tags are versions of the shared tools
  (ADR 0048); they say nothing about an exam, and product code would stay where the rules say there is none.
- **A module of its own.** One more repository and one more stage of a release.

## Decision

- A new module `exams` (Rust, `modules/exams`): arenas, tasks, verdicts, the conductor and the exam, as a library
  and a program `exam`. It uses `robots-gym`'s Rust library, `engine`, `framework`, `objects` and `parts` at tags,
  like any outside user. In a release it comes after `robots-gym` and before `training`.
- It is for every robot, not for the humanoid: an exam names a robot, an arena and a goal. What is specific to one
  robot is a file in it, as the kinds of robot are in robots-gym (ADR 0050).
- Its release carries what an exam needs besides the code, as the other modules' releases do (ADR 0007): the
  program `exam` built by CI for Linux, and the set of networks with their checksums. No set is made by hand any
  more, and there are no `humanoid-networks-N` releases of the root after the last one.
- `training` pins `exams` at a tag, which `scripts/release.sh` moves. Its lab fetches the program of that tag into
  the user's cache and verifies it; `$ROBOTS_EXAM` still replaces it, and `go-task quick` at the root uses the
  one built from the checkout. A record of an exam names the version that judged it.
- `examples/humanoid` goes back to being an example: a window, the keys and a few lines that call `exams`.
- Clankers takes the networks from the release of `exams`.

## Consequences

- A result can be repeated from a run's folder and three tags, without the root.
- A change of an arena or of a verdict is a release of `exams` with its own version, so two results can be told
  apart by what judged them. Results of different versions of `exams` are not compared without running both again.
- One more module to release. A change that needs something new from robots-gym goes there first, as the
  outside-in rule says; that is slower than editing one folder, and it is the point.
- The move waits for two things: the release that moves the engine to MuJoCo 4, and
  robots-gym's library without its Python extension (its issue 3), so that `exams` does not compile what only
  Python reaches.
- Until the move, `examples/humanoid` stays the judge, and `training` finds it as before.
