Continued from [[2026-11-20 the footing read into the vault and its first experiments]], on the next step named there: a correction of contact counts by pair of cell types, for [[Q014 cause of runaway|Q014]]. It led further than counts. No default was changed and no preset was added.

## Built

- **A rule in the bench: `edge_table`** ([[bench]]). An arm can scale every connection by a number looked up in a table by the two neurons' cell types, with a scale for what the table does not list and a way to keep fractions of a contact. The arm names the table's digest; a file with another is refused. Tested on the nine-neuron graph (`crates/drosophila-core/tests/bench.rs`). An arm without a table is written as before, so no saved run changes.
- **`uv run validate counts`** writes two such tables from the two datasets into `~/.drosophila/tables/`: one for pairs of types with the same number of cells in both animals (13% of the contacts of the male's brain), one comparing the contacts onto one receiving cell (76%). They are not in the repository.
- **`uv run validate flywire-smell`** runs the published model on FlyWire with its olfactory receptor neurons driven.
- Six experiment files and two screens (`crates/drosophila-core/experiments/`, `screens/`).

## Found

[[fidelity]], section [[fidelity#26. The runaway: counts pair by pair, signs carried from FlyWire, and FlyWire with its nose firing|26]]; [[findings#39. The published model runs away on FlyWire too, when the nose fires at its resting rate|findings 39]] and [[findings#40. On MaleCNS the spread of the runaway hangs on the sign of a handful of cell types, most of them without a transmitter prediction|40]].

- **Counts alone are not the cause.** With three quarters of the brain's contacts brought to FlyWire's, the network still fires without end after sugar.
- **Signs are most of MaleCNS's part.** 122 cell types excite here where the published model's FlyWire files have them inhibitory, most for want of a prediction in MaleCNS. Made inhibitory, they nearly end the runaway after sugar; with FlyWire's counts as well, MaleCNS answers sugar and falls silent. Four types, eleven neurons, each bring it back alone.
- **Part of the runaway is the model's own.** On FlyWire itself, the antennal lobe and mushroom body saturate when the receptor neurons fire at their resting rate. The record had said the runaway was not a property of the model on the connectome it was made for; that held for sugar only, and [[saturation]] now says so.

## Changed in the notes

[[saturation]] (sections 2, 4 and 6), [[Q014 cause of runaway|Q014]], [[Q012 lln1 bc sign|Q012]], [[limitations#^C1|limitation C1]], [[bench]], `AGENTS.md`.

## Not done

- The transmitter of the eight cell types was not read at a source. FlyWire's label is a prediction, and its later annotations disagree with the published model's files for three of the eight.
- No variant was made a preset. The candidate is in [[Q014 cause of runaway|Q014]]'s next steps: unpredicted cell types take the sign of their FlyWire counterpart. It waits on that reading and a decision note.
- Whether the antennal lobe's activity outlasts its input on FlyWire was not run.
- The comparison of signs was made with a scratch script and its two lists of types are written into the experiment files; only the counts have a kept generator.
