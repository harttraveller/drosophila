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


EQUATIONS_WITH_PER_TAU = """
dv/dt = (v_0 + v_leak - v + g + i_held) / t_mbr : volt (unless refractory)
dg/dt = (rho - g) / tau                          : volt (unless refractory)
da/dt = (v - v_0 - a) / tau_adapt                : volt (unless refractory)
t_mbr                                            : second
tau_adapt                                        : second
v_leak                                           : volt
rfc                                              : second
i_held                                           : volt
rho                                              : volt
spiking                                          : boolean
"""
"""Used by a case with per-neuron `tau_membrane`, `release_adapt`, or `v_leak`."""


EQUATIONS_CONDUCTANCE = """
dv/dt = (v_0 + v_leak - v + (g_e / e_exc) * (e_exc - (v - v_0)) + (g_i / (-e_inh)) * (e_inh - (v - v_0)) + i_held) / t_mbr : volt (unless refractory)
dg_e/dt = (rho_e - g_e) / tau : volt (unless refractory)
dg_i/dt = (rho_i - g_i) / tau : volt (unless refractory)
g = g_e - g_i : volt
t_mbr : second
e_exc : volt
e_inh : volt
v_leak : volt
rfc : second
i_held : volt
rho_e : volt
rho_i : volt
spiking : boolean
"""
"""Used by a case with conductance-based shunting synapses, integrated by Brian2's
`exponential_euler` method."""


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
    has_cond = bool(case.conductance)
    has_tau = bool(case.tau_membrane)
    has_per_adapt = bool(case.release_adapt)
    has_v_leak = bool(case.v_leak)
    if adapting and not (has_tau or has_per_adapt or has_v_leak):
        namespace["tau_adapt"] = case.release.adapt * ms
    if has_cond or has_tau or has_per_adapt or has_v_leak:
        namespace.pop("t_mbr", None)
    equations = EQUATIONS_WITH_CURRENT if case.currents else EQUATIONS
    if has_cond:
        chosen = EQUATIONS_CONDUCTANCE
        method = "exponential_euler"
        reset_code = "v = v_rst; g_e = 0 * mV; g_i = 0 * mV"
    elif has_tau or has_per_adapt or has_v_leak:
        chosen = EQUATIONS_WITH_PER_TAU
        method = "exact"
        reset_code = "v = v_rst; g = 0 * mV"
    elif adapting:
        chosen = EQUATIONS_WITH_ADAPTIVE_GRADED
        method = "exact"
        reset_code = "v = v_rst; g = 0 * mV"
    elif case.graded:
        chosen = EQUATIONS_WITH_GRADED
        method = "exact"
        reset_code = "v = v_rst; g = 0 * mV"
    else:
        chosen = equations
        method = "exact"
        reset_code = "v = v_rst; g = 0 * mV"
    neurons = NeuronGroup(
        case.neurons,
        chosen,
        method=method,
        threshold="v > v_th and spiking"
        if (case.graded or has_cond or has_tau or has_per_adapt or has_v_leak)
        else "v > v_th",
        reset=reset_code,
        # The name of the per-neuron variable holding the period. Brian2 has no type
        # annotations, and its default of `False` makes a checker expect a bool here.
        refractory=cast("bool", "rfc"),
        namespace=namespace,
        dt=dt,
    )
    neurons.v = model.v_rest * mV
    if has_cond:
        neurons.g_e = 0 * mV
        neurons.g_i = 0 * mV
        neurons.t_mbr = model.tau_membrane * ms
        neurons.v_leak = 0 * mV
        for neuron, exc_mv, inh_mv in case.conductance:
            neurons[neuron].e_exc = exc_mv * mV
            neurons[neuron].e_inh = inh_mv * mV
    else:
        neurons.g = 0 * mV
        if has_tau or has_per_adapt or has_v_leak:
            neurons.t_mbr = model.tau_membrane * ms
            neurons.v_leak = 0 * mV
            default_tau_adapt = case.release.adapt if case.release.adapt > 0.0 else 100.0
            neurons.tau_adapt = default_tau_adapt * ms
            for neuron, adapt_ms in case.release_adapt:
                neurons[neuron].tau_adapt = (adapt_ms if adapt_ms > 0.0 else 100.0) * ms
    for neuron, tau_ms in case.tau_membrane:
        neurons[neuron].t_mbr = tau_ms * ms
    for neuron, leak_mv in case.v_leak:
        neurons[neuron].v_leak = leak_mv * mV
    if adapting or ((has_tau or has_per_adapt or has_v_leak) and not has_cond):
        neurons.a = 0 * mV
    neurons.rfc = model.refractory * ms
    for neuron in case.exempt:
        neurons[neuron].rfc = 0 * ms
    for neuron, millivolts in case.currents:
        neurons[neuron].i_held = millivolts * mV
    objects: list[object] = [neurons]
    if case.graded or has_cond or has_tau or has_per_adapt or has_v_leak:
        neurons.spiking = [neuron not in set(case.graded) for neuron in range(case.neurons)]
    if case.graded:
        objects.append(graded_release(case, model, neurons, split_conductance=has_cond))

    if case.edges:
        silenced = set(case.silenced)
        if has_cond:
            synapses = Synapses(
                neurons,
                neurons,
                "w_e : volt\nw_i : volt",
                on_pre="g_e += w_e; g_i += w_i",
                delay=model.delay * ms,
                dt=dt,
            )
            synapses.connect(i=[edge[0] for edge in case.edges], j=[edge[1] for edge in case.edges])
            synapses.w_e = [
                0.0 if (source in silenced or count <= 0) else count * model.weight
                for source, _, count in case.edges
            ] * mV
            synapses.w_i = [
                0.0 if (source in silenced or count >= 0) else (-count) * model.weight
                for source, _, count in case.edges
            ] * mV
        else:
            synapses = Synapses(
                neurons, neurons, "w : volt", on_pre="g += w", delay=model.delay * ms, dt=dt
            )
            synapses.connect(i=[edge[0] for edge in case.edges], j=[edge[1] for edge in case.edges])
            # A graded neuron sends no spikes, so its weights are never used.
            synapses.w = [
                0.0 if source in silenced else count * model.weight
                for source, _, count in case.edges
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


def graded_release(
    case: Case, model: Model, neurons: NeuronGroup, *, split_conductance: bool = False
) -> NetworkOperation:
    """What graded neurons do at each step, run after Brian2's threshold and before
    its synapses: after the voltages are updated and before input events are added.

    At step `t` each graded neuron's release is worked out from its voltage. The
    change from what it last sent is put in transit. The changes sent at step
    `t - delay` arrive: each adds its size times the contacts to its targets'
    pulls, and the pulls set `rho` (or `rho_e`, `rho_i`) for the update of step `t + 1`.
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
    contacts_exc = np.maximum(contacts, 0)
    contacts_inh = np.maximum(-contacts, 0)
    ceiling = float(np.floor(release.span / release.step + 0.5))
    # One contact from a sender whose release is one step, in millivolts.
    worth = release.step * (release.rate / 1000.0) * model.tau_synapse * model.weight
    delay = round(model.delay / model.dt)
    sent = np.zeros(case.neurons, dtype=np.int64)
    pull = np.zeros(case.neurons, dtype=np.int64)
    pull_exc = np.zeros(case.neurons, dtype=np.int64)
    pull_inh = np.zeros(case.neurons, dtype=np.int64)
    in_transit: list[Ints] = []

    adapting_mask = np.full(case.neurons, release.adapt > 0.0, dtype=bool)
    for neuron, adapt_ms in case.release_adapt:
        adapting_mask[neuron] = adapt_ms > 0.0
    any_adapting = bool(np.any(adapting_mask))

    def step() -> None:
        above_rest = np.asarray(neurons.v / mV, dtype=np.float64) - model.v_rest
        if any_adapting:
            a_mv = np.asarray(neurons.a / mV, dtype=np.float64)
            above_rest = above_rest - np.where(adapting_mask, a_mv, 0.0)
        steps = np.floor((above_rest + rest) / release.step + 0.5)
        now = np.clip(steps, 0.0, ceiling).astype(np.int64)
        now[~graded | quiet] = 0
        in_transit.append(now - sent)
        sent[:] = now
        if len(in_transit) > delay:
            arrived = in_transit.pop(0)
            if split_conductance:
                pull_exc[:] += arrived @ contacts_exc
                pull_inh[:] += arrived @ contacts_inh
                neurons.rho_e = pull_exc.astype(np.float64) * worth * mV
                neurons.rho_i = pull_inh.astype(np.float64) * worth * mV
            else:
                pull[:] += arrived @ contacts
                neurons.rho = pull.astype(np.float64) * worth * mV

    return NetworkOperation(step, dt=model.dt * ms, when="thresholds", order=1)
