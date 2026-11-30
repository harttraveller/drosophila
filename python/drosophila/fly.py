"""A Fly with a parametrized brain; functions are registered on it.

    fly = Fly(Model.shiu())

    @fly.sense.touch
    def read_bumpers() -> Touch: ...

    @fly.act.walk(limit=0.6)
    def drive(command: Walk) -> None: ...

    fly.warm_up()
    fly.run(seconds=60)

Every fly feature is a typed slot on `fly.sense` or `fly.act`. A slot with
nothing registered is inactive, so any subset of features can be used alone.

Ways to supply a sense (all end up in the same slot):
    @fly.sense.tilt                       polled every tick
    @fly.sense.camera(every_ms=200)       polled at its own period
    @fly.sense.touch(timeout_ms=500)      dropped, and reported lost, if it goes quiet
    fly.sense.tilt.push(value)            pushed from any thread, whenever data arrives
    fly.sense.tilt(aggregate="mean")      pushed samples are averaged over the tick
    fly.step(tilt=value)                  passed directly for one tick
    fly.sense.touch.gain = 0.15           scale a sense the fly is causing itself
The most recent sample is held until replaced. Senses that share neurons add.

Ways to consume an action:
    @fly.act.walk                         called every tick with the new value
    @fly.act.walk(limit=0.6, deadband=0.05, slew=2.0, every_ms=40)
    @fly.act.escape                       event: called with no arguments when it fires
    fly.act.escape.veto(500)              no escape for the next 500 ms
    fly.act.walk.value                    latest value, unshaped
    out = fly.step(); out.walk            returned from each tick

Ways to drive the loop:
    fly.warm_up(seconds)                  settle, then take rest levels; actuators stay off
    fly.run(seconds, realtime=...)        the fly owns the loop
    fly.step(...)                         the caller owns it (simulators, ROS timers, tests)
`run` is a loop over `step`, so both behave identically.

Also here:
    Fly(model, condition=...)             run as a named control (blank input, crossed sides, ...)
    Fly(brain=ScriptedBrain())            test decoders and plumbing without a kernel
    fly.sense.add(sense)                  a user-defined sense: channel values, or a function over neurons
    fly.act.add(action)                   a user-defined action: from actuator channels, or a decoder over neurons
    fly.attach(body)                      register an object's methods by channel name
    fly.wire(config, devices)             register from a YAML-shaped mapping
    fly.reset(seed)                       back to time zero; registrations are kept
    fly.checkpoint() / fly.restore(state)
    fly.record() / fly.replay(recording)  every sample that went in, and the same run again
    fly.stop()                            end `run` from any thread; sinks get rest values
    fly.describe()                        what is connected, to which neurons, on what evidence
    fly.engineered()                      every hand-set part between the user and the connectome

Threading: `push` and `stop` are safe from any thread. Polled functions and
action callbacks always run on the thread that calls `step` or `run`.

Where the work is done: a `Fly` made from a model runs on the Rust core's fly
(`drosophila.rs.Fly`) under the literature harness. The built-in senses hand it
channel values and the built-in actions read its actuator channels, so which
neurons they touch is the harness's data and not this module's code. The slots,
options, callbacks and pacing here are conveniences around that one call per tick.
"""

from __future__ import annotations

import copy
import dataclasses
import math
import threading
from collections.abc import Callable, Iterator, Mapping
from dataclasses import dataclass, field
from typing import Any, overload

from drosophila import vocabulary as core
from drosophila.brain import KernelBrain
from drosophila.literal import Aggregate
from drosophila.vocabulary import (
    Condition,
    Image,
    LegSpeed,
    Looming,
    Model,
    OpticFlow,
    SmallTarget,
    Smell,
    Taste,
    Tilt,
    Touch,
    Walk,
)

type Source[T] = Callable[[], T | None]  # returns a new sample, or None for "nothing new"
type Sink = Callable[..., None]


