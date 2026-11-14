"""MaleCNS: neurons and edges re-derived from the source tables (specification section 5)."""

from dataclasses import dataclass
from pathlib import Path

import numpy as np
from numpy.typing import NDArray

from drosophila_verify import arrow_io
from drosophila_verify.columns import Frame, NumberColumn, number_column, text_column
from drosophila_verify.edges import EdgeBuilder, Edges, lookup, repeated_pairs
from drosophila_verify.jsonshape import Json
from drosophila_verify.kinds import (
    ABSENT,
    ROLES,
    SIDES,
    SIGN_OF_EFFECT,
    TRANSMITTERS,
    UNCLEAR,
    UNKNOWN_SIDE,
    Effect,
    NeuronRule,
    Refused,
    Role,
    Side,
)
from drosophila_verify.policy import Policy
from drosophila_verify.report import some

ROLE_OF_SUPERCLASS: dict[str, Role] = {
    "cb_sensory": "sensory",
    "ol_sensory": "sensory",
    "vnc_sensory": "sensory",
    "sensory_ascending": "sensory",
    "sensory_descending": "sensory",
    "cb_sensory_tbc": "sensory",
    "vnc_sensory_tbc": "sensory",
    "sensory_ascending_tbc": "sensory",
    "cb_motor": "motor",
    "vnc_motor": "motor",
    "descending_neuron": "descending",
    "descending_neuron_tbc": "descending",
    "ascending_neuron": "ascending",
}

# What the manifest calls the removal each neuron rule makes.
REMOVAL_NAME: dict[NeuronRule, str] = {
    "superclass": "no_superclass",
    "traced": "status_not_traced",
    "typed": "no_type",
}

# The annotation column each neuron rule reads.
RULE_COLUMN: dict[NeuronRule, str] = {
    "superclass": "superclass",
    "traced": "status",
    "typed": "type",
}

ADDED_COLUMNS = ("side", "role", "transmitter", "sign", "effect")

# The order in which the manifest lists sign groups: by transmitter, then by effect.
GROUP_LABELS: tuple[str, ...] = (*TRANSMITTERS, UNCLEAR, ABSENT)
GROUP_EFFECTS: tuple[Effect, ...] = ("inhibitory", "none", "modulatory", "excitatory")


@dataclass(frozen=True)
class Neurons:
    body_ids: NDArray[np.int64]
    source_rows: int
    removal: str
    carried: Frame
    """The annotation table restricted to the kept rows, in graph order."""
    side: list[Side]
    role: list[Role | None]
    cell_type: list[str | None]
    transmitter: list[str]
    effect: list[Effect]
    sign: NDArray[np.int8]
    """The sign that goes with each neuron's effect."""


def derive_neurons(policy: Policy, annotations: Path, transmitters: Path) -> Neurons:
    """Steps 1 to 3 of section 5, and the columns the neuron table adds."""
    signs = policy.sign
    if signs is None or policy.neurons not in REMOVAL_NAME:
        raise Refused([f"a MaleCNS build cannot use the policy {policy.label()}"])

    table = arrow_io.read_feather(annotations)
    taken = [name for name in ADDED_COLUMNS if name in table.names]
    if taken:
        raise Refused([f"the annotation table already has the columns {some(taken)}"])
    ids_column = table.frame(["bodyId"]).columns[0]
    if not isinstance(ids_column, NumberColumn) or ids_column.type != "int64":
        raise Refused([f"the annotation column bodyId is {ids_column.storage}, expected int64"])
    if not ids_column.valid.all():
        raise Refused(["the annotation column bodyId has missing values"])
    all_ids = ids_column.values.astype(np.int64)

    selected = np.flatnonzero(_selected(table.frame([RULE_COLUMN[policy.neurons]]), policy.neurons))
    rows = selected[np.argsort(all_ids[selected], kind="stable")].astype(np.int64)
    body_ids = all_ids[rows]
    if len(body_ids) > 1 and not bool((body_ids[1:] > body_ids[:-1]).all()):
        raise Refused(["the kept annotation rows do not have distinct bodyId values"])

    carried = table.take(rows).frame()
    cell_type = carried.text("type")
    transmitter = _transmitters(body_ids, transmitters)

    unmatched = sorted(set(signs.by_type) - {name for name in cell_type if name is not None})
    if unmatched:
        raise Refused([f"by_type names cell types no kept neuron has: {some(unmatched)}"])

    soma = carried.text("somaSide")
    root = carried.text("rootSide")
    effect: list[Effect] = [
        signs.of(name, nt) for name, nt in zip(cell_type, transmitter, strict=True)
    ]
    return Neurons(
        body_ids=body_ids,
        source_rows=table.rows,
        removal=REMOVAL_NAME[policy.neurons],
        carried=carried,
        side=[
            _side(root_value if soma_value is None else soma_value)
            for soma_value, root_value in zip(soma, root, strict=True)
        ],
        role=[
            None if name is None else ROLE_OF_SUPERCLASS.get(name)
            for name in carried.text("superclass")
        ],
        cell_type=cell_type,
        transmitter=transmitter,
        effect=effect,
        sign=np.array([SIGN_OF_EFFECT[name] for name in effect], dtype=np.int8),
    )


