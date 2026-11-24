The user said on 2026-11-24 to go on with wiring the eye. This is the first of the three pieces named to them: a stand-in for the outer photoreceptors MaleCNS does not hold, so that every column of the eye can be lit and a single column read ([[Q023 photoreceptor columns|Q023]], steps 2 and 4). No preset was changed and no default moved.

## Found in the dataset

- **The dataset places the neurons of fifteen cell types in columns** (`assignedOlHex1`, `assignedOlHex2` of its annotation table: 23,720 neurons). The project had read only the authors' spreadsheet of L1, R7 and R8.
- **An outer photoreceptor's column can be read from its contacts**: 3,343 of 3,377 placed, nearly all with every contact in one column. An inference of the project's.
- **Few columns are whole**: 240 of 1,771 have exactly six outer photoreceptors and 946 have none ([[fidelity]], section [[fidelity#33. The columns of the lamina, and the stand-in for their missing photoreceptors|33]]; `scripts/eye-cells/cartridges.py`).

## Built

- **A design, written first**, and the experiment file with it: [[outer photoreceptors]]; `crates/drosophila-core/experiments/light-on-every-column.json`.
- **Each neuron's column**, as `optic_column` in the neuron table in memory, with `outer_photoreceptors` (`uv run validate columns` writes the table; [[graph file format]], section 10). `eye_column` is as it was.
- **In the kernel, a sender**: a graded cell that is not a neuron of the graph. The fly's neurons and every table of them are unchanged.
- **The stand-in**: one sender for each column with fewer than six outer photoreceptors, with the contacts a whole column shows, times the share missing (`crates/drosophila-core/src/sim/lamina.rs`). Declared in [[deviations]], section 11.
- **In the bench**: `stand_ins` and `light` in a variant ([[bench]]).

## Checked

- A fly with senders gives the same voltages, to the last bit in the dense kernel, as a fly whose graph has each sender as a graded neuron; dense against lazy; a checkpoint holds them.
- A fly with no sender gives the same result hashes as before ([[benchmarks]]).
- `uv run check`.

## Run

- **The stand-in does what it is declared to do**: the L1 and L2 of a column with no photoreceptor come within 3 mV of those of a whole column, dark and lit. Light on one column moves that column's lamina cells and no other's. 11 of 14 expectations met.
- **What it shows about the eye** ([[findings#46. With every column given its photoreceptors, every L1 and L2 sits below where its release stops, and the only ones that were in range were the ones light could not reach|finding 46]]): with every column whole, every L1 and L2 sits more than 35 mV below rest in the dark, below where its release stops. In the first run the only L1 cells in range were those light could not reach. Mi1 does not rise anywhere.
- Light is a current held by the experimenter in every lit arm.

## Changed

- [[fidelity]], section 33; [[findings]], entry 46; [[deviations]], section 11; [[limitations]], A6.
- Tickets: [[Q023 photoreceptor columns|Q023]] (steps 2 and 4 done, a sixth step added), [[Q032 where a graded cell rests|Q032]] (its first next step done, and what the run adds).
- [[backlog]]: what is left of the stand-in.

## Not done

- **The eye still does not see.** The simulated eye's light does not reach the outer photoreceptors or the senders, light is not yet turned into a photoreceptor's voltage, and where a column looks is still laid out by rule.
- **Nothing was done about the working point** ([[Q032 where a graded cell rests|Q032]]). The stand-in makes it worse in the sense that it now holds in every column.
- **Not in the Python package, the app or a recording.**
- **Three expectations not met** were recorded and not looked into: small movements of the lamina cells where none was predicted.
