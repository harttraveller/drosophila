"""The input-output atlas: every sensory unit pulsed alone, every motor and
descending unit recorded.

A unit is one cell type on one side. Each sensory unit is driven at 150 events per
second for 100 ms in a fly of its own, from rest, and the spikes of every motor and
descending unit over those 100 ms are counted. The result is a table with one row
per sensory unit and one column per output unit.

Two uses. It checks the literature harness: for a pair the literature names, the
named input should rank high among all inputs to that output. And it is the first
measurement a search over harnesses needs: which inputs reach which outputs at all.
"""

import json

import numpy as np
import numpy.typing as npt
from drosophila import preset, rs, user

from .measure import graph_file, table

type Floats = npt.NDArray[np.float64]

BATCH = 48
SECONDS = 0.1
RATE = 150.0


def units(file: rs.GraphFile, roles: set[str]) -> tuple[list[str], list[list[int]]]:
    """The names and neurons of the units with these roles."""
    names: list[str] = []
    members: list[list[int]] = []
    for name, role, selector in zip(
        file.unit_text("name"), file.unit_text("role"), file.unit_text("selector"), strict=True
    ):
        if role in roles and name is not None and selector is not None:
            names.append(name)
            members.append(file.select(json.loads(selector)))
    return names, members


def measure(file: rs.GraphFile, model: dict[str, float]) -> tuple[list[str], list[str], Floats]:
    """The atlas: firing rate per neuron of each output unit (columns) while each
    sensory unit (rows) is driven, in spikes per second."""
    inputs, driven = units(file, {"sensory"})
    outputs, read = units(file, {"motor", "descending"})
    neurons = file.neuron_count
    # One column per output unit: averaging a fly's spikes over the unit's neurons.
    average = np.zeros((neurons, len(outputs)))
    for column, members in enumerate(read):
        average[members, column] = 1.0 / (len(members) * SECONDS)
    atlas = np.zeros((len(inputs), len(outputs)))
    for start in range(0, len(inputs), BATCH):
        batch = driven[start : start + BATCH]
        flies = rs.Population(file.graph(), [0] * len(batch), model=model)
        flies.count_neurons(True)
        for fly, members in enumerate(batch):
            flies.drive(fly, members, RATE)
        flies.advance(round(SECONDS * 1000.0 / flies.model["dt"]))
        for fly in range(len(batch)):
            counts = np.frombuffer(flies.neuron_counts(fly), dtype="<u4").astype(np.float64)
            atlas[start + fly] = counts @ average
    return inputs, outputs, atlas


def run() -> None:
    model = preset.SETTLED
    file = graph_file("malecns-v1.0", model.policy())
    inputs, outputs, atlas = measure(file, model.model)
    path = user.cache / "atlas" / f"atlas-{model.name}-{file.id[:16]}.npz"
    path.parent.mkdir(parents=True, exist_ok=True)
    np.savez_compressed(path, inputs=np.asarray(inputs), outputs=np.asarray(outputs), atlas=atlas)

    reached = atlas > 0
    print(
        f"Model `{model.name}`, graph file id {file.id[:16]}. {len(inputs)} sensory units, each "
        f"at {RATE:g} Hz for {SECONDS * 1000:g} ms from rest; {len(outputs)} motor and "
        f"descending units read. Saved to {path}.\n"
    )
    print(
        f"- {int(reached.any(axis=1).sum())} of {len(inputs)} sensory units make at least one "
        f"output unit fire; {int((reached.sum(axis=1) > 50).sum())} reach more than 50.\n"
        f"- {int(reached.any(axis=0).sum())} of {len(outputs)} output units fire for at least "
        f"one sensory unit.\n"
        f"- {reached.mean():.1%} of all input-output pairs show any response.\n"
    )

    # The pair the literature is surest of: sweet taste neurons to the motor neuron
    # that extends the proboscis.
    sweet = [name for name in inputs if name.split("@")[0] in {"LB3b", "LB3c"}]
    body: list[list[object]] = []
    for output in ("MN9@L", "MN9@R"):
        column = atlas[:, outputs.index(output)]
        order = np.argsort(-column, kind="stable")
        rank = {inputs[index]: place + 1 for place, index in enumerate(order.tolist())}
        responding = int((column > 0).sum())
        body.extend(
            [
                output,
                name,
                f"{column[inputs.index(name)]:.0f}",
                f"{rank[name]} of {responding} that reach it"
                if column[inputs.index(name)] > 0
                else "no response",
                ", ".join(
                    f"{inputs[i]} ({column[i]:.0f})" for i in order[:5].tolist() if column[i] > 0
                ),
            ]
            for name in sweet
        )
    print(
        table(
            [
                "Output unit",
                "Sweet taste unit",
                "Response, Hz",
                "Rank among sensory units",
                "The five strongest inputs (Hz)",
            ],
            body,
        )
    )
