"""API prototype: a Fly with a parametrized brain; functions are registered on it.

    fly = Fly(model=Model.strandbeest())

    @fly.sense.tilt
    def read_tilt() -> Tilt: ...

    @fly.act.walk(limit=0.6)
    def drive(command: Walk) -> None: ...

    fly.run(seconds=60)

Every fly feature is a typed slot on `fly.sense` or `fly.act`. A slot with
nothing registered is inactive, so any subset of features can be used alone.

Ways to supply a sense (all end up in the same slot):
    @fly.sense.tilt                    polled every tick
    @fly.sense.camera(every_ms=200)    polled at its own period
    fly.sense.tilt.push(value)         pushed from any thread, whenever data arrives
    fly.step(tilt=value)               passed directly for one tick
The most recent sample is held until replaced. When a slot has both a pushed
sample and a polled function, the pushed sample wins for that tick and the
function is not called.

Ways to consume an action:
    @fly.act.walk                      called every tick with the new value
    @fly.act.walk(limit=0.6, deadband=0.05)
    @fly.act.escape                    event: called with no arguments when it fires
    fly.act.walk.value                 latest value, unshaped
    out = fly.step(); out.walk         returned from each tick

Ways to drive the loop:
    fly.run(seconds, realtime=...)     the fly owns the loop
    fly.step(...)                      the caller owns it (simulators, ROS timers, tests)
`run` is a loop over `step`, so both behave identically.

Also here:
    fly.sense.add(channel)             user-defined channels
    fly.attach(body)                   register an object's methods by channel name
    fly.wire(config, devices)          register from a YAML-shaped mapping
    fly.stop()                         end `run` from any thread; sinks get rest values
    fly.describe()                     what is connected, to which neurons, on what evidence

Threading: `push` and `stop` are safe from any thread. Polled functions and
action callbacks always run on the thread that calls `step` or `run`.
"""

from __future__ import annotations

import threading
from collections.abc import Callable, Iterator, Mapping
from dataclasses import dataclass, field
from typing import Any, overload

from . import core
from .core import (
    Image,
    LegSpeed,
    Looming,
    Model,
    OpticFlow,
    SmallTarget,
    Taste,
    Tilt,
    Walk,
)

type Source[T] = Callable[
    [], T | None
]  # returns a new sample, or None for "nothing new"
type Sink = Callable[..., None]


class SenseSlot[T]:
    def __init__(self, sense: core.Sense[T]) -> None:
        self.sense = sense
        self._source: Source[T] | None = None
        self._every_ms = core.TICK_MS
        self._due_ms = 0.0
        self._pushed: T | None = None
        self._lock = threading.Lock()

    @overload
    def __call__(self, source: Source[T]) -> Source[T]: ...
    @overload
    def __call__(
        self, *, every_ms: float = ...
    ) -> Callable[[Source[T]], Source[T]]: ...
    def __call__(
        self, source: Source[T] | None = None, *, every_ms: float = core.TICK_MS
    ) -> Any:
        """Register the function the fly polls. One per slot; a second replaces the first."""

        def register(fn: Source[T]) -> Source[T]:
            self._source, self._every_ms = fn, every_ms
            return fn

        return register if source is None else register(source)

    def push(self, value: T) -> None:
        """Hand over a sample from any thread. Applied on the next tick, then held."""
        with self._lock:
            self._pushed = value

    @property
    def connected(self) -> bool:
        return self._source is not None or self._pushed is not None

    def take(self, now_ms: float) -> T | None:
        with self._lock:
            value, self._pushed = self._pushed, None
        if value is None and self._source is not None and now_ms >= self._due_ms:
            self._due_ms = now_ms + self._every_ms
            value = self._source()
        return value