def _average(samples: list[Any]) -> Any:
    """Mean of numbers, field by field for dataclasses of numbers; else the latest."""
    first = samples[0]
    if isinstance(first, (int, float)) and not isinstance(first, bool):
        return sum(samples) / len(samples)
    if dataclasses.is_dataclass(first) and not isinstance(first, type):
        fields = dataclasses.fields(first)
        if all(
            isinstance(getattr(first, f.name), (int, float))
            or dataclasses.is_dataclass(getattr(first, f.name))
            for f in fields
        ):
            return type(first)(**{
                f.name: _average([getattr(s, f.name) for s in samples]) for f in fields
            })
    return samples[-1]


class SenseSlot[T]:
    def __init__(self, sense: core.Sense[T]) -> None:
        self.sense = sense
        self.gain = 1.0  # lower it while the fly's own movement causes this sensation
        self.lost = False  # set when `timeout_ms` passes with no sample
        self._source: Source[T] | None = None
        self._every_ms = core.TICK_MS
        self._timeout_ms: float | None = None
        self._mean = False
        self._pushed: list[T] = []
        self._lock = threading.Lock()
        self.clear()

    @overload
    def __call__(self, source: Source[T]) -> Source[T]: ...
    @overload
    def __call__(
        self,
        *,
        every_ms: float = ...,
        timeout_ms: float | None = ...,
        aggregate: Aggregate = ...,
    ) -> Callable[[Source[T]], Source[T]]: ...
    def __call__(
        self,
        source: Source[T] | None = None,
        *,
        every_ms: float = core.TICK_MS,
        timeout_ms: float | None = None,
        aggregate: Aggregate = "last",
    ) -> Any:
        """Register the function the fly polls (one per slot), or set options
        for pushed samples with `fly.sense.tilt(aggregate="mean")`.

        timeout_ms  after this long without a sample the held value is dropped
                    and the slot reports `lost`, instead of holding it forever.
        aggregate   "mean" averages the samples pushed during a tick. Holding
                    only the last one throws away a faster sensor's readings.
        """
        self._every_ms, self._timeout_ms = every_ms, timeout_ms
        self._mean = aggregate == "mean"

        def register(fn: Source[T]) -> Source[T]:
            self._source = fn
            return fn

        return register if source is None else register(source)

    def push(self, value: T) -> None:
        """Hand over a sample from any thread. Applied on the next tick, then held."""
        with self._lock:
            if self._mean:
                self._pushed.append(value)
            else:
                self._pushed = [value]

    @property
    def connected(self) -> bool:
        return self._source is not None or self._held is not None or bool(self._pushed)

    def take(self, now_ms: float, *, poll: bool = True) -> T | None:
        with self._lock:
            samples, self._pushed = self._pushed, []
        if samples:
            return _average(samples) if self._mean else samples[-1]
        if poll and self._source is not None and now_ms >= self._due_ms:
            self._due_ms = now_ms + self._every_ms
            return self._source()
        return None

    def clear(self) -> None:
        """Forget samples and timing. The registered function and options stay."""
        with self._lock:
            self._pushed = []
        self.lost = False
        self._due_ms = 0.0
        self._seen_ms: float | None = None
        self._held: T | None = None  # the value now applied to the brain
        self._held_gain = 1.0
        self._first: T | None = None  # for Condition.FROZEN_INPUT


@dataclass
class _Sink:
    fn: Sink
    limit: float | None
    deadband: float
    slew: float | None  # largest change per second
    every_ms: float
    due_ms: float = 0.0
    last: Any = None


