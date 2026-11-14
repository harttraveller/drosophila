"""The neuron model in plain NumPy: the reference every kernel is compared with.

It is written to be read, in 64-bit floats, and it is slow. `Oracle.advance` is the
whole model; the Rust kernel in `crates/drosophila-core/src/kernel/dense.rs` does
the same five things in the same order.

The model is the network of Shiu et al. (2024). Each neuron has a voltage `v` and
a synaptic variable `g`, in millivolts:

    dv/dt = (v_rest - v + g) / tau_membrane
    dg/dt = -g / tau_synapse

The oracle holds `u = v - v_rest`. Over one step the exact solution is

    u' = u a + g c        a = exp(-dt / tau_membrane)
    g' = g b              b = exp(-dt / tau_synapse)
                          c = (a - b) tau_synapse / (tau_membrane - tau_synapse)

A neuron may also hold a current `i`, given as the millivolts it would settle at:
`dv/dt = (v_rest - v + g + i) / tau_membrane`, which adds `i (1 - a)` to `u'`.
"""

import math
from collections.abc import Iterable, Mapping
from dataclasses import dataclass

import numpy as np
import numpy.typing as npt

type Floats = npt.NDArray[np.float64]
type Ints = npt.NDArray[np.int64]


@dataclass(frozen=True, kw_only=True)
class Model:
    """The model's constants. Times are in milliseconds, voltages in millivolts."""

    dt: float = 0.1
    v_rest: float = -52.0
    v_reset: float = -52.0
    v_threshold: float = -45.0
    tau_membrane: float = 20.0
    tau_synapse: float = 5.0
    refractory: float = 2.2
    delay: float = 1.8
    weight: float = 0.275
    """What one synaptic contact adds to the target's synaptic variable."""
    input_weight: float = 0.275 * 250
    """What one external input event adds to a neuron's voltage."""

    @property
    def delay_steps(self) -> int:
        """The delay in whole steps, rounded to the nearest as Brian2 does."""
        return round(self.delay / self.dt)

    @property
    def refractory_steps(self) -> int:
        """Steps from a spike to the neuron's next update; it is frozen for one fewer."""
        return math.floor(self.refractory / self.dt + 1e-3)


class Oracle:
    """A network of the model's neurons.

    Attributes:
        u (Floats): Voltage above rest, per neuron.
        g (Floats): Synaptic variable, per neuron.
        frozen_until (Ints): A neuron is frozen at every step below this.
        step (int): The number of steps completed.
    """

    def __init__(
        self,
        offsets: Iterable[int],
        targets: Iterable[int],
        counts: Iterable[int],
        model: Model | None = None,
        *,
        exempt: Iterable[int] = (),
        silenced: Iterable[int] = (),
        currents: Mapping[int, float] | None = None,
    ) -> None:
        """
        Args:
            offsets (Iterable[int]): One entry per neuron plus one. Neuron `i` owns
                the edges from `offsets[i]` to `offsets[i + 1]`.
            targets (Iterable[int]): The target neuron of each edge.
            counts (Iterable[int]): The signed contact count of each edge.
            model (Model | None): The constants; the published ones if omitted.
            exempt (Iterable[int]): Neurons with no refractory period.
            silenced (Iterable[int]): Neurons whose spikes are delivered to no one.
            currents (Mapping[int, float] | None): Held current per neuron, in the
                millivolts it would settle at.
        """
        self.model = model or Model()
        self.offsets: Ints = np.asarray(offsets, dtype=np.int64)
        self.targets: Ints = np.asarray(targets, dtype=np.int64)
        self.counts: Ints = np.asarray(counts, dtype=np.int64)
        neurons = len(self.offsets) - 1

        m = self.model
        self.a = math.exp(-(m.dt / m.tau_membrane))
        self.b = math.exp(-(m.dt / m.tau_synapse))
        self.c = (self.a - self.b) * (m.tau_synapse / (m.tau_membrane - m.tau_synapse))
        self.threshold = m.v_threshold - m.v_rest
        self.reset = m.v_reset - m.v_rest

        self.refractory: Ints = np.full(neurons, m.refractory_steps, dtype=np.int64)
        self.refractory[np.asarray(list(exempt), dtype=np.int64)] = 0
        self.speaks = np.ones(neurons, dtype=np.bool_)
        self.speaks[np.asarray(list(silenced), dtype=np.int64)] = False
        self.current: Floats = np.zeros(neurons)
        for neuron, millivolts in (currents or {}).items():
            self.current[neuron] = millivolts
        self.charge = 1.0 - self.a

        self.u: Floats = np.zeros(neurons)
        self.g: Floats = np.zeros(neurons)
        self.frozen_until: Ints = np.zeros(neurons, dtype=np.int64)
        self.step = 0
        # Spikes in transit: ring[s % delay] holds the neurons that fired at the
        # most recent step congruent to s.
        self.ring: list[Ints] = [np.zeros(0, dtype=np.int64) for _ in range(m.delay_steps)]
        self.events: dict[int, list[int]] = {}

    @property
    def v(self) -> Floats:
        """Voltage per neuron."""
        return self.model.v_rest + self.u

    def add_events(self, steps: Iterable[int], neurons: Iterable[int]) -> None:
        """Schedules input events: event `i` reaches `neurons[i]` at step `steps[i]`."""
        for step, neuron in zip(steps, neurons, strict=True):
            self.events.setdefault(int(step), []).append(int(neuron))

    def advance(self, steps: int) -> list[tuple[int, int]]:
        """Advances the network and returns its spikes as (step, neuron) pairs."""
        m = self.model
        spikes: list[tuple[int, int]] = []
        for _ in range(steps):
            now = self.step

            # 1. Update: every neuron that is not frozen moves one step forward.
            awake = now >= self.frozen_until
            stepped = self.u * self.a + self.g * self.c
            if self.current.any():
                stepped = stepped + self.current * self.charge
            self.u = np.where(awake, stepped, self.u)
            self.g = np.where(awake, self.g * self.b, self.g)

            # 2. Threshold: strictly above.
            fired = np.flatnonzero(awake & (self.u > self.threshold))

            # 3. Arrivals: the spikes fired `delay` steps ago. Contacts are summed
            # per target as integers and turned into millivolts once. A frozen
            # target drops what arrives.
            slot = now % m.delay_steps
            contacts = np.zeros(len(self.u), dtype=np.int64)
            for source in self.ring[slot]:
                edges = slice(self.offsets[source], self.offsets[source + 1])
                contacts[self.targets[edges]] += self.counts[edges]
            receiving = awake & (contacts != 0)
            self.g[receiving] += contacts[receiving] * m.weight

            # 4. External input, again unless the neuron is frozen.
            for neuron in self.events.pop(now, ()):
                if awake[neuron]:
                    self.u[neuron] += m.input_weight

            # 5. Reset: last, so anything that reached a neuron in the step it
            # fired is erased. The spikes go into transit.
            self.u[fired] = self.reset
            self.g[fired] = 0.0
            self.frozen_until[fired] = now + self.refractory[fired]
            self.ring[slot] = fired[self.speaks[fired]]

            spikes.extend((now, int(neuron)) for neuron in fired)
            self.step = now + 1
        return spikes
