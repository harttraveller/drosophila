"""Writes the literature harness for MaleCNS: `uv run validate literature`.

The harness is data (`python/drosophila/harnesses/literature-malecns-v1.0.json`).
This module is where that data is assembled from, so that each entry's neurons are
counted against the real graph when the file is written and the count is stored
with the entry. Run it again after changing an entry here.

Which neurons carry which signal is taken from the sources named with each entry.
The gains are hand-set unless a source is given for them, and none is calibrated.
"""

import json
import math
from pathlib import Path

from drosophila import rs

from .measure import graph_file, repository

type Json = dict[str, object]

SIDES = (("left", "L"), ("right", "R"))
LEG_NERVES = {"F": "ProLN", "M": "MesoLN", "H": "MetaLN"}
DEG = math.pi / 180.0
GAP = 7.0  # mV from rest to threshold: a held current at or below it does nothing
TOP = 30.0  # mV, about 133 spikes per second for a neuron alone
LABELLAR = "labellar bristle"

WALK_DRIVE = 4.0  # mV above the gap at full urge: about 45 spikes per second alone

PATH = "python/drosophila/harnesses/literature-malecns-v1.0.json"


def sense(
    channel: str,
    element: str,
    where: dict[str, list[str]],
    input_kind: str,
    gain: float,
    source: str,
    *,
    offset: float = 0.0,
    limit: float | None = None,
    provenance: str = "literature",
) -> Json:
    entry: Json = {
        "channel": channel,
        "element": element,
        "target": {"where": where},
        "input": input_kind,
        "gain": round(gain, 4),
    }
    if offset:
        entry["offset"] = offset
    if limit is not None:
        entry["limit"] = limit
    entry["provenance"] = provenance
    entry["source"] = source
    return entry


