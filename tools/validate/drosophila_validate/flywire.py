"""The published results of Shiu et al. on FlyWire v630, reproduced.

The authors' repository ships the spikes of five experiments (30 trials of 1 s
each). Each is run again here with the same neurons, rate and silencing, and
compared: the firing rate of the motor neuron the paper is about (MN9), how many
neurons become active, and the mean rate of every neuron.

Their input is random and unseeded, so the comparison is statistical. The plan's
criterion is that our MN9 rate falls within one standard deviation of theirs.
"""

import csv
from dataclasses import dataclass
from pathlib import Path

import numpy as np
import numpy.typing as npt
import pyarrow.parquet as pq
from drosophila import rs, shiu

from . import ids
from .measure import graph_file, repository, spread, table

type Ints = npt.NDArray[np.int64]
type Floats = npt.NDArray[np.float64]

TRIALS = 30


@dataclass(frozen=True, kw_only=True)
class Experiment:
    name: str
    """The published result file, without its extension."""
    rate: float
    silenced: tuple[int, ...] = ()


EXPERIMENTS = [
    Experiment(name="sugarR_100Hz", rate=100.0),
    # The file was made at 200 Hz, not the default of 150: its driven neurons fire at 197.
    Experiment(name="sugarR", rate=200.0),
    Experiment(name="sugarR-720575940617937543", rate=100.0, silenced=(720575940617937543,)),
    Experiment(name="sugarR-720575940621754367", rate=100.0, silenced=(720575940621754367,)),
    Experiment(name="sugarR-720575940622695448", rate=100.0, silenced=(720575940622695448,)),
]


def published(path: Path, row_of: dict[int, int], neurons: int) -> Ints:
    """Spikes per trial and neuron from one of the authors' result files."""
    stored = pq.read_table(path)
    trial: Ints = stored["trial"].to_numpy().astype(np.int64)
    rows: Ints = np.asarray([row_of[i] for i in stored["flywire_id"].to_pylist()], dtype=np.int64)
    counts: Ints = np.zeros((TRIALS, neurons), dtype=np.int64)
    np.add.at(counts, (trial, rows), 1)
    return counts


def ours(file: rs.GraphFile, experiment: Experiment, row_of: dict[int, int], seed: int) -> Ints:
    spikes = shiu.run_trials(
        file.graph(),
        [row_of[i] for i in ids.SUGAR],
        slnc=[row_of[i] for i in experiment.silenced],
        params={"r_poi": experiment.rate, "n_run": TRIALS},
        seed=seed,
    )
    return np.stack([
        np.bincount(neurons, minlength=file.neuron_count).astype(np.int64) for _, neurons in spikes
    ])


