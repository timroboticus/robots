"""Picking a block up from a table and holding it up: `TablePick` of the training module (ADR 0034),
with tries that begin with the block already between the pads of a hand, so that lifting is learnt
before reaching (a reverse curriculum).

The teacher knows where the block and the table are from the simulator, not from the camera.

task = "practice.pickup:Pickup"
"""

from typing import Any

import torch
from training.gpu import preflight
from training.gpu.robots import rotation
from training.gpu.table import IN_M, TablePick, width_m, yaw_quat

BELOW_M = 0.05
"""In a try that begins gripped, the table's top is this far below the middle of the pads, or more."""
LOWER_M = 0.03
AHEAD_M = (0.27, 0.6)
"""How far ahead of the trunk a hand may hold the block at the start."""
CLEAR_M = 0.2
"""From the trunk to the table's near edge, at least."""
TALLEST_M = 0.045
"""Half the height of a block that begins gripped: taller ones would stand in the table."""
LEVEL = 0.2
"""How far the jaws' closing direction may be from level."""


class Pickup(TablePick):
    """`gripped` is the share of tries that begin with the block in a hand, just above the table.
    With `arms_peak`, the arms may give their peak torque, as they do in robots-gym while an
    operator holds them."""

    def __init__(
        self,
        robot: dict[str, Any],
        num_envs: int,
        gripped: float = 0.5,
        arms_peak: bool = True,
        **settings: Any,
    ) -> None:
        self._share, self._bank = 0.0, None
        super().__init__(robot, num_envs, **settings)
        r = self.robots
        if arms_peak:
            most = r.physics.own("actuator_forcerange")
            for i in self._arm.tolist():
                joint = r.joints[i]
                peak = joint.get("peak_torque_nm") or joint["torque_limit_nm"]
                peak *= joint["gear_efficiency"]
                most[:, i, 0], most[:, i, 1] = -peak, peak
            r._most = most.clone()
        self._bank = self._holds()
        self._share = gripped
        self._restart(preflight.everyone(self))
        r.forward()
        self._frames = self._row()[:, None].repeat(1, self._frames.shape[1], 1)

    def _arms_out(self, n: int) -> tuple[torch.Tensor, torch.Tensor]:
        """Random poses with one arm held out ahead, and which hand that is."""
        r, device = self.robots, self.device
        u = torch.rand(n, 5, device=device)
        left = torch.stack(
            [-(0.1 + 1.3 * u[:, 0]), 0.5 * u[:, 1] - 0.1, 0.7 * (2 * u[:, 2] - 1),
             0.1 + 1.4 * u[:, 3], 0.78 * (2 * u[:, 4] - 1)], 1,
        )  # fmt: skip
        side = torch.randint(0, 2, (n,), device=device)
        ours = self._arm[:5]
        theirs = torch.as_tensor(r.mirror, device=device)[ours]
        mirrored = left * r.mirror_sign[ours]
        pose = r.start[self._arm].repeat(n, 1)
        # The right arm's joints come after the left's, in the same order.
        assert theirs.tolist() == self._arm[5:].tolist()
        pose[:, :5] = torch.where(side[:, None] == 0, left, pose[:, :5])
        pose[:, 5:] = torch.where(side[:, None] == 1, mirrored, pose[:, 5:])
        return pose.clamp(self._arm_low, self._arm_high), side

    def _holds(self, rounds: int = 6) -> dict[str, torch.Tensor]:
        """Poses in which a hand can hold a block that stands upright over a table without anything
        touching the table or the robot itself: tried here, with the largest table."""
        r, n, device = self.robots, self.num_envs, self.device
        everyone = preflight.everyone(self)
        which = torch.arange(n, device=device)
        found: dict[str, list[torch.Tensor]] = {}
        for _ in range(rounds):
            pose, side = self._arms_out(n)
            qpos = self._stand.repeat(n, 1)
            qpos[:, r._q[self._arm]] = pose
            r.place(everyone, qpos, 0 * r.qvel, qpos[:, r._q].clone())
            r.forward()
            pads = r.geom_pos[:, self._pads][which, side]
            fixed, moving = pads[:, 0], pads[:, 1]
            quat = r.physics.state("geom_xquat")[which, self._pads[side, 0]]
            # The pad is thin along its own z: that is the way the jaw closes.
            normal = rotation(quat)[:, :, 2]
            normal = normal * torch.sign((normal * (moving - fixed)).sum(1, keepdim=True))
            ahead = fixed[:, 1]
            top = fixed[:, 2] - BELOW_M
            near = (ahead - IN_M[1]).clamp(min=CLEAR_M)
            deep = 0.4
            at = torch.stack([0 * top, near + deep, top / 2], 1)[:, None]
            half = torch.stack([0 * top + 0.6, 0 * top + deep, top / 2], 1)[:, None]
            r.furnish(everyone, at, yaw_quat(0 * top)[:, None], half)
            r.forward()
            good = (
                (normal[:, 2].abs() < LEVEL)
                & (ahead > AHEAD_M[0])
                & (ahead < AHEAD_M[1])
                & (top > 0.4)
                & (top < 0.9)
                & (r.touches(boxes=True) == 0)
                & (r.touches(boxes=False) == 0)
            )
            local = fixed - qpos[:, :3]
            for name, value in (
                ("pose", pose), ("side", side), ("fixed", local), ("normal", normal),
            ):  # fmt: skip
                found.setdefault(name, []).append(value[good])
        bank = {name: torch.cat(values) for name, values in found.items()}
        if not len(bank["pose"]):
            raise ValueError("no pose holds a block over a table")
        return bank

    def _restart(self, mask: torch.Tensor) -> None:
        super()._restart(mask)
        if not self._bank or not self._share:
            return
        chosen = mask & (torch.rand(self.num_envs, device=self.device) < self._share)
        if chosen.any():
            self._begin_gripped(chosen)

    def _begin_gripped(self, mask: torch.Tensor) -> None:
        """The robots in `mask` begin with the block between the pads of a hand, over a table that
        stands straight in front of them."""
        r, n, device = self.robots, self.num_envs, self.device
        bank = self._bank
        assert bank is not None
        u = lambda: torch.rand(n, device=device)  # noqa: E731
        pick = torch.randint(0, len(bank["pose"]), (n,), device=device)
        pose, side = bank["pose"][pick], bank["side"][pick]
        heading = 2 * torch.atan2(r.qpos[:, 6], r.qpos[:, 3])
        cos, sin = torch.cos(heading), torch.sin(heading)

        def turned(v: torch.Tensor) -> torch.Tensor:
            return torch.stack([cos * v[:, 0] - sin * v[:, 1], sin * v[:, 0] + cos * v[:, 1]], 1)

        fixed = torch.cat([turned(bank["fixed"][pick]), bank["fixed"][pick][:, 2:]], 1)
        fixed = fixed + r.qpos[:, :3]
        normal = torch.nn.functional.normalize(turned(bank["normal"][pick]), dim=1)
        half = self._block_half.clone()
        half[:, 2].clamp_(max=TALLEST_M)
        # The pad's middle is a millimetre under its face.
        middle = fixed[:, :2] + normal * (half[:, :1] + 0.001)
        block = torch.cat([middle, fixed[:, 2:]], 1)
        block_yaw = torch.atan2(normal[:, 1], normal[:, 0])

        which = torch.arange(n, device=device)
        gripper = self._grippers[side]
        low, high = self._jaw_low[side], self._jaw_high[side]
        lo, hi = low.clone(), high.clone()
        for _ in range(20):
            jaw = (lo + hi) / 2
            below = width_m(gripper, jaw) < 2 * half[:, 0] - 0.001
            lo, hi = torch.where(below, jaw, lo), torch.where(below, hi, jaw)
        jaws = torch.zeros(n, 2, device=device)
        jaws[which, side] = (lo + hi) / 2

        front = torch.stack([-sin, cos], 1)
        ahead = (bank["fixed"][pick][:, 1]).clamp(min=AHEAD_M[0])
        inward = IN_M[0] + (IN_M[1] - IN_M[0]) * u()
        inward = torch.minimum(inward, ahead - CLEAR_M)
        top = fixed[:, 2] - BELOW_M - LOWER_M * u()
        across, deep = self._table[:, 4], self._table[:, 5]
        table_at = middle + front * (deep - inward)[:, None]
        table = torch.stack([table_at[:, 0], table_at[:, 1], heading, top, across, deep], 1)
        chosen = mask[:, None]
        self._table = torch.where(chosen, table, self._table)
        self._block_half = torch.where(chosen, half, self._block_half)
        r.shape_things(mask, half[:, None])
        at = torch.cat([table_at, (top / 2)[:, None]], 1)[:, None]
        size = torch.stack([across, deep, top / 2], 1)[:, None]
        r.furnish(mask, at, yaw_quat(heading)[:, None], size)
        rest = torch.cat([middle, (top + half[:, 2] + 0.002)[:, None]], 1)
        self._rest = torch.where(chosen, rest, self._rest)

        q = r.thing_q[0]
        place = torch.cat([block, yaw_quat(block_yaw)], 1)
        r.qpos[:, q : q + 7] = torch.where(chosen, place, r.qpos[:, q : q + 7])
        arm_q = r._q[self._arm]
        r.qpos[:, arm_q] = torch.where(chosen, pose, r.qpos[:, arm_q])
        r.qvel[:, r._v[self._arm]] = torch.where(chosen, 0.0, r.qvel[:, r._v[self._arm]])
        r.qpos[:, r.hand_q] = torch.where(chosen, jaws, r.qpos[:, r.hand_q])
        self._arm_at = torch.where(chosen, pose, self._arm_at)
        r.target[:, self._arm] = self._arm_at
        self._jaw_at = torch.where(chosen, jaws, self._jaw_at)
        r.hand_target.copy_(self._jaw_at)
        # What it said last holds the block: zeros would open the hand at once.
        act = torch.zeros_like(self._act)
        act[:, 3:13] = ((pose - r.start[self._arm]) / self.ARM_REACH).clamp(-1, 1)
        act[which, 13 + side] = -1.0
        self._act = torch.where(chosen, act, self._act)
        r.physics.restart(mask)

    ARM_REACH = 1.5
    """`table.ARM_REACH_RAD`."""
