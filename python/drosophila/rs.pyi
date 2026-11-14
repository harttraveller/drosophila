"""Type stubs for the compiled module built from `python/src/lib.rs`."""

from collections.abc import Mapping, Sequence
from os import PathLike
from typing import final

from drosophila.literal import ConditionName, KernelName, Precision

type _Path = str | PathLike[str]

class DataError(Exception):
    """A source table or a graph file is not what it should be."""

class SpikeLogFull(Exception):
    """A fly's spike log reached its limit. Take the log and advance again."""

def core_version() -> str:
    """The version of the `drosophila-core` crate this module was built against."""

def sign_policies() -> list[str]:
    """The names of the built-in sign policies."""

def malecns_policy(
    sign: str = "shiu", *, min_contacts: int = 1, self_connections: bool = True
) -> str:
    """A MaleCNS build policy with a built-in sign policy, as JSON."""

def flywire_policy(*, min_contacts: int = 1, self_connections: bool = True) -> str:
    """A FlyWire build policy, as JSON. The defaults give the graph as published."""

def policy_label(policy: str) -> str:
    """The short name of a policy given as JSON, used in graph file names."""

def manifest_summary(manifest: str) -> str:
    """A report of a build for people, from a manifest given as JSON."""

def build_malecns(
    dataset: str,
    weights: _Path,
    annotations: _Path,
    transmitters: _Path,
    output: _Path,
    policy: str,
) -> str:
    """Builds a MaleCNS graph file and returns its manifest as JSON."""

def build_flywire(
    dataset: str,
    neurons: _Path,
    connectivity: _Path,
    output: _Path,
    policy: str,
) -> str:
    """Builds a FlyWire graph file and returns its manifest as JSON."""

@final
class GraphFile:
    """A graph file loaded into memory with every check passed."""

    @staticmethod
    def open(path: _Path) -> GraphFile:
        """Reads and verifies a graph file. Raises `DataError` if it is damaged."""

    @property
    def id(self) -> str:
        """The file's content hash as 64 hexadecimal digits."""

    @property
    def neuron_count(self) -> int: ...
    @property
    def edge_count(self) -> int: ...
    @property
    def contact_count(self) -> int:
        """The number of synaptic contacts over all edges."""

    def graph(self) -> Graph:
        """The graph of fast edges, which the spiking model runs on. It is shared
        with the file, not copied."""

    def modulatory_graph(self) -> Graph:
        """The modulatory edges as a graph over the same neurons. Every count is
        positive: the file records where they go, not what they do."""

    @property
    def modulatory_edge_count(self) -> int:
        """The number of modulatory edges: the connections of neurons whose effect
        is slow, which the file keeps apart from the graph."""

    @property
    def modulatory_contact_count(self) -> int:
        """The number of synaptic contacts over all modulatory edges."""

    @property
    def manifest(self) -> str:
        """The manifest as JSON, exactly as stored in the file."""

    @property
    def unit_count(self) -> int:
        """The number of units."""

    def body_ids(self) -> list[int]:
        """The dataset's identifier of each neuron, in graph order."""

    def neuron_columns(self) -> list[str]:
        """The column names of the neuron table."""

    def neuron_text(self, column: str) -> list[str | None]:
        """A text column of the neuron table, one value per neuron."""

    def neuron_points(self, column: str) -> bytes:
        """A column of points of the neuron table (MaleCNS: `somaLocation`, where a
        neuron's cell body is, in voxels) as three little-endian `f64` per neuron:
        x, y, z. A neuron without a value has three NaN."""

    def unit_columns(self) -> list[str]:
        """The column names of the unit table."""

    def unit_text(self, column: str) -> list[str | None]:
        """A text column of the unit table, one value per unit."""

    def select(self, where: Mapping[str, Sequence[str]], count: int | None = None) -> list[int]:
        """The rows of the neurons a selector matches, ascending. With `count`, the
        selector must match exactly that many neurons."""

    def out_edges(self, neuron: int) -> tuple[list[int], list[int]]:
        """The targets and signed contact counts of the edges leaving a neuron."""

    def modulatory_out_edges(self, neuron: int) -> tuple[list[int], list[int]]:
        """The targets and contact counts of the modulatory edges leaving a neuron.
        The counts have no sign."""

def shiu_model() -> dict[str, float]:
    """The constants of the published model (Shiu et al. 2024): times in milliseconds,
    voltages in millivolts."""

