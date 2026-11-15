# DQL, the Drosophila Query Language: proposed syntax and semantics

A proposal, written 2026-11-15 at the user's request (`meta/human/ideas.md`: "maybe create a DSL for interacting with the brain data"). Nothing here is built. The name and the rule for case (section 3) are the user's, given the same day. Section 11 lists the decisions that are still the user's.

What was read to write it: `AGENTS.md`, `bench.md`, the experiment, scenario, screen and preset files, the type definitions in `bench/`, `harness/format.rs`, `data/table.rs`, `sim/scenario.rs`, `sim/live.rs`, `sim/world.rs`, the headings and rules of `plan.md`, `backlog.md`, `graph-file-format.md` and the public surface of the Python package. Not read: `fidelity.md`, `findings.md`, `app-design.md`, the kernel, the body. `flybench` was not run. Statements about what the core does today come from `bench.md` and the type definitions.

## Contents

1. What the repository already has
2. What DQL is, and what it is not
3. Lexical rules and case
4. Neuron expressions
5. Quantities
6. Declarations: preset, experiment, screen, scenario, harness
7. Queries
8. Sessions: a running simulation
9. Semantics
10. What the core would need, in order
11. Decisions for the user
12. Grammar

## 1. What the repository already has

The project already has a data language. It is written in JSON and read by serde:

| Thing | Type in the core | Written today as |
|---|---|---|
| A group of neurons | `data::Selector` | `{"type": ["LB3b", "LB3c"], "side": ["L"]}` |
| A change to the fly, the harness or the world | `bench::Variant` | an entry of `variants`, or a preset file |
| An experiment | `bench::Experiment` | `crates/drosophila-core/experiments/*.json` |
| A screen | `bench::Screen` | `crates/drosophila-core/screens/*.json` |
| A world and what happens in it | `sim::Scenario` | `crates/drosophila-core/scenarios/*.json` |
| Which neurons a channel drives or is read from | `harness::Harness` | `literature-malecns-v1.0.json` |
| Something done by hand to a running simulation | `sim::Act` | a command from the app |

What JSON does not give:

