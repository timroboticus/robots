"""The training module's lab (`training.lab`) as tools of the Model Context Protocol, over stdio.

Nothing of the project is decided here: every tool calls the library. See the README beside this
file.
"""

import argparse
import os
import subprocess
from pathlib import Path

from mcp.server.mcpserver import MCPServer
from training.lab import clips, exam, registry
from training.lab.registry import Lab
from training.report import study as studies
from training.report import theories as thought

server = MCPServer("robots-lab", instructions="Runs, Rust exams on fixed seeds, the best network.")
RUNS = Path("runs")


def lab() -> Lab:
    return Lab()


@server.tool()
def list_runs() -> list[dict]:
    """Every training run on record: name, start, parent, code of each module, machine."""
    keep = ("name", "started", "parent", "code", "machine", "config_file", "folder")
    return [{k: r.get(k) for k in keep} for r in registry.runs(RUNS)]


@server.tool()
def run_status(run: str) -> dict:
    """Where a run is: newest snapshot and its age, the end of its log, its latest exam results."""
    return registry.status(RUNS / run, lab())


@server.tool()
def examine(network: str, seeds: str = "selection", first: int | None = 20) -> dict:
    """Examines a network file in the Rust exam on a set of seeds (`selection` or `held-out`;
    `first` for only its first seeds, null for all 50, which takes about 5 minutes) and returns its
    line of the results table. An exam that the table has is not run again.
    """
    found = lab()
    return found.examine(Path(network), found.settings.set(seeds, first))


@server.tool()
def results(seeds: str | None = None, last: int = 30) -> list[dict]:
    """The results table, newest last: one line per exam, of one set of seeds if given."""
    return [r for r in lab().results() if not seeds or r["set"] == seeds][-last:]


@server.tool()
def compare(old: str, new: str) -> dict:
    """Two results (ids from the table, or exam files) on the seeds of both: the seeds that only one
    of them passed with both verdicts, and how likely so uneven a split is by chance.
    """
    found = lab()
    return exam.compare(found.tries(old), found.tries(new))


@server.tool()
def story(result: str, seed: int) -> list[str]:
    """What happened in one try of a result: timed events and the verdict."""
    return exam.story(lab().tries(result), seed)


@server.tool()
def study(name: str) -> dict:
    """What the runs of a study (`studies/NAME.toml`) measured: the question, every run with its
    exams, each run against the baseline, and what to be careful about.
    """
    return studies.report(name, RUNS, lab())


@server.tool()
def theories() -> dict:
    """What the reports think so far: each theory, its state, and the reports and facts behind it."""
    return thought.load(Path("reports"))


@server.tool()
def best() -> dict | None:
    """The network that is the best on the held-out seeds, if one was named."""
    return lab().best()


@server.tool()
def window(network: str, seed: int) -> str:
    """Opens a window on one try of the exam's course with a network, counted as the exam counts."""
    found = lab()
    command = found.settings.window(found.keep(Path(network)).resolve(), seed)
    quiet = subprocess.DEVNULL
    subprocess.Popen(command, cwd=exam.root(), env=exam.environment(), stdout=quiet, stderr=quiet)
    return "started: " + " ".join(command)


@server.tool()
def clip(
    network: str,
    seed: int,
    around: str | None = None,
    start: float | None = None,
    end: float | None = None,
    views: str = "side,hand",
    frames: int = 12,
    film: bool = False,
) -> dict:
    """Pictures of one try with a network, counted as the exam counts: PNG sheets of `frames`
    moments, most of them where the story tells of something, each with its time and the nearest
    line of the story. Open the files in `sheets` to look. `views`: `side` (the whole robot), `hand`
    (close to the thing, from the side and from above, a centimetre is 8 points), `top`. The whole
    try, or `around` the first line of the story with those words (2 s before to 3 s after), or
    `start` to `end` in seconds. `film` adds a small GIF for a person. About a minute; recordings
    are deleted after a day.
    """
    options = clips.options(views, frames, around, start, end, film)
    return clips.clip(lab(), Path(network), seed, options)


@server.tool()
def clear_clips() -> str:
    """Deletes every recording that `clip` made."""
    home = lab().folder / "clips"
    return f"deleted {clips.clear(home) / 1e6:.1f} MB in {home}"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--training", type=Path, help="the training module's folder, with runs/")
    args = parser.parse_args()
    if args.training:
        os.chdir(args.training)
    server.run("stdio")


if __name__ == "__main__":
    main()