class ActionSlot[T]:
    def __init__(self, action: core.Action[T], brain: core.Brain) -> None:
        if (action.read is None) == (action.decoder is None):
            raise ValueError(f"action {action.name!r} needs either `read` or `decoder`, not both")
        self.action = action
        self._brain = brain
        # This fly's own readout state, for an action written as a decoder over
        # populations. An action read from actuator channels has none here: the
        # harness keeps it.
        self.decoder = action.decoder() if action.decoder is not None else None
        self.value: T = action.rest
        self._sinks: list[_Sink] = []

    def read(self) -> T:
        """The action's value after the tick the brain has just run."""
        if self.action.read is not None:
            return self.action.read(self._brain.actuators)
        assert self.decoder is not None
        return self.decoder.step(self._brain, core.TICK_MS)

    @overload
    def __call__(self, sink: Sink) -> Sink: ...
    @overload
    def __call__(
        self,
        *,
        limit: float | None = ...,
        deadband: float = ...,
        slew: float | None = ...,
        every_ms: float = ...,
    ) -> Callable[[Sink], Sink]: ...
    def __call__(
        self,
        sink: Sink | None = None,
        *,
        limit: float | None = None,
        deadband: float = 0.0,
        slew: float | None = None,
        every_ms: float = core.TICK_MS,
    ) -> Any:
        """Register a callback. Several are allowed; each has its own limit,
        dead band, rate-of-change limit (`slew`, per second) and period."""

        def register(fn: Sink) -> Sink:
            self._sinks.append(_Sink(fn, limit, deadband, slew, every_ms))
            return fn

        return register if sink is None else register(sink)

    @property
    def connected(self) -> bool:
        return bool(self._sinks)

    def veto(self, ms: float) -> None:
        """Suppress an event action for `ms` of fly time."""
        if isinstance(self.decoder, core.Event):
            self.decoder.veto(ms)
        elif self.action.event and self.action.channel:
            self._brain.veto(self.action.channel, ms)
        else:
            raise TypeError(f"{self.action.name} is not an event action")

    def emit(self, value: T, now_ms: float) -> None:
        self.value = value
        for sink in self._sinks:
            if self.action.event:
                self.action.deliver(sink.fn, value)
            elif now_ms >= sink.due_ms:
                sink.due_ms = now_ms + sink.every_ms
                sink.last = _shape(value, sink)
                self.action.deliver(sink.fn, sink.last)

    def rest(self) -> None:
        """Put every sink at rest now, whatever its period or slew limit."""
        self.value = self.action.rest
        for sink in self._sinks:
            sink.due_ms, sink.last = 0.0, None
            self.action.deliver(sink.fn, self.action.rest)


def _shape(value: Any, sink: _Sink) -> Any:
    """Dead band, clamp, then rate-of-change limit, on the numeric parts of a value."""

    def f(x: float, previous: float | None) -> float:
        if abs(x) < sink.deadband:
            x = 0.0
        if sink.limit is not None:
            x = max(-sink.limit, min(sink.limit, x))
        if sink.slew is not None and previous is not None:
            step = sink.slew * sink.every_ms / 1000.0
            x = max(previous - step, min(previous + step, x))
        return x

    last = sink.last
    if isinstance(value, Walk):
        before = last if isinstance(last, Walk) else None
        return Walk(
            f(value.forward, before.forward if before else None),
            f(value.turn, before.turn if before else None),
        )
    if isinstance(value, float):
        return f(value, last if isinstance(last, float) else None)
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
        self.touch: SenseSlot[Touch] = self.add(core.TOUCH)
        self.taste: SenseSlot[Taste] = self.add(core.TASTE)
        self.smell: SenseSlot[Smell] = self.add(core.SMELL)
        self.walk_drive: SenseSlot[float] = self.add(core.WALK_DRIVE)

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

    def __init__(self, brain: core.Brain) -> None:
        self._brain = brain
        self._slots: dict[str, ActionSlot[Any]] = {}
        self.walk: ActionSlot[Walk] = self.add(core.WALK)
        self.steer: ActionSlot[float] = self.add(core.STEER)
        self.escape: ActionSlot[bool] = self.add(core.ESCAPE)
        self.feed: ActionSlot[float] = self.add(core.FEED)
        self.groom: ActionSlot[bool] = self.add(core.GROOM)
        self.body_map: ActionSlot[tuple[float, ...]] = self.add(core.BODY_MAP)

    def add[T](self, action: core.Action[T]) -> ActionSlot[T]:
        if action.name in self._slots:
            raise ValueError(f"action {action.name!r} already exists")
        slot = self._slots[action.name] = ActionSlot(action, self._brain)
        return slot

    def __getitem__(self, name: str) -> ActionSlot[Any]:
        return self._slots[name]

    def __iter__(self) -> Iterator[ActionSlot[Any]]:
        return iter(self._slots.values())


@dataclass(frozen=True)
class Actions:
    """Everything the fly decoded in one tick."""

    time_ms: float = 0.0
    condition: Condition = Condition.INTACT  # which control this run is
    walk: Walk = field(default_factory=Walk)
    steer: float = 0.0
    escape: bool = False
    feed: float = 0.0
    groom: bool = False
    body_map: tuple[float, ...] = ()
    custom: dict[str, Any] = field(default_factory=dict)  # user-defined actions, by name
    lost: tuple[str, ...] = ()  # senses that timed out


