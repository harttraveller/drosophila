Date: 2026-11-13. This is the specification of the file that `drosophila data build` writes and that the kernel loads. The Rust implementation is `crates/drosophila-core/src/data/`. An independent verifier, written from this document alone, is `tools/verify/`.

A graph file holds one built connectome: the graph, a second set of edges for slow chemical signalling, a table of its neurons, a table of units, and a manifest that records what it was built from and what each build choice removed.

Version 2 (2026-11-13) differs from version 1 in one respect: the connections of modulatory neurons are kept as a second edge set instead of being left out. Section 10 lists every change. Version 1 files are not read; rebuild them.

## Contents

1. [Container](#1-container)
2. [Sections](#2-sections)
3. [Checks on load](#3-checks-on-load)
4. [Build policy](#4-build-policy)
5. [Building MaleCNS](#5-building-malecns)
6. [Building FlyWire](#6-building-flywire)
7. [Units](#7-units)
8. [Manifest](#8-manifest)
9. [File names](#9-file-names)
10. [What is added in memory when a file is opened](#10-what-is-added-in-memory-when-a-file-is-opened)
11. [Changes from version 1](#11-changes-from-version-1)

---

## 1. Container

All integers are little-endian. Offsets are in bytes from the start of the file.

Header:

| Offset | Size | Field |
|---|---|---|
| 0 | 8 | Magic: the ASCII bytes `DROSGRPH` |
| 8 | 4 | Format version, `u32`. This document describes version 2 |
| 12 | 4 | Number of sections `k`, `u32` |
| 16 | 8 | Number of neurons `N`, `u64` |
| 24 | 8 | Number of edges `E`, `u64` |
| 32 | 8 | Length of the whole file in bytes, `u64` |
| 40 | 8 | Number of modulatory edges `M`, `u64` |
| 48 | 16 | Zero |
| 64 | 64 × k | Section table, one 64-byte entry per section |
| 64 + 64k | 32 | Header hash: SHA-256 of bytes 0 to 64 + 64k |

Section table entry:

| Offset | Size | Field |
|---|---|---|
| 0 | 16 | Tag: printable ASCII with no spaces, 1 to 16 bytes, padded with zero bytes |
| 16 | 8 | Offset of the section, `u64` |
| 24 | 8 | Length of the section in bytes, `u64` |
| 32 | 32 | SHA-256 of the section's bytes |

Layout rules:

- Sections are stored in table order.
- The first section starts at the first multiple of 64 at or after the end of the header hash. Each later section starts at the first multiple of 64 at or after the end of the one before it.
- Every byte between the header and a section, or between two sections, is zero.
- The file ends with the last byte of the last section.

The layout therefore depends only on the section contents, and every byte is either covered by a hash or required to be zero. The header hash covers the section hashes, so it identifies the whole file. It is called the file's **id** and is written as 64 hexadecimal digits.

The 64-byte alignment lets a reader memory-map the file and use the array sections in place. The current loader reads the file into memory instead.

## 2. Sections

A version 2 file has these ten sections, in this order:

| Tag | Type | Contents |
|---|---|---|
| `row_ptr` | `u32[N + 1]` | Offsets into `targets` and `counts`. Neuron `i` owns edges `row_ptr[i]` to `row_ptr[i + 1]` |
| `targets` | `u32[E]` | The target neuron of each edge |
| `counts` | `i16[E]` | The signed number of synaptic contacts of each edge: positive excites, negative inhibits |
| `mod_row_ptr` | `u32[N + 1]` | Offsets into `mod_targets` and `mod_counts`, in the same way |
| `mod_targets` | `u32[M]` | The target neuron of each modulatory edge |
| `mod_counts` | `u16[M]` | The number of synaptic contacts of each modulatory edge. It has no sign |
| `body_ids` | `u64[N]` | The dataset's identifier for each neuron |
| `neurons` | Arrow IPC stream | The neuron table: one row per neuron, in graph order |
| `units` | Arrow IPC stream | The unit table: one row per unit |
| `manifest` | UTF-8 JSON | The manifest (section 8) |

The file holds two edge sets over the same neurons:

- The **fast** edges (`row_ptr`, `targets`, `counts`) are the graph the spiking model runs on: a spike pushes the target's voltage up or down after a short delay.
- The **modulatory** edges (`mod_row_ptr`, `mod_targets`, `mod_counts`) are the connections of neurons whose transmitter acts slowly on how strongly the target responds (section 4). The file records where they go and with how many contacts. It says nothing about what they do; a model that uses them must supply that from elsewhere.

An ordered pair of neurons is in at most one of the two sets, because every edge leaving a neuron goes to the same set. All three modulatory sections are always present. When no neuron is modulatory, `M` is 0, `mod_row_ptr` is `N + 1` zeros and the other two sections are empty (zero bytes long).

Graph rules:

- Neurons are in ascending order of identifier, so `body_ids` is strictly ascending. Row `i` of the graph, of `body_ids` and of the neuron table is the same neuron.
- In each edge set, edges are grouped by source neuron. Within a source neuron the targets are strictly ascending, so an ordered pair of neurons has at most one edge.
- No count is zero, and none exceeds 32,767 in magnitude: a fast count is between -32,767 and 32,767, a modulatory count between 1 and 32,767.
- `row_ptr[0]` is 0 and `row_ptr[N]` is `E`. `mod_row_ptr[0]` is 0 and `mod_row_ptr[N]` is `M`.

The two tables are in the Arrow IPC streaming format, uncompressed: a schema message, one record batch, then the end-of-stream marker. Text columns are Arrow `string` (32-bit offsets). Two things are not part of the format, and a reader must not depend on them: whether a field is marked as allowing missing values, and schema metadata.

The neuron table always has these three columns. Its other columns depend on the dataset (sections 5 and 6).

| Column | Type | Value |
|---|---|---|
| `bodyId` | `int64`, no missing values | Equal to `body_ids` |
| `sign` | `int8`, no missing values | 1, -1 or 0: the sign of the neuron's fast edges, or 0 if it has none by rule |
| `effect` | text, no missing values | `excitatory` (sign 1), `inhibitory` (sign -1), `modulatory` (sign 0) or `none` (sign 0) |

## 3. Checks on load

A loader must refuse the file unless all of these hold:

1. The magic matches. The version is one the loader knows (otherwise the error says the version is unsupported, not that the file is corrupt).
2. The reserved header bytes are zero, the header hash matches, and the recorded file length equals the actual length.
3. Each section is where the layout rules put it, lies inside the file, has a valid and unique tag, is preceded by zero padding, and matches its hash. Nothing follows the last section.
4. All ten sections are present, and the seven array sections have exactly the lengths `N`, `E` and `M` imply.
5. The graph rules of section 2 hold for both edge sets, and every target is below `N`.
6. The neuron table has `N` rows and its `bodyId` column equals `body_ids`.
7. For every neuron, `effect` is one of the four names and agrees with `sign` as in the table of section 2. Its fast edges, if it has any, all have the sign of `sign`, so a neuron with sign 0 has none. It has modulatory edges only if its `effect` is `modulatory`.
8. Every unit's selector, resolved against the neuron table, matches exactly the unit's `count` (section 7).
9. The manifest parses and its edge account balances (section 8). `neurons.kept` equals `N`. `edges.kept` equals the number of fast edges (`E`) and the contacts they carry (the sum of the magnitudes of `counts`). `edges.modulatory` equals the number of modulatory edges (`M`) and the sum of `mod_counts`.

## 4. Build policy

A policy is the set of choices that turns source tables into a graph. It is stored in the manifest.

| Field | Values | Meaning |
|---|---|---|
| `neurons` | `superclass`, `traced`, `typed`, `listed` | Which rows of the neuron source become neurons |
| `min_contacts` | integer, 1 or more | Edges with fewer contacts are left out. 1 keeps every edge |
| `self_connections` | `true`, `false` | Whether an edge from a neuron to itself is kept |
| `sign` | `"published"`, or `{"transmitter": {...}}` | Where each neuron's effect comes from |

Neuron rules:

- `superclass`: annotation rows whose `superclass` is not missing (MaleCNS).
- `traced`: annotation rows whose `status` is `Traced` (MaleCNS).
- `typed`: annotation rows whose `type` is not missing (MaleCNS).
- `listed`: every row of the neuron list (FlyWire).

A transmitter sign policy has a `name`, one effect for each of `acetylcholine`, `gaba`, `glutamate`, `histamine`, `dopamine`, `serotonin`, `octopamine` and `unknown`, and `by_type`, a map from cell type to effect. An effect is one of four JSON values:

| Value | Effect | The neuron's `sign` | The neuron's `effect` | Its outgoing edges |
|---|---|---|---|---|
| `1` | Fast, excitatory | 1 | `excitatory` | Fast edges with positive counts |
| `-1` | Fast, inhibitory | -1 | `inhibitory` | Fast edges with negative counts |
| `"modulatory"` | Slow | 0 | `modulatory` | Modulatory edges |
| `0` | None claimed | 0 | `none` | Left out of the file |

A neuron's effect is:

1. the `by_type` entry for its `type`, if there is one;
2. otherwise the effect for its transmitter, where the transmitters `unclear` and `absent` both use `unknown`.

Every edge leaving a neuron is treated according to that neuron's effect.

In the manifest the fields of a policy are in the order given here, and the entries of `by_type` are sorted by cell type, comparing text by byte value. The same policy therefore always has the same identity (section 8), whatever order its overrides were written in.

Two sign policies are built in:

| Name | [[acetylcholine]] | [[GABA\|gaba]] | [[glutamate]] | [[histamine]] | [[dopamine]] | [[serotonin]] | [[octopamine]] | unknown |
|---|---|---|---|---|---|---|---|---|
| `shiu` | 1 | -1 | -1 | 1 | 1 | 1 | 1 | 1 |
| `cautious` | 1 | -1 | -1 | -1 | `"modulatory"` | `"modulatory"` | `"modulatory"` | 0 |

`shiu` is the published rule of Shiu et al. applied literally; it has no modulatory edges. `cautious` makes [[histamine]] inhibitory, which it is in the fly, keeps the connections of [[dopamine]], [[serotonin]] and [[octopamine]] neurons as modulatory edges, and leaves out the connections of neurons with no usable transmitter prediction.

Edge rules are applied in this order, and an edge is counted under the first rule that removes it:

1. `endpoint_not_kept`: the source or the target is not a kept neuron.
2. `self_connection`: source equals target and `self_connections` is false.
3. `below_min_contacts`: the contact count is below `min_contacts`.
4. `zero_sign`: the source neuron's effect is `none`. (The rule keeps its version 1 name, from when it tested for a sign of 0.)

An edge that passes all four rules is a fast edge if its source neuron's effect is `excitatory` or `inhibitory`, and a modulatory edge if it is `modulatory`. Rules 1 to 3 apply to both sets in the same way.

The build fails, and nothing is merged, clipped or skipped, if the edge source:

- lists the same ordered pair twice, on any rows;
- has a missing value in a column the build reads;
- has a row with fewer than 1 contact;
- has an edge that passes rules 1 to 3 with more than 32,767 contacts.

## 5. Building MaleCNS

Sources, as published in the MaleCNS flat connectome:

| Role | File | Columns used |
|---|---|---|
| `annotations` | `body-annotations-*.feather` | `bodyId`, and all others carried through |
| `transmitters` | `body-neurotransmitters-*.feather` | `body`, `consensus_nt` |
| `weights` | `connectome-weights-*.feather` | `body_pre`, `body_post`, `weight` |

Steps:

1. Keep the annotation rows the neuron rule selects, in ascending `bodyId` order.
2. A neuron's transmitter is the `consensus_nt` of the row of the transmitter table whose `body` equals its `bodyId`. If there is no such row or the value is missing, the transmitter is `absent`. The build fails if any row of the table, for a kept neuron or not, has a value other than the seven transmitter names and `unclear`, or if a kept neuron has two rows.
3. Compute each neuron's effect from the policy (section 4). A `by_type` entry that matches no kept neuron fails the build.
4. Read the weights. Each row is one ordered pair with `weight` contacts. Apply the edge rules.

The build also fails if `bodyId` or `body` has a missing value, or if two kept annotation rows have the same `bodyId`.

The neuron table is the annotation table restricted to the kept rows: every column, with its name and type unchanged. The one exception is text stored with a dictionary (`statusLabel`) or with 64-bit offsets, which is stored as plain text. The table's schema metadata is not carried over. Five columns are added at the end, in this order:

| Column | Type | Value |
|---|---|---|
| `side` | text | Take `somaSide`, or `rootSide` where `somaSide` is missing. The side is that value if it is `L`, `R` or `M`, otherwise `U`. A `somaSide` that is present always wins, whatever its value |
| `role` | text, may be missing | From `superclass`, by the table below |
| `transmitter` | text | The transmitter name, `unclear` or `absent` |
| `sign` | `int8` | The neuron's sign |
| `effect` | text | The neuron's effect (section 4) |

The build fails if the annotation table already has a column with one of these five names.

| Role | Superclasses |
|---|---|
| `sensory` | `cb_sensory`, `ol_sensory`, `vnc_sensory`, `sensory_ascending`, `sensory_descending`, `cb_sensory_tbc`, `vnc_sensory_tbc`, `sensory_ascending_tbc` |
| `motor` | `cb_motor`, `vnc_motor` |
| `descending` | `descending_neuron`, `descending_neuron_tbc` |
| `ascending` | `ascending_neuron` |
| missing | every other superclass |

## 6. Building FlyWire

Sources, as published in the repository of Shiu et al.:

| Role | File | Contents |
|---|---|---|
| `neurons` | `Completeness_783.csv`, `2023_03_23_completeness_630_final.csv` | Header `,Completed`, then one row per neuron: identifier, then `True` or `False`. Lines end with a line feed, with or without a carriage return before it. Empty lines are ignored |
| `connectivity` | `Connectivity_783.parquet`, `2023_03_23_connectivity_630_final.parquet` | `Presynaptic_ID`, `Postsynaptic_ID`, `Presynaptic_Index`, `Postsynaptic_Index`, `Connectivity`, `Excitatory`, `Excitatory x Connectivity`. Any other column (the files have `__index_level_0__`) is ignored |

The policy must be `neurons: listed` and `sign: published`.

Steps:

1. Every row of the neuron list is a neuron. Row `i` of the list (counting from 0 after the header) has index `i` in the connectivity table.
2. Each connectivity row is one ordered pair with `Connectivity` contacts and sign `Excitatory` (1 or -1). The build fails if an index does not name the neuron whose identifier the row gives, if `Excitatory x Connectivity` is not the product of the two, or if one neuron has outgoing edges of both signs.
3. Neurons are stored in ascending identifier order. In the published files the list is already in that order, so graph row `i` is index `i`.
4. Apply the edge rules. `endpoint_not_kept` and `zero_sign` cannot occur, and there are no modulatory edges.

The build also fails if `Excitatory` is anything other than 1 or -1, or if the neuron list repeats an identifier or does not start with the header line.

The neuron table has four columns, in this order: `bodyId` (`int64`), `Completed` (boolean), `sign` (`int8`) and `effect` (text). The sign is that of the neuron's outgoing rows in the connectivity table, before any edge rule is applied, or 0 if it has no such row. The effect is `excitatory`, `inhibitory` or `none` accordingly. The unit table is empty.

## 7. Units

A unit is a named group of input or output neurons that a harness connects a body channel to. A unit is one cell type on one side.

Every neuron whose `role` and `type` are both present belongs to exactly one unit, identified by (`role`, `type`, `side`). Neurons with a role and no type belong to no unit, and the manifest counts them.

Unit table columns:

| Column | Type | Value |
|---|---|---|
| `name` | text | `type@side`, for example `DNa02@L`. Unique in the table |
| `role` | text | `sensory`, `motor`, `descending` or `ascending` |
| `type` | text | The cell type |
| `side` | text | `L`, `R`, `M` or `U` |
| `count` | `uint32` | The number of neurons in the unit |
| `selector` | text | The selector that picks the unit's neurons, as JSON |
| `superclass`, `class`, `subclass`, `entryNerve`, `exitNerve`, `flywireType`, `mancType`, `dimorphism`, `fruDsx`, `transmitter` | text, may be missing | The distinct values of that neuron column among the unit's neurons, sorted by byte value and joined with `\|`. Missing if no neuron has a value. A column is present only if the neuron table has it as a text column; MaleCNS has all ten |

Rows are sorted by (`role`, `type`, `side`), comparing text by byte value.

A **selector** is a JSON object from column name to a list of values, with the column names in alphabetical order: `{"role":["sensory"],"side":["L"],"type":["LB3c"]}`. A row of the neuron table matches when, for every column named, its value is one of those listed. A missing value never matches. Only text columns can be named.

The neuron column `effect` is not summarised: it follows from the policy and the transmitter, and a selector can name it directly.

A unit table for a dataset without a `role` column has no rows and only the first six columns.

## 8. Manifest

The manifest is a JSON object. The order of fields is part of the format, at the top level and inside every nested object: it is the order in which this section and section 4 list them, and the order of the examples. Fields, in order:

| Field | Value |
|---|---|
| `format_version` | 2 |
| `dataset` | The dataset's name and version: `malecns-v1.0`, `flywire-v783`, `flywire-v630` |
| `builder` | The crate and version that wrote the file, for example `drosophila-core 0.1.0` |
| `identity` | A hash of what the graph was built from (below) |
| `sources` | A list of `{role, name, bytes, sha256}`, one per source file. The order is `weights`, `annotations`, `transmitters` for MaleCNS and `neurons`, `connectivity` for FlyWire |
| `policy` | The build policy (section 4) |
| `neurons` | `{source_rows, removed: [{rule, neurons}], kept}` |
| `edges` | The edge account (below) |
| `sign_groups` | A list of `{label, sign, effect, neurons, edges, contacts}` (below) |
| `roles` | A list of `{role, neurons, units, neurons_without_unit}`, sorted by role. Only roles with at least one neuron are listed. Empty for FlyWire |

Neuron account: `source_rows` is the number of rows in the neuron source. For MaleCNS `removed` has one entry, whose rule is `no_superclass`, `status_not_traced` or `no_type` according to the neuron rule. For FlyWire it is empty.

Edge account:

```json
{
  "source": {"edges": 151856684, "contacts": 311833243},
  "removed": [
    {"rule": "endpoint_not_kept", "edges": 126273746, "contacts": 187655626},
    {"rule": "self_connection", "edges": 0, "contacts": 0},
    {"rule": "below_min_contacts", "edges": 0, "contacts": 0},
    {"rule": "zero_sign", "edges": 0, "contacts": 0}
  ],
  "kept": {"edges": 25582938, "contacts": 124177617},
  "excitatory": {"edges": 15858663, "contacts": 77408383},
  "inhibitory": {"edges": 9724275, "contacts": 46769234},
  "max_contacts": 2591,
  "modulatory": {"edges": 0, "contacts": 0}
}
```

- `source` counts every row of the edge source and the contacts they carry.
- `removed` lists the rules in the order they are applied. FlyWire files have no `endpoint_not_kept` entry.
- `kept` counts the fast edges and `modulatory` counts the modulatory edges.
- The account balances: `source` equals `kept` plus `modulatory` plus the sum of `removed`, in edges and in contacts.
- `excitatory` and `inhibitory` split `kept` by the sign of the count. `max_contacts` is the largest magnitude among the fast edges, or 0 if there is none.

Sign groups: for MaleCNS, neurons are grouped by transmitter and effect, with the transmitter name as the label. Groups are in the order [[acetylcholine]], [[GABA|gaba]], [[glutamate]], [[histamine]], [[dopamine]], [[serotonin]], [[octopamine]], unclear, absent, and within a transmitter in the order `inhibitory`, `none`, `modulatory`, `excitatory`. Only groups with at least one neuron are listed. For FlyWire the groups are always `inhibitory`, `no_outputs` and `excitatory`, in that order, with the effects `inhibitory`, `none` and `excitatory`. Each group carries the `sign` and the `effect` of its neurons. In each group, `edges` and `contacts` count the edges leaving its neurons that pass edge rules 1 to 3. A `none` group therefore shows exactly what `zero_sign` removed, and a `modulatory` group shows what went to the modulatory edges.

Identity: the SHA-256, as 64 hexadecimal digits, of this JSON written without any whitespace:

```json
{"format_version":2,"dataset":"<dataset>","sources":[["<role>","<sha256>"],...],"policy":<policy>}
```

where `sources` follows the manifest's order and `<policy>` is the manifest's `policy` value with its fields in the manifest's order. Text is UTF-8 with only the escapes JSON requires; characters outside ASCII are written as themselves, not as `\u` escapes. Two files with the same identity were built from the same sources by the same rules. The identity does not change if a source file is renamed.

The manifest is stored indented by two spaces with a final newline.

## 9. File names

`drosophila data build` writes to `~/.drosophila/graphs/<dataset>.<label>.graph`. The label is `<neuron rule>-<sign name>-min<min_contacts>`, with `-noself` appended when self-connections are dropped. The sign name is `published` or the transmitter policy's name.

- `malecns-v1.0.superclass-shiu-min1.graph`
- `flywire-v783.listed-published-min1.graph`

The name is a convenience. The manifest's identity is what tells two graphs apart.

## 10. What is added in memory when a file is opened

Not part of the file. The core carries small tables of what is known about a dataset's neurons beyond the dataset's own annotation table (`crates/drosophila-core/annotations/`, `src/data/annotations.rs`). When a graph file of that dataset is opened, each becomes one more text column of the neuron table in memory, so that a selector can use it. The file, its identity and everything `verify-graph` checks are unchanged.

| Column | Dataset | What it is | Source |
|---|---|---|---|
| `eye_column` | `malecns-v1.0` | The column of the medulla a neuron belongs to, as its two hex coordinates (`12_07`), for the L1, R7 and R8 neurons assigned to columns: 892 columns on the right, 880 on the left. With `side` it names one ommatidium | Berg et al. 2025, supplementary table of optic column assignments; written by `uv run validate columns` |
| `optic_column` | `malecns-v1.0` | The same name of a column, for every neuron that can be given one: 29,694 neurons. Three grounds of different standing: the dataset's annotation of fifteen cell types (`assignedOlHex1`, `assignedOlHex2`; 23,720 neurons), the spreadsheet's R7 and R8 (2,631), and for an outer photoreceptor the column most of its contacts onto L1, L2, L3 and T1 go to (3,343; the project's inference, [[outer photoreceptors]]). `eye_column` is kept as it was | The dataset's annotation table, the same spreadsheet, and the published graph file; written by `uv run validate columns` |
| `outer_photoreceptors` | `malecns-v1.0` | For a neuron with an `optic_column`: how many outer photoreceptors its column has in the dataset, as text (`0` to `11`; the fly's column has six) | Counted from `optic_column` when the file is opened |

A table is written by a tool from a published source and never by hand. A neuron the build left out of the graph is skipped.

## 11. Changes from version 1

- The header has `M`, the number of modulatory edges, at offset 40. In version 1 those 8 bytes were zero.
- Three sections are added after `counts`: `mod_row_ptr`, `mod_targets` and `mod_counts`. A file has ten sections.
- An effect in a transmitter sign policy may be the text `"modulatory"` as well as 1, -1 or 0. The built-in `cautious` policy uses it for [[dopamine]], [[serotonin]] and [[octopamine]], where it had 0.
- The neuron table has a column `effect`, after `sign`.
- The edge account has `modulatory`, and balances with it included.
- Each sign group has `effect`. Within a transmitter, groups are ordered by effect.
- A loader also checks each neuron's `effect` against its `sign` and against the edges it has in each set (check 7 of section 3).
- `format_version` is 2 in the header, in the manifest and in the identity, so no version 2 file has the identity of a version 1 file.
