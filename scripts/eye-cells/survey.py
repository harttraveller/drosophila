"""What the MaleCNS graph file holds of the eye's first cells.

For the design of the graded neuron (vault/design/graded neurons.md): how many
neurons would be graded and how many connections leave them; how much of the
lamina's photoreceptor input is in the dataset; and what each of the early
visual cell types receives, by the type and the sign of the sender.

It reads the published model's graph file, so a sign printed here is the
published rule's: histamine's contacts print as positive there, and are
negative under the presets `settled` and `lineage`.

    uv run python scripts/eye-cells/survey.py
"""

from collections import Counter

import numpy as np
import numpy.typing as npt
from drosophila_validate.measure import graph_file

type Ints = npt.NDArray[np.int64]
type Flags = npt.NDArray[np.bool_]

OPTIC = ("ol_intrinsic", "ol_sensory")
LAMINA = ("L1", "L2", "L3", "L4", "L5", "Lai", "T1", "C2", "C3", "Lawf1", "Lawf2")
EARLY = (
    "R1-R6",
    "R7y",
    "R8y",
    "L1",
    "L2",
    "L3",
    "L4",
    "L5",
    "Mi1",
    "Tm3",
    "Tm1",
    "Tm2",
    "Mi4",
    "Mi9",
    "Tm9",
    "T4a",
    "T5a",
    "Dm9",
    "Lai",
)


def main() -> None:
    file = graph_file("malecns-v1.0")
    kinds = np.array([value or "" for value in file.neuron_text("type")])
    superclass = np.array([value or "" for value in file.neuron_text("superclass")])
    column = file.neuron_text("eye_column")
    neurons = len(kinds)

    stored = file.graph().arrays()
    offsets: Ints = np.frombuffer(stored[0], dtype="<u4").astype(np.int64)
    targets: Ints = np.frombuffer(stored[1], dtype="<u4").astype(np.int64)
    counts: Ints = np.frombuffer(stored[2], dtype="<i2").astype(np.int64)
    sources: Ints = np.repeat(np.arange(neurons, dtype=np.int64), np.diff(offsets))
    contacts: Ints = np.abs(counts)

    optic: Flags = np.isin(superclass, OPTIC)
    out: Flags = optic[sources]
    print(f"{neurons} neurons, {len(sources)} connections, {int(contacts.sum())} contacts")
    print(
        f"optic lobe intrinsic and sensory neurons: {int(optic.sum())}; connections out of them "
        f"{int(out.sum())} ({int(contacts[out].sum())} contacts), of which onto one another "
        f"{int((out & optic[targets]).sum())}"
    )
    degree = np.bincount(sources, minlength=neurons)
    print(
        f"connections out of one neuron, mean: {degree[optic].mean():.0f} for these, "
        f"{degree[~optic].mean():.0f} for the others"
    )

    sensory = superclass == "ol_sensory"
    print("photoreceptors by type:", Counter(kinds[sensory].tolist()).most_common())
    with_column = np.array([value is not None for value in column])
    print("neurons with an eye column:", Counter(kinds[with_column].tolist()).most_common())

    print("\nThe outer photoreceptors' input to the cells of the lamina:")
    outer: Flags = kinds == "R1-R6"
    for name in LAMINA:
        rows: Flags = kinds == name
        onto: Flags = rows[targets]
        from_outer = onto & outer[sources]
        per_cell = np.bincount(targets[from_outer], weights=contacts[from_outer], minlength=neurons)
        per_cell = per_cell[rows]
        every = float(contacts[onto].sum())
        reached = per_cell > 0
        median = float(np.median(per_cell[reached])) if reached.any() else 0.0
        print(
            f"  {name}: {int(rows.sum())} cells, {int(reached.sum())} with any; median contacts "
            f"where any {median:.0f}; share of all the type's input contacts "
            f"{per_cell.sum() / max(every, 1.0):.3f}"
        )

    print("\nInput by type of sender, signed contacts per receiving cell (published signs):")
    for name in EARLY:
        rows = kinds == name
        onto = rows[targets]
        by: Counter[str] = Counter()
        for sender, count in zip(kinds[sources[onto]].tolist(), counts[onto].tolist(), strict=True):
            by[sender] += count
        cells = int(rows.sum())
        top = sorted(by.items(), key=lambda item: -abs(item[1]))[:9]
        listed = ", ".join(f"{sender or 'untyped'} {count / cells:+.0f}" for sender, count in top)
        print(f"  {name} ({cells}): {listed} | all {contacts[onto].sum() / cells:.0f}")

    print("\nWhat the photoreceptors reach, contacts by type of receiver:")
    for name in ("R1-R6", "R7y", "R7p", "R7d", "R8y", "R8p", "R8d"):
        rows = kinds == name
        of = rows[sources]
        to: Counter[str] = Counter()
        for receiver, count in zip(kinds[targets[of]].tolist(), contacts[of].tolist(), strict=True):
            to[receiver] += count
        listed = ", ".join(
            f"{receiver or 'untyped'} {count}" for receiver, count in to.most_common(8)
        )
        print(f"  {name} ({int(rows.sum())}): {listed}")


if __name__ == "__main__":
    main()