@dataclass
class Recording:
    """Every sample that entered the fly, by tick. With the seed it is enough
    to repeat the run exactly, provided the kernel is deterministic."""

    seed: int
    condition: Condition
    ticks: int = 0
    # (tick, sense name, value, gain); the name "!calibrate" marks a rest calibration
    events: list[tuple[int, str, Any, float]] = field(default_factory=list)
    kernel: str | None = None
    """On a brain with a kernel: the kernel's own recording, as JSON. It holds
    exactly what entered the brain at every tick and the brain's state hash every
    second, and it is what a replay runs. None while the recording is open."""


_CALIBRATE = "!calibrate"
_SKIP: Any = object()


class Fly:
    def __init__(
        self,
        model: Model | None = None,
        *,
        brain: core.Brain | None = None,
        condition: Condition = Condition.INTACT,
        seed: int = 0,
    ) -> None:
        """Pass `model` for the usual case: the fly then runs on the kernel, on the
        MaleCNS graph built for that model (the published model if none is given).
        Pass `brain` to supply one built elsewhere: a `ScriptedBrain` for tests, a
        `vocabulary.Brain` for plumbing without a simulation, a shared brain."""
        if model is not None and brain is not None:
            raise ValueError("pass model or brain, not both")
        if brain is None:
            brain = KernelBrain(model, seed=seed, condition=condition)
        self.brain = brain
        self.sense = Senses()
        self.act = Acts(brain)
        self.realtime_factor: float | None = None  # fly time over wall time, last real-time run
        self._stop = threading.Event()
        self._tick = 0
        self._recording: Recording | None = None

    @property
    def condition(self) -> Condition:
        return self.brain.condition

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
        touch: Touch | None = None,
        taste: Taste | None = None,
        smell: Smell | None = None,
        walk_drive: float | None = None,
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
            touch=touch,
            taste=taste,
            smell=smell,
            walk_drive=walk_drive,
            **custom,
        )
        for name, value in given.items():
            if value is not None:
                self.sense[name].push(value)
        return self._advance()

    def _advance(self, *, emit: bool = True, poll: bool = True) -> Actions:
        now = self.brain.time_ms
        for slot in self.sense:
            self._deliver(slot, slot.take(now, poll=poll), now)
        self.brain.advance()
        return self._after_tick(emit=emit)

    def _after_tick(self, *, emit: bool) -> Actions:
        """Reads every action from the tick the brain has just run."""
        for slot in self.act:
            value = slot.read()
            if emit:
                slot.emit(value, self.brain.time_ms)
            else:
                slot.value = value
        self._tick += 1
        if self._recording is not None:
            self._recording.ticks = self._tick
        return self._actions()

    def _deliver(self, slot: SenseSlot[Any], sample: Any, now: float) -> None:
        name = slot.sense.name
        if sample is not None:
            if self._recording is not None:
                self._recording.events.append((self._tick, name, sample, slot.gain))
            slot._seen_ms, slot.lost = now, False
            value = self._conditioned(slot, sample)
            if value is not _SKIP:
                slot._held = value
        elif (
            slot._timeout_ms is not None
            and slot._seen_ms is not None
            and now - slot._seen_ms > slot._timeout_ms
            and not slot.lost
        ):
            self.brain.clear(name)
            slot.lost, slot._held = True, None
            return
        if slot._held is not None and (sample is not None or slot.gain != slot._held_gain):
            slot.sense.encode(self.brain, slot._held, slot.gain)
            slot._held_gain = slot.gain

    def _conditioned(self, slot: SenseSlot[Any], value: Any) -> Any:
        """Apply the input controls. Graph controls and crossed sides are the brain's
        job, and a brain with a kernel applies all of them to channel values."""
        sense = slot.sense
        if self.brain.applies_conditions and sense.encoder is None:
            return value
        if self.condition is Condition.NO_INPUT:
            return _SKIP
        if self.condition is Condition.BLANK_INPUT:
            self.brain.clear(slot.sense.name)
            return _SKIP if slot.sense.blank is None else slot.sense.blank
        if self.condition is Condition.FROZEN_INPUT:
            if slot._first is None:
                slot._first = value
            return slot._first
        return value

    def warm_up(self, seconds: float = 3.0, *, calibrate: bool = True) -> None:
        """Run with the senses live and the actuators off, then take the
        present activity as rest. The network needs seconds to settle after a
        reset, and a baseline taken while the robot moves is a wrong baseline."""
        for _ in range(round(seconds * 1000 / core.TICK_MS)):
            self._advance(emit=False)
        if calibrate:
            self.calibrate()

    def calibrate(self) -> None:
        """Take the present smoothed rates as every decoder's rest level."""
        if self._recording is not None:
            self._recording.events.append((self._tick, _CALIBRATE, None, 1.0))
        self.brain.calibrate()
        for slot in self.act:
            if slot.decoder is not None:
                slot.decoder.calibrate()

    def run(self, seconds: float, *, realtime: bool = False) -> Actions:
        """Step until the time is up or `stop()` is called, then put every action at rest.

        `realtime` sleeps so fly time does not run ahead of the wall clock. If
        the brain is slower than real time the fly runs slow; nothing is
        skipped or queued, and `realtime_factor` reports the ratio.
        """
        self._stop.clear()
        pace = core.Pace() if realtime else None
        start_ms = self.brain.time_ms
        try:
            for _ in range(round(seconds * 1000 / core.TICK_MS)):
                if self._stop.is_set():
                    break
                self._advance()
                if pace is not None:
                    pace.wait(self.brain.time_ms - start_ms)
        finally:
            for slot in self.act:
                slot.rest()
            self.realtime_factor = pace.factor if pace is not None else None
        return self._actions()

    def stop(self) -> None:
        """Emergency stop. Safe from any thread or from inside a callback."""
        self._stop.set()

    def _actions(self) -> Actions:
        values = {slot.action.name: slot.value for slot in self.act}
        builtin = {name: values.pop(name) for name in core.ACTIONS}
        return Actions(
            time_ms=self.brain.time_ms,
            condition=self.condition,
            **builtin,
            custom=values,
            lost=tuple(s.sense.name for s in self.sense if s.lost),
        )

    # ---- lifecycle -------------------------------------------------------

    def reset(self, seed: int | None = None) -> None:
        """Back to time zero and rest. Registered functions and options are
        kept; samples, calibration and any recording in progress are not."""
        self.brain.reset(seed)
        for sense in self.sense:
            sense.clear()
        for action in self.act:
            if action.decoder is not None:
                action.decoder.reset()
            action.value = action.action.rest
            for sink in action._sinks:
                sink.due_ms, sink.last = 0.0, None
        self._tick = 0
        self._recording = None

    def checkpoint(self) -> dict[str, Any]:
        """The brain's state plus every decoder's, sense slot's and sink's state."""
        return {
            "brain": self.brain.checkpoint(),
            "decoders": {
                s.action.name: copy.deepcopy(s.decoder) for s in self.act if s.decoder is not None
            },
            "senses": {
                s.sense.name: {
                    "gain": s.gain,
                    "lost": s.lost,
                    "due_ms": s._due_ms,
                    "seen_ms": s._seen_ms,
                    "held": copy.deepcopy(s._held),
                    "held_gain": s._held_gain,
                    "first": copy.deepcopy(s._first),
                }
                for s in self.sense
            },
            "actions": {
                s.action.name: {
                    "value": copy.deepcopy(s.value),
                    "sinks": [(sink.due_ms, copy.deepcopy(sink.last)) for sink in s._sinks],
                }
                for s in self.act
            },
            "tick": self._tick,
        }

    def restore(self, checkpoint: Mapping[str, Any]) -> None:
        self.brain.restore(checkpoint["brain"])
        for slot in self.act:
            if slot.decoder is not None:
                slot.decoder = copy.deepcopy(checkpoint["decoders"][slot.action.name])
            if "actions" in checkpoint and slot.action.name in checkpoint["actions"]:
                saved = checkpoint["actions"][slot.action.name]
                slot.value = copy.deepcopy(saved["value"])
                for sink, (due_ms, last) in zip(slot._sinks, saved["sinks"], strict=False):
                    sink.due_ms = due_ms
                    sink.last = copy.deepcopy(last)
        if "senses" in checkpoint:
            for slot in self.sense:
                if slot.sense.name in checkpoint["senses"]:
                    saved = checkpoint["senses"][slot.sense.name]
                    slot.gain = saved["gain"]
                    slot.lost = saved["lost"]
                    slot._due_ms = saved["due_ms"]
                    slot._seen_ms = saved["seen_ms"]
                    slot._held = copy.deepcopy(saved["held"])
                    slot._held_gain = saved["held_gain"]
                    slot._first = copy.deepcopy(saved["first"])
                    with slot._lock:
                        slot._pushed = []
        self._tick = checkpoint["tick"]
        # A recording in progress would no longer describe one run.
        self._recording = None

    def record(self) -> Recording:
        """Start recording everything that enters the fly from here. On a brain
        with a kernel the fly must be new or just reset, and the recording is the
        kernel's own.

        Raises:
            RuntimeError: Raised on a brain with a kernel if the fly has already run.
        """
        if isinstance(self.brain, KernelBrain):
            self.brain.record()
        self._recording = Recording(self.brain.seed, self.condition, self._tick)
        return self._recording

    def _closed(self, recording: Recording) -> Recording:
        """Ends a recording that is still open, taking the kernel's text."""
        if recording is self._recording:
            if isinstance(self.brain, KernelBrain):
                recording.kernel = self.brain.finish_recording()
            self._recording = None
        return recording

    def replay(self, recording: Recording) -> list[Actions]:
        """Reset and run a recording again. Registered functions are not
        polled and actuators are not driven; the decoded actions are returned.

        On a brain with a kernel the kernel replays its own recording: every
        input exactly as it arrived, checked against the recorded state hashes.

        Raises:
            ValueError: Raised if the recording was made on another graph, harness,
                model or condition.
            rs.ReplayDiverged: Raised if the brain does not pass through the states
                the recording did.
        """
        recording = self._closed(recording)
        calibrations = {tick for tick, name, _, _ in recording.events if name == _CALIBRATE}

        def calibrate_decoders(tick: int) -> None:
            # The kernel replays its own calibrations; decoders written in Python
            # are calibrated here at the same ticks.
            if tick in calibrations:
                for slot in self.act:
                    if slot.decoder is not None:
                        slot.decoder.calibrate()

        if isinstance(self.brain, KernelBrain):
            if recording.kernel is None:
                raise ValueError("the recording was not made on a brain with a kernel")
            self.reset(recording.seed)
            self.brain.start_replay(recording.kernel)
            out: list[Actions] = []
            calibrate_decoders(0)
            while self.brain.step_replay():
                out.append(self._after_tick(emit=False))
                calibrate_decoders(self._tick)
            return out

        self.reset(recording.seed)
        by_tick: dict[int, list[tuple[str, Any, float]]] = {}
        for tick, name, value, gain in recording.events:
            by_tick.setdefault(tick, []).append((name, value, gain))

        def apply(tick: int) -> None:
            for name, value, gain in by_tick.get(tick, []):
                if name == _CALIBRATE:
                    self.calibrate()
                else:
                    self.sense[name].gain = gain
                    self.sense[name].push(value)

        out = []
        for tick in range(recording.ticks):
            apply(tick)
            out.append(self._advance(emit=False, poll=False))
        apply(recording.ticks)
        return out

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
        """One line per channel: connected or not, its neurons with their
        expected counts, and the evidence for it. Then the warnings that apply."""
        rows = [("sense", s.sense, s.connected) for s in self.sense]
        rows += [("act", s.action, s.connected) for s in self.act]

        def cells(channel: Any) -> str:
            return ", ".join(
                f"{p.name} ({p.count})" if p.count else p.name for p in channel.populations
            )

        lines = [f"condition: {self.condition.name.lower()}"]
        lines += [
            f"{'*' if on else ' '} {kind:5} {ch.name:13} {cells(ch)}  [{ch.evidence.name.lower()}]"
            for kind, ch, on in rows
        ]
        lines += [f"! {ch.name}: {ch.warning}" for _, ch, on in rows if on and ch.warning]
        return "\n".join(lines)

    def engineered(self) -> list[str]:
        """Everything in use that is neither the connectome nor the published
        model: the model's declared additions, and the hand-set parts of each
        connected channel. What the fly does is partly these."""
        out = [
            f"model: {a.name} [{a.source}]. Without it: {a.claim}"
            for a in self.brain.model.additions
        ]
        for kind, channels in (("sense", self.sense), ("act", self.act)):
            for slot in channels:
                channel = slot.sense if isinstance(slot, SenseSlot) else slot.action
                if slot.connected:
                    out += [f"{kind} {channel.name}: {part}" for part in channel.engineered]
        return out


