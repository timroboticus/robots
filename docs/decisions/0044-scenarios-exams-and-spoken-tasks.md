# 0044: Scenarios, exams that are kept, and spoken tasks drawn for any room

- Status: accepted
- Date: 2026-12-22

## Context

Exam results were only printed. Two runs could not be compared but by reading their output side by side, and nothing
said whether a difference was more than chance. The exams took seeds 10000 and up, `go-task eval` took 0 and up, and
nothing kept training off them: that held only because training draws 63-bit seeds. Each practice had its own
difficulty; `WorldConfig` had no way to say "this world, but harder". The cleaning operator had one script; nothing
drew tasks for a robot that can't do all of them, or for a room that it didn't make.

## Decision

- **Test seeds by hash.** `robots_gym.scenarios.is_test(seed)` is true for one seed in 16, by blake2b of the seed.
  Exams and `go-task eval` take only test seeds; `train_seed(rng)` and `RobotVectorEnv(..., train_only=True)` never
  draw one. `train_only` is off by default, so a vector environment draws the seeds it always drew.
- **Scenarios.** `SCENARIOS` names a world and its test seeds for every robot here (the humanoid's exams, the rover's
  goal, the arm's block, LeKiwi's fetch), each with seeds of its own (`base`). `examples/worlds_report.py` (`go-task
  worlds:report`) prints their settings and histograms of what was drawn.
- **One knob for difficulty.** `WorldConfig.at(level)` goes from the world itself at 0 (the same object, so the same
  bits) to hard bounds at 1: wind 12 m/s (not in furnished rooms, which are indoors), sight 3 m, floor friction 0.3 to 0.5, mess 3, steps 18 cm, wear 0.3, dark
  light above 0.5. It only touches what applies (no stairs where there were none, no wear without `damage`, no dust on
  a course) and never makes a world easier.
- **Exams are records.** Every humanoid exam returns one record per robot (seed, kind, pass, fail or fell, time,
  a measure) as well as printing. `--run runs/x` writes them to `runs/x/exams/<exam>.json` with the sha256 of the robot's
  file and of every network beside it. `configs/exams/*.toml` says each exam's arguments, the practice it examines, its
  scenario and what passing means.
- **Comparison with a range.** `go-task exams -- runs/a runs/b` shows passed of all per kind with Wilson's 95 % range,
  and the seeds that now pass or no longer pass. `likely_range` and `compare` are copied from perception's
  `examples/evaluate.py`, not imported: an example is no API.
- **Report.** `go-task report -- runs/a runs/b`: the keys of `config.toml` that differ, how `git/training.diff`
  differs, the last and best value of each reward term and the level, and the terms that never moved.
- **A queue by memory.** `go-task exams:all` runs each exam alone the first time and keeps its peak memory and graphics
  memory in `runs/x/exams/peaks.json`. Later an exam starts only when its peak and a quarter more fits into
  `MemAvailable` and the card's free memory, beside what running exams may still take, three at most. Ten exams at
  once once ran out of memory and closed the user's terminal.
- **Spoken tasks drawn for any room.** `TaskSampler(room, capabilities, difficulty)` draws chains of one to three
  tasks of every kind for any `RoomView`. Difficulty opens ways of naming in order: noun, colour, where, nearest, "the
  other one", "all the". Each task means one thing of the room alone (or all of a class) and carries its ids.
  `capabilities_from(roles)` reads the roles of ADR 0035: no hand, nothing but `stop` and `come_here`; no legs or
  wheels, no `tidy`, `vacuum`, `come_here` or floor. The tasks of a chain are about different classes, and `tidy`,
  `come_here` and `stop` only end one, so that doing one task doesn't change what the next means.
  `ScriptedOperator(..., sampler=...)` and `exam(seed, difficulty=...)` say such a chain to a robot.

Not chosen: making exam seeds a reserved numeric range. A range must be told to every place that draws seeds; a hash
needs no list and holds for seeds anyone draws.

Not chosen: wind in furnished rooms. At 12 m/s it blows their light things about, and the humanoid's living room ran
at 0.9x real time on 4 threads instead of 8.5x.

## Measurements

- 4 threads (`taskset -c 0-3`), the humanoid alone in `humanoid-living-room`, standing, a dev build of robots-gym on a
  loaded computer: 8.5x real time at level 0 and 8.1x at level 1. With wind of 12 m/s (now left out indoors) 0.9x, of
  3 m/s 4.8x; dust, a dusty floor and mess 3 cost nothing measurable.
- 22 500 drawn tasks over 1500 rooms at every difficulty: `Dialogue` heard each as it was meant (10 000 in the test).
  1000 chains said to the stub robot: every task done, nothing misunderstood.
- `step` (8 robots), `walk` (4 of each wish) and `stairs` (4 of 8 cm) through `exams:all` for four runs, alone and three
  at once: the records were the same in every run, byte for byte. Peaks: 240, 400 and 510 MB.
- `worlds:report --check`: the same seeds gave the same signals in every scenario tried (rover, arm, humanoid stairs,
  living room).

## Consequences

- Exam numbers from before this ADR came from other worlds (seeds 10000 and up; `go-task eval` from 0) and differ by
  chance. Compare runs examined after it, with the ranges.
- `train.py` (SB3) does not yet pass `train_only=True`; until it does, training is kept off the test seeds only by
  drawing 63-bit seeds.
- The tasks' words had one gap: `Vocabulary.plural_name("tables")` said "tableses". The sampler finds such gaps; a test
  hears 10 000 drawn tasks back as they were meant.
- Training's new commands need the robots-gym release with `scenarios`.
- The humanoid exams that hold a hand or step (`kneel`, `step`, `reach`) built actions 25 wide, and the humanoid with
  hands takes 29 since ADR 0033: they failed at once. They take the width from the action space now.
