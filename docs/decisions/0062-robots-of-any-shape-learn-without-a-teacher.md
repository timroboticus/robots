# 0062: Robots of any shape learn without a teacher

- Status: proposed
- Date: 2026-12-30

## Context

In the practice `move` a robot that somebody built learns alone to go where it is told, from the simple way that its
builder knows. The skills of the humanoid have teachers, and this one has none. Could one network, practised on many
generated bodies, give a robot it has never seen a head start? It would have been worth having if 2 minutes with it
were as good as 10 minutes alone.

## Decision

`move` stays without a teacher. Robots of any shape learn alone, and we make that faster instead: the training pull
request "Robots learn to move a third faster" brings a round from 0.63 s to 0.47 s on an RTX 4090.

## What was tried

The network has one token for each joint: where it sits, what its drive can do and its part in the simple way, beside
what it senses. Attention lets each joint see all others, so the number of joints doesn't matter. It saw nothing that
the robot can't sense. The bodies were generated: up to 21 joints, most with legs, some with wheels. None of the
robots that it was judged on was among them.

1. **Trial and error (PPO) on 40 bodies at once.** It stalled at about the simple way. The adaptive learning rate ran
   to its limit of 0.01, which ended all learning within a few rounds. At fixed rates it learned very slowly. It
   also stalled with a single robot on which a small network learns within seconds, so the variety of bodies was not
   the cause. The exact cause was not found.
2. **Copying.** 113 generated robots each learned alone for 200 rounds (of 24 checked in the engine, 19 beat their
   simple way). The network then copied all of them for half an hour. A new robot copied the network into its own
   small one, and went on alone.

## What it does

Marks of the engine's exam for ten robots with legs that it had never seen. It is a sum of how well a robot follows,
how far it goes ahead and turns, whether it stands still when told, and its falls. All learned with 4096 robots; one
run each, so differences of a few hundredths are chance.

| Robot | Simple way | Copied, no practice | 50 rounds alone | 50 after copying | 250 alone | 250 after copying | 1000 alone |
| --- | --- | --- | --- | --- | --- | --- | --- |
| trotter | 0.74 | 1.15 | 1.28 | 1.29 | 1.51 | 1.64 | 1.64 |
| beetle | 1.37 | 1.35 | 1.33 | 1.34 | 1.52 | 1.52 | not run |
| granny-zigzag | 1.29 | 1.35 | 1.30 | 1.33 | 1.51 | 1.53 | 1.63 |
| baby-bolt | 0.82 | 1.38 | 1.34 | 1.32 | 1.45 | 1.55 | 1.58 |
| uncle-pancake | 0.73 | 1.13 | 1.26 | 1.22 | 1.47 | 1.46 | 1.58 |
| baby-biscuit | 0.41 | 1.08 | 1.15 | 1.18 | 1.44 | 1.44 | 1.55 |
| sleepy-biscuit | 0.82 | 1.15 | 1.33 | 1.36 | 1.52 | 1.51 | 1.60 |
| little-bolt | 0.52 | 1.16 | 1.24 | 1.27 | 1.50 | 1.43 | 1.64 |
| captain-noodle | 1.35 | 1.32 | 1.37 | 1.35 | 1.49 | 1.46 | 1.56 |
| disco-rusty | 1.36 | 1.34 | 1.35 | 1.36 | 1.47 | 1.43 | 1.59 |
| **mean** | 0.94 | 1.24 | 1.30 | 1.30 | 1.49 | 1.50 | 1.60 |

- The network does carry over to new bodies: without any practice it lifts the robots whose simple way is poor. But
  they get as far alone in 25 to 50 rounds, 15 to 30 seconds on that card, and the copying takes about as long.
- After that the head start makes no difference.
- Every one of the ten beat its simple way alone, within 200 rounds in the longer runs. None got stuck, so there was
  none that a teacher could have saved.

## Consequences

- Players' robots need no download and no extra memory for this skill.
- Time spent on this skill goes into the speed of a round and of learning, not into a teacher.
- Not known: whether a teacher helps on a card so slow that 50 rounds take minutes, on rough ground, or for a skill that
  robots don't find alone. The first question to ask there is what a robot reaches alone, and how soon. Here that
  measurement came after the first attempts and would have saved them.
- The code is on the branch `move-teacher` of training, not merged. It has the copying; the trial and error is in its
  earlier commits.
