# 0049: One contract for the programs and the practices

- Status: proposed
- Date: 2026-12-22

## Context

A network trained in `training` runs in a program of `robots-gym` (`walker.rs`, `duck.rs`). Both sides must agree on
rates, action scales, how many rows a network remembers, what each row holds and how it is scaled, the cameras'
sizes, the humanoid's action layout and more. Each side typed these numbers itself, linked only by comments:
`HOLDING` three times, `FRAMES`, `MOST`, `ACTION_RAD` in up to five practices, the kneeling offsets (`KNEEL_AT = 19`)
in two Python files, the gripper's width in a practice. Three copies already disagreed or were dead (`WIDEST_M`).
A silent mismatch trains a network that then fails in the simulator. The practices also each declared their
observation rows twice: once to build them, once by hand-written sizes in `mirrored` (nine copies).

## Decision

- `robots-gym/rust/src/contract.rs` holds the numbers and the row builders that the programs use. `walker.rs` and
  `duck.rs` use them from there.
- `SimConfig.CONTRACT` gives them to Python as a dict per kind of program (`humanoid`, `duck`), without building a
  robot. `SimConfig.observation_row(network, **parts)` builds a row with the program's own code.
  `SimConfig.action_at` says where each part of the humanoid's action begins, from the built robot.
- A gripper's width comes from the hand's `width` in its roles (`practice()["roles"]`), never typed.
- `training/gpu/contract.py` reads `SimConfig.CONTRACT` once; practices import from it. Its `still_row` and
  `walk_row` build the rows; a test checks them against `observation_row`.
- Each practice declares its `policy` and `critic` rows once as parts (size and mirror,
  `training/gpu/layout.py`); one `mirrored` follows from that. `Robots`, `Ducks` and `Arms` share a `Batch` base.

## Consequences

- A change to a contract number is made once in Rust; training follows with the next robots-gym release. The
  practices need that release before they run.
- Numbers that only a practice chooses (rewards, curricula, `BACK_MPS`, the stairs' scan) stay in the practice.
- Rows of the pilot and the course are still built in each practice; only their layout and sizes are declared once.