def run() -> None:
    file = graph_file("flywire-v630")
    row_of = {body_id: row for row, body_id in enumerate(file.body_ids())}
    results = repository() / ".local/reference/Drosophila_brain_model/results/example"
    mn9 = row_of[ids.MN9[0]]
    sugar = [row_of[i] for i in ids.SUGAR]

    print(f"Graph: flywire-v630, file id {file.id[:16]}. {TRIALS} trials of 1 s, seeds 0 to 29.\n")
    rows: list[list[object]] = []
    for experiment in EXPERIMENTS:
        theirs = published(results / f"{experiment.name}.parquet", row_of, file.neuron_count)
        mine = ours(file, experiment, row_of, seed=0)
        a, b = theirs[:, mn9].astype(np.float64), mine[:, mn9].astype(np.float64)
        # Mean rate of every neuron active in either, compared with the difference
        # two sets of 30 random trials would show by chance.
        either = np.flatnonzero((theirs.sum(axis=0) + mine.sum(axis=0)) > 0)
        mean_a, mean_b = theirs[:, either].mean(axis=0), mine[:, either].mean(axis=0)
        error = np.sqrt((theirs[:, either].var(axis=0) + mine[:, either].var(axis=0)) / TRIALS)
        apart = np.abs(mean_a - mean_b) > 3 * np.maximum(error, 1e-9)
        rows.append([
            experiment.name,
            f"{theirs[:, sugar].mean():.1f}, {mine[:, sugar].mean():.1f}",
            spread(a),
            spread(b),
            "yes" if abs(a.mean() - b.mean()) <= a.std() else "NO",
            f"{(theirs.sum(axis=0) > 0).sum()}, {(mine.sum(axis=0) > 0).sum()}",
            f"{(theirs > 0).sum(axis=1).mean():.1f}, {(mine > 0).sum(axis=1).mean():.1f}",
            f"{np.corrcoef(mean_a, mean_b)[0, 1]:.5f}",
            f"{np.abs(mean_a - mean_b).max():.1f}",
            f"{int(apart.sum())} of {len(either)}",
        ])
    print(
        table(
            [
                "Experiment",
                "Driven neurons, Hz (theirs, ours)",
                "MN9, Hz (theirs)",
                "MN9, Hz (ours)",
                "Within their spread",
                "Neurons active in any trial (theirs, ours)",
                "Neurons active per trial (theirs, ours)",
                "Correlation of mean rates",
                "Largest difference in a mean rate, Hz",
                "Neurons more than 3 standard errors apart",
            ],
            rows,
        )
    )

    # Sugar with bitter, which the paper reports to suppress MN9 (its figure 3).
    print("\nSugar at 100 Hz with bitter neurons at a second rate (no published file):\n")
    rows = []
    for bitter_rate in (0.0, 50.0, 100.0, 200.0):
        spikes = shiu.run_trials(
            file.graph(),
            sugar,
            [row_of[i] for i in ids.BITTER],
            params={"r_poi": 100.0, "r_poi2": bitter_rate, "n_run": 12},
            seed=100,
        )
        rates = np.asarray([float((neurons == mn9).sum()) for _, neurons in spikes])
        rows.append([f"{bitter_rate:g}", spread(rates)])
    print(table(["Bitter rate, Hz", "MN9, Hz (12 trials)"], rows))

    looming()


def looming() -> None:
    """LC4 neurons driven at 200 Hz on FlyWire v783, read at the Giant Fiber.

    Cell types are from the FlyWire annotation table of Schlegel et al., which is
    for this release. One reference project reports about 130 Hz from the authors'
    code; that figure was not checked at its source (open question Q018 in vault/question).
    """
    annotations = (
        repository()
        / ".local/reference/flywire_annotations/supplemental_files"
        / "Supplemental_file1_neuron_annotations.tsv"
    )
    file = graph_file("flywire-v783")
    row_of = {body_id: row for row, body_id in enumerate(file.body_ids())}
    cells: dict[str, list[int]] = {"LC4": [], "DNp01": []}
    with annotations.open(newline="") as handle:
        for line in csv.DictReader(handle, delimiter="\t"):
            if line["cell_type"] in cells and int(line["root_id"]) in row_of:
                cells[line["cell_type"]].append(row_of[int(line["root_id"])])
    spikes = shiu.run_trials(
        file.graph(), cells["LC4"], params={"r_poi": 200.0, "n_run": 12}, seed=200
    )
    fiber = np.asarray([
        float(np.isin(neurons, cells["DNp01"]).sum()) / len(cells["DNp01"]) for _, neurons in spikes
    ])
    active = np.asarray([float(len(np.unique(neurons))) for _, neurons in spikes])
    print(
        f"\nFlyWire v783, file id {file.id[:16]}: {len(cells['LC4'])} LC4 neurons at 200 Hz, "
        f"12 trials of 1 s. Giant Fiber ({len(cells['DNp01'])} neurons): {spread(fiber)} Hz each. "
        f"Neurons active per trial: {spread(active)}."
    )