- **Checking against the dataset.** A misspelt type name is found only when the selector picks nothing. A misspelt value in a list that also has a correct value is not found at all.
- **Units.** A protocol's times are seconds, a decoder's are milliseconds, a hold is events per second or millivolts depending on which key is used. Nothing checks them.
- **Groups of neurons beyond one conjunction.** A selector cannot say "or" or "not", and cannot say "everything within two connections of these". A screen can (`between`), an experiment cannot.
- **Length.** `sugar-at-the-proboscis.json` is 126 lines. The same experiment in section 6 is 24.
- **A text form for a live session.** What the app does to a running simulation, and the debugger in the backlog (breakpoints on a population's rate, step, run to a condition), have no written form.
- **Queries.** There is no way to ask the neuron table or the graph a question without Python.

## 2. What DQL is, and what it is not

**Recommendation: a surface syntax over the types the core already has, not a second engine.** A DQL file is parsed, checked and turned into the same `Experiment`, `Screen`, `Scenario`, `Harness` and `Variant` values the JSON files make. Everything after that (the runs, the reports, a variant's tag, recordings, the app's playback) is unchanged.

Reasons:

- Plan rule 17 puts every capability in the Rust crate, and `bench.md` says a new idea should need a new file and not new code. A language with its own evaluator would be a second place where capabilities live.
- The backlog already records one thing stated twice (`settled`, in Rust and in Python). A language that does not reduce to the core's types would be a third statement.
- A report can then say which experiment it ran by the hash of the elaborated form, so a `.json` file and a `.dql` file that say the same thing give the same report.

What it is not:

- **Not a general-purpose language.** No user-defined functions, no loops over run-time values, no arithmetic on what a run measures. Every file elaborates to a finite value in bounded time. The Python package remains the way to write a program.
- **Not a way to add a mechanism to the fly.** Section 9 says how the fidelity rules of `AGENTS.md` are kept by what the grammar can and cannot say.
- **Not a table language.** Section 7 has a few queries. Analysis of the neuron table beyond them belongs in Python, where the table is already an Arrow table.

The three things the request names map onto it like this:

| Request | Part of DQL |
|---|---|
| Interacting with a connectome | Neuron expressions (section 4), queries (section 7) |
| Conducting experiments | Declarations (section 6) |
| Controlling | Sessions (section 8) and harness declarations (section 6). Connecting a harness to a robot's devices stays in Python (`Fly.wire`, `Fly.attach`) |

I took "controlling" to mean acting on a running simulation and stating the sense and action wiring. If it meant something else, section 8 is the part to change.

A DQL file has the extension `.dql`.

## 3. Lexical rules and case

- **Comment:** `#` to the end of the line. A comment is not data. Text that should reach a report goes in `about`, `in_fly` or `source`.
- **Word:** `[A-Za-z0-9_]+`. Column names, channel names, cell types and declared names are words. `02_07` (an eye column) is a word.
- **String:** `"..."`, with `\"` and `\\`. Texts (`about`, `in_fly`, `source`), file paths and the dataset's name are strings. A value from the dataset that is not a word (`"labellar bristle"`) or that is a keyword is written as a string.
- **Number:** a decimal number, with an optional fraction and exponent. A word made only of digits is read as a number where the grammar asks for one, and as text where it asks for a value.
- **Quantity:** a number followed by a unit (section 5).
- **Statements** end at a line end or `;`. Blocks are in `{ }`. Indentation means nothing.
- **Keywords** are reserved only as the first word of a statement and as operators inside expressions (`and`, `or`, `not`, `in`, `is`, `missing`, `by`, `at`).

### Case

| What | Case | Examples |
|---|---|---|
| Keywords, functions, named arguments | snake case | `held_out`, `in_fly`, `rate(...)`, `downstream(...)`, `min_contacts:` |
| Names a file declares: groups, arms, variants, presets, experiments, screens, scenarios, harnesses, things, watches | snake case | `leg_sugar`, `walking_sugar`, `sugar_at_the_proboscis` |
| Names the core defines: channels, score terms, model constants, conditions, provenance | snake case, as the core has them | `taste_labellum.sugar`, `answered`, `tau_synapse`, `rewired`, `hand_set` |
| Constructors of a value with fields: decoders and the forms of a thing | Pascal case, with named arguments in parentheses | `Event(...)`, `Difference(...)`, `Sphere(radius: 4 mm)` |
| What comes from the dataset: column names and their values, unit names | As the dataset spells them | `entryNerve`, `bodyId`, `DNg100`, `MN9@L` |
| Units of measurement | Their standard symbols | `Hz`, `mV`, `uL` |

- **A declared name is a word.** The checker refuses one that is not in snake case. The human-readable description of a thing goes in its `about`.
- **The grammar still accepts a string as a name**, so that the printer can convert an existing JSON file whose names have spaces or commas (`"walking, sugar"`). The printer warns for each.
- **`Rate(...)` is a decoder and `rate(...)` is a measure.** The case tells them apart.
- **Dataset spellings are not changed**, because a selector is matched against the neuron table exactly. MaleCNS's columns are in camel case and its cell types in mixed case.

## 4. Neuron expressions

A neuron expression denotes a set of rows of one graph file's neuron table. It is never a list of identifiers, in a file or after elaboration (plan rule 2).

```
[type = MN9]
[type in {LB3b, LB3c} and side = L]
[class = gustatory and entryNerve = ProLN and not side = R]
[transmitter in {unclear, absent}]
[type is missing]
unit MN9@L
```

- **A selector literal** is in square brackets. Inside it, a test is `column = value`, `column in {value, ...}` or `column is missing`, and tests are joined with `and`, `or`, `not` and parentheses. `not` binds tightest, then `and`, then `or`.
- **A test on a missing value is false**, as in the core today. `not` is the complement over the whole table, so `[not type = MN9]` includes neurons with no type.
- **`unit NAME@SIDE`** is a row of the unit table.
- **A group** gives an expression a name: `group leg_sugar = [type in {LgLG3, LgLG4, LgAG2}]`.
- **Outside brackets**, groups and literals are joined with the same `and`, `or`, `not`: `leg_sugar or [type = LB3b]`, `sensory and not leg_sugar`.
- **`expect N`** after an expression states how many neurons it must pick: `[type in {DNg100, DNg97}] expect 4`. This is `Target.count` in the harness.

Expressions that use the graph:

```
downstream(leg_sugar, hops: 2, min_contacts: 10)
upstream([type = MN9], hops: 1)
between(leg_sugar, [type = MN9], hops: 5, min_contacts: 5)
```

- `downstream(A, hops: n)` is every neuron reachable from `A` in at most `n` connections, each of at least `min_contacts` contacts (1 if not given). `A` itself is not included unless reached. `upstream` is the same against the direction of the connections.
- `between(A, B, ...)` is every neuron on a path from `A` to `B` of at most `hops` connections. It is the `between` of a screen's `candidates`, made available everywhere.
- **These are evaluated on the graph file's own graph**, never on an arm's. A screen already does this. The reason holds generally: if an arm removes connections and a group were evaluated on the arm's graph, the same name would pick different neurons in different arms, and the arms would no longer be comparable.

Checks, all refusals and not warnings:

- The column exists in the neuron table of the file's dataset.
- Every value written occurs in that column. Today a wrong value in a list goes unnoticed if another value in the list matches.
- The expression picks at least one neuron, and exactly `N` if `expect N` is given.

## 5. Quantities

A number with a unit. The checker knows the dimension each position expects and converts to the unit the core's field uses.

| Dimension | Units | Used for |
|---|---|---|
| Time | `s`, `ms` | durations, windows, event times, decoder constants |
| Rate | `Hz` | a held rate (input events per second), a measured rate (spikes per second per neuron) |
| Potential | `mV` | a held current as the core states it, `weight`, thresholds |
| Length | `mm` | positions, radii |
| Speed | `mm/s` | velocities |
| Angle | `rad`, `deg` | yaw, swing |
| Angular speed | `rad/s`, `deg/s` | image motion |
| Volume | `uL` | the amount of a thing |

- **A unit decides between alternatives.** `hold leg_sugar at 150 Hz` is the `rate` of a `Hold`; `hold walkers at 8 mV` is its `current`. There is one statement and no way to give both.
- **A number without a unit** is accepted only where the core's value has none: a sensor value, a gain, a scale, a luminance, a seed, a count.
- **A sensor value is checked against its channel's range** in the channel list (`harness/channels.rs`).
- Score terms have no unit in the core today (`ingested`, `latency`, `path` are all plain numbers). In this proposal a score is compared with a plain number. Giving each term its unit is a small addition to the core and would let `expect score(latency) in x < 0.2 s` be checked.

## 6. Declarations

A file starts with the dataset its selectors are written for, then holds declarations:

```
dataset "malecns-v1.0"
use "groups.dql"          # brings that file's groups and variants into scope
```

The checker refuses a file whose dataset is not the graph file's. `use` may not form a circle.

### A preset

`presets/settled.json`, whole:

```
preset settled {
  about "The published model with the fewest changes found under which MaleCNS
         responds to sugar and to a looming object and falls silent again when
         the input ends. Evidence: fidelity.md, section 11."
  model weight = 0.2 mV
  sign [transmitter = histamine] = inhibit
  sign [transmitter in {dopamine, serotonin, octopamine}] = none
  sign [transmitter in {unclear, absent}] = none
  sign [type in {GLNO, lLN1_bc}] = inhibit
}
```

### What can be written in a preset, a variant or an arm

Each statement is one field of `bench::Variant`. Nothing else can be written there.

| Statement | Field | Meaning (from `bench.md`) |
|---|---|---|
| `model NAME = quantity` | `model` | A constant of the model |
| `sign N = excite \| inhibit \| none` | `signs` | 1, -1 or 0. Later rules override earlier ones |
| `edges N -> N scale x` | `edges` | Scales the connections from one group to another. 0 removes, a negative number reverses |
| `condition NAME seed n` | `condition`, `control_seed` | A control: `rewired`, `sides_crossed`, `blank_input` and the others |
| `silence N` | `silence` | They hear nothing and nothing hears them |
| `mute N` | `mute` | They fire, and their spikes reach no one |
| `hold N at quantity` | `hold` | A rate or a current held for the whole run |
| `gain N = x` | `gain` | Scales how strongly they respond |
| `sensor CHANNEL = x` | `sensors` | A value held on a sense for the whole run |
| `harness remove CHANNEL` | `harness` | Removes a channel's entries |
| `harness scale CHANNEL by x` | `harness` | Scales the gain of a sense |
| `harness aim CHANNEL at N` | `harness` | Aims a sense at other neurons |
| `sense ...`, `action ...` | `harness` | `add_sense`, `add_action`; the syntax is that of a harness file |
| `add thing NAME { ... }`, `remove thing NAME`, `place NAME at ...` | `things` | Things put in, taken out or moved before the run |
| `tether free \| pivot \| fixed` | `scenario` | A patch of the scenario's `tether` |
| `hear CHANNEL on \| off` | `scenario` | A patch of the scenario's `hear` |
| `scenario { ... }` | `scenario` | Any other patch, in scenario syntax |

`N` is a neuron expression. `CHANNEL` is a channel name with its element after a dot (`taste_labellum.sugar`).

### An experiment

`experiments/sugar-at-the-proboscis.json`, whole (the `about` and `in_fly` texts are shortened here; a real file keeps them):

```
dataset "malecns-v1.0"

experiment sugar_at_the_proboscis {
  about  "Sugar on the labellum drives the motor neuron of proboscis extension, and it halts the walking neurons."
  source "Shiu et al. 2024; Sapkal et al. 2024"
  base   settled

  arm walking        { sensor walk_drive = 0.5 }
  arm sugar          { sensor taste_labellum.sugar = 1.0 }
  arm walking_sugar  extends walking, sugar {}
  arm sugar_rewired  extends sugar { condition rewired seed 1 }

  protocol brain { duration 1.5 s; window 0.5 s .. 1.5 s }

  read mn9 = [type = MN9], mn11d = [type = MN11D], bdn2 = [type = DNg100],
       odn1 = [type = DNg97], bluebell = [type = DNg60]

  expect rate(mn9) in sugar > 5 Hz  in_fly "..." source "Shiu et al. 2024, abstract"
  expect rate(mn9) in sugar_rewired < in sugar  in_fly "..." source "fidelity.md, section 13"
  expect rate(bdn2) in walking > 5 Hz  in_fly "..." source "Sapkal et al. 2024"
  expect rate(bdn2) in walking_sugar < in walking by 5 Hz  in_fly "..." source "Sapkal et al. 2024"
  expect rate(odn1) in walking_sugar < in walking by 5 Hz  in_fly "..." source "Sapkal et al. 2024"
  expect act(walk_forward) in walking_sugar < in walking by 0.1  in_fly "..." source "Sapkal et al. 2024"
}
```

- **`base`** names presets. **`intact`** is always an arm, as today.
- **`arm NAME extends A, B { ... }`** is a variant. The order in which what it extends is folded in is the core's (section 9).
- **`protocol brain`** has `duration`, an optional `window`, and timed steps: `from 0.2 s until 0.7 s { sensor taste_labellum.sugar = 1.0; hold leg_sugar at 150 Hz }`. Only `sensor` and `hold` can be in a step, because that is what `bench::Step` holds.
- **`protocol world`** has `scenario "path"` or a scenario written in place.
- **`read`** names the groups measured. `read NAME = N` declares the group and reads it; `read NAME` reads one declared earlier.
- **A measure** is `rate(GROUP)`, `spikes`, `act(NAME)` or `score(TERM)`. These are the core's measures `GROUP`, `spikes`, `act:NAME` and `TERM`, and reports keep the core's names. `score` is refused under `protocol brain`.
- **An expectation** is `expect MEASURE in ARM REL (quantity | in ARM) [by quantity]`.

| Written | `Relation` |
|---|---|
| `> quantity` | `above` |
| `< quantity` | `below` |
| `> in ARM` | `higher` |
| `< in ARM` | `lower` |
| `~ in ARM` | `same` |

  The arm compared with is always written, `in intact` included. When an expectation is met is the core's rule and is not restated in DQL: the difference must be at least `by` and more than twice the standard error over seeds.
- **`seeds n`**, **`tick 20 ms`** and **`held_out`** are the fields of those names.
- **`in_fly` and `source`**: the checker warns when an expectation has no `source`. `bench.md` calls that a guess; whether it should be a refusal is the user's choice.

**Arms made from a list.** One construct is evaluated when the file is elaborated:

```
arm image_motion(g) for g in {0.03, 0.1, 0.3, 1.0} {
  harness scale flow_yaw by g
}
```

It makes one arm for each value, named with the value in parentheses: `image_motion(0.03)`, `image_motion(0.1)` and so on. An expectation refers to one as `in image_motion(0.1)`. The list is written out, so the number of arms is known before anything runs. This is the only form of repetition.

### A screen

`screens/unpredicted-relays-of-leg-sugar.json`, whole:

```
screen unpredicted_relays_of_leg_sugar {
  about "..."
  experiment "../experiments/sugar-on-the-legs.dql" on sugar
  measure rate(mn9)
  candidates between([type in {LgLG3, LgLG4, LgAG2}], [type = MN9], hops: 5, min_contacts: 5)
             and [transmitter in {unclear, absent}]
             by type limit 60
  change { sign candidate = excite }
  seeds 2
}
```

- `candidates N by COLUMN` makes one candidate for each value of the column among the neurons picked (`type` unless given).
- `change { ... }` holds arm statements, with `candidate` where the candidate's neurons go. Without it each candidate is silenced. `activate 100 Hz` is short for `change { hold candidate at 100 Hz }`.

### A scenario

`scenarios/escape.json`, whole except its `about`:

```
scenario escape {
  duration 6 s
  arena radius 150 mm
  fly at (0, 0, 0) mm yaw 0 rad swing 180 deg
  sensor walk_drive = 0.5
  flip
  at 3 s from fly add thing ball {
    form Sphere(radius: 4 mm)
    at (0, 60, 2) mm
    velocity (0, -100, 0) mm/s
    luminance 0.05
    solid
  }
  window 3.0 s .. 3.6 s
  clock walk_forward = 0.45
  clock jump = 1.0 every 2.5 s
  primary answered
}
```

Each statement is a field of `sim::Scenario`, `sim::Start`, `sim::Event` or `sim::Thing`. `from fly` is `by_fly`. The forms are `Sphere`, `Patch` and `Cylinder(radius: ..., height: ...)`. A thing also takes `taste sugar = 1.0`, `odour NAME = x reach 10 mm` and `amount 2 uL`.

### A harness

```
harness literature for "malecns-v1.0" channels 3 {
  sense walk_drive -> [type in {DNg100, DNg97}] expect 4
    as current gain 4 mV offset 7 mV limit 11 mV
    provenance hand_set source "Sapkal et al. 2024 ..."

  sense taste_labellum.sugar -> [subclass = "labellar bristle" and type in {LB3b, LB3c}] expect 34
    as rate gain 150 Hz limit 150 Hz
    provenance literature source "Shiu et al. 2024 ..."

  action jump = Event([type = DNp01], spikes: 2, window: 5 ms, refractory: 50 ms)
    provenance literature source "..."
  action turn = Difference(unit DNa02@L - unit DNa02@R, full_scale: 40 Hz, tau: 50 ms)
    provenance literature source "..."
}
```

- A sense is a `SenseEntry`; an action is an `ActionEntry` whose decoder is `Level`, `Difference`, `Event`, `Switch` or `Rate`, with the fields of `DecoderSpec`. The numbers in the two action lines above are made up to show the syntax; they are not the literature harness's.
- The literature harness is generated (`uv run validate literature`) and has 1,498 senses. Nobody would write it by hand in either form. This syntax is for the `sense` and `action` statements of an arm, for small hand-written harnesses and for printing an evolved one so that it can be read.

## 7. Queries

A query reads a graph file and returns a table. It changes nothing and is not part of an experiment.

```
count [class = gustatory] by entryNerve, side
table [type = MN9] columns bodyId, side, transmitter, effect
edges leg_sugar -> [type = MN9]
inputs of [type = MN9] by type top 20
outputs of leg_sugar by type min_contacts 10
paths leg_sugar -> [type = MN9] hops 3 min_contacts 10 limit 50
```

- `count N by COLUMNS`: the number of neurons for each combination of values.
- `table N columns ...`: rows of the neuron table. This is the one place identifiers are shown.
- `edges A -> B`: the connections from `A` to `B` with their contact counts and signs.
- `inputs of N by COLUMN`, `outputs of N by COLUMN`: contacts into or out of a group, summed by a column of the other end.
- `paths A -> B`: paths, strongest first by their weakest connection.
- `on ARM` after a query in an experiment file evaluates it on that arm's graph: `edges leg_sugar -> [type = MN9] on h1`. This is the one place an arm's graph is used, and it has to be asked for.

The list is short on purpose. I am not certain these six are the right six; they are the questions the experiment and screen files in the repository imply someone asked. Anything further (joins, statistics over columns) is Python on the Arrow table, or rustworkx through `drosophila.research`.

## 8. Sessions: a running simulation

A session is a sequence of commands to one running simulation. The same commands can be typed one at a time or kept in a file. It is the written form of the app's Simulate screen and of the debugger in the backlog.

```
session {
  open "scenarios/escape.dql" seed 3 base settled

  watch giant_fiber = [type = DNp01]
  watch takeoff = downstream(giant_fiber, hops: 1, min_contacts: 20) and [role = motor]

  break when rate(giant_fiber) > 50 Hz
  break when act(jump) fires

  run until break                # or: run 2 s, step 10
  show rate(takeoff), act(jump), score(answered)

  do sensor walk_drive = 0.8
  do add thing sugar { form Patch(radius: 5 mm); at (10, 0, 0) mm from fly; taste sugar = 1.0 }
  do part gait off
  do tether pivot

  run 2 s
  save recording "escape-3.rec"
  save experiment "escape-by-hand.dql"
}
```

- **`do ...` is the only thing that changes the run**, and it is `sim::Live::act`: a world edit, a held input, a part of the body, the tether. It is kept in the recording with its tick, as `AGENTS.md` requires of the app.
- **`watch`, `show` and `break` change nothing.** A run with them equals the run without them, hash for hash.
- **`break when CONDITION`** stops the simulation before the next tick after the condition becomes true. A condition is a measure compared with a quantity, or `act(NAME) fires` for an event actuator. A rate here is over the gauges' window (`sim::live::Gauges`).
- **A breakpoint only stops.** There is no `when CONDITION do ...`. Section 9 says why.
- **`do silence N`, `do hold N at ...`** and the other changes to the fly are not in `sim::Act` today (it has `Edit`, `Input`, `Part`, `Tether`). The Brain view in the backlog (ablate a selection and run again) needs them. Until then a session refuses them and says so.
- **`save experiment`** writes the scenario as the protocol and what was done by hand as an arm, which the backlog asks for ("save as an experiment").

## 9. Semantics

### Elaboration

A file goes through five steps, and nothing is run until all five succeed:

1. Parse.
2. Resolve `use`, groups, variants and arm names.
3. Expand each `for`.
4. Check: against the neuron table and unit table of the graph file, the channel list, the harness and the model's constants. Without a graph file only syntax, names and units are checked, and the tool says that the rest was not.
5. Emit the core's values.

- **The result depends on the file's text and what it `use`s, and on nothing else.** Not on the clock, the machine or a random number.
- **The emitted form is the canonical one.** A variant's tag is the hash the core already computes from it. Two files that elaborate to the same value are the same experiment.
- **The other direction is a printer:** any `Experiment`, `Screen`, `Scenario`, `Harness` or `Variant` can be printed as DQL. The existing JSON files can be converted by it and the app's editors can write through it.

### Order

DQL adds no rule of order of its own. It keeps the order statements are written in and hands it to the core, whose rules are (from `bench/variant.rs`):

- What a variant extends is folded in before the variant itself, each ancestor once, in the order named.
- Sign rules and connection rules are applied in order; a later one overrides an earlier one for the same neurons.
- `model`, `sensor` values and `condition`: the last one stated wins.
- On a fly, silencing is applied, then muting, then gains, then holds.
- Harness edits are made in order. Scenario patches are merged in order.

### The fidelity rules

`AGENTS.md`: nothing outside the simulated nervous system may start, stop, choose or time a behaviour, and an input an experimenter applies is a condition of the run, off by default and labelled.

- **Every change in an experiment is fixed before the run.** An arm statement holds for the whole run; a step or an event has a time written in the file. Nothing in an experiment, scenario or screen can read the fly's state during a run and act on it. The grammar has no expression that refers to a measured value except inside `expect`, `show` and `break`.
- **A session's `break` reads state and can only stop the simulation.** The person at the session may then `do` something, and that `do` is recorded as done by hand.
- **Everything a file adds that is not the fly is listed.** The core's reports already carry `engineered` and each arm's `changes`. DQL does not add a way to do something that is not listed there.
- **A closed-loop intervention cannot be written.** For example: "hold a current on these neurons whenever the fly turns left". Real experiments of this kind exist. Under the rule above it is an experimenter's input, and it also times a behaviour from outside the nervous system. I have left it out because `AGENTS.md` says that what is unclear is off by default and the user is asked (section 11, decision 2).

### Errors

A file that is wrong is refused, with the line and column. This follows the core, which refuses a selector that picks nothing and an edit that matches nothing. The one warning is an expectation without a `source`.

## 10. What the core would need, in order

1. **A `dql` module in `drosophila-core`**: lexer, parser, checker, elaborator, printer. `flybench run` and `flybench screen` accept `.dql` beside `.json`; `flybench check FILE` runs steps 1 to 4; `flybench print FILE.json` converts. This covers presets, experiments, screens, scenarios and harnesses as they are today, with selectors limited to what `Selector` can hold (a conjunction of `in` tests). No behaviour of the core changes.
2. **`Selector` as an expression.** `or`, `not`, `is missing` and the graph functions need `data::Selector` to hold a tree. A JSON form that keeps every existing file valid: the present object is a conjunction, and keys beginning with `$` are operators (`{"$any": [...]}`, `{"$not": ...}`, `{"$downstream": {"of": ..., "hops": 2}}`), in line with the `"$candidate"` a screen already uses. Unit selectors in a graph file stay in the conjunctive form, so `verify-graph` and `graph-file-format.md` do not change.
3. **Queries**, over `GraphFile`. `paths` and `between` can share the search a screen already has.
4. **A session interpreter over `sim::Live`**, with `break`. The app's backend commands and the debugger then have one implementation. Changes to the fly as `Act`s come with the Brain view.
5. **Measures over a time course** (a latency, an order of events, a rate after its input ends), which the backlog lists for the bench. When the core has them DQL gets `latency(act(jump), after: 3 s)` and a window on a measure, `rate(mn9) over 1.5 s .. 2 s`.
6. **Screens over pairs or sets**, also in the backlog: `candidates ... choose 2`.

Not proposed, because the things they would describe are not built: a `search` declaration for the evolutionary search over harnesses (plan section 8), a learning rule (phase 9), slow modulation (phase 10). When they exist they should arrive as new declarations that elaborate to new core types, in the same way.

## 11. Decisions for the user

| # | Decision | Recommended | The alternative |
|---|---|---|---|
| 1 | What DQL is | A surface syntax that elaborates to the core's existing types | A language with its own evaluator and run-time values. More expressive; a second home for capabilities, and results no longer comparable by the hash of a variant |
| 2 | Closed-loop interventions (`when CONDITION do ...` inside an experiment) | Not expressible | Expressible, refused unless the experiment is marked, and every result labelled. This needs the user's reading of the fidelity rule |
| 3 | Richer selectors | Extend `data::Selector` (section 10, step 2) | Resolve them to rows when the file is elaborated. Simpler, but it puts row numbers into variants and harnesses, against plan rule 2, and a harness would no longer carry over to a rebuilt graph file |
| 4 | Which form is kept in the repository | DQL for what people and agents write; JSON for what the core emits and what a report embeds | Both kept side by side. They would drift |
| 5 | Score terms with units | Add a unit to each score term in the core | Scores stay plain numbers |
| 6 | An expectation without a `source` | A warning | A refusal |

**The name.** The user offered NQL (Neural Query Language) or DQL (Drosophila Query Language), whichever was free, preferring NQL. A web search on 2026-11-15 found both sets of letters in use. NQL: Neural Query Language, a Google Research knowledge-base query language for TensorFlow with that exact expansion (Cohen, Siegler and Hofer 2019, arXiv:1905.06209), and Neptune Query Language. DQL: Dgraph Query Language and Dynatrace Query Language. The search found no use of the words "Drosophila Query Language". DQL was taken because its clash is of letters only, with products in other fields, while NQL's is of the full name, in machine learning. The name appears in the title, the `.dql` extension and the `dql` module, so changing it is a small edit.

## 12. Grammar

In EBNF. `WORD`, `STRING` and `NUMBER` are as in section 3. `{ x }` is repetition, `[ x ]` is optional, and quoted brackets and braces are the characters themselves.

```
file        = "dataset" STRING { "use" STRING } { decl } ;
decl        = group | variant | preset | experiment | screen | scenario | harness | session | query ;

name        = WORD | STRING ;      (* a string only for a converted file; section 3 *)
arm_ref     = name [ "(" NUMBER ")" ] ;
value       = WORD | STRING ;
quantity    = NUMBER [ unit ] ;
unit        = "s" | "ms" | "Hz" | "mV" | "mm" | "mm/s" | "rad" | "deg" | "rad/s" | "deg/s" | "uL" ;
vector      = "(" NUMBER "," NUMBER "," NUMBER ")" unit ;
channel     = WORD { "." WORD } ;

(* neurons *)
neurons     = n_or [ "expect" NUMBER ] ;
n_or        = n_and { "or" n_and } ;
n_and       = n_not { "and" n_not } ;
n_not       = "not" n_not | n_atom ;
n_atom      = "[" p_or "]" | "unit" WORD "@" WORD | name | "candidate"
            | ( "upstream" | "downstream" ) "(" neurons "," "hops" ":" NUMBER [ "," "min_contacts" ":" NUMBER ] ")"
            | "between" "(" neurons "," neurons "," "hops" ":" NUMBER [ "," "min_contacts" ":" NUMBER ] ")"
            | "(" n_or ")" ;
p_or        = p_and { "or" p_and } ;
p_and       = p_not { "and" p_not } ;
p_not       = "not" p_not | test | "(" p_or ")" ;
test        = WORD "=" value | WORD "in" "{" value { "," value } "}" | WORD "is" "missing" ;

group       = "group" name "=" neurons ;

(* changes *)
variant     = "variant" name [ "extends" name { "," name } ] "{" { change } "}" ;
preset      = "preset" name "{" [ about ] { change } "}" ;
about       = "about" STRING ;
change      = "model" WORD "=" quantity
            | "sign" neurons "=" ( "excite" | "inhibit" | "none" )
            | "edges" neurons "->" neurons "scale" NUMBER
            | "condition" WORD [ "seed" NUMBER ]
            | "silence" neurons | "mute" neurons
            | "hold" neurons "at" quantity
            | "gain" neurons "=" NUMBER
            | "sensor" channel "=" NUMBER
            | "harness" ( "remove" channel | "scale" channel "by" NUMBER | "aim" channel "at" neurons )
            | sense | action
            | "add" thing | "remove" "thing" name | "place" name "at" vector [ "velocity" vector ]
            | "tether" ( "free" | "pivot" | "fixed" )
            | "hear" channel ( "on" | "off" )
            | "scenario" "{" { scenario_item } "}" ;

(* experiment *)
experiment  = "experiment" name "{" { exp_item } "}" ;
exp_item    = about | "source" STRING | "base" name { "," name } | "seeds" NUMBER
            | "tick" quantity | "held_out" | group | arm | protocol | read | expect | query ;
arm         = "arm" name [ "(" WORD ")" "for" WORD "in" "{" NUMBER { "," NUMBER } "}" ]
              [ "extends" arm_ref { "," arm_ref } ] "{" [ about ] { change } "}" ;
protocol    = "protocol" "brain" "{" "duration" quantity [ "window" span ] { step } "}"
            | "protocol" "world" "{" ( "scenario" STRING | scenario ) "}" ;
span        = quantity ".." quantity ;
step        = "from" quantity [ "until" quantity ] "{" { "sensor" channel "=" NUMBER | "hold" neurons "at" quantity } "}" ;
read        = "read" read_one { "," read_one } ;
read_one    = name [ "=" neurons ] ;
measure     = "rate" "(" name ")" | "spikes" | "act" "(" channel ")" | "score" "(" WORD ")" ;
expect      = "expect" measure "in" arm_ref ( ">" | "<" | "~" ) ( quantity | "in" arm_ref ) [ "by" quantity ]
              [ "in_fly" STRING ] [ "source" STRING ] ;

(* screen *)
screen      = "screen" name "{" { screen_item } "}" ;
screen_item = about | "experiment" STRING [ "on" arm_ref ] | "measure" measure
            | "candidates" neurons [ "by" WORD ] [ "limit" NUMBER ]
            | "change" "{" { change } "}" | "activate" quantity | "seeds" NUMBER ;

(* scenario *)
scenario    = "scenario" name "{" { scenario_item } "}" ;
scenario_item = about | "duration" quantity | "arena" "radius" quantity
            | "fly" "at" vector [ "yaw" quantity ] [ "scatter" quantity ] [ "swing" quantity ]
            | "sensor" channel "=" NUMBER | "hear" channel ( "on" | "off" ) | "flip"
            | "at" quantity [ "from" "fly" ] ( "add" thing | "remove" "thing" name | "place" name "at" vector [ "velocity" vector ] )
            | "add" thing | "window" span | "tether" ( "free" | "pivot" | "fixed" )
            | "clock" channel "=" NUMBER [ "every" quantity ] | "primary" WORD ;
thing       = "thing" name "{" { thing_item } "}" ;
thing_item  = "form" form | "at" vector [ "from" "fly" ] | "velocity" vector
            | "luminance" NUMBER | "solid" | "taste" WORD "=" NUMBER
            | "odour" value "=" NUMBER | "reach" quantity | "amount" quantity ;

form        = ( "Sphere" | "Patch" ) "(" "radius" ":" quantity ")"
            | "Cylinder" "(" "radius" ":" quantity "," "height" ":" quantity ")" ;

(* harness *)
harness     = "harness" name "for" STRING "channels" NUMBER "{" [ about ] { sense | action } "}" ;
sense       = "sense" channel "->" neurons "as" ( "rate" | "current" )
              "gain" quantity [ "offset" quantity ] [ "limit" quantity ] origin ;
action      = "action" channel "=" decoder origin ;
decoder     = ( "Level" | "Difference" | "Event" | "Switch" | "Rate" ) "(" args ")" ;
origin      = "provenance" ( "literature" | "hand_set" | "evolved" | "random" ) [ "source" STRING ] ;

(* queries *)
query       = ( "count" neurons [ "by" WORD { "," WORD } ]
            | "table" neurons [ "columns" WORD { "," WORD } ]
            | "edges" neurons "->" neurons
            | ( "inputs" | "outputs" ) "of" neurons [ "by" WORD ] [ "top" NUMBER ] [ "min_contacts" NUMBER ]
            | "paths" neurons "->" neurons [ "hops" NUMBER ] [ "min_contacts" NUMBER ] [ "limit" NUMBER ] )
              [ "on" arm_ref ] ;

(* session *)
session     = "session" "{" { command } "}" ;
command     = "open" STRING [ "seed" NUMBER ] [ "base" name { "," name } ]
            | "watch" name [ "=" neurons ]
            | "break" "when" condition | "clear" "breaks"
            | "run" ( quantity | "until" "break" ) | "step" [ NUMBER ]
            | "show" measure { "," measure }
            | "do" ( change | "part" WORD ( "on" | "off" | quantity ) )
            | "save" ( "recording" | "experiment" | "scenario" ) STRING
            | query ;
condition   = measure ( ">" | "<" ) quantity | "act" "(" channel ")" "fires" ;
```

Known gaps in this grammar:

- `args` of a decoder is not written out. Each decoder takes the fields of its `DecoderSpec` variant by name, with targets as neuron expressions; `Difference` takes pairs as `LEFT - RIGHT`.
- Of `sim::World`, only the arena's radius and the things are covered. The arena's wall and floor, the light and the air are not.
- A group name and the word `candidate` share a position in `n_atom`; `candidate` is a keyword only inside a screen's `change`.
