"""How the outer photoreceptors of MaleCNS fall into the columns of the lamina.

For the design of what stands in for the outer photoreceptors the dataset lacks
(vault/design/outer photoreceptors.md). The dataset gives a column of the medulla
(two hex coordinates) to the neurons of fifteen cell types, among them L1, L2, L3
and T1, and to no photoreceptor R1-R6. This counts: which column each R1-R6 neuron
would be given by the lamina cells it contacts, how sure that is, how many
photoreceptors each column then has, what one photoreceptor puts on each cell of
its column, and what comes back onto it.

    uv run python scripts/eye-cells/cartridges.py
"""

import math
from collections import Counter, defaultdict
from pathlib import Path

import numpy as np
import numpy.typing as npt
from drosophila_validate.measure import graph_file
from pyarrow import feather

type Ints = npt.NDArray[np.int64]

ANNOTATIONS = Path.home() / ".drosophila" / "body-annotations-male-cns-v1.0-minconf-0.5.feather"
ANCHORS = ("L1", "L2", "L3", "T1")
"""The cell types of the lamina that the dataset assigns to a column."""


def main() -> None:
    file = graph_file("malecns-v1.0")
    kinds = [value or "" for value in file.neuron_text("type")]
    sides = [value or "" for value in file.neuron_text("side")]
    bodies = [int(body) for body in file.body_ids()]
    row_of = {body: row for row, body in enumerate(bodies)}
    neurons = len(kinds)

    table = feather.read_table(
        ANNOTATIONS, columns=["bodyId", "assignedOlHex1", "assignedOlHex2"]
    ).to_pydict()
    column: dict[int, tuple[str, int, int]] = {}
    for body, hex1, hex2 in zip(
        table["bodyId"], table["assignedOlHex1"], table["assignedOlHex2"], strict=True
    ):
        row = row_of.get(int(body))
        if row is None or hex1 is None or hex2 is None or math.isnan(hex1):
            continue
        column[row] = (sides[row], int(hex1), int(hex2))
    by_type = Counter(kinds[row] for row in column)
    print("neurons with a column, by type:", sorted(by_type.items(), key=lambda item: -item[1]))

    stored = file.graph().arrays()
    offsets: Ints = np.frombuffer(stored[0], dtype="<u4").astype(np.int64)
    targets: Ints = np.frombuffer(stored[1], dtype="<u4").astype(np.int64)
    counts: Ints = np.abs(np.frombuffer(stored[2], dtype="<i2").astype(np.int64))
    sources: Ints = np.repeat(np.arange(neurons, dtype=np.int64), np.diff(offsets))

    outer = [row for row in range(neurons) if kinds[row] == "R1-R6"]
    print(f"\n{len(outer)} R1-R6 neurons; by side {Counter(sides[row] for row in outer)}")

    # The column each photoreceptor's contacts onto the anchor types point to.
    given: dict[int, tuple[str, int, int]] = {}
    shares: list[float] = []
    none = 0
    other_side = 0
    for row in outer:
        votes: Counter[tuple[str, int, int]] = Counter()
        for edge in range(int(offsets[row]), int(offsets[row + 1])):
            target = int(targets[edge])
            if kinds[target] in ANCHORS and target in column:
                votes[column[target]] += int(counts[edge])
        if not votes:
            none += 1
            continue
        best, most = votes.most_common(1)[0]
        given[row] = best
        shares.append(most / sum(votes.values()))
        other_side += best[0] != sides[row]
    share = np.array(shares)
    print(
        f"given a column: {len(given)}; with no contact onto a cell that has one: {none}; "
        f"given a column on the other side from the photoreceptor's own: {other_side}"
    )
    print(
        "share of a photoreceptor's contacts onto L1, L2, L3 and T1 that go to its column: "
        f"median {np.median(share):.3f}, 10th percentile {np.percentile(share, 10):.3f}, "
        f"below 0.8 in {int((share < 0.8).sum())}, below 0.5 in {int((share < 0.5).sum())}"
    )

    columns = {(side, hex1, hex2) for side, hex1, hex2 in column.values()}
    per_column = Counter(given.values())
    for side in ("R", "L"):
        every = [key for key in columns if key[0] == side]
        spread = Counter(per_column.get(key, 0) for key in every)
        print(
            f"side {side}: {len(every)} columns; photoreceptors per column: "
            + ", ".join(f"{count}: {spread[count]}" for count in sorted(spread))
        )

    # What one photoreceptor puts on each cell type of its own column, and of others.
    own: dict[str, list[int]] = defaultdict(list)
    elsewhere: Counter[str] = Counter()
    total: Counter[str] = Counter()
    for row, home in given.items():
        mine: Counter[str] = Counter()
        for edge in range(int(offsets[row]), int(offsets[row + 1])):
            target = int(targets[edge])
            kind = kinds[target] or "untyped"
            total[kind] += int(counts[edge])
            if column.get(target) == home:
                mine[kind] += int(counts[edge])
            elif target in column:
                elsewhere[kind] += int(counts[edge])
        for kind in ANCHORS:
            own[kind].append(mine.get(kind, 0))
    print("\nContacts from one photoreceptor onto the cell of its own column:")
    for kind in ANCHORS:
        values = np.array(own[kind])
        there = values[values > 0]
        print(
            f"  {kind}: with any {len(there)} of {len(values)}; where any: median "
            f"{np.median(there):.0f}, quartiles {np.percentile(there, 25):.0f} to "
            f"{np.percentile(there, 75):.0f}; onto cells of other columns in all "
            f"{elsewhere[kind]} of {total[kind]} contacts"
        )
    print(
        "all contacts out of the photoreceptors given a column, by receiving type: "
        + ", ".join(f"{kind} {count}" for kind, count in total.most_common(14))
    )

    # Columns with six: what the cell of the column receives from all its photoreceptors.
    full = {key for key, count in per_column.items() if count == 6}
    members: dict[tuple[str, int, int], list[int]] = defaultdict(list)
    for row, home in given.items():
        members[home].append(row)
    print(f"\ncolumns with exactly six photoreceptors: {len(full)}")
    cell_at: dict[tuple[str, tuple[str, int, int]], list[int]] = defaultdict(list)
    for row, home in column.items():
        cell_at[(kinds[row], home)].append(row)
    for kind in ANCHORS:
        sums: list[int] = []
        for key in full:
            cells = set(cell_at.get((kind, key), []))
            if not cells:
                continue
            received = 0
            for row in members[key]:
                for edge in range(int(offsets[row]), int(offsets[row + 1])):
                    if int(targets[edge]) in cells:
                        received += int(counts[edge])
            sums.append(received)
        values = np.array(sums)
        if len(values):
            print(
                f"  {kind} of a column with six: {len(values)} cells; contacts from the six: "
                f"median {np.median(values):.0f}, quartiles {np.percentile(values, 25):.0f} "
                f"to {np.percentile(values, 75):.0f}"
            )

    # What comes back onto a photoreceptor.
    is_outer = np.array([kind == "R1-R6" for kind in kinds])
    onto = is_outer[targets]
    back: Counter[str] = Counter()
    for sender, count in zip(sources[onto].tolist(), counts[onto].tolist(), strict=True):
        back[kinds[sender] or "untyped"] += count
    print(
        f"\ncontacts onto the {len(outer)} photoreceptors, by sending type "
        f"(per photoreceptor {sum(back.values()) / len(outer):.0f}): "
        + ", ".join(f"{kind} {count}" for kind, count in back.most_common(12))
    )


if __name__ == "__main__":
    main()
