# 0027: Generations of robots

- Status: accepted
- Date: 2026-12-20

## Context

Since [ADR 0026](0026-damage-and-heat.md) the simulator tells how long each part of a robot lasts. That lets us look for better robots, and not
only for better networks. It also asks what a robot can still do once something has broken.

## Decision

- `go-task generations` in training breeds designs. A plan lists choices (material, wheel, battery, place of the axle), each with options that
  replace text in the robot file, so it works for any robot and any part in the catalog.
- The score is physical: how many goals a robot reaches until its first part fails. Designs that succeed clearly less often than the original
  don't count. All drive in the same arenas, and the best one and the original once more in new ones, since the best of many has also been lucky.
- What can't be built doesn't compete. Wrong wiring already was an error. The framework now also warns about parts of a rover that take up the
  same space, and the search throws those designs out.
- Casters and rollers wear by load times distance, at the wear rate of dry plastic on steel (Archard's law), until 1 mm is gone. ADR 0026
  had measured their load as a share of the robot's own weight, so a heavier robot got a better caster for nothing.
- Loads below a material's endurance limit cost a little (Haibach's rule). They cost nothing at first, and the search then found arms that
  lasted for 83 000 hours by staying just below it.
- `WorldConfig.broken_parts` names what is broken, to try each part in turn.
- A robot says itself what it can do without. The design of a duck lists the joints without whose servo it walks on (`walks_without`).

## Consequences

- The first search tried 41 rovers in five generations. In the winner, the axle is 30 mm nearer to the middle and the caster 12 mm nearer to
  the front, so the caster carries less. In 256 new arenas it reaches 47 % more goals until its first part fails (4.2 against 2.9 million)
  and succeeds as often (99.2 % and 99.6 %). Its battery lasts for 5 % fewer goals.
- With three cells instead of two, a rover with that axle gets three times as far on a charge as the original, and still lasts for fewer goals than
  the winner, as it is heavier. Wheels of 80 mm give 16 % more goals per charge. What is best depends on the score.
- The first search for an SO-101 that places blocks showed that its moving jaw breaks first, after about 5700 blocks, because it hits the block as it
  shuts. That needed no new arm: `PickRule` now shuts the fingers at half the speed, and the same arm places about 30 times as many. It picks up
  blocks, baseballs and mugs as often as before (100, 97.5 and 99 % of 200), within half a second of the time.
- The speed limit in the robot's file stays, since its trained network picks up 22 % instead of 99 % of the blocks with half of it.
- With that, links of ABS instead of PLA give tens of millions of blocks, or 80 000 hours. Read it as "something else will fail first".
- The same search with the old rule for casters praised an aluminium plate, only because it is heavy. With the new one it is gone from
  the best designs. A search finds every weak spot of a model, so ask of each winner why it is better.
- The check for parts in the same space found mistakes of ours at once: in three rovers a tilted sensor or lamp was 1 to 2 mm inside the
  plate. They sit higher now. It knows boxes and the plate, wheels and motors, not cables, screws or robots with joints.
- A search takes about 10 minutes on 16 threads. It tries what the plan lists, and the network or rule that drives stays the same.
- Of a duck's 17 parts that can break alone, 8 don't stop it from walking: neck, head, the servos that turn its legs, foot switches. Without any of
  the others it falls if it tries, so it stands still.
- An arm's network went on with a dead elbow and did about 800 times its usual damage to itself. It held still when a joint was silent, until its practice on the graphics card had joints fail too: now it goes on with what still works (a limp wrist or gripper: 89 to 100 % placed instead of 7 to 17 %).
- An arm now learns to reach on the processor (97 % of 1000 unseen goals), as `ReachTask` pays for precision. A price on damage changed nothing
  there, because reaching hardly hurts an arm. Carefulness needs a task with contact, such as picking, whose practice runs on the graphics
  card and doesn't know damage yet.