def expected_table(neurons: Neurons) -> Frame:
    """The neuron table: the carried columns, then the five added ones."""
    carried = neurons.carried
    return Frame(
        rows=carried.rows,
        names=(*carried.names, *ADDED_COLUMNS),
        columns=(
            *carried.columns,
            text_column(neurons.side),
            text_column(neurons.role),
            text_column(neurons.transmitter),
            number_column("int8", neurons.sign),
            text_column(neurons.effect),
        ),
    )


def derive_edges(policy: Policy, weights: Path, neurons: Neurons) -> Edges:
    """Step 4 of section 5: every weights row through the edge rules."""
    builder = EdgeBuilder(len(neurons.body_ids), policy.min_contacts, policy.self_connections)
    sign = neurons.sign.astype(np.int64)
    slow = np.array([name == "modulatory" for name in neurons.effect], dtype=np.bool_)
    for pre, post, weight in arrow_io.feather_integers(
        weights, ["body_pre", "body_post", "weight"]
    ):
        source = lookup(neurons.body_ids, pre)
        target = lookup(neurons.body_ids, post)
        if len(sign):
            from_row = np.maximum(source, 0)
            builder.add(source, target, weight, sign[from_row], slow[from_row])
        else:
            builder.add(source, target, weight, np.zeros_like(source))

    repeated = repeated_pairs(lambda: arrow_io.feather_integers(weights, ["body_pre", "body_post"]))
    edges = builder.finish()
    if repeated:
        edges.violations.insert(0, f"ordered pairs listed more than once: {some(repeated)}")
    return edges


def sign_groups(neurons: Neurons, edges: Edges) -> Json:
    """The sign groups of section 8: neurons by transmitter, then by effect."""
    transmitter = np.array(neurons.transmitter, dtype=np.str_)
    effect = np.array(neurons.effect, dtype=np.str_)
    groups: list[Json] = []
    for label in GROUP_LABELS:
        for name in GROUP_EFFECTS:
            members = (transmitter == label) & (effect == name)
            if members.any():
                groups.append({
                    "label": label,
                    "sign": SIGN_OF_EFFECT[name],
                    "effect": name,
                    "neurons": int(members.sum()),
                    "edges": int(edges.out_edges[members].sum()),
                    "contacts": int(edges.out_contacts[members].sum()),
                })
    return groups


def role_accounts(neurons: Neurons) -> Json:
    """Per role with at least one neuron: its neurons, its units, its neurons with no unit."""
    accounts: list[Json] = []
    for role in ROLES:
        members = [index for index, value in enumerate(neurons.role) if value == role]
        if not members:
            continue
        typed = [index for index in members if neurons.cell_type[index] is not None]
        units = {(neurons.cell_type[index], neurons.side[index]) for index in typed}
        accounts.append({
            "role": role,
            "neurons": len(members),
            "units": len(units),
            "neurons_without_unit": len(members) - len(typed),
        })
    return accounts


def _selected(frame: Frame, rule: NeuronRule) -> NDArray[np.bool_]:
    """Which annotation rows the neuron rule keeps."""
    name = frame.names[0]
    values = frame.text(name)
    if rule == "traced":
        return np.array([value == "Traced" for value in values], dtype=np.bool_)
    return np.array([value is not None for value in values], dtype=np.bool_)


def _transmitters(body_ids: NDArray[np.int64], path: Path) -> list[str]:
    """Step 2 of section 5: each neuron's transmitter, `absent` without a row or a value."""
    table = arrow_io.read_feather(path)
    allowed = {*TRANSMITTERS, UNCLEAR}
    strange = sorted(
        value
        for value in table.distinct("consensus_nt")
        if value is not None and value not in allowed
    )
    if strange:
        raise Refused([f"consensus_nt holds values that are not transmitters: {some(strange)}"])

    bodies = table.frame(["body"]).columns[0]
    if not isinstance(bodies, NumberColumn) or not bodies.type.startswith(("int", "uint")):
        raise Refused([f"the transmitter column body is {bodies.storage}, expected integers"])
    present = np.flatnonzero(bodies.valid)
    values = bodies.values.astype(np.int64)[present]
    order = np.argsort(values, kind="stable")
    ordered = values[order]
    first = np.searchsorted(ordered, body_ids, side="left")
    last = np.searchsorted(ordered, body_ids, side="right")
    twice = body_ids[last - first > 1]
    if len(twice):
        listed = [str(body) for body in twice.tolist()]
        raise Refused([f"neurons with more than one transmitter row: {some(listed)}"])

    found = np.flatnonzero(last - first == 1)
    rows = present[order[first[found]]].astype(np.int64)
    names = table.take(rows).frame(["consensus_nt"]).text("consensus_nt")
    result = [ABSENT] * len(body_ids)
    for neuron, name in zip(found.tolist(), names, strict=True):
        if name is not None:
            result[neuron] = name
    return result


def _side(value: str | None) -> Side:
    for side in SIDES:
        if side == value:
            return side
    return UNKNOWN_SIDE