def input_events(
    seed: int, neuron: int, hz: float, first_step: int, steps: int, *, dt: float = 0.1
) -> list[int]:
    """The steps, from `first_step` on, at which a neuron with an input rate receives
    a random input event, for a fly with this seed. The kernel's random numbers are
    a function of (seed, neuron, step) alone, so this is exactly what a fly does."""

@final
class Graph:
    """A directed graph of neurons with a signed contact count on every edge. Read-only
    and shared: a population made from it does not copy it."""

    @staticmethod
    def from_edges(
        neuron_count: int, sources: Sequence[int], targets: Sequence[int], counts: Sequence[int]
    ) -> Graph:
        """Builds a graph from a list of edges, in any order. An edge is a source, a
        target and a signed contact count that is not zero. A pair of neurons may
        have at most one edge in each direction."""

    @property
    def neuron_count(self) -> int: ...
    @property
    def edge_count(self) -> int: ...
    @property
    def contact_count(self) -> int:
        """The number of synaptic contacts over all edges."""

    def out_edges(self, neuron: int) -> tuple[list[int], list[int]]:
        """The targets and signed contact counts of the edges leaving a neuron."""

    def arrays(self) -> tuple[bytes, bytes, bytes]:
        """The graph's three arrays as little-endian bytes: row offsets (`u32`, one per
        neuron plus one), targets (`u32`) and signed contact counts (`i16`). Neuron
        `i` owns the edges from `offsets[i]` to `offsets[i + 1]`."""

