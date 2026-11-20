"""Contact counts of MaleCNS against FlyWire, cell type pair by cell type pair.

For hypothesis H2 of the runaway (vault/record/saturation.md): the published
weight per contact was fitted on FlyWire, and MaleCNS counts more contacts. This
asks whether it counts more of them everywhere alike.

Both tables of connections are the ones the graph files are built from. A cell
type is matched by name: the male neuron's `flywireType` (its `type` where that
is empty) against the female neuron's `cell_type` (its `hemibrain_type` where
that is empty). Only pairs of types with the same number of cells in both
animals are kept, and only pairs with at least 20 contacts in the female.

    uv run python scripts/contact-counts/compare.py ~/.drosophila <annotations.tsv>

The second argument is FlyWire's table of neuron annotations
(`Supplemental_file1_neuron_annotations.tsv` of the flywire_annotations
repository; a copy is in `vault/source/berg-2025/repo/`). It is read as data.
"""

import sys
from pathlib import Path

import numpy as np
import numpy.typing as npt
import pandas as pd
from pyarrow import feather, parquet

BRAIN = [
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
]
CLASSES = ["Kenyon_Cell", "ALPN", "ALLN", "MBON", "DAN"]

Floats = npt.NDArray[np.float64]
Flags = npt.NDArray[np.bool_]


def line(name: str, male: Floats, female: Floats, where: Flags) -> None:
    """One row: the pairs picked by `where`, their summed ratio and its spread."""
    if not where.any():
        print(f"{name:48s} none")
        return
    m, f = male[where], female[where]
    low, median, high = np.quantile(m / f, [0.25, 0.5, 0.75])
    print(
        f"{name:48s} pairs {int(where.sum()):6d}  total {m.sum() / f.sum():.2f}"
        f"  median {median:.2f}  quartiles {low:.2f} to {high:.2f}"
    )


def main(home: Path, annotations: Path) -> None:
    female_cells = pd.read_csv(
        annotations,
        sep="\t",
        low_memory=False,
        usecols=["root_id", "cell_type", "hemibrain_type"],
    )
    female_cells["t"] = female_cells["cell_type"].fillna(female_cells["hemibrain_type"])
    female_type = female_cells.set_index("root_id")["t"]
    female = parquet.read_table(
        home / "Connectivity_783.parquet",
        columns=["Presynaptic_ID", "Postsynaptic_ID", "Connectivity"],
    ).to_pandas()
    female["pre"] = female["Presynaptic_ID"].map(female_type)
    female["post"] = female["Postsynaptic_ID"].map(female_type)

    male_cells = feather.read_table(
        home / "body-annotations-male-cns-v1.0-minconf-0.5.feather",
        columns=["bodyId", "superclass", "class", "type", "flywireType"],
    ).to_pandas()
    male_cells["t"] = male_cells["flywireType"].fillna(male_cells["type"])
    by_body = male_cells.set_index("bodyId")
    male = feather.read_table(
        home / "connectome-weights-male-cns-v1.0-minconf-0.5.feather"
    ).to_pandas()
    male["pre"] = male["body_pre"].map(by_body["t"])
    male["post"] = male["body_post"].map(by_body["t"])
    in_brain = male["body_pre"].map(by_body["superclass"]).isin(BRAIN) & male["body_post"].map(
        by_body["superclass"]
    ).isin(BRAIN)
    male = male[in_brain]
    print(
        f"FlyWire 783: {len(female)} connections, {female['Connectivity'].sum()} contacts."
        f" MaleCNS, brain: {len(male)} connections, {male['weight'].sum()} contacts."
    )

    typed = male_cells.dropna(subset=["t"])
    cells_male: dict[str, int] = typed.groupby("t").size().to_dict()
    cells_female: dict[str, int] = female_cells.dropna(subset=["t"]).groupby("t").size().to_dict()
    superclass: dict[str, str] = typed.groupby("t")["superclass"].first().dropna().to_dict()
    cell_class: dict[str, str] = typed.groupby("t")["class"].first().dropna().to_dict()

    for least in (1, 5):
        m = male[male["weight"] >= least].dropna(subset=["pre", "post"])
        f = female[female["Connectivity"] >= least].dropna(subset=["pre", "post"])
        pairs = pd.concat(
            [
                m.groupby(["pre", "post"])["weight"].sum().rename("male"),
                f.groupby(["pre", "post"])["Connectivity"].sum().rename("female"),
            ],
            axis=1,
        ).dropna()
        pairs = pairs.reset_index()
        pre = [str(v) for v in pairs["pre"].tolist()]
        post = [str(v) for v in pairs["post"].tolist()]
        male_all = pairs["male"].to_numpy(dtype=float)
        female_all = pairs["female"].to_numpy(dtype=float)
        keep = np.array([
            cells_male.get(a) == cells_female.get(a) and cells_male.get(b) == cells_female.get(b)
            for a, b in zip(pre, post, strict=True)
        ]) & (female_all >= 20)
        pre = [a for a, k in zip(pre, keep, strict=True) if k]
        post = [b for b, k in zip(post, keep, strict=True) if k]
        m, f = male_all[keep], female_all[keep]
        pre_s = np.array([superclass.get(a, "") for a in pre])
        post_s = np.array([superclass.get(b, "") for b in post])
        pre_c = np.array([cell_class.get(a, "") for a in pre])
        post_c = np.array([cell_class.get(b, "") for b in post])
        central = (pre_s == "cb_intrinsic") & (post_s == "cb_intrinsic")
        both_ways = set(zip(pre, post, strict=True))
        reciprocal = np.array([(b, a) in both_ways for a, b in zip(pre, post, strict=True)])
        itself = np.array([a == b for a, b in zip(pre, post, strict=True)])
        every = np.ones(len(pre), dtype=bool)
        print(f"\nConnections of at least {least} contact(s) in both. Male contacts over female:")
        line("all pairs of types", m, f, every)
        line("central brain onto central brain", m, f, central)
        line("  where each type also contacts the other", m, f, central & reciprocal)
        line("  a type onto itself", m, f, central & itself)
        line("onto descending neurons", m, f, post_s == "descending_neuron")
        line("onto motor neurons of the brain", m, f, post_s == "cb_motor")
        line(
            "visual projection onto central brain",
            m,
            f,
            (pre_s == "visual_projection") & (post_s == "cb_intrinsic"),
        )
        line(
            "optic lobe onto optic lobe",
            m,
            f,
            (pre_s == "ol_intrinsic") & (post_s == "ol_intrinsic"),
        )
        for name in CLASSES:
            line(f"onto {name}", m, f, post_c == name)
            line(f"from {name}", m, f, pre_c == name)
        for low, high in ((20, 50), (50, 200), (200, 1000), (1000, 10**9)):
            line(f"female contacts {low} to {high}", m, f, (f >= low) & (f < high))


if __name__ == "__main__":
    main(Path(sys.argv[1]).expanduser(), Path(sys.argv[2]))
