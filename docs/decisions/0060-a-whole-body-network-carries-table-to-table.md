# 0060: A whole-body network carries from table to table

- Status: accepted
- Date: 2026-12-26

## Context

ADR 0057 let one network move all 26 joints of the humanoid. Training one took three days, and most of that time
went to faults in our own setup, not to learning. This records what was trained, what it does, and what the faults
were, so that the next task and the next robot do not pay for them again.

## Decision

- **A teacher, then a student.** The teacher learns with PPO in the practice (`training.gpu.whole`) from the
  simulator's truth; a scripted walking guide moves its legs there. The student (`training.gpu.copy_whole`) copies it
  from its own senses with DAgger: five moments of joint angles, speeds, what was told, gyroscope, where the thing
  and the mark are, and two depth pictures. Nothing is scripted when the student runs.
- **The camera says where the thing and the mark are while it has them in view** (`--goal seen`, `sees` in the
  practice): within 25° of its axis and 2 m, wrong by 1 to 2 cm. It stands in for a detector on the picture, with
  the simulator's truth and no check of what is in the way. Out of view, the place seen last is kept, in both
  simulators.
- **The practice shows the camera what the exam shows it:** a shelf with boxes behind most tables (`shelves`), in the
  camera only.
- **The few moments that decide a try weigh more in the student's loss** (`--fine`): a hand at the thing, the thing at
  its mark. They are under 2 % of all moments.
- **A network is chosen on one set of seeds and reported on another** (`training.lab`: selection 1000100..1000150,
  held-out 1000200..1000250), and a claim is made on seeds used for nothing else.

## What it does

`examples/humanoid/networks/whole.bin` (student 29, snapshot 1225-2241), in the Rust engine, arena
`pickup+dropoff`, level 0, `--goal seen`:

| Seeds | Placed | Lifted | Fell |
| --- | --- | --- | --- |
| 1002000..1002200, used for nothing else | 174 of 200 (82 to 91 %) | 200 | 1 |
| held-out 1000200..1000250 | 40 of 50 | 50 | 0 |
| selection 1000100..1000150 | 44 of 50 | 50 | 0 |

Of the 26 that did not pass among the 200: 18 let go 5 to 9 cm from the mark (the limit is 5), 4 held the thing to
the end, 1 fell, 1 moved a placed thing away, 1 lost it on the way, 1 never lifted it. The script that reads the
truth (`carry.rs`) passes 50 of 51. The network before these changes passed 16 of 50.

## The faults in our setup

Each cost hours and none was about learning:

1. Spreading the masses of the practice's robots left MuJoCo's sum of each body's masses stale; a turning free body
   was then pushed from nowhere and a third of the tries along an aisle ended with a thing flung away
   (`spread.weigh`; the teacher's aisle tries went from 51 % to 90 % placed).
2. The exam's camera saw shelves and walls that the practice never showed: the student then reached 4 cm past the
   thing. Physics and inputs of the two simulators agreed to millimetres (`training.gpu.parity`).
3. Out of view, the practice went back to the place first told and the engine kept the place seen last.
4. The robot's reckoning of its own steps drifted up to 36 cm in the engine.
5. The viewer handed a standing robot's legs to the walking network, and gave the network colour pictures that the
   exam does not; `--exact` now shows what the exam counts.
6. A constant bound twice in one file (`CLEAR_M`), and a row of inputs typed by hand in two languages.
7. Snapshots were chosen and reported on the same 20 seeds.

## Consequences

- Before a long run: the parity replay of an exam try in the practice, the funnel of teacher and student
  (`go-task diagnose`), and a ten-minute trial. A difference between the two simulators is looked for first.
- `go-task lab -- clip NETWORK SEED` draws a try as pictures; a tipped parcel was in no number.
- Open: the student lets go at the edge of what passes; it does not step back and try a grip again; it paws at a
  thing it has placed; a parcel on its side, the floor, a box in two hands and rough ground are not learned.
- The practice still ends a try at a milder tilt than the engine, and stands tables nearer the trunk than was meant;
  both wait for a teacher trained with the change.

## 27 December: what did not get better, and why

No network beat the released one. On 200 seeds never used before the released network placed 175 and the best new
one 172 (`student-whole-43`, its averaged weights). What the two days showed:

- Tries that begin with the thing in the hand had it square and centred between the pads. After the robot's own
  grips it sits about 16 mm out towards the jaw's mouth and turned about 10°, in the exam and in the practice alike.
  `own_grip` begins such tries that way; with it every parcel on the 50 selection seeds was lifted and carried.
- Every network that copied the teachers trained after 26 December (lying things, lingering, a head told where to
  look) placed 2 to 26 of 50; those that copied the teacher before them hold at about 40. Seven such students were
  trained before the plain control, the released recipe on the day's code, was run. The cause is not known.
- A head that looks at the mark while it carries (`copy_whole --gaze`) halves the parcels set down 5 to 8 cm off,
  10 against 19 of 200. The same network touches the thing about 3 cm to the side and lifts 16 fewer of 200.
- A control comes first: when a result gets worse, the last recipe that worked is run on the day's code before
  anything else is changed.

## 30 December: the published teacher makes poor students

`whole-26`, published with training v0.15.0, is teacher 69. In the release's own exam teachers 64 and 69 are equal (86 and
85 %), and it took 69 because that one kept its `model.pt`. New students practised 30 minutes on an RTX 4090 with the same settings and robot, two at a time, and took the exam on the 50 selection
seeds with their averaged weights. Engine 0.19.0, robots-gym 0.14.0, `--goal seen`:

| Network | Placed | Lifted | Fell |
| --- | --- | --- | --- |
| new student of teacher 69 | 5 of 50 | 19 | 12 |
| new student of teacher 64 | 20 of 50 | 30 | 0 |
| new student of teacher 64, another seed | 23 of 50 | 34 | 2 |
| student 43 as it was | 39 of 50 | 48 | 0 |
| student 43 after 30 more minutes with teacher 64 | 31 of 50 | 41 | 1 |
| the released `whole.bin` | 38 of 50 | 49 | 1 |

- Teacher 64 is the better one to publish, and training v0.16.0 does, with student 43 beside it as `whole-26-student`.
  This is one student of teacher 69, but it agrees with the seven of 27 December.
- A teacher should be chosen by what its students do, not by what it does itself. The release doesn't
  examine students yet: `configs/teachers.toml` names the run.
- Half an hour from nothing ends well below a finished student. Going on from a finished one did better than starting anew,
  and no better than leaving it as it was; 31 against 39 may be chance.
