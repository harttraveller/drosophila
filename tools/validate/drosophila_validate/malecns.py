"""The open model questions of the plan's phase 3, on MaleCNS.

Every experiment drives a named group of neurons with random input, as the
published model does, in 12 flies with seeds 0 to 11, and reports means and
standard deviations over the flies.
"""

from collections.abc import Sequence
from dataclasses import dataclass

import numpy as np
from drosophila import preset, rs

from .measure import Counts, Run, graph_file, malecns_policy, remove_graph, spread, table

FLIES = 12

REGIONS: dict[str, dict[str, list[str]]] = {
    "sensory": {"role": ["sensory"]},
    "optic lobe": {"superclass": ["ol_intrinsic"]},
    "visual projection": {"superclass": ["visual_projection", "visual_centrifugal"]},
    "central brain": {"superclass": ["cb_intrinsic"]},
    "nerve cord": {"superclass": ["vnc_intrinsic"]},
    "ascending": {"role": ["ascending"]},
    "descending": {"role": ["descending"]},
    "motor": {"role": ["motor"]},
}

STIMULI: dict[str, dict[str, list[str]]] = {
    "sugar": {"subclass": ["labellar bristle"], "type": ["LB3b", "LB3c"]},
    "bitter": {"subclass": ["labellar bristle"], "type": ["LB1a", "LB1b", "LB1c", "LB1d"]},
    "light": {"superclass": ["ol_sensory"]},
    "smell": {"class": ["olfactory"]},
    "loom": {"type": ["LC4", "LPLC2"]},
}


@dataclass(frozen=True, kw_only=True)
class Signs:
    """A sign policy for MaleCNS: the effect of the transmitter groups the published
    rule does not speak about. The rest is as published (acetylcholine excites,
    GABA and glutamate inhibit)."""

    name: str
    histamine: int
    monoamines: int
    """Dopamine, serotonin and octopamine: 1, or 0 for no fast effect."""
    unknown: int
    """Neurons without a usable transmitter prediction: 1, or 0 for no effect."""

    def policy(self, min_contacts: int = 1) -> str:
        monoamine: int | str = 1 if self.monoamines else "modulatory"
        return malecns_policy(
            f"{self.name}",
            min_contacts=min_contacts,
            histamine=self.histamine,
            dopamine=monoamine,
            serotonin=monoamine,
            octopamine=monoamine,
            unknown=self.unknown,
        )


SHIU = Signs(name="shiu", histamine=1, monoamines=1, unknown=1)
CAUTIOUS = Signs(name="cautious", histamine=-1, monoamines=0, unknown=0)
KNOWN = Signs(name="known-only", histamine=0, monoamines=0, unknown=0)
"""Only the three transmitters the published rule names have an effect. This is the
graph one reference project (`drosophila-brain-mlx`) built for MaleCNS."""

FACTORIAL = [
    Signs(name=f"h{'p' if h > 0 else 'n'}-m{m}-u{u}", histamine=h, monoamines=m, unknown=u)
    for h in (1, -1)
    for m in (1, 0)
    for u in (1, 0)
]
"""Every combination of the three choices; `hp-m1-u1` is `shiu`, `hn-m0-u0` is `cautious`."""


def rows(file: rs.GraphFile, where: dict[str, list[str]]) -> list[int]:
    return file.select(where)


def thousands(counts: Counts) -> str:
    """Whole-network spikes per second, in thousands, over the flies."""
    total = counts.total() / 1000.0
    return f"{total.mean():,.0f} ± {total.std():,.0f}"


def sustained(counts: Counts, driven_rate: float) -> str:
    """How many flies still fire well after the input stopped."""
    return f"{int((counts.total() > driven_rate).sum())} of {len(counts.total())}"


