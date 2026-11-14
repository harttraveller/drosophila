"""Literal types used in more than one place. Define a literal here once and import it."""

from typing import Literal

type Side = Literal["left", "right"]
"""A body side, as the fly sees it."""

type Aggregate = Literal["last", "mean"]
"""How samples pushed between two ticks are combined: keep the newest, or average them."""

type DatasetGroup = Literal["malecns", "flywire"]
"""What a source file is for: the MaleCNS brain, or validation against FlyWire."""

type ConnectomeName = Literal["malecns-v1.0", "flywire-v783", "flywire-v630"]
"""A dataset a graph file can be built from."""

type SignPolicyName = Literal["shiu", "cautious"]
"""A built-in rule for the sign of each neuron's outgoing connections."""

type KernelName = Literal["lazy", "dense"]
"""An implementation of the simulation step: `lazy` skips neurons that cannot fire, `dense`
updates every neuron every step and is the reference."""

type Precision = Literal["f32", "f64"]
"""The floating-point width a fly's state is held in."""

type StimulusName = Literal["all", "sugar", "bitter", "water", "light", "smell", "loom", "random"]
"""What `drosophila test` drives: a named group of sensory neurons, sensory neurons picked
at random, or each of those in turn."""

type PresetName = Literal["shiu", "settled"]
"""A named model: the published one, or the published one with declared additions."""

type ConditionName = Literal[
    "intact",
    "blank_input",
    "frozen_input",
    "no_input",
    "sides_crossed",
    "recurrence_off",
    "edges_removed",
    "rewired",
    "weights_shuffled",
    "signs_shuffled",
]
"""What a run is a control for. The first five change the input; the others change the
network, and need the graph `rs.control_graph` gives."""
