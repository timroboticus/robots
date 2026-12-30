# lab-mcp

The training module's lab (`training.lab`: runs on record, the Rust exam on fixed seeds, the results table, the
best network) as tools for an AI agent, over the Model Context Protocol on stdio. It is optional and has no logic
of its own: each tool is one call into the library, so the command line `go-task lab` does the same. It is not
part of any module or of the image.

| Tool | What it gives |
| --- | --- |
| `list_runs` | every run with a `lab.json`: start, parent, code, machine |
| `run_status(run)` | newest snapshot and its age, end of the log, latest results |
| `examine(network, seeds, first)` | examines a network file (`selection` or `held-out`; the first 20 by default) and returns its line |
| `results(seeds, last)` | the results table |
| `compare(old, new)` | seeds that only one of two results passed, with verdicts |
| `story(result, seed)` | what happened in one try |
| `study(name)` | what a study's runs measured: each run's exams, each against the baseline, what to be careful about |
| `theories` | what the reports think so far, each theory with its state and what is behind it |
| `best` | the best network on the held-out seeds |
| `window(network, seed)` | opens a window on one try, counted as the exam counts |
| `clip(network, seed, around, start, end, views, frames, film)` | pictures of one try for a reader that cannot watch a window: the files of PNG sheets, the story, and whether that is the story of the exam on record |
| `clear_clips` | deletes every recording |

Naming the best (`lab promote`) is left to the command line on purpose: a person decides that.

## Start

It needs the training module's Python with the `mcp` package beside it, and runs in the training module's folder
(where `runs/` is). From the root:

```sh
uv run --project modules/training --extra cpu --with 'mcp>=2,<3' python tools/lab-mcp/server.py --training modules/training
```

`$ROBOTS_LAB`, `$ROBOTS_EXAM`, `$ROBOTS_ROOT` and `$ROBOTS_SSH` mean what they mean for `go-task lab` (training's
README). An exam of 20 seeds takes about two minutes on 6 threads; the tool answers when it is done.

## Register it with a client

A client that reads a JSON list of servers (the usual `mcpServers` form) gets, in its own settings file, outside
this project:

```json
{
  "mcpServers": {
    "robots-lab": {
      "command": "uv",
      "args": ["run", "--project", "/path/to/robots/modules/training", "--extra", "cpu", "--with", "mcp>=2,<3",
               "python", "/path/to/robots/tools/lab-mcp/server.py", "--training", "/path/to/robots/modules/training"]
    }
  }
}
```

A client with a command for it takes the same command line, for example
`CLIENT mcp add robots-lab -- uv run ... server.py --training ...`.
