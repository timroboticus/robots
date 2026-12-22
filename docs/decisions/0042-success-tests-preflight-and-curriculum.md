# 0042: Success tests, a preflight, and one curriculum

- Status: accepted
- Date: 2026-12-22

## Context

Each GPU practice wrote its own tests of success. "Fallen" was in six files with different thresholds: the trunk's up
below 0.6 in roaming and the course, 0.5 on stairs, in the duck, the legs and table picking, 0.3 when kneeling.
Gripped and lifted were written separately for table picking, the arm and stepping. A reward term that can never fire
was found only after a run: table picking lost runs to a pad that was 7 cm beside the gripper (ADR 0035), and the
lesson was to prove by hand that every term can fire before training. Reward weights were numbers in the code, so a
run folder didn't say what it was paid for. Five practices each had their own way to make practice harder as the robot
got better, and getting up had a good sampler of starts (`getup.Starts`) that no other practice could use.

## Decision

- `training.gpu.checks` has `fallen`, `gripped`, `lifted`, `placed` and `knelt`, and `broken`. They find feet, knees
  and pads through the roles (ADR 0035). Their thresholds are a `Checks`; each practice has its own defaults, today's
  numbers, and a config's `[checks]` table changes them.
- Each practice has its reward weights by term (`REWARD`). A config's `[reward]` table changes them, and the GPU
  configs write all of them out. A name that the practice doesn't have is an error, and a test reads every config.
- Each practice has `success()` and `probes()`. A probe puts the robots in a state where one term must fire: a block
  between the pads, the trunk on its back, a foot over a step's edge, the hand at its target on a knee.
- `training.gpu.preflight` builds 8 robots without spread, runs each probe for one step and reads the logged
  `/reward <term>`. It fails when a term or the success test gives 0, NaN or infinity, and lists terms that have no
  probe. It runs at the start of every GPU practice, before its run folder exists (`--no-preflight` skips it), and on
  its own as `go-task preflight -- configs/x.toml`.
- During practice, a term that pays and has never fired after 200 rounds (`unfired_iterations`) stops the run, with a
  warning.
- `go-task reward:audit` steps 64 robots with random actions and with scripted ones (robots-gym's rule for the arm,
  otherwise none) and reports each term's mean, spread and how often it isn't 0.
- `training.gpu.curriculum` has `Level`, each robot's difficulty with rates up and down (or a target share of
  episodes that go well), a range to begin in, one for a network that is resumed, and a log line; and `StartBank`,
  `getup.Starts` for any practice. A config's `[curriculum]` table sets them. The course, duck, legs, table picking and
  stairs use `Level`, getting up uses `StartBank`, and `--resume` resumes both.
- Refactored practices give the same bits as before with their defaults.

## Consequences

- A new robot, or a pad on the wrong shape, fails the preflight in seconds instead of after a run. Pointing the first
  hand's pad at a foot makes table picking's `grip` probe fail.
- Every new reward term needs a probe, or the preflight lists it.
- A run folder's config says what each term weighs and when the robot counts as fallen.
- A practice whose term only pays once it has learned a lot could be stopped early; `unfired_iterations = 0` turns that
  off.
- Each practice starts some seconds later: the preflight builds a second, small set of robots. Getting up builds a
  smaller bank of starts for it (`bank`).

## Measured

On an RTX 4070 Ti with 8 robots, the probes fire in all 19 GPU configs. That takes 5 to 16 s, and getting up 67 to
145 s, most of it for its bank of starts. Getting up with grippers fails on the robot without them, because "hands"
can't fire. The audit of table picking shows that random actions never touch, grip or lift (0 %). Only the probes
show that those terms can fire. The arm's scripted grasp holds in 30 % of steps, and random actions in 18 %.

On the processor, the duck and the arm give the same bits as before over 12 steps with seeded random actions. MuJoCo
Warp on the graphics card differs from run to run, so the humanoid's practices could only be compared by reading the
code.