def senses() -> list[Json]:
    out: list[Json] = []

    # The urge to walk. The model is silent without input, so nothing in it starts
    # a walk. A real fly's walking is started from inside (arousal, hunger, the
    # time of day), which the model does not have. This entry stands in for that:
    # a current on the two pairs of descending neurons whose activation makes a
    # fly walk. A current and not random events, so that what the network sends
    # these neurons still adds to it or holds it back.
    out.append(
        sense(
            "walk_drive",
            "",
            {"type": ["DNg100", "DNg97"]},
            "current",
            WALK_DRIVE,
            "DNg100 (BDN2) and DNg97 (oDN1): activating either makes a fly walk forwards, "
            "BDN2 more strongly, and silencing BDN2 slows a walking fly (Sapkal et al. 2024, "
            "full text read; the match of these names to MaleCNS types is from the MaleCNS "
            "neuron table). That the urge is a current on these cells, and its size, are "
            "this project's: the model has no internal state to start a walk",
            offset=GAP,
            limit=GAP + WALK_DRIVE,
            provenance="hand_set",
        )
    )

    taste = "cell types of the labellar bristles; Shiu et al. 2024 drive the sugar neurons"
    for element, types in (
        ("sugar", ["LB3b", "LB3c"]),
        ("bitter", ["LB1a", "LB1b", "LB1c", "LB1d"]),
        ("water", ["LB3a"]),
        ("high_salt", ["LB3d"]),
    ):
        where = {"subclass": [LABELLAR], "type": types}
        out.append(sense("taste_labellum", element, where, "rate", 150.0, taste, limit=150.0))
    out.append(
        sense(
            "taste_labellum",
            "low_salt",
            {"subclass": [LABELLAR], "type": ["LB3b"]},
            "rate",
            150.0,
            "LB3b: its projections match the Ir56b-labelled labellar neurons, the main mediators "
            "of the attractive response to low salt, which overlap with the sugar neurons "
            "(Tastekin et al. 2026, text read). These are also sugar cells in this harness",
            limit=150.0,
        )
    )

    # Taste on the legs. A fly's legs touch food first. The cell types and what
    # each tastes are the proposals of Tastekin et al. 2026, made by matching
    # the shape and the wiring of each type to labelled receptor lines.
    leg_sugar = (
        "leg taste cells of this leg proposed to taste sugar: LgLG3 (likely sugar receptors, "
        "especially Gr5a) and LgLG4 (matched to Gr64f- and Ir56b-labelled cells; its path "
        "reaches MN9, the pump and the Foxglove halting neuron), which end in the nerve cord, "
        "and LgAG2 (matched to Gr61a), which ascends to the brain (Tastekin et al. 2026, text "
        "read). Sweet cells of the leg that end in the cord suppress walking and those that "
        "ascend start feeding (Thoma et al. 2016, abstract)"
    )
    leg_bitter = (
        "LgAG1 of this leg: matched to Gr33a, which marks bitter cells; it also expresses "
        "Gr32a and senses pheromones that inhibit courtship (Tastekin et al. 2026, text read)"
    )
    for name, side in SIDES:
        for leg, nerve in LEG_NERVES.items():
            for element, types, source in (
                ("sugar", ["LgLG3", "LgLG4", "LgAG2"], leg_sugar),
                ("bitter", ["LgAG1"], leg_bitter),
            ):
                where = {"type": types, "entryNerve": [nerve], "side": [side]}
                label = f"{side}{leg}.{element}"
                out.append(sense("taste_leg", label, where, "rate", 150.0, source, limit=150.0))

    for name, side in SIDES:
        # Looming. Gains from one reference project (Strandbeest), in mV per degree
        # and per degree per second, converted to radians; capped at 30 mV.
        out.extend((
            sense(
                "loom_expansion",
                name,
                {"type": ["LC4"], "side": [side]},
                "current",
                0.35 / DEG,
                "LC4 reaches the Giant Fiber; gain 0.35 mV per deg/s (Strandbeest)",
                limit=TOP,
            ),
            sense(
                "loom_size",
                name,
                {"type": ["LPLC2"], "side": [side]},
                "current",
                0.2 / DEG,
                "LPLC2 reaches the Giant Fiber; gain 0.2 mV per degree (Strandbeest). The body "
                "should report a size only while the patch grows",
                limit=TOP,
            ),
        ))

        # Image motion, injected at the motion-sensitive cells: an engineering
        # choice, since vision from the photoreceptors does not work in this model.
        full_scale = 300.0 * DEG  # rad/s that gives the top current; hand-set
        per_rad = (TOP - GAP) / full_scale
        flow = "injection at motion-sensitive cells; full scale 300 deg/s is hand-set"
        for channel, forward, backward in (
            ("flow_yaw", (["T4a", "T5a"], ["LLPC1"], ["HSE", "HSN", "HSS"]), (["T4b", "T5b"],)),
            ("flow_pitch", (["T4c", "T5c"],), (["T4d", "T5d"],)),
        ):
            for sign, groups in ((1.0, forward), (-1.0, backward)):
                for types in groups:
                    where = {"type": list(types), "side": [side]}
                    reaches = "; HS reaches DNa02 (closed-loop-fly)" if "HSE" in types else ""
                    out.append(
                        sense(
                            channel,
                            name,
                            where,
                            "current",
                            sign * per_rad,
                            flow + reaches,
                            offset=GAP,
                            limit=TOP,
                        )
                    )

        for types in (["LC9"], ["LC10c-1", "LC10c-2", "LC10d"]):
            out.append(
                sense(
                    "target_size",
                    name,
                    {"type": types, "side": [side]},
                    "current",
                    (TOP - GAP) / 0.2,
                    "small-object cells; one project measures an onset burst downstream, another "
                    "no response. Full scale 0.2 rad is hand-set",
                    offset=GAP,
                    limit=TOP,
                    provenance="hand_set",
                )
            )

        for sign in (1.0, -1.0):
            out.append(
                sense(
                    "antenna_deflection",
                    name,
                    {"class": ["mechanosensory"], "subclass": ["wind_gravity"], "side": [side]},
                    "current",
                    sign * (TOP - GAP),
                    "Johnston's organ wind and gravity cells, by annotation subclass. Untested: "
                    "these cells also drive antennal grooming",
                    offset=GAP,
                    limit=TOP,
                    provenance="hand_set",
                )
            )

        for glomerulus in rs_glomeruli():
            out.append(
                sense(
                    "odor",
                    f"{name}.{glomerulus}",
                    {"type": [f"ORN_{glomerulus}"], "side": [side]},
                    "rate",
                    150.0,
                    "receptor neurons of one glomerulus on one side, by cell type. Which odour "
                    "excites which glomerulus is the body's table",
                    limit=150.0,
                )
            )

        for leg, nerve in LEG_NERVES.items():
            label = f"{side}{leg}"
            out.append(
                sense(
                    "leg_contact",
                    label,
                    {"class": ["mechanosensory_tactile"], "entryNerve": [nerve], "side": [side]},
                    "rate",
                    150.0,
                    "tactile neurons entering by this leg's nerve; a touch pathway survived a "
                    "crossed-wiring control in one project (Jhongdlp--FlyBrain)",
                    limit=150.0,
                )
            )
            for sign in (1.0, -1.0):
                out.append(
                    sense(
                        "leg_joint_velocity",
                        f"{label}.femur",
                        {
                            "class": ["mechanosensory_proprioceptive"],
                            "subclass": ["chordotonal organ"],
                            "entryNerve": [nerve],
                            "side": [side],
                        },
                        "rate",
                        sign * 7.5,
                        "chordotonal neurons of this leg; position, movement and vibration cells "
                        "are driven alike. 20 rad/s for full rate is hand-set",
                        limit=150.0,
                        provenance="hand_set",
                    )
                )
    out.extend(photoreceptors())
    return out


