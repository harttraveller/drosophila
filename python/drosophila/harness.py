"""Harnesses: the data that connects a body's channels to a brain's neurons.

A harness is a JSON text. `rs.Rig` resolves one against a graph file and runs it,
one tick at a time: sensor values in, actuator values out. The format is described
in `crates/drosophila-core/src/harness/format.rs`, and the channels a harness can
name are `rs.channels()`.

    from drosophila import harness, rs

    rig = rs.Rig(harness.literature(), file)
    rig.attach(flies, 0)
    out = rig.tick(flies, 0, harness.sensors({"taste_labellum.sugar": 1.0}), steps=200)
    harness.actuators(out)["proboscis_extend"]
"""

from collections.abc import Mapping, Sequence
from functools import cache
from importlib import resources

from drosophila import rs
from drosophila.literal import ConnectomeName


def literature(dataset: ConnectomeName = "malecns-v1.0") -> str:
    """
    The harness taken from the literature and the reference projects, as JSON.

    Each entry names its source. Which neurons carry a signal is from that source;
    the gains are hand-set and not calibrated.

    Raises:
        FileNotFoundError: Raised if there is no literature harness for the dataset.
    """
    name = f"literature-{dataset}.json"
    return resources.files("drosophila").joinpath("harnesses", name).read_text()


@cache
def _names() -> tuple[tuple[str, ...], tuple[str, ...]]:
    sensor_names, actuator_names = rs.channel_values()
    return tuple(sensor_names), tuple(actuator_names)


def sensors(values: Mapping[str, float]) -> list[float]:
    """
    A full list of sensor values, zero everywhere but where `values` says.

    Args:
        values (Mapping[str, float]): Values by name: `flow_yaw.left`, or
            `airspeed` for a channel with one element.

    Raises:
        KeyError: Raised for a name the channel list does not have.
    """
    names, _ = _names()
    out = [0.0] * len(names)
    for name, value in values.items():
        if name not in names:
            raise KeyError(f"no sensor value '{name}'")
        out[names.index(name)] = value
    return out


def actuators(values: Sequence[float]) -> dict[str, float]:
    """The actuator values a rig returned, by name."""
    _, names = _names()
    return dict(zip(names, values, strict=True))