def signs() -> None:
    """Which sign for histamine, the monoamines and unpredicted neurons?

    Each graph is driven for 0.5 s, measured over the second half of that, then
    left without input for 0.5 s and measured over the second half of that.
    """
    stimuli = ("sugar", "light", "smell")
    header = ["Signs (histamine, monoamines, unknown)", "Fast edges"]
    for name in stimuli:
        header += [f"{name}: spikes/s during, thousands", f"{name}: after, thousands"]
    header += ["sugar: MN9, Hz", "Flies still active 0.25 s after input ends (sugar, light, smell)"]
    body: list[list[object]] = []
    for sign in [*FACTORIAL, KNOWN]:
        policy = sign.policy()
        file = graph_file("malecns-v1.0", policy)
        mn9 = rows(file, {"type": ["MN9"]})
        line: list[object] = [
            f"{sign.name} ({sign.histamine:+d}, {sign.monoamines}, {sign.unknown})",
            f"{file.edge_count:,}",
        ]
        still: list[str] = []
        proboscis = ""
        for name in stimuli:
            driven = rows(file, STIMULI[name])
            run = Run(file.graph(), FLIES)
            run.drive(driven, 150.0)
            run.advance(0.25)
            during = run.advance(0.25)
            run.release(driven)
            run.advance(0.25)
            after = run.advance(0.25)
            line += [thousands(during), thousands(after)]
            still.append(sustained(after, 1000.0))
            if name == "sugar":
                proboscis = spread(during.rate(mn9))
        line += [proboscis, ", ".join(still)]
        body.append(line)
        if sign.name not in {"hp-m1-u1", "hn-m0-u0"}:
            remove_graph("malecns-v1.0", policy)
        print(table(header, [line]).splitlines()[-1], flush=True)
    print()
    print(table(header, body))


def reference() -> None:
    """The one independent MaleCNS figure: `drosophila-brain-mlx` drives the 17 sweet
    neurons of the right labellum at 100 Hz on a graph where only acetylcholine,
    GABA and glutamate have an effect, for 30 trials of 1 s. It reports MN9 at
    52.97 Hz on the left and 0.20 Hz on the right, and 1,036,265 spikes from 5,021
    neurons over the 30 trials."""
    policy = KNOWN.policy()
    file = graph_file("malecns-v1.0", policy)
    instance = file.neuron_text("instance")
    pick = lambda *names: [row for row, name in enumerate(instance) if name in names]
    driven = pick("LB3b_R", "LB3c_R")
    run = Run(file.graph(), 30)
    run.drive(driven, 100.0)
    counts = run.advance(1.0)
    left, right = counts.rate(pick("MN9_L")), counts.rate(pick("MN9_R"))
    print(
        table(
            ["", "Reported", "Ours (30 flies, seeds 0 to 29)"],
            [
                ["Neurons driven", 17, len(driven)],
                ["MN9 left, Hz", "52.97", spread(left)],
                ["MN9 right, Hz", "0.20", spread(right)],
                ["Spikes over the 30 trials", "1,036,265", f"{int(counts.per_fly.sum()):,}"],
                [
                    "Neurons active in any trial",
                    "5,021",
                    f"{int((counts.per_fly.sum(axis=0) > 0).sum()):,}",
                ],
                ["Fast edges in the graph", "not stated", f"{file.edge_count:,}"],
            ],
        )
    )
    remove_graph("malecns-v1.0", policy)


def onset() -> None:
    """How fast, and where, activity spreads under the published signs and under
    `cautious`: spikes per second per neuron in each region, in 50 ms windows."""
    for sign, stimuli in ((SHIU, ("sugar", "light")), (CAUTIOUS, ("sugar", "light"))):
        file = graph_file("malecns-v1.0", sign.policy())
        regions = {name: rows(file, where) for name, where in REGIONS.items()}
        for stimulus in stimuli:
            driven = rows(file, STIMULI[stimulus])
            run = Run(file.graph(), FLIES)
            run.drive(driven, 150.0)
            body: list[list[object]] = []
            for window in range(10):
                if window == 6:
                    run.release(driven)
                counts = run.advance(0.05)
                body.append([
                    f"{window * 50} to {window * 50 + 50}" + (" (no input)" if window >= 6 else ""),
                    f"{counts.total().mean() / 1000:,.0f}",
                    *(f"{counts.rate(members).mean():.2f}" for members in regions.values()),
                ])
            print(
                f"\n{sign.name}, {stimulus} ({len(driven):,} neurons at 150 Hz, then released):\n"
            )
            print(table(["Window, ms", "All spikes/s, thousands", *regions], body), flush=True)