# --------------------------------------------------------------------------
# Examples
# --------------------------------------------------------------------------


class RangeAsLoom:
    """A range sensor, reported as a looming object. Assumes a sample every tick.

    Only the rate of approach counts. A range sensor always sees something, so
    reporting the range itself would be a standing escape drive whenever the
    robot faces a wall. The first sample sets the starting point and reports
    nothing, so an obstacle already there at start-up is not an event.
    """

    def __init__(self, object_width_m: float = 0.3) -> None:
        self.width = object_width_m
        self._size: float | None = None

    def __call__(self, metres: float) -> Mapping[str, float]:
        size = math.degrees(2 * math.atan(self.width / (2 * max(metres, 0.01))))
        growth = 0.0 if self._size is None else (size - self._size) / (core.TICK_MS / 1000)
        self._size = size
        loom = core.Loom(size, max(growth, 0.0))
        # The same channel values the looming sense writes, under this sense's
        # own name, so they add to the camera's instead of replacing them.
        channels = core.LOOMING.channels
        assert channels is not None
        return channels(Looming(loom, loom))


# A user-defined sense: a sensor the fly does not have, reported on channels the
# fly does have.
RANGE = core.Sense(
    "range",
    float,
    (core.LPLC2, core.LC4),
    core.Evidence.PROPOSED,
    "Ultrasonic or lidar range, as looming.",
    None,
    channels=RangeAsLoom(),
    blank=math.inf,
    engineered=("range rate converted to angular expansion; flies have no ranging sense",),
)

