"""Runs a case in Brian2. This is the only module that imports it.

The network is built the way the published model builds its own (`model.py` of
Shiu et al.): the same equations, threshold, reset, refractory flag, synapse
statement and delay, integrated exactly. Input events are a spike generator joined
to the neurons one to one, as the Brian2-tested reference projects do.

A case with graded neurons (`vault/design/graded neurons.md`) has one thing that
is not Brian2's own. Brian2 integrates the two equations, with the level a
neuron's synaptic variable is drawn to as a variable of the neuron. What sets
that level is worked out here in NumPy at every step, between Brian2's threshold
and its synapses: each graded neuron's release from its voltage, the changes of
release in transit, and their arrival. Brian2's synapses cannot carry the size of
a change through a delay. That part is therefore this project's rule written a
second time in another language, not Brian2's account of it.
"""

from dataclasses import dataclass
from typing import cast

import brian2
import numpy as np
import numpy.typing as npt
from brian2 import (
    Hz,
    Network,
    NetworkOperation,
    NeuronGroup,
    PoissonInput,
    SpikeGeneratorGroup,
    SpikeMonitor,
    StateMonitor,
    Synapses,
    ms,
    mV,
)
from drosophila.oracle import Model

from .cases import Case

type Floats = npt.NDArray[np.float64]
type Ints = npt.NDArray[np.int64]

EQUATIONS = """
dv/dt = (v_0 - v + g) / t_mbr : volt (unless refractory)
dg/dt = -g / tau               : volt (unless refractory)
rfc                            : second
"""


EQUATIONS_WITH_CURRENT = """
dv/dt = (v_0 - v + g + i_held) / t_mbr : volt (unless refractory)
dg/dt = -g / tau                        : volt (unless refractory)
rfc                                     : second
i_held                                  : volt
"""
"""Used only by a case that holds a current, so that every other case runs the
published equations exactly as published."""


EQUATIONS_WITH_GRADED = """
dv/dt = (v_0 - v + g + i_held) / t_mbr : volt (unless refractory)
dg/dt = (rho - g) / tau                 : volt (unless refractory)
rfc                                     : second
i_held                                  : volt
rho                                     : volt
spiking                                 : boolean
"""
"""Used only by a case with graded neurons. `rho` is the level the synaptic variable
is drawn to; a graded neuron has `spiking` false and never crosses the threshold."""


EQUATIONS_WITH_ADAPTIVE_GRADED = """
dv/dt = (v_0 - v + g + i_held) / t_mbr : volt (unless refractory)
dg/dt = (rho - g) / tau                 : volt (unless refractory)
da/dt = (v - v_0 - a) / tau_adapt       : volt (unless refractory)
rfc                                     : second
i_held                                  : volt
rho                                     : volt
spiking                                 : boolean
"""
"""Used only by a case with adaptive graded release (`release.adapt > 0`). Brian2
integrates `a` (the slow baseline voltage above rest) exactly alongside `v` and `g`."""


@dataclass(frozen=True, kw_only=True)
class Result:
    """What Brian2 made of a case. Voltages are in millivolts."""

    spike_steps: Ints
    spike_neurons: Ints
    v: Floats
    """Final voltage per neuron."""
    g: Floats
    """Final synaptic variable per neuron."""
    v_trace: Floats | None
    """Voltage per step and neuron, at the end of each step, if the case asks for it."""
    g_trace: Floats | None


def version() -> str:
    return str(brian2.__version__)


