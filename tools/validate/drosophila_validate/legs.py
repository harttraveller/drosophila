"""Sugar on the legs against sugar at the proboscis, on MaleCNS under `settled`.

The leg taste cell types and what each tastes are the proposals of Tastekin et al.
2026, as are the neurons read here: the article traces a path from `LgLG4` through
the ascending neuron `AN01B004` to the motor neuron of proboscis extension (`MN9`)
and to a neuron that halts walking, and through `AN05B106` to the pump (`MN11D`).
This drives each group of taste cells alone and reads those neurons, to see how
far along that path the model carries the signal.
"""

from drosophila import preset, rs

from .measure import Run, graph_file, spread, table

FLIES = 12
RATE = 150.0  # the rate the harness gives a taste cell at full strength

STIMULI: tuple[tuple[str, dict[str, list[str]]], ...] = (
    ("Proboscis: LB3b, LB3c", {"subclass": ["labellar bristle"], "type": ["LB3b", "LB3c"]}),
    ("Legs: LgLG3", {"type": ["LgLG3"]}),
    ("Legs: LgLG4", {"type": ["LgLG4"]}),
    ("Legs: LgAG2", {"type": ["LgAG2"]}),
    ("Legs: all three", {"type": ["LgLG3", "LgLG4", "LgAG2"]}),
)
READ: tuple[tuple[str, str], ...] = (
    ("AN01B004", "AN01B004"),
    ("AN05B106", "AN05B106"),
    ("Dandelion", "AN13B002"),
    ("DNg103", "DNg103"),
    ("MN9", "MN9"),
    ("MN11D", "MN11D"),
    ("BDN2", "DNg100"),
    ("oDN1", "DNg97"),
    ("Bluebell", "DNg60"),
    ("P9", "DNp09"),
)


def run() -> None:
    model = preset.SETTLED
    file: rs.GraphFile = graph_file("malecns-v1.0", model.policy())
    graph = file.graph()
    read = [(name, file.select({"type": [kind]})) for name, kind in READ]
    print(f"Model `{model.name}`, graph file id {file.id[:16]}. {FLIES} flies.")
    print(f"Each group driven at {RATE:.0f} events per second for 1 s; the last 0.5 s is read.")
    print("Hz per neuron, mean ± standard deviation over flies.\n")
    print("Neurons read: " + ", ".join(f"{name} ({len(rows)})" for name, rows in read) + ".\n")
    header = ["Driven", "Cells", *(name for name, _ in read), "Whole network, spikes/s"]
    lines: list[list[object]] = []
    for label, where in STIMULI:
        rows = file.select(where)
        flies = Run(graph, FLIES, model=model.model)
        flies.drive(rows, RATE)
        flies.advance(0.5)
        counts = flies.advance(0.5)
        lines.append([
            label,
            len(rows),
            *(spread(counts.rate(group)) if group else "none" for _, group in read),
            spread(counts.total()),
        ])
    print(table(header, lines))