@final
class Population:
    """Several flies running the spiking model on one shared graph.

    Every method that concerns one fly takes its index first. A fly's results depend
    on its own seed and input only: not on the other flies, not on the number of
    threads, and not on how a run is split into calls.
    """

    def __init__(
        self,
        graph: Graph,
        seeds: Sequence[int],
        *,
        kernel: KernelName = "lazy",
        precision: Precision = "f32",
        model: Mapping[str, float] | None = None,
    ) -> None:
        """One fly per seed, each at rest at step 0.

        `kernel` is `lazy` (skips neurons that cannot fire; the one to use) or
        `dense` (updates every neuron every step; the reference). `precision` is
        `f32` or `f64`. `model` replaces constants of the published model, by name.
        """

    @property
    def fly_count(self) -> int: ...
    @property
    def neuron_count(self) -> int: ...
    @property
    def kernel(self) -> KernelName:
        """`lazy` or `dense`."""

    @property
    def precision(self) -> Precision:
        """`f32` or `f64`."""

    @property
    def model(self) -> dict[str, float]:
        """The model's constants by name: times in milliseconds, voltages in millivolts."""

    @property
    def delay_steps(self) -> int:
        """The delay from a spike to its arrival, in steps."""

    @property
    def refractory_steps(self) -> int:
        """The number of steps from a spike to the neuron's next update."""

    def add(self, seed: int) -> int:
        """Adds a fly at rest and returns its index."""

    def step(self, fly: int) -> int:
        """The number of steps a fly has completed."""

    def seed(self, fly: int) -> int: ...
    def set_seed(self, fly: int, seed: int) -> None:
        """Changes a fly's seed. Its state is untouched; random input from the next
        step on follows the new seed."""

    def drive(self, fly: int, neurons: Sequence[int], hz: float, *, exempt: bool = True) -> None:
        """Gives neurons random input events at `hz` events per second each. With
        `exempt`, they also lose their refractory period, as in the published
        model. A rate of 0 stops the input."""

    def rate(self, fly: int, neuron: int) -> float:
        """The rate of random input events to a neuron."""

    def clear_rates(self, fly: int) -> None:
        """Stops all of a fly's random input."""

    def set_exempt(self, fly: int, neurons: Sequence[int], exempt: bool = True) -> None:
        """Gives neurons no refractory period, or gives it back."""

    def set_current(self, fly: int, neurons: Sequence[int], millivolts: float) -> None:
        """Holds a current on neurons, given as the depolarisation in millivolts each
        would settle at with no other input. More than the distance from rest to
        threshold (7 mV in the published model) makes a neuron fire by itself:
        15 mV is 68 spikes per second, 30 mV is 133. Zero removes the current."""

    def current(self, fly: int, neuron: int) -> float:
        """The current held on a neuron, in millivolts."""

    def clear_currents(self, fly: int) -> None:
        """Removes every current a fly holds."""

    def add_events(self, fly: int, steps: Sequence[int], neurons: Sequence[int]) -> None:
        """Schedules input events: event `i` reaches `neurons[i]` at step `steps[i]`.
        They must be in ascending order of (step, neuron), without repeats, and not
        before the fly's current step."""

    def set_silenced(self, fly: int, neurons: Sequence[int], silenced: bool = True) -> None:
        """Silences neurons, or lets them speak again. A silenced neuron fires as
        before and its spikes are counted, but they are delivered to no one."""

    def set_gain(self, fly: int, neurons: Sequence[int], gain: float) -> None:
        """Sets the gain of neurons: a factor on the synaptic input each receives.
        1 is neutral."""

    def gain(self, fly: int, neuron: int) -> float:
        """A neuron's gain."""

    def set_weight(self, fly: int, source: int, target: int, contacts: int) -> None:
        """Sets the signed contact count from one neuron to another, for one fly only.
        The shared graph is not changed."""

    def weight(self, fly: int, source: int, target: int) -> int:
        """The signed contact count from one neuron to another as a fly sees it."""

    def advance(self, steps: int, *, threads: int = 0) -> None:
        """Advances every fly by `steps`, on up to `threads` threads (0 means one per
        available core). If a fly cannot go on, the others still finish and the
        first error is raised."""

    def advance_fly(self, fly: int, steps: int) -> None:
        """Advances one fly by `steps` and leaves the others where they are."""

    def reset(self, fly: int) -> None:
        """Returns a fly to rest at step 0 and forgets its scheduled input events.
        Rates, the seed, silencing, gains, weight changes and counters are kept."""

    def rest(self, fly: int) -> None:
        """Puts every neuron of a fly at rest and discards its spikes in transit,
        without turning the clock back. The step count, scheduled input events,
        rates, the seed and every per-fly change are kept."""

    def checkpoint(self, fly: int) -> bytes:
        """Everything that decides what a fly does next, as bytes. Counters and the
        spike log are not part of it."""

    def restore(self, fly: int, checkpoint: bytes) -> None:
        """Puts a fly in the state a checkpoint describes. The checkpoint must come
        from a fly on the same graph, model, kernel and precision."""

    def copy_state(self, source: int, targets: Sequence[int]) -> None:
        """Copies one fly's whole state into others. Each keeps its own seed, so the
        copies part ways as soon as random input arrives."""

    def state_hash(self, fly: int) -> int:
        """A 64-bit fingerprint of a fly's checkpoint: equal for two flies exactly when
        everything that decides their future is equal, bit for bit."""

    def states(self, fly: int) -> tuple[bytes, bytes]:
        """Every neuron's voltage above rest and synaptic variable, in millivolts, as
        two arrays of little-endian `f64`. The conversion from `f32` is exact."""

    def set_groups(self, groups: Sequence[Sequence[int]]) -> None:
        """Counts spikes per group for every fly, from zero. `groups[k]` lists the
        neurons of group `k`; a neuron may be in several. An empty list stops."""

    def group_counts(self, fly: int) -> list[int]:
        """A fly's spikes per group since its counters were last cleared."""

    def count_neurons(self, enabled: bool) -> None:
        """Starts or stops counting spikes per neuron, for every fly. Starting clears
        the per-neuron counts."""

    def neuron_counts(self, fly: int) -> bytes:
        """A fly's spikes per neuron since its counters were last cleared, as
        little-endian `u32`. Raises if per-neuron counting is off."""

    def spike_count(self, fly: int) -> int:
        """A fly's spikes since its counters were last cleared."""

    def clear_counts(self, fly: int) -> None:
        """Sets a fly's counters to zero. Its spike log is left alone."""

    def log_spikes(self, fly: int, limit: int | None) -> None:
        """Starts logging every spike of a fly, or stops with `None`. When the log
        holds `limit` spikes the fly stops at a step boundary and `advance` raises
        `SpikeLogFull`; take the log and advance again. Nothing is ever dropped."""

    def take_spikes(self, fly: int) -> tuple[bytes, bytes]:
        """Hands over a fly's logged spikes and empties the log: the step and the
        neuron of each, as two arrays of little-endian `u32`, ascending by step and
        by neuron within a step."""

    def work(self, fly: int) -> dict[str, int]:
        """The work a fly has done since it was made or last reset, by name: `updates`
        (neuron updates), `delivered` (edges a spike was delivered over), `inhibited`
        (times a neuron received net inhibition), `dropped` (inputs that reached a
        frozen neuron) and `woken` (sleeping neurons woken by the lazy kernel)."""

    def awake_count(self, fly: int) -> int:
        """How many neurons the lazy kernel is stepping right now; every neuron, for
        the dense kernel."""

    def memory(self, fly: int) -> int:
        """The memory a fly holds, in bytes, not counting the shared graph."""

