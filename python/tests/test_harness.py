"""The harness from Python: the channel list, control graphs, and a rig on the real
graph with the literature harness."""

import json
from collections.abc import Iterator
from typing import cast

import pytest
from drosophila import brain as kernel_brain
from drosophila import connectome, harness, preset, rs
from drosophila.literal import ConditionName


def test_the_channel_list_is_the_published_vocabulary() -> None:
    channels = rs.channels()
    assert rs.channels_version() == 4
    assert len(channels) == 71
    names = [channel[0] for channel in channels]
    assert len(set(names)) == len(names)
    by_name = {channel[0]: channel for channel in channels}
    name, direction, elements, unit, low, high, event = by_name["flow_yaw"]
    assert (name, direction, elements, event) == ("flow_yaw", "sensor", ["left", "right"], False)
    assert "rad/s" in unit and low < 0 < high
    assert by_name["jump"][1] == "actuator" and by_name["jump"][6]
    assert len(by_name["leg_muscle"][2]) == 36

    sensor_names, actuator_names = rs.channel_values()
    assert (len(sensor_names), len(actuator_names)) == (3100, 144)
    # Versions 2, 3 and 4 added to the end, so nothing that was there has moved.
    assert (sensor_names[256], sensor_names[3063]) == (
        "ommatidium.left.01_01",
        "ommatidium.right.36_39",
    )
    assert (sensor_names[254], sensor_names[255]) == ("time_of_day", "walk_drive")
    assert actuator_names[88:91] == [
        "wing_steering_muscle.right.hg4",
        "walk_sideways",
        "flight_yaw",
    ]
    # Version 4: the hinges of a jointed leg that version 1 had no channel for.
    assert (sensor_names[3064], sensor_names[3099]) == (
        "leg_hinge_angle.LF.coxa_abduct",
        "leg_hinge_velocity.RH.femur_twist",
    )
    assert (actuator_names[96], actuator_names[143]) == (
        "leg_hinge_muscle.LF.coxa_abduct_pos",
        "leg_hinge_muscle.RH.femur_twist_neg",
    )
    assert sensor_names[:3] == [
        "eye_mean_luminance.left",
        "eye_mean_luminance.right",
        "flow_yaw.left",
    ]
    assert actuator_names[:3] == ["walk_forward", "walk_turn", "walk_halt"]

    values = harness.sensors({"flow_yaw.right": 2.5, "airspeed": 1.0})
    assert len(values) == 3100 and sum(values) == pytest.approx(3.5)
    assert values[sensor_names.index("flow_yaw.right")] == pytest.approx(2.5)
    with pytest.raises(KeyError, match="no sensor value 'flow_yaw'"):
        harness.sensors({"flow_yaw": 1.0})
    assert harness.actuators([0.0] * 143 + [0.5])[actuator_names[-1]] == pytest.approx(0.5)


def test_there_are_ten_conditions_and_five_make_another_graph() -> None:
    assert rs.conditions() == [
        "intact",
        "blank_input",
        "frozen_input",
        "no_input",
        "sides_crossed",
        "recurrence_off",
        "edges_removed",
        "rewired",
        "weights_shuffled",
        "signs_shuffled",
    ]
    graph = rs.Graph.from_edges(
        6, [0, 0, 1, 2, 3, 4, 5], [1, 2, 3, 4, 5, 0, 1], [5, -9, 3, 7, 2, -4, 8]
    )
    edges = lambda g: [g.out_edges(neuron) for neuron in range(6)]
    for condition in ("intact", "blank_input", "sides_crossed", "recurrence_off"):
        assert edges(rs.control_graph(graph, condition, 1)) == edges(graph)
    assert rs.control_graph(graph, "edges_removed", 1).edge_count == 0
    for condition in ("rewired", "weights_shuffled", "signs_shuffled"):
        control = rs.control_graph(graph, condition, 1)
        assert (control.edge_count, control.contact_count) == (7, graph.contact_count)
        assert edges(control) == edges(rs.control_graph(graph, condition, 1))
    assert edges(rs.control_graph(graph, "rewired", 1)) != edges(graph)
    with pytest.raises(ValueError, match="unknown condition 'upside_down'"):
        rs.control_graph(graph, cast("ConditionName", "upside_down"), 1)