# A user-defined action: a decoder over any population, declared as data.
# DNg60 is the "Bluebell" halting neuron of Sapkal et al. 2024, recruited when the
# fly stops to feed. It mainly suppresses turning.
DNG60 = core.of_type("DNg60", source="halting during feeding (Sapkal et al. 2024)")
HALT = core.Action(
    "halt",
    bool,
    (DNG60,),
    core.Evidence.PROPOSED,
    "The feeding halt neurons are active.",
    rest=False,
    decoder=lambda: core.Switch(core.Level(core.Term(DNG60, 1.0, 30.0))),
)


def demo_decorators() -> None:
    rover = core.SimRover()
    fly = Fly(Model.strandbeest())

    @fly.sense.camera(every_ms=200)
    def read_frame() -> Image | None:
        return rover.read_frame()

    @fly.sense.touch(timeout_ms=500)
    def read_bumpers() -> Touch:
        left, right = rover.read_bumpers()
        return Touch(float(left), float(right))

    range_sense = fly.sense.add(RANGE)

    @range_sense
    def read_range() -> float:
        return 2.0

    @fly.act.walk(limit=0.6, deadband=0.05, slew=2.0)
    def drive(command: Walk) -> None:
        rover.set_wheels(*command.wheels())
        # The rover's own wheel speed is sensation it causes itself.
        fly.sense.touch.gain = 1.0 - 0.85 * min(1.0, abs(command.forward))

    @fly.act.escape
    def jump() -> None:
        rover.jump()
        fly.act.escape.veto(500)  # the jump itself will look like looming

    halt = fly.act.add(HALT)

    @halt(every_ms=100)
    def show(halted: bool) -> None:
        pass

    # Tilt arrives on its own thread at 100 Hz, five samples per tick: average them.
    fly.sense.tilt(aggregate="mean")

    def imu_thread() -> None:
        for _ in range(100):
            fly.sense.tilt.push(Tilt(*rover.read_imu()))

    fly.warm_up(seconds=1)
    thread = threading.Thread(target=imu_thread)
    thread.start()
    fly.run(seconds=1)
    thread.join()
    print(fly.describe())
    print("engineered parts in use:", len(fly.engineered()))


