# 0017: The humanoid learns to get around on an agility course, to a post that it has to find

- Status: accepted
- Date: 2026-12-20

## Context

The pilot that roams is rewarded for new floor, which is vague, and it falls and bumps into furniture too often. "Get to that
point, fast, without a fall or touch" is one clear score, and something that other skills can build on.

## Decision

- A course is a slalom of rows with gaps, or a furnished room (`WorldConfig.course`). The point is a post with printed
  tags, such as AprilTags. The robot isn't told where it is: the head has to find it, and also to look where it walks.
- The engine works out which tags a camera reads from where things are: whole in the picture, large and sharp enough, and not
  hidden. We don't run a detector on rendered pictures, which would need the graphics card in every examination.
- Between sightings the robot reckons where the post is, from its gyro and the speed that it asked of its legs.
- Clean runs come first, and time only counts for those. In practice, a touch costs more than haste can win.
- The pilot for the course is a network of its own (`course.bin`). Roaming keeps its own.
- Gaps are 0.8 to 1.2 m. We had planned 0.6 m, but standing straight the robot is 0.59 m wide.

- On a course the camera takes a picture of 96 × 54 instead of 32 × 18. The pilot still gets 16 × 9 distances, and for each of them
  the height of the tallest thing in that part of the picture. It can't get heights from its sense of up, which is off by
  3 cm at 1.5 m while it walks, so it fits a plane to the floor that it sees. Other worlds keep the small picture, which
  takes a third of the time to simulate.

## Consequences

100 unseen slaloms and 100 unseen furnished rooms, at most 60 s each:

| | Pilot | Simple rule (look for the post, walk to it, turn away from what is near) |
| --- | --- | --- |
| Slalom: clean, without a fall or touch | 97% | 1% |
| ... falls, got there | 0, 100 | 5, 6 |
| Furnished room: clean | 74% | 8% |
| ... falls, got there | 1, 97 | 24, 50 |
| ... time of clean runs, per metre of the way | 1.8 s | 3.4 to 6.3 s |

- Our goal was 80% for slaloms and 70% for rooms. These courses weren't used in practice, but we chose between versions by them. On
  50 of each that nobody had used before, the last version got 96% of the slaloms and 68% of the rooms clean, without a fall.
- What made the difference in rooms was seeing small things on the floor, such as mugs and books. With 16 × 9 distances alone, a
  pixel hit a mug at 1.5 m only 23% of the time, and 48% of the rooms were clean, with 13 falls in 200 runs. Heights from the
  sharper picture made that 63% and 2 falls, and a last hour of practice with less random movement 74% and 1 fall.
- Range, noise, delay and blur of reading tags are estimates from the camera's pixels. Bad light and wrong readings aren't modelled.
- When something holds the robot back, it goes on counting the steps that it asked for. After a few seconds of that without
  seeing the post, it looks for it in the wrong place.