EYE_COLUMNS = "crates/drosophila-core/annotations/eye-columns-malecns-v1.0.csv"
LIGHT = 100.0  # events per second in a photoreceptor at full radiance; hand-set


def photoreceptors() -> list[Json]:
    """Light on single ommatidia: one entry for each ommatidium the dataset's authors
    found an inner photoreceptor for. This is the eye's other path to the brain,
    beside the measured features; a creature's brain does not hear it unless a run
    switches it on."""
    source = (
        "the R7 and R8 photoreceptors the dataset's authors assigned to this column of the "
        "medulla (Berg et al. 2025, supplementary table of optic columns), which is the "
        "ommatidium they sit behind. The outer photoreceptors, R1 to R6, are not assigned "
        "to columns and are not driven. That light becomes random events, and their rate, "
        "are this project's"
    )
    out: list[Json] = []
    for line in (repository() / EYE_COLUMNS).read_text().splitlines():
        if line.startswith(("#", "side,")) or not line:
            continue
        side, hex1, hex2, _, _, r7, r8 = line.split(",")
        if not r7 and not r8:
            continue
        column = f"{int(hex1):02}_{int(hex2):02}"
        name = "left" if side == "L" else "right"
        where = {"eye_column": [column], "side": [side], "superclass": ["ol_sensory"]}
        out.append(
            sense(
                "ommatidium",
                f"{name}.{column}",
                where,
                "rate",
                LIGHT,
                source,
                limit=LIGHT,
                provenance="hand_set",
            )
        )
    return out


def rs_glomeruli() -> list[str]:
    """The glomeruli the channel list has odour elements for."""
    odor = next(channel for channel in rs.channels() if channel[0] == "odor")
    return [label.removeprefix("left.") for label in odor[2] if label.startswith("left.")]


def term(types: list[str], weight: float, full_scale: float) -> Json:
    return {"target": {"where": {"type": types}}, "weight": weight, "full_scale": full_scale}


