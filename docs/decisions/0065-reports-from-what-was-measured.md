# 0065: Reports are generated from what was measured, and a writer adds only the reasoning

- Status: proposed
- Date: 2026-12-30

## Context

A run keeps its settings, its code and its exams, and a release publishes the best networks. What all of it meant was
written by hand, in ADRs such as 0060 and 0062, from numbers copied out of logs. Nothing said which runs belonged to
one question, why a run was started or why it stopped, and what we came to think had no place where the next round
could find it. A release's page had only the list of commits.

An AI can write a good summary and conclusion. It can also invent a number or a paper, and nobody notices.

## Decision

The training module makes reports (`training.report`), in three layers.

1. **Recorded when it happens.** A study (`studies/NAME.toml`) holds the question, what was expected, the baseline
   and the exam that decides, written before the runs. A run names its study and notes why it ran, and its
   `lab.json` says how it ended. Its learning curves are kept small beside it.
2. **Generated.** `report.json` has every run of a study, each exam with its likely range, each run against the
   baseline, and `cautions` that are worked out: a difference within chance, several things changed at once, tries
   that are not the same, a run that stopped early, what was not recorded. A release's report also has a card for
   each network it publishes. What was not recorded is `null`, never filled in.
3. **Reasoned.** A writer gets a brief of these facts and answers with `reasoning.json`: summary, method, results,
   conclusion, limits, what to do next, new theories with the test for each, changes to known theories, and up to
   five published sources it found on the web that bear on the study. The writer is any command in `$ROBOTS_WRITER`:
   the project names no AI and needs none. Its answer is kept only if every number in it is among the facts, every
   claim names a place in the facts or a source, and every source's page answers and shows its title.

Theories live in `reports/theories.json` with their state (`open`, `supported`, `refuted`, `dropped`) and what is
behind each change, and sources in `reports/research.json`. Reports are in the training repository, so they are in
the diff of the release that made them. `go-task release` makes the report after it has chosen the teachers, and
the release's page begins with its summary.

## Consequences

- A run that answers a question needs a study first. Old runs have none, and their reports say what is missing.
- A release without a writer still has every table, and says that the reasoning is not written. A refused answer
  never blocks a release.
- The check on numbers is strict: a writer can't give a difference that the facts don't hold, so the facts must
  hold what is worth saying. When a good answer is refused, the fix is a new fact in `report.json`.
- Sources are checked for existing, not for saying what the writer claims. A person reads that part before
  building on it; a theory that rests only on a source is marked as not tried here.
- The check opens the sources' pages, so a release needs the network for it, as it already does for everything else.
- `report.json` has a `schema` number. A change that breaks readers raises it.
