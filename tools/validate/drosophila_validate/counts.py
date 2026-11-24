"""Writes the table that brings MaleCNS's contact counts to FlyWire's, pair by pair.

The published weight per contact was fitted on FlyWire, and MaleCNS counts more
contacts for the same connection, by a factor that differs from one pair of
cell types to the next (`vault/record/fidelity.md`, section 25). This writes,
for each pair of MaleCNS cell types that can be compared, the number a
connection's count is to be multiplied by to have FlyWire's: the female's
contacts over the male's, summed over the pair.

A pair is compared when both of its types are matched by name to a FlyWire
type (a male neuron's `flywireType`, its `type` where that is empty, against a
female neuron's `cell_type`, its `hemibrain_type` where that is empty) and the
female has at least 20 contacts between them. Only the brain is compared:
FlyWire has no nerve cord. Two tables are written:

- one for the pairs whose two types have the same number of cells in both
  animals, where the totals can be set side by side as they are;
- one for every matched pair, comparing the contacts onto one cell of the
  receiving type, which is what a neuron of the model sums. It covers the types
  whose cell numbers differ between the two animals, Kenyon cells among them.

The tables go beside the graph files, in `~/.drosophila/tables/`, and are not
part of the repository: they are made from the two datasets, as a graph file is.
An arm of an experiment names one with its digest (`edge_table`,
`vault/design/bench.md`). What is printed here is what such an arm needs.

FlyWire's cell types are read from the table of neuron annotations of the
`flywire_annotations` repository, as data.
"""

import csv
import hashlib
from pathlib import Path

import numpy as np
import numpy.typing as npt
from pyarrow import feather, parquet

from .measure import repository

ANNOTATIONS = (
    ".local/reference/flywire_annotations/supplemental_files/"
    "Supplemental_file1_neuron_annotations.tsv"
)
HOME = Path.home() / ".drosophila"
OUTPUT = HOME / "tables" / "contacts-flywire-783-over-malecns-v1.0.tsv"
PER_CELL = HOME / "tables" / "contacts-per-receiving-cell-flywire-783-over-malecns-v1.0.tsv"
BY_KIND = HOME / "tables" / "contacts-by-superclass-flywire-783-over-malecns-v1.0.tsv"
LEAST = 20
BRAIN = {
    "cb_intrinsic",
    "cb_sensory",
    "cb_motor",
    "cb_endocrine",
    "descending_neuron",
    "ascending_neuron",
    "visual_projection",
    "visual_centrifugal",
    "ol_intrinsic",
    "ol_sensory",
}

Ints = npt.NDArray[np.int64]


def codes(ids: Ints, known: dict[int, int]) -> Ints:
    """For each id its code in `known`, or -1."""
    unique, inverse = np.unique(ids, return_inverse=True)
    lookup = np.array([known.get(int(value), -1) for value in unique], dtype=np.int64)
    return lookup[inverse]