def actions() -> list[Json]:
    table = "function from the MaleCNS authors' table of descending neurons"

    def event(types: list[str]) -> Json:
        return {
            "event": {
                "target": {"where": {"type": types}},
                "spikes": 4.0,
                "window": 50.0,
                "refractory": 1000.0,
            }
        }

    def switch(types: list[str]) -> Json:
        weight = round(1.0 / len(types), 4)
        return {
            "switch": {
                "terms": [term([cell_type], weight, 40.0) for cell_type in types],
                "tau": 100.0,
                "on": 0.5,
                "off": 0.3,
                "dwell": 400.0,
            }
        }

    def pair(cell_type: str, weight: float) -> Json:
        return {
            "left": {"where": {"type": [cell_type], "side": ["L"]}},
            "right": {"where": {"type": [cell_type], "side": ["R"]}},
            "weight": weight,
        }

    def action(channel: str, decoder: Json, source: str, *, element: str = "") -> Json:
        entry: Json = {"channel": channel}
        if element:
            entry["element"] = element
        return entry | {"decoder": decoder, "provenance": "literature", "source": source}

    return [
        action(
            "walk_forward",
            {
                "level": {
                    "terms": [
                        term(["DNg100"], 0.4, 30.0),
                        term(["DNg97"], 0.4, 30.0),
                        term(["DNp09"], 0.2, 30.0),
                    ],
                    "tau": 100.0,
                    "reverse": {
                        "target": {"where": {"type": ["MDN"]}},
                        "above": 20.0,
                        "after": 200.0,
                        "scale": 0.5,
                    },
                }
            },
            f"DNg100, DNg97 (walking), DNp09, MDN (backwards walking): {table}. Weights, 30 Hz "
            "full scale and the reverse rule are hand-set. No reviewed project obtained a "
            "reliable forward signal on MaleCNS",
        ),
        action(
            "walk_turn",
            {
                "difference": {
                    "terms": [pair("DNa02", 1.0), pair("DNa01", 0.6)],
                    "full_scale": 25.0,
                    "tau": 150.0,
                    "recenter": 8.0,
                }
            },
            f"DNa02 and DNa01, turning during forwards walking: {table}. The 8 s baseline, the "
            "25 Hz full scale and DNa01's weight are hand-set",
        ),
        action(
            "walk_halt",
            {"level": {"terms": [term(["AN19A018"], 1.0, 30.0)], "tau": 100.0}},
            f"AN19A018, halting: {table} (Sapkal et al. 2024). Taken to be that article's "
            "Brake neurons, which stop all walking and stiffen the legs, from the table and "
            "from their number, six a side; the article's own identifiers were not checked. "
            "Its other halting neurons, Bluebell (DNg60) and Foxglove, act by silencing the "
            "walking neurons and so already show in the walking command. 30 Hz full scale "
            "is hand-set",
        ),
        action(
            "jump",
            {
                "event": {
                    "target": {"where": {"type": ["DNp01"]}},
                    "spikes": 4.0,
                    "window": 50.0,
                    "refractory": 1000.0,
                }
            },
            "the Giant Fiber pair, escape takeoff. Spike count, window and refractory period "
            "are hand-set. Carries no direction",
        ),
        action(
            "proboscis_extend",
            {"level": {"terms": [term(["MN9"], 1.0, 30.0)], "tau": 120.0}},
            "MN9, proboscis extension (Shiu et al. 2024). 30 Hz full scale is hand-set",
        ),
        action(
            "groom",
            {
                "switch": {
                    "terms": [term(["DNg62"], 0.5, 40.0), term(["DNge078"], 0.5, 40.0)],
                    "tau": 100.0,
                    "on": 0.5,
                    "off": 0.3,
                    "dwell": 400.0,
                }
            },
            f"DNg62 and DNge078, antennal grooming: {table}. Thresholds and dwell hand-set",
            element="antenna",
        ),
        # Added with channel list 2. The neurons are the ones the table names for
        # each behaviour; every number in a decoder is hand-set, and none of these
        # has been tested against a control.
        action(
            "takeoff",
            event(["DNp02", "DNp04", "DNp11"]),
            f"DNp02, DNp04 and DNp11, escape takeoff by routes other than the Giant Fiber: "
            f"{table} (Dombrovski et al. 2023). In that article two take-off neurons promote "
            "opposite directions; pooling them here discards the direction. Spike count, "
            "window and refractory period are hand-set",
        ),
        action(
            "land",
            event(["DNp07", "DNp10"]),
            f"DNp07 and DNp10, landing: {table} (Ache et al. 2019). Spike count, window and "
            "refractory period are hand-set",
        ),
        action(
            "flight_yaw",
            {
                "difference": {
                    "terms": [pair("DNa15", 1.0), pair("DNb01", 1.0)],
                    "full_scale": 25.0,
                    "tau": 100.0,
                }
            },
            f"DNa15 and DNb01, turns in flight: {table} (Ros et al. 2024). In that article "
            "each turn direction has an excitatory neuron and an inhibitory one, DNb01; this "
            "entry adds the two, which may be wrong. Which side turns which way is assumed, "
            "not checked; the 25 Hz full scale is hand-set",
        ),
        action(
            "groom",
            switch([f"DNg12_{letter}" for letter in "abcdefgh"]),
            f"the DNg12 types, ventral head grooming and front leg rubbing: {table} (Guo et "
            "al. 2022). Thresholds and dwell hand-set",
            element="head",
        ),
        action(
            "groom",
            switch(["DNg11"]),
            f"DNg11, front leg rubbing: {table} (Guo et al. 2022). Thresholds and dwell hand-set",
            element="front_legs",
        ),
        action(
            "song",
            {
                "level": {
                    "terms": [term(["pIP10"], 1.0, 30.0)],
                    "tau": 100.0,
                }
            },
            f"pIP10, song: {table} (Lillvis et al. 2024). 30 Hz full scale is hand-set. dMS9, "
            "which the table gives for pulse song, is left out: in this model it fires "
            "whenever the walking neurons do",
            element="pulse",
        ),
        action(
            "abdomen_bend",
            {"level": {"terms": [term(["aSP22"], 1.0, 30.0)], "tau": 100.0}},
            f"aSP22, courtship (proboscis extension, front leg reaching, abdomen bending): "
            f"{table} (McKellar et al. 2019). 30 Hz full scale is hand-set",
        ),
        action(
            "ingest",
            {
                "level": {
                    "terms": [term(["MN11D", "MN11V"], 0.5, 30.0), term(["MN12D"], 0.5, 30.0)],
                    "tau": 120.0,
                }
            },
            "the motor neurons of proboscis muscles 11 and 12, the pump that draws fluid in "
            "(Manzo et al. 2012). 30 Hz full scale is hand-set",
        ),
    ]


