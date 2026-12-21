# 0016: The humanoid practises getting up where things are in the way

- Status: accepted
- Date: 2026-12-19

## Context

Getting up was practised on an empty floor only. Beside a wall, between two objects, under a table or on steps, the same
movements hit something.

## Decision

- Falls can be placed: open floor, wall, corner, gap, table, steps. Practice mixes them, and `fallen_where` makes them in
  our simulator for the examination.
- It stays one network. It is told which of four ways to use, and changes to the next one if it isn't up after 5 s.
- Gaps and tables get narrower and lower only as it succeeds.
- We left out a network that chooses the way by looking around (`ways.bin`), because there is nothing to choose yet: the
  four ways turned out to succeed equally often in every kind of place.

## Consequences

- Standing within 10 s and still 3 s later, in our simulator:

  | Where it fell | Before | Now |
  | --- | --- | --- |
  | Open floor | 197 of 200 | 199 of 200 |
  | Beside a wall | 39 of 50 | 49 of 50 |
  | In a corner | 39 of 50 | 49 of 50 |
  | On steps | 38 of 50 | 40 of 50 |
  | Under a table | 8 of 50 | 7 of 50 |
  | Between two objects | 4 of 50 | 2 of 50 |

  Both were examined on unseen falls, but not on the same ones.

- What helps beside things is mostly trying again, not another way. Really different movements need a search for each kind
  of place, as was done for the open floor, and the network would have to be rewarded for keeping them apart.
- Narrow gaps and low tables remain unsolved.
- With grippers and knee pads (`hands=True`, ADR 0028) it has a network of its own, `getup-hands.bin`, trained the
  same way for 30 minutes from this one: 195 of 200 on open floor, and 37, 35, 43, 6 and 2 of 50 beside a wall, in a
  corner, on steps, under a table and between two objects ([ADR 0031](0031-kneeling-to-pick-things-up.md)).