def smell() -> None:
    """The olfactory receptor neurons of FlyWire v783 driven at their resting rate and above.

    The published work drives taste and mechanosensory neurons. This asks what
    the same model does on the same connectome when the nose fires: at 2.2 and
    3.44 Hz, the spontaneous rates measured in the fly (Tobin et al. 2017; Kazama
    and Wilson 2009), and at 20 and 100 Hz. Cell classes are from the FlyWire
    annotation table of Schlegel et al.

    It is run three times: with the published signs; with the local neurons of the
    type lLN1_bc, excitatory in the published files, made inhibitory; and with
    every local neuron of the antennal lobe that excites made inhibitory. The last
    two are not claims about the fly: they say which signs the saturation hangs on.
    """
    annotations = (
        repository()
        / ".local/reference/flywire_annotations/supplemental_files"
        / "Supplemental_file1_neuron_annotations.tsv"
    )
    file = graph_file("flywire-v783")
    row_of = {body_id: row for row, body_id in enumerate(file.body_ids())}
    classes = {
        "olfactory": "Receptor neurons",
        "ALPN": "Projection neurons",
        "ALLN": "Local neurons",
        "Kenyon_Cell": "Kenyon cells",
    }
    cells: dict[str, list[int]] = {name: [] for name in classes}
    lln1: list[int] = []
    with annotations.open(newline="") as handle:
        for line in csv.DictReader(handle, delimiter="\t"):
            if line["cell_class"] in cells and int(line["root_id"]) in row_of:
                cells[line["cell_class"]].append(row_of[int(line["root_id"])])
            if line["cell_type"] == "lLN1_bc" and int(line["root_id"]) in row_of:
                lln1.append(row_of[int(line["root_id"])])

    # The graph's edges, to make the same graph with some neurons' sign changed.
    stored = file.graph().arrays()
    offsets: Ints = np.frombuffer(stored[0], dtype="<u4").astype(np.int64)
    targets: Ints = np.frombuffer(stored[1], dtype="<u4").astype(np.int64)
    counts: Ints = np.frombuffer(stored[2], dtype="<i2").astype(np.int64)
    sources: Ints = np.repeat(np.arange(file.neuron_count, dtype=np.int64), np.diff(offsets))

    def inhibitory(rows: list[int]) -> rs.Graph:
        changed = counts.copy()
        for row in rows:
            changed[offsets[row] : offsets[row + 1]] = -np.abs(
                changed[offsets[row] : offsets[row + 1]]
            )
        return rs.Graph.from_edges(
            file.neuron_count, sources.tolist(), targets.tolist(), changed.tolist()
        )

    local = cells["ALLN"]
    exciting = [row for row in local if counts[offsets[row] : offsets[row + 1]].sum() > 0]
    contacts = np.abs(counts)
    carried = sum(int(contacts[offsets[row] : offsets[row + 1]].sum()) for row in exciting)
    every = sum(int(contacts[offsets[row] : offsets[row + 1]].sum()) for row in local)
    print(
        f"FlyWire v783, file id {file.id[:16]}: {len(cells['olfactory'])} olfactory receptor "
        "neurons driven for 1 s, 4 trials. Rates are spikes per second per neuron.\n"
    )
    print(
        f"Of {len(local)} local neurons of the antennal lobe, {len(exciting)} excite in the "
        f"published files, with {carried} of the local neurons' {every} output contacts; "
        f"{len(lln1)} of them are lLN1_bc.\n"
    )
    graphs = {
        "the published signs": file.graph(),
        "lLN1_bc inhibitory": inhibitory(lln1),
        "every local neuron inhibitory": inhibitory(exciting),
    }
    rows: list[list[object]] = []
    for name, graph in graphs.items():
        for rate in (2.2, 3.44, 20.0, 100.0):
            spikes = shiu.run_trials(
                graph, cells["olfactory"], params={"r_poi": rate, "n_run": 4}, seed=300
            )
            fired = np.stack([
                np.bincount(neurons, minlength=file.neuron_count).astype(np.float64)
                for _, neurons in spikes
            ])
            rows.append([
                name,
                f"{rate:g}",
                spread(fired.sum(axis=1)),
                int((fired.sum(axis=0) > 0).sum()),
                *(f"{fired[:, cells[kind]].mean():.1f}" for kind in classes),
            ])
    print(
        table(
            [
                "Signs",
                "Drive, Hz",
                "Whole network, spikes per second",
                "Neurons active in any trial",
                *classes.values(),
            ],
            rows,
        )
    )