def sustainers() -> None:
    """Which neurons keep firing after the input has ended, under `cautious`?

    From 0.25 s to 0.5 s after the end of 0.5 s of input, the cell types with the
    most spikes, with the transmitter predicted for them.
    """
    file = graph_file("malecns-v1.0", CAUTIOUS.policy())
    types = np.asarray([name or "(no type)" for name in file.neuron_text("type")], dtype=object)
    transmitter = file.neuron_text("transmitter")
    superclass = file.neuron_text("superclass")
    names, index = np.unique(types, return_inverse=True)
    members = np.bincount(index)
    first = {name: int(np.flatnonzero(index == k)[0]) for k, name in enumerate(names)}
    for stimulus in ("sugar", "loom", "smell"):
        driven = rows(file, STIMULI[stimulus])
        run = Run(file.graph(), FLIES)
        run.drive(driven, 150.0)
        run.advance(0.5)
        run.release(driven)
        run.advance(0.25)
        after = run.advance(0.25)
        per_neuron = after.per_fly.mean(axis=0) / after.seconds
        by_type = np.bincount(index, weights=per_neuron)
        total = float(per_neuron.sum())
        firing = int((per_neuron > 1.0).sum())
        order = np.argsort(-by_type)[:12]
        print(
            f"\ncautious, after {stimulus}: {total:,.0f} spikes/s from {firing:,} neurons "
            f"firing above 1 Hz. The 12 most active cell types carry "
            f"{by_type[order].sum() / total:.0%} of it:\n"
        )
        print(
            table(
                ["Cell type", "Neurons", "Hz per neuron", "Share", "Transmitter", "Superclass"],
                [
                    [
                        names[k],
                        int(members[k]),
                        f"{by_type[k] / members[k]:.0f}",
                        f"{by_type[k] / total:.0%}",
                        transmitter[first[str(names[k])]],
                        superclass[first[str(names[k])]],
                    ]
                    for k in order
                ],
            ),
            flush=True,
        )


def weights() -> None:
    """Which weight per contact, with which contact threshold?

    Two pathways are read at once: sugar to MN9, and looming (LC4 and LPLC2) to the
    Giant Fiber. Smell is added as the stimulus that most easily starts activity
    that outlasts it. A usable weight gives both pathways a response and lets the
    network fall silent when the input ends.

    "During" is the second half of 0.5 s of input. "After" is from 0.25 s to 0.5 s
    after the input ended, with the number of flies (of 12) still firing then.
    """
    scale = (0.05, 0.075, 0.1, 0.125, 0.15, 0.2, 0.275, 0.32)
    probes = (("sugar", "MN9"), ("loom", "DNp01"), ("smell", None))
    for sign in (SHIU, CAUTIOUS):
        for min_contacts in (1, 3, 5):
            policy = sign.policy(min_contacts)
            file = graph_file("malecns-v1.0", policy)
            body: list[list[object]] = []
            for weight in scale:
                line: list[object] = [f"{weight:g}"]
                for stimulus, readout in probes:
                    driven = rows(file, STIMULI[stimulus])
                    run = Run(file.graph(), FLIES, model={"weight": weight})
                    run.drive(driven, 150.0)
                    run.advance(0.25)
                    during = run.advance(0.25)
                    run.release(driven)
                    run.advance(0.25)
                    after = run.advance(0.25)
                    if readout:
                        line.append(spread(during.rate(rows(file, {"type": [readout]}))))
                    line += [
                        thousands(during),
                        f"{thousands(after)} ({int((after.total() > 0).sum())})",
                    ]
                body.append(line)
            print(
                f"\n{sign.name}, edges of at least {min_contacts} contacts "
                f"({file.edge_count:,} edges):\n"
            )
            print(
                table(
                    [
                        "Weight, mV per contact",
                        "sugar: MN9, Hz",
                        "sugar: during, thousands/s",
                        "sugar: after (flies active)",
                        "loom: Giant Fiber, Hz",
                        "loom: during",
                        "loom: after (flies active)",
                        "smell: during",
                        "smell: after (flies active)",
                    ],
                    body,
                ),
                flush=True,
            )
            if min_contacts != 1:
                remove_graph("malecns-v1.0", policy)


def compare(a: Counts, b: Counts, readout: Sequence[int]) -> list[object]:
    """Two sets of flies on the same stimulus, compared as populations."""
    mean_a, mean_b = a.per_fly.mean(axis=0) / a.seconds, b.per_fly.mean(axis=0) / b.seconds
    either = (mean_a + mean_b) > 0
    return [
        spread(a.rate(readout)),
        spread(b.rate(readout)),
        f"{a.total().mean():,.0f}, {b.total().mean():,.0f}",
        f"{a.active().mean():,.0f}, {b.active().mean():,.0f}",
        f"{np.corrcoef(mean_a[either], mean_b[either])[0, 1]:.5f}",
    ]


COMPARISON = [
    "Graph and stimulus",
    "Readout, Hz (first)",
    "Readout, Hz (second)",
    "All spikes/s (first, second)",
    "Neurons active per fly (first, second)",
    "Correlation of mean rates",
]