class ActionSlot[T]:
    def __init__(self, action: core.Action[T]) -> None:
        self.action = action
        self.value: T = action.rest
        self._sinks: list[tuple[Sink, float | None, float]] = []

    @overload
    def __call__(self, sink: Sink) -> Sink: ...
    @overload
    def __call__(
        self, *, limit: float | None = ..., deadband: float = ...
    ) -> Callable[[Sink], Sink]: ...
    def __call__(
        self,
        sink: Sink | None = None,
        *,
        limit: float | None = None,
        deadband: float = 0.0,
    ) -> Any:
        """Register a callback. Several are allowed; each has its own limit and dead band."""

        def register(fn: Sink) -> Sink:
            self._sinks.append((fn, limit, deadband))
            return fn

        return register if sink is None else register(sink)

    @property
    def connected(self) -> bool:
        return bool(self._sinks)

    def emit(self, value: T) -> None:
        self.value = value
        for sink, limit, deadband in self._sinks:
            self.action.deliver(sink, _shape(value, limit, deadband))


def _shape(value: Any, limit: float | None, deadband: float) -> Any:
    """Dead band then clamp, on the numeric parts of a value."""

    def f(x: float) -> float:
        if abs(x) < deadband:
            return 0.0
        return x if limit is None else max(-limit, min(limit, x))

    if isinstance(value, Walk):
        return Walk(f(value.forward), f(value.turn))
    if isinstance(value, float):
        return f(value)
    return value


class Senses:
    """Built-in senses as typed attributes; `add` for user-defined ones."""

    def __init__(self) -> None:
        self._slots: dict[str, SenseSlot[Any]] = {}
        self.camera: SenseSlot[Image] = self.add(core.CAMERA)
        self.optic_flow: SenseSlot[OpticFlow] = self.add(core.OPTIC_FLOW)
        self.looming: SenseSlot[Looming] = self.add(core.LOOMING)
        self.small_target: SenseSlot[SmallTarget] = self.add(core.SMALL_TARGET)
        self.tilt: SenseSlot[Tilt] = self.add(core.TILT)
        self.leg_speed: SenseSlot[LegSpeed] = self.add(core.LEG_SPEED)
        self.taste: SenseSlot[Taste] = self.add(core.TASTE)

    def add[T](self, sense: core.Sense[T]) -> SenseSlot[T]:
        """Add a channel and return its slot. Keep the return value: it is typed,
        where a lookup by name (`fly.sense["range"]`) is not."""
        if sense.name in self._slots:
            raise ValueError(f"sense {sense.name!r} already exists")
        slot = self._slots[sense.name] = SenseSlot(sense)
        return slot

    def __getitem__(self, name: str) -> SenseSlot[Any]:
        return self._slots[name]

    def __iter__(self) -> Iterator[SenseSlot[Any]]:
        return iter(self._slots.values())


class Acts:
    """Built-in actions as typed attributes; `add` for user-defined ones."""

    def __init__(self) -> None:
        self._slots: dict[str, ActionSlot[Any]] = {}
        self.walk: ActionSlot[Walk] = self.add(core.WALK)
        self.escape: ActionSlot[bool] = self.add(core.ESCAPE)
        self.feed: ActionSlot[float] = self.add(core.FEED)
        self.body_map: ActionSlot[dict[str, float]] = self.add(core.BODY_MAP)

    def add[T](self, action: core.Action[T]) -> ActionSlot[T]:
        if action.name in self._slots:
            raise ValueError(f"action {action.name!r} already exists")
        slot = self._slots[action.name] = ActionSlot(action)
        return slot

    def __getitem__(self, name: str) -> ActionSlot[Any]:
        return self._slots[name]

    def __iter__(self) -> Iterator[ActionSlot[Any]]:
        return iter(self._slots.values())


@dataclass(frozen=True)
class Actions:
    """Everything the fly decoded in one tick."""

    time_ms: float = 0.0
    walk: Walk = Walk()
    escape: bool = False
    feed: float = 0.0
    body_map: dict[str, float] = field(default_factory=dict)
    custom: dict[str, Any] = field(
        default_factory=dict
    )  # user-defined actions, by name


