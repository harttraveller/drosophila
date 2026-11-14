"""FlyWire: neurons and edges re-derived from the source tables (specification section 6)."""

from dataclasses import dataclass
from pathlib import Path

import numpy as np
from numpy.typing import NDArray

from drosophila_verify import arrow_io
from drosophila_verify.columns import Frame, number_column, text_column
from drosophila_verify.edges import EdgeBuilder, Edges, repeated_pairs
from drosophila_verify.jsonshape import Json
from drosophila_verify.kinds import SIGN_OF_EFFECT, Effect, Refused
from drosophila_verify.policy import Policy
from drosophila_verify.report import some

LIST_HEADER = ",Completed"
FLAGS = {"True": True, "False": False}

CONNECTIVITY_COLUMNS = (
    "Presynaptic_ID",
    "Postsynaptic_ID",
    "Presynaptic_Index",
    "Postsynaptic_Index",
    "Connectivity",
    "Excitatory",
    "Excitatory x Connectivity",
)

# The columns the neuron table adds to those of the neuron list.
ADDED_COLUMNS = ("sign", "effect")

# The sign groups of a FlyWire manifest, always all three, in this order, each
# with the effect of its neurons.
GROUPS: tuple[tuple[str, Effect], ...] = (
    ("inhibitory", "inhibitory"),
    ("no_outputs", "none"),
    ("excitatory", "excitatory"),
)

# A FlyWire neuron's effect follows from the sign of its outgoing rows.
EFFECT_OF_SIGN: dict[int, Effect] = {1: "excitatory", -1: "inhibitory", 0: "none"}


@dataclass(frozen=True)
class Listed:
    """The neuron list. Row `i` of the list has index `i` in the connectivity table."""

    ids: NDArray[np.int64]
    completed: NDArray[np.bool_]
    order: NDArray[np.int64]
    """The list row of each graph row: the list sorted by ascending identifier."""

    @property
    def body_ids(self) -> NDArray[np.int64]:
        return self.ids[self.order]


def read_list(policy: Policy, path: Path) -> Listed:
    """Step 1 of section 6: every row of the neuron list is a neuron."""
    if policy.neurons != "listed" or policy.sign is not None:
        raise Refused([f"a FlyWire build cannot use the policy {policy.label()}"])
    # Lines end with a line feed, with or without a carriage return. Empty lines are ignored.
    text = path.read_bytes().decode("utf-8")
    numbered = [
        (number, line.removesuffix("\r")) for number, line in enumerate(text.split("\n"), start=1)
    ]
    lines = [(number, line) for number, line in numbered if line]
    if not lines or lines[0][1] != LIST_HEADER:
        raise Refused([f"the neuron list does not start with the header {LIST_HEADER!r}"])
    ids: list[int] = []
    completed: list[bool] = []
    bad: list[str] = []
    for number, line in lines[1:]:
        identifier, _, flag = line.partition(",")
        if identifier.isascii() and identifier.isdigit() and flag in FLAGS:
            ids.append(int(identifier))
            completed.append(FLAGS[flag])
        else:
            bad.append(f"line {number} {line!r}")
    if bad:
        raise Refused([
            f"neuron list rows that are not an identifier and True or False: {some(bad)}"
        ])
    all_ids = np.array(ids, dtype=np.int64)
    order = np.argsort(all_ids, kind="stable").astype(np.int64)
    ordered = all_ids[order]
    if len(ordered) > 1 and not bool((ordered[1:] > ordered[:-1]).all()):
        raise Refused(["the neuron list names an identifier more than once"])
    return Listed(ids=all_ids, completed=np.array(completed, dtype=np.bool_), order=order)


def derive_edges(policy: Policy, path: Path, listed: Listed) -> tuple[Edges, NDArray[np.int8]]:
    """Steps 2 to 4 of section 6. Returns the edges and each neuron's sign, in graph order."""
    count = len(listed.ids)
    rank = np.zeros(count, dtype=np.int64)
    rank[listed.order] = np.arange(count, dtype=np.int64)
    builder = EdgeBuilder(count, policy.min_contacts, policy.self_connections)
    excites = np.zeros(count, dtype=np.bool_)
    inhibits = np.zeros(count, dtype=np.bool_)
    faults = {"index out of range": 0, "identifier": 0, "sign": 0, "product": 0}

    for batch in arrow_io.parquet_integers(path, CONNECTIVITY_COLUMNS):
        pre_id, post_id, pre, post, contacts, sign, product = batch
        inside = (pre >= 0) & (pre < count) & (post >= 0) & (post < count)
        faults["index out of range"] += int((~inside).sum())
        pre, post = np.where(inside, pre, 0), np.where(inside, post, 0)
        if count:
            named = (listed.ids[pre] == pre_id) & (listed.ids[post] == post_id)
            faults["identifier"] += int((inside & ~named).sum())
        faults["sign"] += int((np.abs(sign) != 1).sum())
        faults["product"] += int((product != contacts * sign).sum())
        excites[pre[inside & (sign > 0)]] = True
        inhibits[pre[inside & (sign < 0)]] = True
        source = np.where(inside, rank[pre] if count else -1, -1)
        target = np.where(inside, rank[post] if count else -1, -1)
        builder.add(source, target, contacts, sign)

    repeated = repeated_pairs(lambda: arrow_io.parquet_integers(path, CONNECTIVITY_COLUMNS[2:4]))
    edges = builder.finish()
    violations = edges.violations
    messages = {
        "index out of range": "rows whose index names no row of the neuron list",
        "identifier": "rows whose index does not name the neuron whose identifier the row gives",
        "sign": "rows whose Excitatory is neither 1 nor -1",
        "product": "rows whose Excitatory x Connectivity is not the product of the two",
    }
    violations += [f"{found} {messages[fault]}" for fault, found in faults.items() if found]
    mixed = listed.ids[excites & inhibits]
    if len(mixed):
        names = [str(identifier) for identifier in mixed.tolist()]
        violations.append(f"neurons with outgoing edges of both signs: {some(names)}")
    if repeated:
        violations.append(f"ordered pairs of indexes listed more than once: {some(repeated)}")

    sign_by_index = excites.astype(np.int8) - inhibits.astype(np.int8)
    return edges, sign_by_index[listed.order]


def expected_table(listed: Listed, sign: NDArray[np.int8]) -> Frame:
    """The neuron table: `bodyId`, `Completed`, `sign` and `effect`, in graph order."""
    return Frame(
        rows=len(listed.ids),
        names=("bodyId", "Completed", *ADDED_COLUMNS),
        columns=(
            number_column("int64", listed.body_ids),
            number_column("bool", listed.completed[listed.order]),
            number_column("int8", sign),
            text_column([EFFECT_OF_SIGN[value] for value in sign.tolist()]),
        ),
    )


def sign_groups(sign: NDArray[np.int8], edges: Edges) -> Json:
    groups: list[Json] = []
    for label, effect in GROUPS:
        value = SIGN_OF_EFFECT[effect]
        members = sign == value
        groups.append({
            "label": label,
            "sign": value,
            "effect": effect,
            "neurons": int(members.sum()),
            "edges": int(edges.out_edges[members].sum()),
            "contacts": int(edges.out_contacts[members].sum()),
        })
    return groups
