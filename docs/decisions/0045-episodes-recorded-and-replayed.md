# 0045: Episodes recorded and replayed

- Status: accepted
- Date: 2026-12-22

## Context

Scripted rules (`PickRule`, `FetchRule`, the cleaning program) and the policies we ship produce good episodes, and
exams produce failures. Both were thrown away when the process ended. A good episode is data for imitation. A failure
is only worth something if one can look at it again, and until now that meant writing down a seed and building the
same policy again.

The simulator already gives the same rollout for the same seed and actions, on any number of threads. Nothing saved
what is needed to use that: the seed of each episode, the actions, and the world's settings.

## Decision

- `robots_gym.record`, in Python only. No change in the simulator.
- `Recorder(env, folder, signals, only)` wraps a `RobotVectorEnv` and writes one `.npz` per finished episode: the
  settings of `WorldConfig`, the name of the task, the seed, observations, actions, rewards, the named signals after
  each action, the outcome and the version of robots-gym.
  - It only reads what `reset` and `step` return, so the environment gives the same bits with it as without.
  - Pictures are kept only if named among the signals.
  - `only` keeps one outcome, for a folder of successes to learn from or of failures to study.
- `RobotVectorEnv.episode_seeds` is new: the seed of the episode each simulation is in now. It is the only edit of
  `env.py`, and draws no random number.
- `replay(episode)` runs the actions on the seed in a simulation of its own and returns the first step after which a
  kept signal differs, or `None`. It compares bits, with NaN equal to NaN. It needs no task: signals depend on the
  seed and the actions only. Rewards are stored and not compared.
- `Replayed(episode)` is a policy for `view()`, so an episode can be watched.
- An episode that went on with a worn robot (`keep_wear`) is marked as not replayable: the wear is not in the seed.
- Every robot is recorded the same way. The recorder knows no part and no robot.

## Consequences

- Demonstrations for imitation can be gathered now, without a training run; training can read them later.
- An exam can keep each failed episode as a file that anyone replays and watches. Wiring that is for the exams.
- Replay is a test of determinism for any robot and world: record on 4 threads, replay on 1.
- A file is replayed bit for bit only by the version that wrote it. The version is in the file; `replay` does not
  refuse another one, it reports the step where they part.
- The start of an episode after a restart is not among `info["signals"]`, so signals are kept from the first action
  on, and observations from the start.
- An episode is held in memory until it ends. With pictures among the signals that is large for long episodes.
- A file holds the robot file's path, not its text. A robot of one's own has to be where it was, or be passed as
  `world`.

## Measured

On 4 threads (`taskset -c 0-3`), the build of `go-task quick` (Cargo's `dev` profile), other teams' jobs running
on the same computer. No training.

- 64 rovers, 1000 random actions each, three runs. Without a recorder: 2655, 2466 and 2673 steps per second. With
  one, keeping two signals: 2386, 2502 and 2576. About 4 % slower, less than the spread between runs.
- That run wrote 89 episodes, 28 kB a file on average.
- The observations of that rollout are the same bits with a recorder as without (`test_recording_changes_nothing`).
- Rover: 6 episodes recorded on 4 threads replay the same on 1 thread and on 4. An action with its sign turned is
  found within three steps.
- `SO101` with `PickRule` on 20 tables (`examples/record.py`): 20 successes, 496 kB together, all 20 replay the
  same. Replaying them takes 8.7 s.
- The humanoid was not replayed: its downloaded body is not on this computer.