class Fly:
    def __init__(
        self, model: Model | None = None, *, brain: core.Brain | None = None
    ) -> None:
        """Pass `model` for the usual case. Pass `brain` to supply one built
        elsewhere (another kernel, a shared or checkpointed brain)."""
        if model is not None and brain is not None:
            raise ValueError("pass model or brain, not both")
        self.brain = brain or core.Brain(model)
        self.sense = Senses()
        self.act = Acts()
        self._stop = threading.Event()

    # ---- the loop --------------------------------------------------------

    def step(
        self,
        *,
        camera: Image | None = None,
        optic_flow: OpticFlow | None = None,
        looming: Looming | None = None,
        small_target: SmallTarget | None = None,
        tilt: Tilt | None = None,
        leg_speed: LegSpeed | None = None,
        taste: Taste | None = None,
        **custom: Any,
    ) -> Actions:
        """One tick: take samples, advance 20 ms of fly time, emit and return actions."""
        given = dict(
            camera=camera,
            optic_flow=optic_flow,
            looming=looming,
            small_target=small_target,
            tilt=tilt,
            leg_speed=leg_speed,
            taste=taste,
            **custom,
        )
        for name, value in given.items():
            if value is not None:
                self.sense[name].push(value)

        for slot in self.sense:
            value = slot.take(self.brain.time_ms)
            if value is not None:
                slot.sense.encode(self.brain, value)
        self.brain.advance()
        for slot in self.act:
            slot.emit(slot.action.decode(self.brain))
        return self._actions()

    def run(self, seconds: float, *, realtime: bool = False) -> Actions:
        """Step until the time is up or `stop()` is called, then put every action at rest."""
        self._stop.clear()
        try:
            for _ in core.ticks(seconds, realtime=realtime):
                if self._stop.is_set():
                    break
                self.step()
        finally:
            for slot in self.act:
                slot.emit(slot.action.rest)
        return self._actions()

    def stop(self) -> None:
        """Emergency stop. Safe from any thread or from inside a callback."""
        self._stop.set()

    def _actions(self) -> Actions:
        values = {slot.action.name: slot.value for slot in self.act}
        builtin = {name: values.pop(name) for name in core.ACTIONS}
        return Actions(time_ms=self.brain.time_ms, **builtin, custom=values)

    # ---- other ways to register -----------------------------------------

    def attach(self, body: object) -> list[str]:
        """Register every method of `body` named after a channel. Returns the names found."""
        found = []
        slots: list[tuple[Any, str]] = [(s, s.sense.name) for s in self.sense]
        slots += [(s, s.action.name) for s in self.act]
        for slot, name in slots:
            method = getattr(body, name, None)
            if callable(method):
                slot(method)
                found.append(name)
        return found

    def wire(self, config: Mapping[str, Any], devices: Mapping[str, object]) -> None:
        """Register from a YAML-shaped mapping. Endpoints are "device.method";
        remaining keys are the same options the decorators take."""

        def endpoint(path: str) -> Callable[..., Any]:
            device, method = path.split(".")
            return getattr(devices[device], method)

        for row in config.get("senses", []):
            row = dict(row)
            slot, source = self.sense[row.pop("sense")], endpoint(row.pop("from"))
            slot(**row)(source)
        for row in config.get("actions", []):
            row = dict(row)
            slot, sink = self.act[row.pop("action")], endpoint(row.pop("to"))
            slot(**row)(sink)

    # ---- introspection ---------------------------------------------------

    @property
    def connected(self) -> list[str]:
        return [s.sense.name for s in self.sense if s.connected] + [
            s.action.name for s in self.act if s.connected
        ]

    def describe(self) -> str:
        """One line per channel: connected or not, its neurons, and the evidence for it."""
        rows = [("sense", s.sense, s.connected) for s in self.sense]
        rows += [("act", s.action, s.connected) for s in self.act]
        return "\n".join(
            f"{'*' if on else ' '} {kind:5} {ch.name:13} {', '.join(p.name for p in ch.populations)}"
            f"  [{ch.evidence.name.lower()}]"
            for kind, ch, on in rows
        )