def demo_step() -> None:
    """The caller owns the loop: lockstep with a simulator, or one ROS timer callback per step."""
    rover = core.SimRover()
    fly = Fly(Model.shiu())
    out = Actions()
    for _ in range(50):
        out = fly.step(tilt=Tilt(*rover.read_imu()), leg_speed=LegSpeed(*rover.read_wheels()))
        rover.set_wheels(*out.walk.wheels())
    print("step:", out.walk, "lost:", out.lost)


def demo_scripted() -> None:
    """Decoders exercised without a kernel: the test sets the firing rates."""
    brain = core.ScriptedBrain()
    fly = Fly(brain=brain)
    fly.act.escape(lambda: print("  escape fired"))

    # The steering pair idles unequally, as it does in every model examined.
    brain.script(core.DNA02, 13.0, side="left")
    brain.script(core.DNA02, 9.0, side="right")
    brain.script(core.DNA01, 5.0)
    fly.warm_up(seconds=3)
    print("turn at rest, after calibration:", round(fly.step().walk.turn, 3))

    brain.script(core.DNA02, 40.0, side="left")
    brain.script(core.DNG100, 25.0)
    brain.script(core.MN9, 30.0)
    out = Actions()
    for _ in range(25):
        out = fly.step()
    print(
        "walking neurons and left steering neuron up: forward",
        round(out.walk.forward, 2),
        "turn",
        round(out.walk.turn, 2),
        "feed",
        round(out.feed, 2),
    )

    # Both steering neurons fall silent. Rest-subtracted, that would read as a turn.
    brain.script(core.DNA02, 0.0)
    brain.script(core.DNA01, 0.0)
    for _ in range(50):
        out = fly.step()
    print("steering pair silent: turn", abs(round(out.walk.turn, 3)))

    print("Giant Fiber burst for 0.2 s:")
    brain.script(core.GIANT_FIBER, 150.0)
    fired = sum(fly.step().escape for _ in range(10))
    print("  events:", fired)