def test_the_literature_harness_is_valid_data_with_a_source_for_every_entry() -> None:
    text = harness.literature()
    parsed = json.loads(text)
    assert (parsed["format"], parsed["dataset"], parsed["channels"]) == (1, "malecns-v1.0", 3)
    assert len(parsed["senses"]) == 1498 and len(parsed["actions"]) == 14
    # Light on single ommatidia: one entry for each that has an inner photoreceptor,
    # picked by the column the dataset's authors assigned it to.
    eyes = [entry for entry in parsed["senses"] if entry["channel"] == "ommatidium"]
    assert len(eyes) == 1332
    assert all(
        set(entry["target"]["where"]) == {"eye_column", "side", "superclass"} for entry in eyes
    )
    assert all(1 <= entry["target"]["count"] <= 2 for entry in eyes)
    # Taste on each leg is connected for sugar and for bitter, each to that leg's cells.
    legs = [entry for entry in parsed["senses"] if entry["channel"] == "taste_leg"]
    assert len(legs) == 12
    assert {entry["element"] for entry in legs} >= {"LF.sugar", "RH.bitter"}
    assert all(len(entry["target"]["where"]["entryNerve"]) == 1 for entry in legs)
    # The urge to walk is a current, so that the network can still hold the walking
    # neurons back, and it is declared as this project's choice.
    drive = next(entry for entry in parsed["senses"] if entry["channel"] == "walk_drive")
    assert (drive["input"], drive["provenance"]) == ("current", "hand_set")
    for entry in (*parsed["senses"], *parsed["actions"]):
        assert entry["source"], entry["channel"]
        assert entry["provenance"] in {"literature", "hand_set"}
    # Entries name neurons by selector with a count, never by identifier.
    assert all(
        "where" in entry["target"] and entry["target"]["count"] > 0 for entry in parsed["senses"]
    )
    assert len(rs.harness_id(text)) == 64
    assert rs.harness_id(json.dumps(parsed)) == rs.harness_id(text), "spacing does not matter"
    with pytest.raises(ValueError, match="invalid harness"):
        rs.harness_id("{}")
    with pytest.raises(FileNotFoundError):
        harness.literature("flywire-v783")


@pytest.fixture(scope="module")
def settled(tmp_path_factory: pytest.TempPathFactory) -> Iterator[rs.GraphFile]:
    if not connectome.malecns.downloaded:
        pytest.skip("malecns-v1.0: source datasets not downloaded")
    with pytest.MonkeyPatch.context() as patch:
        patch.setattr(connectome, "graphs_directory", tmp_path_factory.mktemp("graphs"))
        patch.setattr(kernel_brain, "_files", {})
        yield kernel_brain.graph_file(preset.SETTLED.policy())


def test_a_rig_runs_the_literature_harness_on_the_real_graph(settled: rs.GraphFile) -> None:
    text = harness.literature()
    flies = rs.Population(settled.graph(), [1, 1, 2], model=preset.SETTLED.model)
    rigs = [rs.Rig(text, settled), rs.Rig(text, settled, condition="blank_input")]
    assert (rigs[0].condition, rigs[1].condition) == ("intact", "blank_input")
    assert len(rigs[0].driven_neurons()) == 22_828
    for fly, rig in enumerate(rigs):
        rig.attach(flies, fly)

    sugar = harness.sensors({"taste_labellum.sugar": 1.0})
    fed: dict[str, float] = {}
    blank: dict[str, float] = {}
    for _ in range(30):
        fed = harness.actuators(rigs[0].tick(flies, 0, sugar, 200))
        blank = harness.actuators(rigs[1].tick(flies, 1, sugar, 200))
    assert fed["proboscis_extend"] > 0.3
    assert blank["proboscis_extend"] == pytest.approx(0.0) and flies.spike_count(1) == 0
    assert fed["jump"] == pytest.approx(0.0), "feeding does not trigger an escape"

    # A loom on both sides: the Giant Fiber fires and the jump event follows, once
    # in a second; vetoed, not at all.
    loom = harness.sensors({"loom_expansion.left": 3.0, "loom_expansion.right": 3.0})
    rigs[0].reset(flies, 0)
    flies.reset(0)
    jumps = sum(harness.actuators(rigs[0].tick(flies, 0, loom, 200))["jump"] for _ in range(40))
    assert jumps == pytest.approx(1.0)
    rigs[0].reset(flies, 0)
    flies.reset(0)
    rigs[0].veto("jump", 5000.0)
    assert sum(rigs[0].tick(flies, 0, loom, 200)[3] for _ in range(40)) == pytest.approx(0.0)

    # The urge to walk makes the fly walk, and the wiring lets sugar stop it.
    rigs[0].reset(flies, 0)
    flies.reset(0)
    urge = {"walk_drive": 0.5}
    walking: dict[str, float] = {}
    feeding: dict[str, float] = {}
    for _ in range(30):
        walking = harness.actuators(rigs[0].tick(flies, 0, harness.sensors(urge), 200))
    for _ in range(30):
        given = harness.sensors(urge | {"taste_labellum.sugar": 1.0})
        feeding = harness.actuators(rigs[0].tick(flies, 0, given, 200))
    assert walking["walk_forward"] > 0.3 and walking["proboscis_extend"] == pytest.approx(0.0)
    assert feeding["walk_forward"] < 0.1 and feeding["proboscis_extend"] > 0.3

    # Apply, advance the whole population, read: the two halves of a tick apart.
    third = rs.Rig(text, settled)
    third.attach(flies, 2)
    third.apply(flies, 2, sugar)
    flies.advance(4000)
    assert harness.actuators(third.read(flies, 2, 400.0))["proboscis_extend"] > 0.3

    with pytest.raises(ValueError, match="sensor values were given"):
        rigs[0].tick(flies, 0, [0.0, 1.0], 200)
    with pytest.raises(ValueError, match="at least one step"):
        rigs[0].tick(flies, 0, sugar, 0)
    with pytest.raises(IndexError):
        rigs[0].tick(flies, 9, sugar, 200)
    with pytest.raises(ValueError, match="not read as an event"):
        rigs[0].veto("walk_turn", 10.0)
    with pytest.raises(ValueError, match="expected 34 neurons"):
        rs.Rig(
            text.replace('"count": 34', '"count": 34', 1).replace('"LB3b",', '"LB3a",', 1), settled
        )