# --------------------------------------------------------------------------
# Examples
# --------------------------------------------------------------------------


def _encode_range(brain: core.Brain, metres: float) -> None:
    """Range rate as apparent angular expansion (research doc section 9). Stub."""
    core.LOOMING.encode(brain, Looming())


# A user-defined channel: a sensor the fly does not have, routed to real cells.
RANGE = core.Sense(
    "range",
    float,
    (core.LPLC2, core.LC4),
    core.Evidence.PROPOSED,
    "Ultrasonic or lidar range, as looming.",
    _encode_range,
)


def demo_decorators() -> None:
    rover = core.SimRover()
    fly = Fly(Model.strandbeest())

    @fly.sense.camera(every_ms=200)
    def read_frame() -> Image | None:
        return rover.read_frame()

    @fly.sense.leg_speed
    def read_speed() -> LegSpeed:
        return LegSpeed(*rover.read_wheels())

    range_sense = fly.sense.add(RANGE)

    @range_sense
    def read_range() -> float:
        return 2.0

    @fly.act.walk(limit=0.6, deadband=0.05)
    def drive(command: Walk) -> None:
        rover.set_wheels(*command.wheels())

    fly.act.escape(rover.jump)

    # Tilt arrives on its own thread, as it would from a 100 Hz telemetry socket.
    def imu_thread() -> None:
        for _ in range(100):
            fly.sense.tilt.push(Tilt(*rover.read_imu()))

    thread = threading.Thread(target=imu_thread)
    thread.start()
    fly.run(seconds=1)
    thread.join()
    print(fly.describe())


def demo_step() -> None:
    """The caller owns the loop: lockstep with a simulator, or one ROS timer callback per step."""
    rover = core.SimRover()
    fly = Fly(Model.strandbeest())
    out = Actions()
    for _ in core.ticks(seconds=1):
        out = fly.step(
            tilt=Tilt(*rover.read_imu()), leg_speed=LegSpeed(*rover.read_wheels())
        )
        rover.set_wheels(*out.walk.wheels())
    print("step:", out)


def demo_isolation() -> None:
    """One feature alone: hold sugar, read feeding."""
    fly = Fly()
    fly.sense.taste.push(Taste(sugar=100.0))
    out = fly.run(seconds=1)
    print("feed after 1 s of sugar:", out.feed)


class RoverBody:
    """For `attach`: methods named after channels."""

    def __init__(self, rover: core.SimRover) -> None:
        self.rover = rover

    def tilt(self) -> Tilt:
        return Tilt(*self.rover.read_imu())

    def leg_speed(self) -> LegSpeed:
        return LegSpeed(*self.rover.read_wheels())

    def walk(self, command: Walk) -> None:
        self.rover.set_wheels(*command.wheels())

    def escape(self) -> None:
        self.rover.jump()


# What a rover.yaml would contain.
ROVER = {
    "senses": [
        {"sense": "tilt", "from": "rover.tilt"},
        {"sense": "leg_speed", "from": "rover.leg_speed", "every_ms": 40},
    ],
    "actions": [
        {"action": "walk", "to": "rover.walk", "limit": 0.6, "deadband": 0.05},
        {"action": "escape", "to": "rover.escape"},
    ],
}


def demo_attach_and_wire() -> None:
    body = RoverBody(core.SimRover())

    fly = Fly(Model.strandbeest())
    print("attach:", fly.attach(body))

    fly = Fly(Model.strandbeest())
    fly.wire(ROVER, devices={"rover": body})
    fly.run(seconds=1)
    print("wire:", fly.connected)


if __name__ == "__main__":
    demo_decorators()
    demo_step()
    demo_isolation()
    demo_attach_and_wire()
