"""Glutamate receptor calls by cell type, from the data of Davis et al. 2020.

Reads two tables of the article's deposit at GEO (GSE116969): 7a, transcript
abundance by gene and cell type, and 7b, the probability that a gene is
expressed in a cell type under the article's two-state model. Prints, for each
profiled cell type, the call for the glutamate-gated chloride channel GluClα and
the genes of ionotropic glutamate receptors that are called on, as a Markdown
table.

    uv run python scripts/receptor-calls/table.py vault/source/davis-2020/data/geo-GSE116969

The article calls a gene on at a probability of 0.8 or more and off at 0.2 or
less (its Methods); the same thresholds are used here.
"""

import gzip
import sys
from pathlib import Path

P_TABLE = "GSE116969_dataTable7b.genes_x_cells_p_expression.modeled_genes.txt.gz"
TPM_TABLE = "GSE116969_dataTable7a.genes_x_cells_TPM.modeled_genes.txt.gz"
CHANNEL = "GluClalpha"
RECEPTORS = [
    "CG3822",
    "CG11155",
    "Ekar",
    "clumsy",
    "GluRIA",
    "GluRIB",
    "Nmdar1",
    "Nmdar2",
    "GluRIIA",
    "GluRIIB",
    "GluRIIC",
    "GluRIID",
    "GluRIIE",
]
MARKERS = {"VGlut": "glutamate", "VAChT": "acetylcholine", "Gad1": "GABA", "Hdc": "histamine"}
ON, OFF = 0.8, 0.2


def read(path: Path) -> tuple[list[str], dict[str, list[float]]]:
    """A table's column names and, by gene, its numbers for the cell types."""
    with gzip.open(path, "rt", encoding="utf-8", errors="replace") as file:
        cells = file.readline().rstrip("\n").split("\t")[1:]
        # Table 7b ends with columns about the model's fit, after the cell types.
        if "diff.elpd" in cells:
            cells = cells[: cells.index("diff.elpd")]
        rows: dict[str, list[float]] = {}
        for line in file:
            name, *values = line.rstrip("\n").split("\t")
            if name in {CHANNEL, *RECEPTORS, *MARKERS}:
                rows[name] = [float(value) for value in values[: len(cells)]]
    return cells, rows


def main(folder: Path) -> None:
    cells, tpm = read(folder / TPM_TABLE)
    p_cells, p = read(folder / P_TABLE)
    print("| Cell type | Its own transmitter | GluClα | GluClα, TPM | Receptor genes called on |")
    print("|---|---|---|---|---|")
    for column, cell in enumerate(cells):
        at = p_cells.index(cell)
        own = [name for gene, name in MARKERS.items() if p[gene][at] >= ON]
        chance = p[CHANNEL][at]
        call = "on" if chance >= ON else "off" if chance <= OFF else f"unsettled ({chance:.2f})"
        receptors = [gene for gene in RECEPTORS if p[gene][at] >= ON]
        print(
            f"| {cell} | {', '.join(own)} | {call} | {tpm[CHANNEL][column]:.0f} |"
            f" {', '.join(receptors)} |"
        )


if __name__ == "__main__":
    main(Path(sys.argv[1]))
