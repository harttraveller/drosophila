"""Writes the preset `lineage` that the core carries for MaleCNS.

The preset is the published model with the sign of some neurons changed and
the weight per contact carried over to this connectome. Why each change is
made, and on what evidence, is in `vault/decision/` (D002) and
`vault/record/deviations.md`. This writes the part of it that has to be worked
out from the dataset: which hemilineages have one clear fast transmitter.

- A neuron with no usable transmitter prediction takes the sign of its
  hemilineage, where at least `SHARE` of the lineage's predicted neurons, `LEAST`
  or more of them, share one fast transmitter. An unpredicted neuron that no
  such lineage speaks for has no effect.
- A local neuron of the antennal lobe that is predicted cholinergic, or has no
  prediction, inhibits.
- Histamine inhibits; dopamine, serotonin and octopamine neurons have no fast
  effect. Both as in the preset `settled`.
- The weight per contact is the published one times `COUNTS`, the ratio of
  FlyWire's contacts to MaleCNS's over the matched pairs of cell types that have
  at least 20 contacts in both animals, each pair compared by the contacts onto
  one receiving cell (`uv run validate counts` prints it, under "by kind of
  connection").

The lineages are read from the published MaleCNS graph file's own neuron table
(`itoleeHl` for the brain, `trumanHl` for the nerve cord), so that the preset's
selectors pick what was counted. Never edit the preset by hand.
"""

import json
from collections import Counter

from .measure import graph_file, repository

OUTPUT = "crates/drosophila-core/presets/lineage.json"
UNPREDICTED = ["unclear", "absent"]
INHIBITORY = {"gaba", "glutamate"}
EXCITATORY = {"acetylcholine"}
MODULATORY = {"dopamine", "serotonin", "octopamine"}
SHARE = 0.9
LEAST = 10
PUBLISHED_WEIGHT = 0.275
COUNTS = 0.609

ABOUT = (
    "The published model with its signs and its weight carried over to MaleCNS on stated "
    "evidence. A neuron with no usable transmitter prediction takes the sign of its "
    "hemilineage where the lineage has one clear fast transmitter, and has no effect where "
    "none speaks for it; a local neuron of the antennal lobe that is predicted cholinergic "
    "or has no prediction inhibits; histamine inhibits; dopamine, serotonin and octopamine "
    "neurons have no fast effect; and a contact weighs the published 0.275 mV times 0.609, "
    "the ratio of FlyWire's contact counts to MaleCNS's. The evidence for each is in "
    "vault/decision (D002) and vault/record/deviations.md."
)


def clear_lineages(lineage: list[str | None], transmitter: list[str | None]) -> dict[str, str]:
    """Each lineage with one clear transmitter among its predicted neurons, and which."""
    counts: dict[str, Counter[str]] = {}
    for name, kind in zip(lineage, transmitter, strict=True):
        if name is None or kind is None or kind in UNPREDICTED:
            continue
        counts.setdefault(name, Counter())[kind] += 1
    clear: dict[str, str] = {}
    for name, kinds in counts.items():
        total = sum(kinds.values())
        kind, most = kinds.most_common(1)[0]
        if total >= LEAST and most / total >= SHARE:
            clear[name] = kind
    return clear


def run() -> None:
    file = graph_file("malecns-v1.0")
    transmitter = file.neuron_text("transmitter")
    signs: list[dict[str, object]] = [
        {"where": {"transmitter": ["histamine"]}, "sign": -1},
        {"where": {"transmitter": ["dopamine", "serotonin", "octopamine"]}, "sign": 0},
        {"where": {"transmitter": UNPREDICTED}, "sign": 0},
    ]
    by_sign: dict[int, list[dict[str, object]]] = {1: [], -1: [], 0: []}
    columns: list[tuple[str, list[str | None], dict[str, str]]] = []
    for column in ("itoleeHl", "trumanHl"):
        lineage = file.neuron_text(column)
        clear = clear_lineages(lineage, transmitter)
        columns.append((column, lineage, clear))
        for sign, kinds in ((1, EXCITATORY), (-1, INHIBITORY), (0, MODULATORY)):
            names = sorted(name for name, kind in clear.items() if kind in kinds)
            if names:
                by_sign[sign].append({
                    "where": {"transmitter": UNPREDICTED, column: names},
                    "sign": sign,
                })
        print(
            f"{column}: {len(clear)} of {len({n for n in lineage if n is not None})} lineages have "
            f"one clear transmitter"
        )
    # Count unique unpredicted neurons across both lineage columns, flagging
    # any neuron whose two clear lineages disagree.
    spoken: Counter[str] = Counter()
    for row, kind in enumerate(transmitter):
        if kind not in UNPREDICTED:
            continue
        found = {
            clear[name]
            for _, lineage, clear in columns
            if (name := lineage[row]) is not None and name in clear
        }
        if not found:
            continue
        if len(found) > 1:
            spoken["conflict"] += 1
        else:
            spoken[next(iter(found))] += 1
    # Apply monoamine zero-sign rules after fast rules so a neuron with a
    # conflicting fast and monoamine lineage stays neutral rather than taking a
    # fast sign silently.
    signs += by_sign[1] + by_sign[-1] + by_sign[0]
    signs.append({
        "where": {"class": ["ALLN"], "transmitter": ["acetylcholine", *UNPREDICTED]},
        "sign": -1,
    })
    unpredicted = sum(kind in UNPREDICTED for kind in transmitter)
    print(
        f"{unpredicted} neurons have no usable prediction; a lineage speaks for "
        f"{sum(spoken.values())} unique neurons: {dict(spoken.most_common())}"
    )
    preset = {
        "name": "lineage",
        "about": ABOUT,
        "model": {"weight": round(PUBLISHED_WEIGHT * COUNTS, 5)},
        "signs": signs,
    }
    path = repository() / OUTPUT
    path.write_text(json.dumps(preset, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(f"written: {OUTPUT}, weight {preset['model']}")