def build(file: rs.GraphFile, dataset: str) -> Json:
    """The harness, with every target's neurons counted against a graph file. A
    sense whose neurons the graph does not have is left out and named in `about`."""
    kept: list[Json] = []
    missing: list[str] = []
    for entry in senses():
        target = entry["target"]
        assert isinstance(target, dict)
        count = len(file.select(target["where"]))
        if count == 0:
            missing.append(f"{entry['channel']}.{entry['element']}")
            continue
        target["count"] = count
        kept.append(entry)

    def count_targets(node: object) -> None:
        if isinstance(node, dict):
            if "where" in node:
                node["count"] = len(file.select(node["where"]))
            for value in node.values():
                count_targets(value)
        elif isinstance(node, list):
            for value in node:
                count_targets(value)

    outputs = actions()
    count_targets(outputs)
    about = (
        "Senses and actions connected to the neurons the literature and the reference "
        "projects name for them. Which neurons is from the source given with each entry; "
        "the gains are hand-set and not calibrated."
    )
    if missing:
        about += " Left out because the graph has no such neurons: " + ", ".join(missing) + "."
    return {
        "format": 1,
        "name": "literature",
        "dataset": dataset,
        "channels": rs.channels_version(),
        "about": about,
        "senses": kept,
        "actions": outputs,
    }


def render(harness: Json) -> str:
    return json.dumps(harness, indent=2, ensure_ascii=False) + "\n"


def run() -> None:
    """Writes the harness file and resolves it against the default MaleCNS graph."""
    file = graph_file("malecns-v1.0")
    text = render(build(file, "malecns-v1.0"))
    path: Path = repository() / PATH
    changed = not path.is_file() or path.read_text() != text
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text)
    rig = rs.Rig(text, file)
    harness = json.loads(text)
    print(
        f"{PATH}: {len(harness['senses'])} senses, {len(harness['actions'])} actions, "
        f"{len(rig.driven_neurons()):,} neurons driven, id {rs.harness_id(text)[:16]}; "
        f"{'written' if changed else 'unchanged'}"
    )
    print(harness["about"])