def run(case: Case, model: Model) -> Result:
    """Runs one case under Brian2's NumPy backend, which needs no compiler."""
    brian2.prefs.codegen.target = "numpy"
    dt = model.dt * ms
    namespace = {
        "v_0": model.v_rest * mV,
        "v_rst": model.v_reset * mV,
        "v_th": model.v_threshold * mV,
        "t_mbr": model.tau_membrane * ms,
        "tau": model.tau_synapse * ms,
    }
    adapting = bool(case.graded) and case.release.adapt > 0.0
    if adapting:
        namespace["tau_adapt"] = case.release.adapt * ms
    equations = EQUATIONS_WITH_CURRENT if case.currents else EQUATIONS
    if adapting:
        chosen = EQUATIONS_WITH_ADAPTIVE_GRADED
    elif case.graded:
        chosen = EQUATIONS_WITH_GRADED
    else:
        chosen = equations
    neurons = NeuronGroup(
        case.neurons,
        chosen,
        method="exact",
        threshold="v > v_th and spiking" if case.graded else "v > v_th",
        reset="v = v_rst; g = 0 * mV",
        # The name of the per-neuron variable holding the period. Brian2 has no type
        # annotations, and its default of `False` makes a checker expect a bool here.
        refractory=cast("bool", "rfc"),
        namespace=namespace,
        dt=dt,
    )
    neurons.v = model.v_rest * mV
    neurons.g = 0 * mV
    if adapting:
        neurons.a = 0 * mV
    neurons.rfc = model.refractory * ms
    for neuron in case.exempt:
        neurons[neuron].rfc = 0 * ms
    for neuron, millivolts in case.currents:
        neurons[neuron].i_held = millivolts * mV
    objects: list[object] = [neurons]
    if case.graded:
        neurons.spiking = [neuron not in set(case.graded) for neuron in range(case.neurons)]
        objects.append(graded_release(case, model, neurons))

    if case.edges:
        synapses = Synapses(
            neurons, neurons, "w : volt", on_pre="g += w", delay=model.delay * ms, dt=dt
        )
        synapses.connect(i=[edge[0] for edge in case.edges], j=[edge[1] for edge in case.edges])
        # A graded neuron sends no spikes, so its weights are never used.
        silenced = set(case.silenced)
        synapses.w = [
            0.0 if source in silenced else count * model.weight for source, _, count in case.edges
        ] * mV
        objects.append(synapses)

    if case.events:
        generator = SpikeGeneratorGroup(
            case.neurons,
            [neuron for _, neuron in case.events],
            [step * model.dt for step, _ in case.events] * ms,
            dt=dt,
        )
        kicks = Synapses(
            generator,
            neurons,
            on_pre="v_post += w_in",
            namespace={"w_in": model.input_weight * mV},
            dt=dt,
        )
        kicks.connect(j="i")
        objects += [generator, kicks]

    for neuron in case.every_step:
        objects.append(
            PoissonInput(
                target=neurons[neuron],
                target_var="v",
                N=1,
                rate=(1000.0 / model.dt) * Hz,
                weight=model.input_weight * mV,
            )
        )

    spikes = SpikeMonitor(neurons)
    objects.append(spikes)
    states = None
    if case.trace:
        # `when="end"`: the default records before the update, which is the state at
        # the end of the previous step. Two projects misread their delays that way.
        states = StateMonitor(neurons, ["v", "g"], record=True, when="end", dt=dt)
        objects.append(states)

    network = Network(*objects)
    network.run(case.steps * dt)

    spike_steps = np.rint(np.asarray(spikes.t / ms, dtype=np.float64) / model.dt).astype(np.int64)
    spike_neurons = np.asarray(spikes.i, dtype=np.int64)
    order = np.lexsort((spike_neurons, spike_steps))
    in_mv = lambda values: np.asarray(values / mV, dtype=np.float64)
    return Result(
        spike_steps=spike_steps[order],
        spike_neurons=spike_neurons[order],
        v=in_mv(neurons.v),
        g=in_mv(neurons.g),
        v_trace=None if states is None else in_mv(states.v).T,
        g_trace=None if states is None else in_mv(states.g).T,
    )


def graded_release(case: Case, model: Model, neurons: NeuronGroup) -> NetworkOperation:
    """What graded neurons do at each step, run after Brian2's threshold and before
    its synapses: after the voltages are updated and before input events are added.

    At step `t` each graded neuron's release is worked out from its voltage. The
    change from what it last sent is put in transit. The changes sent at step
    `t - delay` arrive: each adds its size times the contacts to its targets'
    pulls, and the pulls set `rho` for the update of step `t + 1`.
    """
    release = case.release
    graded = np.zeros(case.neurons, dtype=bool)
    graded[list(case.graded)] = True
    rectified = np.zeros(case.neurons, dtype=bool)
    rectified[list(case.rectified)] = True
    rest = np.where(rectified, 0.0, release.rest)
    quiet = np.zeros(case.neurons, dtype=bool)
    quiet[list(case.silenced)] = True
    contacts = np.zeros((case.neurons, case.neurons), dtype=np.int64)
    for source, target, count in case.edges:
        contacts[source, target] += count
    ceiling = float(np.floor(release.span / release.step + 0.5))
    # One contact from a sender whose release is one step, in millivolts.
    worth = release.step * (release.rate / 1000.0) * model.tau_synapse * model.weight
    delay = round(model.delay / model.dt)
    sent = np.zeros(case.neurons, dtype=np.int64)
    pull = np.zeros(case.neurons, dtype=np.int64)
    in_transit: list[Ints] = []

    def step() -> None:
        above_rest = np.asarray(neurons.v / mV, dtype=np.float64) - model.v_rest
        if release.adapt > 0.0:
            above_rest = above_rest - np.asarray(neurons.a / mV, dtype=np.float64)
        steps = np.floor((above_rest + rest) / release.step + 0.5)
        now = np.clip(steps, 0.0, ceiling).astype(np.int64)
        now[~graded | quiet] = 0
        in_transit.append(now - sent)
        sent[:] = now
        if len(in_transit) > delay:
            pull[:] += in_transit.pop(0) @ contacts
            neurons.rho = pull.astype(np.float64) * worth * mV

    return NetworkOperation(step, dt=model.dt * ms, when="thresholds", order=1)