def conditions() -> list[ConditionName]:
    """The names of the run conditions: what a run can be a control for."""

def channels() -> list[tuple[str, str, list[str], str, float, float, bool]]:
    """The channel list: for every channel its name, direction (`sensor` or
    `actuator`), element labels, unit, lowest and highest value, and whether it is
    an event. A channel's position in the list is its index."""

def channels_version() -> int:
    """The version of the channel list."""

def channel_values() -> tuple[list[str], list[str]]:
    """The name of every sensor value a body supplies each tick, in order
    (`flow_yaw.left`), then of every actuator value a brain returns."""

def control_graph(graph: Graph, condition: ConditionName, seed: int) -> Graph:
    """The graph a run under a condition uses: a control made from `graph` with
    `seed`, or `graph` itself for a condition that leaves the network alone."""

def harness_id(harness: str) -> str:
    """The content hash of a harness given as JSON: the same for two texts that say
    the same thing. Raises `ValueError` if the text is not a valid harness."""

@final
class Rig:
    """A harness resolved against a graph file, for running one fly.

    A tick is `apply` (sensor values become input on neurons), an advance of the
    population, and `read` (spikes become actuator values). `tick` does all three
    for one fly.
    """

    def __init__(
        self, harness: str, file: GraphFile, *, condition: ConditionName = "intact"
    ) -> None:
        """Resolves a harness, given as JSON, against a graph file. Raises
        `ValueError` if a channel does not exist or a target does not match the
        neurons it says."""

    @property
    def condition(self) -> ConditionName:
        """What this run is a control for."""

    def driven_neurons(self) -> list[int]:
        """The neurons the harness drives, by any sense, ascending."""

    def copy(self) -> Rig:
        """A second rig in the same state, for another fly or as a checkpoint."""

    def attach(self, flies: Population, fly: int) -> None:
        """Prepares a fly for this rig: its spike counters count the groups the
        harness reads."""

    def apply(self, flies: Population, fly: int, sensors: Sequence[float]) -> None:
        """Turns sensor values into input on a fly's neurons. One value per element of
        every sensor channel, in the order of `channel_values`."""

    def read(self, flies: Population, fly: int, ms: float) -> list[float]:
        """Reads the actuator values from the spikes a fly has fired since the last
        read, which took `ms` milliseconds. One value per element of every actuator
        channel; channels the harness does not read are zero."""

    def tick(
        self, flies: Population, fly: int, sensors: Sequence[float], steps: int
    ) -> list[float]:
        """One tick for one fly: apply, advance by `steps`, read."""

    def calibrate(self) -> None:
        """Takes the decoders' present smoothed rates as rest. Call after warming up."""

    def veto(self, channel: str, ms: float, *, element: str = "") -> None:
        """Suppresses an event actuator for `ms`."""

    def reset(self, flies: Population, fly: int) -> None:
        """Forgets the decoders' state and removes the input this rig applied to a fly."""

class ReplayDiverged(ValueError):
    """A replay did not pass through the states its recording did."""

@final
class FlyCheckpoint:
    """A fly's whole state at one moment. Opaque: give it back to `Fly.restore`."""