def demo_controls() -> None:
    """The same loop as a named control. Every result carries the label."""
    for condition in (Condition.INTACT, Condition.NO_INPUT, Condition.SIDES_CROSSED):
        fly = Fly(condition=condition)
        out = fly.step(touch=Touch(left=1.0))
        left = fly.brain.applied(core.LEG_TOUCH, "left").hz
        right = fly.brain.applied(core.LEG_TOUCH, "right").hz
        print(f"{out.condition.name:14} touch drive left {left:5.1f} Hz, right {right:5.1f} Hz")


def demo_record_replay() -> None:
    brain = core.ScriptedBrain()
    brain.script(core.MN9, 20.0)
    fly = Fly(brain=brain)
    recording = fly.record()
    first = [fly.step(taste=Taste(sugar=100.0 * (i % 5 == 0))) for i in range(50)]
    again = fly.replay(recording)
    print(
        "replay identical:",
        first == again,
        f"({recording.ticks} ticks, {len(recording.events)} samples)",
    )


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
        {"sense": "tilt", "from": "rover.tilt", "timeout_ms": 500},
        {"sense": "leg_speed", "from": "rover.leg_speed", "every_ms": 40},
    ],
    "actions": [
        {
            "action": "walk",
            "to": "rover.walk",
            "limit": 0.6,
            "deadband": 0.05,
            "slew": 2.0,
        },
        {"action": "escape", "to": "rover.escape"},
    ],
}


def demo_attach_and_wire() -> None:
    body = RoverBody(core.SimRover())

    fly = Fly(Model.shiu())
    print("attach:", fly.attach(body))

    fly = Fly(Model.shiu())
    fly.wire(ROVER, devices={"rover": body})
    fly.run(seconds=1)
    print("wire:", fly.connected)


if __name__ == "__main__":
    demo_decorators()
    demo_step()
    demo_scripted()
    demo_controls()
    demo_record_replay()
    demo_attach_and_wire()