def cases() -> list[tuple[str, rs.GraphFile, list[int], list[int], float]]:
    """Graph, driven neurons, readout neurons and rate for the two comparisons below."""
    from . import ids

    fly = graph_file("flywire-v630")
    row_of = {body_id: row for row, body_id in enumerate(fly.body_ids())}
    male = graph_file("malecns-v1.0", CAUTIOUS.policy())
    return [
        (
            "FlyWire v630, sugar at 100 Hz, MN9",
            fly,
            [row_of[i] for i in ids.SUGAR],
            [row_of[ids.MN9[0]]],
            100.0,
        ),
        (
            "MaleCNS cautious, sugar at 150 Hz, MN9",
            male,
            rows(male, STIMULI["sugar"]),
            rows(male, {"type": ["MN9"]}),
            150.0,
        ),
        (
            "MaleCNS cautious, loom at 150 Hz, Giant Fiber",
            male,
            rows(male, STIMULI["loom"]),
            rows(male, {"type": ["DNp01"]}),
            150.0,
        ),
    ]


def step() -> None:
    """Is a step of 0.5 ms acceptable in place of 0.1 ms? 2 s of input, 12 flies each."""
    body: list[list[object]] = []
    for name, file, driven, readout, rate in cases():
        results: list[Counts] = []
        for dt in (0.1, 0.5):
            run = Run(file.graph(), FLIES, model={"dt": dt})
            run.drive(driven, rate)
            results.append(run.advance(2.0))
        body.append([name, *compare(results[0], results[1], readout)])
    print("First: 0.1 ms. Second: 0.5 ms.\n")
    print(table(COMPARISON, body))


def width() -> None:
    """Do 32-bit and 64-bit state agree in population statistics over 10 s?

    The same seeds, so the same input events; the two then drift apart spike by
    spike, and what is compared is the statistics.
    """
    body: list[list[object]] = []
    for name, file, driven, readout, rate in cases():
        results: list[Counts] = []
        for precision in ("f32", "f64"):
            run = Run(file.graph(), FLIES, precision=precision)
            run.drive(driven, rate)
            results.append(run.advance(10.0))
        body.append([name, *compare(results[0], results[1], readout)])
    print("First: 32-bit. Second: 64-bit. 10 s of input.\n")
    print(table(COMPARISON, body))


def presets() -> None:
    """The two named models side by side, and the second with each addition off.

    Each stimulus is given for 0.5 s and measured over the second half of that;
    "after" is from 0.25 s to 0.5 s after it ended.
    """
    stimuli = ("sugar", "bitter", "light", "smell", "loom")
    readouts = {"sugar": "MN9", "loom": "DNp01"}
    variants = [preset.SHIU, preset.SETTLED]
    variants += [preset.SETTLED.without(addition.name) for addition in preset.SETTLED.additions]
    labels = ["shiu", "settled"] + [
        f"settled without: {addition.name}" for addition in preset.SETTLED.additions
    ]
    header = ["Model"]
    for name in stimuli:
        header += [f"{name}: during, thousands/s", f"{name}: after (flies active)"]
    header += ["sugar: MN9, Hz", "sugar with bitter: MN9, Hz", "loom: Giant Fiber, Hz"]
    body: list[list[object]] = []
    for label, variant in zip(labels, variants, strict=True):
        policy = variant.policy()
        file = graph_file("malecns-v1.0", policy)
        line: list[object] = [label]
        read: dict[str, str] = {}
        for name in stimuli:
            driven = rows(file, STIMULI[name])
            run = Run(file.graph(), FLIES, model=variant.model)
            run.drive(driven, 150.0)
            run.advance(0.25)
            during = run.advance(0.25)
            run.release(driven)
            run.advance(0.25)
            after = run.advance(0.25)
            line += [thousands(during), f"{thousands(after)} ({int((after.total() > 0).sum())})"]
            if name in readouts:
                read[name] = spread(during.rate(rows(file, {"type": [readouts[name]]})))
        both = Run(file.graph(), FLIES, model=variant.model)
        both.drive(rows(file, STIMULI["sugar"]), 150.0)
        both.drive(rows(file, STIMULI["bitter"]), 150.0)
        both.advance(0.25)
        mixed = spread(both.advance(0.25).rate(rows(file, {"type": ["MN9"]})))
        line += [read["sugar"], mixed, read["loom"]]
        body.append(line)
        print(table(header, [line]).splitlines()[-1], flush=True)
        if variant.name not in {"shiu", "settled"}:
            remove_graph("malecns-v1.0", policy)
    print()
    print(table(header, body))