@final
class Fly:
    """A brain on a graph, connected to a body's channels by a harness, with a clock.

    Each tick takes one value per element of every sensor channel and returns one
    value per element of every actuator channel, in the order of `channel_values`.
    """

    def __init__(
        self,
        harness: str,
        file: GraphFile,
        *,
        model: Mapping[str, float] | None = None,
        kernel: KernelName = "lazy",
        precision: Precision = "f32",
        seed: int = 0,
        condition: ConditionName = "intact",
        control_seed: int = 0,
        tick_ms: float = 20.0,
    ) -> None:
        """A fly at rest on a graph file, under a harness given as JSON. Under a
        condition that changes the wiring, the fly runs on a control graph made
        with `control_seed`. Raises `ValueError` if the harness does not fit the
        graph or the tick is not a whole number of model steps."""

    def tick(self, sensors: Sequence[float]) -> list[float]:
        """One tick: the sensor values become input on neurons, the brain advances
        by the tick, and the actuator values are read from its spikes."""

    def warm_up(
        self, seconds: float, sensors: Sequence[float] | None = None, *, calibrate: bool = True
    ) -> None:
        """Runs for `seconds` with these sensor values (all zero if omitted),
        discarding what the fly does, then takes the present activity as rest
        unless `calibrate` is false."""

    def calibrate(self) -> None:
        """Takes the decoders' present smoothed rates as rest."""

    def veto(self, channel: str, ms: float, *, element: str = "") -> None:
        """Suppresses an event actuator for `ms`."""

    def reset(self, seed: int | None = None) -> None:
        """Back to time zero and rest, with a new seed if one is given. Calibration
        and a recording in progress are forgotten."""

    def checkpoint(self) -> FlyCheckpoint:
        """The fly's whole state: the brain's, the decoders' and the clock's."""

    def restore(self, checkpoint: FlyCheckpoint) -> None:
        """Returns to a checkpoint taken from this fly or from another of the same
        graph, harness, model and precision. A recording in progress ends."""

    def record(self, *, hash_every: int = 50) -> None:
        """Starts recording everything that enters the fly, with a state hash every
        `hash_every` ticks. Raises `RuntimeError` unless the fly is new or has
        just been reset."""

    @property
    def recording(self) -> bool:
        """Whether a recording is in progress."""

    def finish_recording(self) -> str | None:
        """Ends the recording and returns it as JSON, or `None` if there was none."""

    def replay(self, recording: str) -> list[list[float]]:
        """Resets the fly and runs a recording again, returning the actuator values
        of every tick. Raises `ValueError` if the recording was made on another
        graph, harness, model or condition, and `ReplayDiverged` if the brain does
        not pass through the states the recording did."""

    def start_replay(self, recording: str) -> None:
        """Resets the fly and prepares to run a recording again one tick at a time
        with `step_replay`, for a caller that reads something between ticks.
        Raises as `replay` does."""

    def step_replay(self) -> list[float] | None:
        """The next tick of the replay begun with `start_replay`: its actuator
        values, or `None` when the recording has been run to its end. Raises
        `RuntimeError` if no replay was started."""

    def drive_current(self, neurons: Sequence[int], millivolts: float) -> None:
        """Holds a current on neurons, beside what the harness gives them, in the
        millivolts each would settle at. It replaces any current set this way
        before, stays until changed or until a reset, and takes effect at the
        next tick. This is how a sense written as a function reaches the brain."""

    def drive_rate(self, neurons: Sequence[int], hz: float) -> None:
        """Gives neurons random input events at `hz`, beside what the harness gives
        them. As `drive_current`, for a rate."""

    def set_gain(self, neurons: Sequence[int], gain: float) -> None:
        """Sets the gain of neurons: a factor on the synaptic input each receives.
        1 is neutral. Kept through a reset, and not part of a recording."""

    def count_neurons(self, on: bool) -> None:
        """Starts or stops counting spikes per neuron. Starting clears the counts."""

    def neuron_counts(self) -> bytes:
        """Spikes per neuron since the fly was made, reset or restored from a
        checkpoint, as little-endian `u32`. Raises `ValueError` if per-neuron
        counting is off."""

    def watch(self, neurons: Sequence[int]) -> int:
        """Counts the spikes of a group of neurons from now on, for a readout
        written as a function. Returns the number to ask `watched` with. Call it
        between ticks."""

    def watched(self, index: int) -> float:
        """The spikes a watched group fired in the last tick, all its neurons
        together. Raises `IndexError` if there is no such group."""

    def set_silenced(self, neurons: Sequence[int], silenced: bool = True) -> None:
        """Silences neurons (their spikes reach no one) or lets them speak again.
        Kept through a reset, and not part of a recording."""

    def driven_neurons(self) -> list[int]:
        """The neurons the harness drives, by any sense, ascending."""

    @property
    def spike_count(self) -> int:
        """The number of spikes the fly has fired since it was made, reset or
        restored from a checkpoint."""

    @property
    def ticks(self) -> int:
        """The number of ticks run since the fly was made or reset."""

    @property
    def tick_ms(self) -> float:
        """The length of a tick in milliseconds."""

    @property
    def time_ms(self) -> float:
        """Fly time in milliseconds since the fly was made or reset."""

    @property
    def condition(self) -> ConditionName:
        """What this run is a control for."""

    @property
    def seed(self) -> int:
        """The seed of the fly's random input."""

    @property
    def state_hash(self) -> int:
        """A hash of the brain's state."""

    @property
    def precision(self) -> Precision:
        """ "f32" or "f64": the width of the brain's state."""
