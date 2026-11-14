"""A closed loop: the prototype's two-wheel rover driven by a fly on the kernel.

The fly is the Python `Fly` on the Rust core's fly, so this also measures what the
Python layer costs per tick.

The rover reports the speed of its own wheels (the fly's leg speed) and its tilt,
which stays level; it takes the fly's walking command for its wheels. Nothing else
is sensed, so whatever the fly does comes from the brain's own state and from the
feedback of its own movement. The question is what it does after the first few
seconds.
"""

import time

import numpy as np
from drosophila.brain import KernelBrain
from drosophila.fly import Fly, RoverBody
from drosophila.vocabulary import DNA02, DNG97, DNG100, MDN, Model, SimRover, Taste, Walk

from .measure import table

SECONDS = 60.0
TICK = 0.02


def drive(model: Model, name: str, *, kick: bool, urge: float = 0.0) -> list[object]:
    """Runs the loop for a minute and summarises it in 10 s stretches. `urge` is the
    walking drive, held throughout."""
    fly = Fly(model, seed=1)
    brain = fly.brain
    assert isinstance(brain, KernelBrain)
    rover = SimRover()
    fly.attach(RoverBody(rover))
    fly.warm_up(1.0)
    brain.kernel_seconds = 0.0

    walks: list[Walk] = []
    started = time.perf_counter()
    ticks = round(SECONDS / TICK)
    for tick in range(ticks):
        # With `kick`, one second of sugar at the start: something to set it going.
        # A sense holds its last sample until it is given another, so the sugar
        # has to be taken away again, not just no longer given.
        taste = Taste(sugar=150.0) if kick and tick < 50 else Taste()
        walks.append(fly.step(taste=taste, walk_drive=urge).walk)
    wall = time.perf_counter() - started
    forward = np.asarray([walk.forward for walk in walks])
    turn = np.asarray([walk.turn for walk in walks])
    stretch = round(10.0 / TICK)
    means = [
        f"{forward[start : start + stretch].mean():+.2f}, {turn[start : start + stretch].mean():+.2f}"
        for start in range(0, ticks, stretch)
    ]
    spikes = sum(brain.spikes(cells) for cells in (DNG100, DNG97, DNA02, MDN))
    overhead = 1.0 - brain.kernel_seconds / wall
    return [
        name
        + (", sugar for the first second" if kick else "")
        + (f", walking drive {urge:g}" if urge else ""),
        *means,
        f"{spikes:,.0f}",
        f"{SECONDS / wall:.1f}",
        f"{overhead:.0%}",
        f"{(wall - brain.kernel_seconds) / ticks * 1000:.2f}",
    ]


def run() -> None:
    header = ["Model"]
    header += [f"{start} to {start + 10} s: forward, turn" for start in range(0, 60, 10)]
    header += [
        "Spikes of the walking and steering neurons",
        "Times real time",
        "Share of time outside the kernel",
        "Python per tick, ms",
    ]
    body = [
        drive(Model.settled(), "settled", kick=False),
        drive(Model.settled(), "settled", kick=True),
        drive(Model.settled(), "settled", kick=True, urge=0.5),
        drive(Model.shiu(), "shiu", kick=True),
    ]
    print(
        f"{SECONDS:g} s of fly time in ticks of 20 ms, seed 1. Forward and turn are means, -1 to 1.\n"
    )
    print(table(header, body))