def sums(first: Ints, second: Ints, weight: Ints, size: int) -> dict[tuple[int, int], int]:
    """The summed weight of every pair of codes; rows with a code of -1 are left out."""
    keep = (first >= 0) & (second >= 0)
    key = first[keep] * size + second[keep]
    unique, inverse = np.unique(key, return_inverse=True)
    total = np.bincount(inverse, weights=weight[keep].astype(np.float64))
    return {
        (int(k) // size, int(k) % size): round(float(t)) for k, t in zip(unique, total, strict=True)
    }


def run() -> None:
    # FlyWire: each neuron's type, and how many cells each type has.
    names: dict[str, int] = {}
    female_type: dict[int, int] = {}
    female_cells: dict[int, int] = {}
    with (repository() / ANNOTATIONS).open(newline="", encoding="utf-8") as file:
        for row in csv.DictReader(file, delimiter="\t"):
            name = row["cell_type"] or row["hemibrain_type"]
            if not name:
                continue
            code = names.setdefault(name, len(names))
            female_type[int(row["root_id"])] = code
            female_cells[code] = female_cells.get(code, 0) + 1

    # MaleCNS: each neuron's matched name, its own type, and whether it is of the brain.
    cells = feather.read_table(
        HOME / "body-annotations-male-cns-v1.0-minconf-0.5.feather",
        columns=["bodyId", "superclass", "type", "flywireType"],
    ).to_pydict()
    male_match: dict[int, int] = {}
    male_cells: dict[int, int] = {}
    own: dict[int, set[str]] = {}
    kind_of: dict[int, str] = {}
    for body, superclass, kind, matched in zip(
        cells["bodyId"], cells["superclass"], cells["type"], cells["flywireType"], strict=True
    ):
        name = matched or kind
        if not name:
            continue
        code = names.setdefault(name, len(names))
        male_cells[code] = male_cells.get(code, 0) + 1
        if superclass in BRAIN:
            male_match[int(body)] = code
            kind_of.setdefault(code, superclass)
            if kind:
                own.setdefault(code, set()).add(kind)
    size = len(names)

    female = parquet.read_table(
        HOME / "Connectivity_783.parquet",
        columns=["Presynaptic_ID", "Postsynaptic_ID", "Connectivity"],
    )
    female_sums = sums(
        codes(female["Presynaptic_ID"].to_numpy(), female_type),
        codes(female["Postsynaptic_ID"].to_numpy(), female_type),
        female["Connectivity"].to_numpy(),
        size,
    )
    male = feather.read_table(HOME / "connectome-weights-male-cns-v1.0-minconf-0.5.feather")
    male_sums = sums(
        codes(male["body_pre"].to_numpy(), male_match),
        codes(male["body_post"].to_numpy(), male_match),
        male["weight"].to_numpy(),
        size,
    )

    everything = {
        int(body): 0
        for body, s in zip(cells["bodyId"], cells["superclass"], strict=True)
        if s in BRAIN
    }
    keep = (codes(male["body_pre"].to_numpy(), everything) == 0) & (
        codes(male["body_post"].to_numpy(), everything) == 0
    )
    brain_contacts = int(male["weight"].to_numpy()[keep].sum())

    for name, per_cell in ((OUTPUT, False), (PER_CELL, True)):
        rows: list[tuple[str, str, float]] = []
        pairs, male_total, female_total = 0, 0, 0
        for (pre, post), contacts in male_sums.items():
            theirs = female_sums.get((pre, post), 0)
            ours, others = male_cells.get(post, 0), female_cells.get(post, 0)
            alike = ours == others and male_cells.get(pre) == female_cells.get(pre)
            if theirs < LEAST or others == 0 or not (per_cell or alike):
                continue
            pairs += 1
            male_total += contacts
            female_total += theirs
            # Per receiving cell: the female's contacts onto one cell of the type
            # over the male's onto one of his.
            scale = theirs * ours / (contacts * others) if per_cell else theirs / contacts
            rows.extend(
                (a, b, scale) for a in sorted(own.get(pre, ())) for b in sorted(own.get(post, ()))
            )
        # Two matched names can share a male type; the first pair written stands.
        seen: set[tuple[str, str]] = set()
        lines = ["from\tto\tscale"]
        for a, b, scale in sorted(rows):
            if (a, b) not in seen:
                seen.add((a, b))
                lines.append(f"{a}\t{b}\t{scale:.4f}")
        text = "\n".join(lines) + "\n"
        name.parent.mkdir(parents=True, exist_ok=True)
        name.write_text(text, encoding="utf-8")

        digest = hashlib.sha256(text.encode()).hexdigest()[:16]
        overall = female_total / male_total
        print(
            "per receiving cell, any matched types:"
            if per_cell
            else "types with equal cell numbers:"
        )
        print(f"  {pairs} pairs of matched types; {len(lines) - 1} pairs of MaleCNS types written")
        print(
            f"  they hold {male_total} of the {brain_contacts} contacts of the male's brain"
            f" ({100 * male_total / brain_contacts:.0f}%)"
        )
        print(
            f"  female contacts over male, summed: {overall:.4f} (male over female {1 / overall:.2f})"
        )
        print(f"  written: {name}")
        print(
            f'  for an arm: "edge_table": {{"file": "~/.drosophila/tables/{name.name}", '
            f'"digest": "{digest}", "otherwise": {overall:.4f}}}'
        )

    # By kind of connection: one number for each pair of superclasses, from the
    # matched pairs of types that have at least LEAST contacts in both animals,
    # each compared by the contacts onto one receiving cell. No number here rests
    # on how one cell type was split in one dataset and not in the other.
    ours_by: dict[tuple[str, str], float] = {}
    theirs_by: dict[tuple[str, str], float] = {}
    for (pre, post), contacts in male_sums.items():
        theirs = female_sums.get((pre, post), 0)
        ours, others = male_cells.get(post, 0), female_cells.get(post, 0)
        if theirs < LEAST or contacts < LEAST or others == 0:
            continue
        kind = (kind_of[pre], kind_of[post])
        ours_by[kind] = ours_by.get(kind, 0.0) + contacts
        theirs_by[kind] = theirs_by.get(kind, 0.0) + theirs * ours / others
    lines = ["from\tto\tscale"]
    for kind in sorted(ours_by):
        if ours_by[kind] >= 10_000:
            lines.append(f"{kind[0]}\t{kind[1]}\t{theirs_by[kind] / ours_by[kind]:.4f}")
    text = "\n".join(lines) + "\n"
    BY_KIND.write_text(text, encoding="utf-8")
    overall = sum(theirs_by.values()) / sum(ours_by.values())
    print("by kind of connection (superclass onto superclass), per receiving cell:")
    for line in lines[1:]:
        print("  " + line.replace("\t", "  "))
    print(f"  female contacts over male, summed: {overall:.4f}")
    print(f"  written: {BY_KIND}")
    print(
        f'  for an arm: "edge_table": {{"file": "~/.drosophila/tables/{BY_KIND.name}", '
        f'"digest": "{hashlib.sha256(text.encode()).hexdigest()[:16]}", "from": "superclass", '
        f'"to": "superclass", "otherwise": {overall:.4f}}}'
    )
