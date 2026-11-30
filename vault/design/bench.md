How to test a hypothesis about the simulated fly without writing code. Built 2026-11-14 (plan phase 11, the tooling). The code is `crates/drosophila-core/src/bench/`; the command is `flybench`.

## Contents

1. What it is for
2. A variant
3. An experiment
4. Running one
5. A screen
6. What a report holds
7. Rules of use

## 1. What it is for

The project assumes the typing and the model are both wrong somewhere and aims to find where. A hypothesis is a claim that changing one thing brings the simulated fly closer to the real one. The bench makes such a claim a small file: the change is an arm, the fly's known behaviour is an expectation, and the answer comes back in seconds.

Nothing about any one hypothesis is in the tools. A new idea should need a new file, not new code. If it needs new code, the missing piece is general and goes into the bench.

## 2. A variant

A variant says how one arm differs from the graph file and the published model. Everything is optional.

| Field | What it changes |
|---|---|
| `model` | Constants of the model by name: `weight`, `delay`, `tau_synapse` and the rest; and the four of graded release, `release_rest`, `release_span`, `release_rate` and `release_step` |
| `signs` | Gives groups of neurons a sign: 1 excites, -1 inhibits, 0 removes every connection they make. Later rules override earlier ones |
| `edges` | Scales the connections from one group to another. 0 removes them, a negative number reverses them |
| `edge_table` | Scales every connection by a number looked up in a table, by a column of the sending neuron and a column of the receiving one. For a correction that differs from one pair of cell types to the next |
| `condition` | A control: `rewired`, `sides_crossed`, `blank_input` and the others, with `control_seed` |
| `silence` | Takes neurons out: they hear nothing and nothing hears them |
| `mute` | Neurons that still fire, but whose spikes reach no one |
| `hold` | A rate (events per second) or a current (mV) held on neurons for the whole run |
| `gain` | Scales how strongly neurons respond to what reaches them |
| `graded` | Groups of neurons that do not spike: each releases by its voltage, all the time ([[graded neurons]]). In no preset |
| `stand_ins` | Stand-ins the fly is given, by name. `outer photoreceptors` is the one there is: a sender for each column of the eye that lacks outer photoreceptors ([[outer photoreceptors]]; [[deviations]], section 11). In no preset |
| `light` | Light held on columns of the eye for the whole run: a `current` (mV) on every photoreceptor of the `columns` named (all if absent) on the `side` named (both if absent), and on those columns' senders if the stand-in is on. An experimenter's input |
| `sensors` | A value held on a sense for the whole run, so that a stimulus can be an arm |
| `harness` | Changes to the harness, in order: `remove` a channel's entries, `scale` the gain of a sense, `aim` a sense at other neurons, `add_sense`, `add_action` |
| `things` | In a world: things put in, taken out or moved before the run starts |
| `scenario` | In a world: anything else about the scenario, as a JSON merge patch over the scenario file. A list is replaced whole; `null` removes a key |
| `extends` | Other variants, by name, to start from |

