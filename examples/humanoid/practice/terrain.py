"""All terrain, walked as a human does: the stations of the example's arenas (`src/arenas`, written
by `--export` and read by `layouts.py`) instead of the agility course's own. Bars and tunnels,
which need a crouch, are left out.

    cargo run --release -- --export layouts.json --seeds 0..1000
    python -m training.gpu.train ../../examples/humanoid/practice/terrain.toml --robot ROBOT.json \\
        --name terrain-1 --resume runs/human-1/model.pt
"""

import math
import os
from typing import Any

import torch
from tensordict import TensorDict
from training.gpu.agility import BEYOND_M, STATIONS, tops
from training.gpu.places import AWAY
from training.gpu.robots import rotation
from training.gpu.stairs import LOOK_RAD

from practice import layouts
from practice.human import Human

LEFT_OUT = ("crouch",)
"""Gaits of stations that another practice teaches."""
AHEAD_M = 0.5
"""It aims at the point this far ahead on its path."""
NEAR_M = 0.3
"""Where a station begins for those that start right before it."""
SLOW = ("balance",)
"""Stations with this gait are walked, not run."""


class Terrain(Human):
    SLABS = layouts.BOXES

    def __init__(self, *args: Any, layouts_file: str, near: float = 0.25, **more: Any) -> None:
        """`layouts_file`: what `--export` wrote. `near`: the share that starts from standing right
        before its station."""
        every = layouts.load(os.path.expandvars(layouts_file))
        kept = {name: s for name, s in every.items() if s.gait not in LEFT_OUT}
        # The agility course's own first, in its order: the first is the sprint.
        self.STATIONS = tuple(
            [n for n in STATIONS if n in kept] + sorted(set(kept) - set(STATIONS))
        )
        self._layouts, self._near = [kept[name] for name in self.STATIONS], near
        super().__init__(*args, **more)

    def _prepare(self) -> None:
        super()._prepare()
        n, device = self.num_envs, self.device
        every = self._layouts = [
            layouts.Layouts(
                **{
                    k: v.to(device) if isinstance(v, torch.Tensor) else v
                    for k, v in vars(s).items()
                }
            )
            for s in self._layouts
        ]
        self._first = torch.tensor([0, *[len(s.level) for s in every]], device=device).cumsum(0)

        def joined(name: str) -> torch.Tensor:
            parts = [getattr(s, name) for s in every]
            if parts[0].dim() == 3 and name in ("void", "path"):
                # As many points for every station: the last one again, and no void as (0, 0).
                most = max(p.shape[1] for p in parts)
                last = 1.0 if name == "path" else 0.0
                parts = [
                    torch.cat([p, last * p[:, -1:].repeat(1, most - p.shape[1], 1)], 1)
                    for p in parts
                ]
            return torch.cat(parts)

        self._all = {
            k: joined(k) for k in ("at", "half", "quat", "obstacle", "void", "path", "length")
        }
        self._slow = torch.tensor([s.gait in SLOW for s in every], device=device)[self.station]
        self._void = torch.zeros(n, self._all["void"].shape[1], 2, device=device)
        self._path = torch.zeros(n, self._all["path"].shape[1], 2, device=device)
        self._obstacle = torch.zeros(n, self.SLABS, dtype=torch.bool, device=device)
        self._looking = False

    def _restart(self, mask: torch.Tensor) -> None:
        r, n, device = self.robots, self.num_envs, self.device

        def between(low: float, high: float) -> torch.Tensor:
            return low + (high - low) * torch.rand(n, device=device)

        if self.any_height:
            self.level.values = torch.where(mask, between(0, 1), self.level.values)
        pick = torch.zeros(n, dtype=torch.long, device=device)
        for i, station in enumerate(self._layouts):
            pick = torch.where(
                self.station == i, self._first[i] + station.near(self.level.values), pick
            )
        start = torch.where(torch.rand(n, device=device) < self._near, NEAR_M, between(0.5, 1.4))
        along = torch.stack([torch.zeros_like(start), start], 1)
        at, half, quat = (self._all[k][pick] for k in ("at", "half", "quat"))
        at = at + torch.cat([along, torch.zeros(n, 1, device=device)], 1)[:, None]
        at[..., 2] = torch.where(self._flat[:, None], AWAY, at[..., 2])
        void = self._all["void"][pick]
        void = torch.where(
            (void[..., 1:] > void[..., :1]) & ~self._flat[:, None, None],
            void + start[:, None, None],
            0.0,
        )
        path = self._all["path"][pick] + along.flip(1)[:, None]

        rows = mask[:, None, None]
        self._at = torch.where(rows, at, self._at)
        self._half = torch.where(rows, half, self._half)
        self._turn = torch.where(rows[..., None], rotation(quat), self._turn)
        self._obstacle = torch.where(mask[:, None], self._all["obstacle"][pick], self._obstacle)
        self._void = torch.where(rows, void, self._void)
        self._path = torch.where(rows, path, self._path)
        self._end = torch.where(mask, start + self._all["length"][pick], self._end)
        r.furnish(mask, at, quat, half)

        heading = torch.where(self._flat, between(-math.pi, math.pi), between(-0.3, 0.3))
        qpos = self._stand.repeat(n, 1)
        qpos[:, 0] = between(-0.2, 0.2)
        qpos[:, 3], qpos[:, 6] = torch.cos(heading / 2), torch.sin(heading / 2)
        qpos[:, r._q] += 0.05 * torch.randn(n, self.num_actions, device=device)
        qpos[:, r.head_q[0]] = torch.where(self._flat, between(-1.5, 1.5), between(-0.1, 0.1))
        qpos[:, r.head_q[1]] = LOOK_RAD + between(-0.05, 0.05)
        r.place(mask, qpos, 0.1 * torch.randn_like(r.qvel), qpos[:, r._q].clone())
        self._own = torch.where(mask[:, None], self._wishes(), self._own)
        for values in (self._last, self._before, self._fed, self._air):
            values.masked_fill_(mask[:, None], 0.0)
        for values in (self._flying, self._best_flight, self.episode_length_buf):
            values.masked_fill_(mask, 0)
        self._begin(mask)

    def _wishes(self) -> torch.Tensor:
        wish = super()._wishes()
        slow = 0.35 + 0.35 * torch.rand(self.num_envs, device=self.device)
        wish[:, 0] = torch.where(self._slow & ~self._flat, slow, wish[:, 0])
        return wish

    def _aim(self) -> None:
        """Towards the point a little ahead on the path."""
        r = self.robots
        ahead = (r.qpos[:, 1] + AHEAD_M)[:, None]
        along, aside = self._path.unbind(-1)
        i = ((along <= ahead).sum(1) - 1).clamp(0, along.shape[1] - 2)[:, None]
        a, b = along.gather(1, i), along.gather(1, i + 1)
        part = ((ahead - a) / (b - a).clamp(min=1e-3)).clamp(0, 1)
        goal = (aside.gather(1, i) * (1 - part) + aside.gather(1, i + 1) * part)[:, 0]
        wanted = torch.atan2(r.qpos[:, 0] - goal, torch.full_like(goal, AHEAD_M)).clamp(-0.9, 0.9)
        follow = (1.5 * (wanted - self._heading())).clamp(-0.75, 0.75)
        self._wish = self._own.clone()
        self._wish[:, 2] = torch.where(self._flat, self._own[:, 2], follow)

    def height(self, points: torch.Tensor) -> torch.Tensor:
        """Of what it can step on. The teacher also sees what is in its way."""
        at = self._at
        if not self._looking:
            at = at.clone()
            at[..., 2] = torch.where(self._obstacle, AWAY, at[..., 2])
        return tops(points, at, self._turn, self._half)

    def get_observations(self) -> TensorDict:
        self._looking = True
        obs = super().get_observations()
        self._looking = False
        return obs

    def success(self) -> torch.Tensor:
        return ~self._flat & (self.robots.qpos[:, 1] > self._end + BEYOND_M)