- **Neurons are named by a selector** on the graph file's neuron table: `{"type": ["DNg103"]}`, `{"transmitter": ["unclear", "absent"]}`, `{"class": ["gustatory"], "entryNerve": ["ProLN"], "side": ["L"]}`. A selector that picks nothing is refused.
- **Signs and connection changes make a new graph in memory**, in half a second for MaleCNS. No graph file is built.
- **A table of scales is named with its digest.** `{"edge_table": {"file": "~/.drosophila/tables/….tsv", "digest": "418b8a2bfe106f38", "otherwise": 0.65, "finer": 10}}`. The file has three columns with tabs between, `from`, `to` and `scale`; `from` and `to` are values of the neuron table's `type` unless the arm names other columns. A connection the table does not list takes `otherwise` (1 unless given). The table is part of the arm, so the arm gives the first 16 digits of the file's SHA-256 and a file with another is refused. `finer` multiplies every count before it is rounded, so that a count of one or two keeps its fraction: divide the model's `weight` by the same number in the same arm. `uv run validate counts` writes the tables that bring MaleCNS's contact counts to FlyWire's and prints what an arm needs.
- **`latest` is a pointer, not a preset.** As a base or in `extends` it stands for the most recent preset the core carries, `lineage` now ([variant.rs:279](../../crates/drosophila-core/src/bench/variant.rs#L279) `pub const LATEST_IS: &'static str = "lineage";`). It is replaced by that preset's own name when an experiment is read, so a report never says `latest`: the pointer moves when a newer preset is added, and what was run does not.
- **A preset is a variant.** `settled` is four sign rules and a weight, stated as changes to the published graph (`crates/drosophila-core/presets/`). Made in memory it is the same graph, edge for edge, as the graph file built with that preset (`flybench preset settled --against <file>`).
- **Run the bench on the published graph**, the one with every connection in it (`malecns-v1.0.superclass-shiu-min1.graph`), and name the preset in the experiment's `base`. A variant can then undo any part of a preset by giving a later rule.
- **Variants that share a base can be combined**: `"extends": ["H2", "H3"]` takes the base once.
- **An arm can change the fly, the harness or the world**, and the three combine. "The same arena without the sugar" is `{"things": [{"remove": "sugar"}]}`; "image motion at a tenth of its strength" is `{"harness": [{"scale": {"channel": "flow_yaw", "by": 0.1}}]}`; "tethered" is `{"scenario": {"tether": "fixed"}}`. An edit that matches nothing, or a key the scenario does not have, is refused.
- **Which senses the brain hears is part of the scenario**, so it can be an arm: `{"scenario": {"hear": {"ommatidium": true, "flow_yaw": false}}}` gives the brain the light on its photoreceptors and takes one measured feature away. Leg contact and the light on single ommatidia are off unless switched on.

## 3. An experiment

```json
{
  "name": "sugar on the legs",
  "about": "What is done, and what the fly does.",
  "source": "Tastekin et al. 2026",
  "base": ["settled"],
  "variants": [
    {"name": "sugar", "hold": [{"where": {"type": ["LgLG3", "LgLG4", "LgAG2"]}, "rate": 150.0}]},
    {"name": "H1 unpredicted excite", "extends": ["sugar"],
     "signs": [{"where": {"transmitter": ["unclear", "absent"]}, "sign": 1}]}
  ],
  "protocol": {"brain": {"seconds": 1.0, "window": [0.5, 1.0]}},
  "read": {"MN9": {"type": ["MN9"]}},
  "expect": [
    {"measure": "MN9", "variant": "sugar", "is": "above", "value": 5.0,
     "in_fly": "leg stimulation elicits proboscis extension", "source": "Tastekin et al. 2026"}
  ],
  "seeds": 12
}
```

- **An arm called `intact` is always run**: the base and nothing else.
- **Two protocols.**
  - `brain`: the brain alone under the harness. `steps` switch sensor values and held inputs on and off at stated times; measures are taken over `window`.
  - `world`: a scenario, given in place or as `scenario_file`. The body, the world and the scenario's score terms.
- **Measures**, the same for every arm: each group under `read` in spikes per second per neuron; `v:<name>` for each group under `read_voltage`, its mean voltage in millivolts above rest at the end of each tick, for neurons that do not spike; `spikes`, the whole network; `act:<name>` for every actuator value (for an event, times per second); and in a world every score term of the scenario.
- **An expectation** names a measure and an arm and says `higher`, `lower` or `same` than another arm (`intact` unless `than` says otherwise), or `above` or `below` a `value`. `by` is the smallest difference that counts. `higher`, `lower`, `above` and `below` are met only if the difference exceeds both `by` and the 95% Student's $t$ confidence half-width (`noise`, using paired seed differences for two-arm comparisons). `same` with `by > 0` requires the 95% interval to lie within `±by` (`|diff| + noise <= by`), preventing noisy runs from passing trivially.
- `in_fly` and `source` say what the fly does and where that is published. Fill them in: an expectation without a source is a guess.
- `held_out: true` marks an experiment that must not be looked at while the model is being changed.

## 4. Running one

```
cargo run --release -p drosophila-core --bin flybench -- run <experiment file>...
```

| Option | |
|---|---|
| `--graph <file>` | Default: `$DROSOPHILA_GRAPH`, or the published MaleCNS graph in `~/.drosophila/graphs/` |
| `--harness <file>` | Default: `$DROSOPHILA_HARNESS`, or the literature harness, from the repository's root |
| `--seeds <n>` | Overrides the file |
| `--out <folder>` | Writes each report as JSON |
| `--traces` | Keeps the first run of each arm tick by tick |
| `--recordings` | Keeps the first run of each arm in a world, to play back |

The experiments written so far are in `crates/drosophila-core/experiments/`.

## 5. A screen

A screen takes one experiment and many candidates, makes the same change to each in turn, and ranks them by how much one measure moves. `flybench screen <screen file>`. The screens written so far are in `crates/drosophila-core/screens/`.

```json
{
  "name": "what the proboscis needs",
  "experiment_file": "sugar-at-the-proboscis.json",
  "measure": "MN9",
  "candidates": {"between": {"from": {"type": ["LB3b", "LB3c"]}, "to": {"type": ["MN9"]},
                             "hops": 3, "min_contacts": 10, "limit": 100}},
  "seeds": 2
}
```

| Field | |
|---|---|
| `candidates` | `{"types": [...]}`; or `{"where": <selector>}`, one candidate for each value the picked neurons have; or `{"between": ...}`, everything on a short, strong path between two groups, kept to `among` if given. Paths are looked for in the graph file's own graph, so a neuron the base has cut off can still be a candidate |
| `by` | The column that makes a candidate. `type` unless given: `supertype`, `class`, `transmitter`, `side` |
| `on` | The arm of the experiment each candidate starts from and is compared with. `intact` unless given |
| `change` | What is done to each candidate: any variant, with `"$candidate"` where the candidate's selector goes. Silencing unless given. `{"signs": [{"where": "$candidate", "sign": 1}]}` gives each its excitation back |
| `activate` | Short for a change that drives each candidate at a rate |

Arms are run a few at a time, so a screen of hundreds of candidates that each need a graph of their own does not hold them all at once.

## 6. What a report holds

For every arm: what it changes beyond the base, every measure as a mean and a standard deviation, every measure of every run, its variant with everything folded in, and, if asked, a trace and a recording. `Bench::fly` makes the fly an arm's recording replays on. This is what the desktop app will play back: the same world, one arm beside another.

## 7. Rules of use

- **An expectation that is not met is a finding.** It goes into [[findings]]. Never change an expectation, a window or a threshold to make it pass; change it only if the source says something else.
- **A hypothesis is an arm**, written before it is run, with the others beside it.
- **Say what is known by construction.** An expectation that follows from how the harness is written tests the bench, not the fly. Mark its source as this project.
- **Silencing is not muting.** A silenced neuron does not fire, so a decoder that reads it reads nothing.
- **A stimulus as held input fires every driven cell at once**, which overstates what they drive ([[Q015 currents in step|Q015]]). Compare arms; do not trust levels.
