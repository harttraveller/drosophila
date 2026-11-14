"""Model presets and the Shiu-compatible experiment runner."""

import json
from pathlib import Path

import numpy as np
import pytest
from drosophila import connectome, data, preset, rs, shiu


def test_the_published_preset_changes_nothing() -> None:
    assert preset.SHIU.additions == ()
    assert preset.SHIU.model == {}
    assert preset.SHIU.policy() == rs.malecns_policy("shiu")
    assert rs.policy_label(preset.SHIU.policy(min_contacts=3)) == "superclass-shiu-min3"


def test_settled_is_the_published_model_plus_declared_additions() -> None:
    settled = preset.SETTLED
    assert [addition.name for addition in settled.additions] == [
        "histamine inhibits",
        "monoamines are not fast",
        "unpredicted neurons have no effect",
        "antennal lobe local neurons inhibit",
        "weight 0.2 mV",
    ]
    # Every addition says what goes wrong without it and where that was measured.
    assert all(addition.claim and addition.evidence for addition in settled.additions)
    assert settled.model == {"weight": 0.2}
    signs = json.loads(settled.policy())["sign"]["transmitter"]
    assert signs == {
        "name": "settled",
        "acetylcholine": 1,
        "gaba": -1,
        "glutamate": -1,
        "histamine": -1,
        "dopamine": "modulatory",
        "serotonin": "modulatory",
        "octopamine": "modulatory",
        "unknown": 0,
        "by_type": {"GLNO": -1, "lLN1_bc": -1},
    }
    assert rs.policy_label(settled.policy()) == "superclass-settled-min1"
    assert preset.PRESETS == {"shiu": preset.SHIU, "settled": settled}


def test_each_addition_can_be_left_out() -> None:
    plain = preset.SETTLED.without("weight 0.2 mV")
    assert plain.model == {}
    assert plain.name == "settled-off4"
    assert len(plain.additions) == 4
    assert json.loads(plain.policy())["sign"] == {
        "transmitter": json.loads(preset.SETTLED.policy())["sign"]["transmitter"]
        | {"name": plain.name}
    }

    excited = preset.SETTLED.without("unpredicted neurons have no effect", "histamine inhibits")
    signs = json.loads(excited.policy())["sign"]["transmitter"]
    assert (signs["unknown"], signs["histamine"], signs["name"]) == (1, 1, "settled-off02")
    assert excited.model == {"weight": 0.2}

    # Leaving all of them out is the published model under another name.
    bare = preset.SETTLED.without(*(addition.name for addition in preset.SETTLED.additions))
    published = json.loads(preset.SHIU.policy())["sign"]["transmitter"]
    assert json.loads(bare.policy())["sign"]["transmitter"] == published | {"name": bare.name}
    with pytest.raises(KeyError, match="no addition 'faster neurons'"):
        preset.SETTLED.without("faster neurons")


def test_the_papers_parameters_map_to_the_models_constants() -> None:
    assert shiu.model_of(shiu.default_params) == rs.shiu_model()
    assert shiu.model_of({"w_syn": 0.2, "t_dly": 2.0})["weight"] == pytest.approx(0.2)
    assert shiu.model_of({"w_syn": 0.2})["input_weight"] == pytest.approx(50.0)
    assert shiu.model_of({"dt": 0.5})["dt"] == pytest.approx(0.5)
    assert (shiu.Hz, shiu.ms, shiu.mV) == (1.0, 1.0, 1.0)


def test_trials_are_seeded_and_follow_the_papers_rules() -> None:
    # 0 drives 1 hard; 1 drives 2 hard.
    graph = rs.Graph.from_edges(3, [0, 1], [1, 2], [1000, 1000])
    params = {"t_run": 200.0, "n_run": 4, "r_poi": 200.0}
    trials = shiu.run_trials(graph, [0], params=params, seed=7)
    assert len(trials) == 4
    counts = [np.bincount(neurons, minlength=3).tolist() for _, neurons in trials]
    # 200 events per second for 0.2 s is about 40; each neuron follows the one before.
    assert all(20 < count[0] < 65 and count[1] > 15 and count[2] > 15 for count in counts)
    assert len({tuple(count) for count in counts}) > 1, "trials differ from one another"

    again = shiu.run_trials(graph, [0], params=params, seed=7)
    assert all(np.array_equal(a[0], b[0]) for a, b in zip(trials, again, strict=True))
    # Trial k of one run is trial k - 1 of a run seeded one higher.
    shifted = shiu.run_trials(graph, [0], params=params, seed=8)
    assert np.array_equal(shifted[0][0], trials[1][0])

    silenced = shiu.run_trials(graph, [0], slnc=[1], params=params, seed=7)
    quiet = [np.bincount(neurons, minlength=3).tolist() for _, neurons in silenced]
    assert all(count[1] > 15 and count[2] == 0 for count in quiet)
    second = shiu.run_trials(graph, [0], exc2=[2], params=params | {"r_poi2": 500.0}, seed=7)
    assert all(np.bincount(neurons, minlength=3)[2] > 70 for _, neurons in second)


def test_run_exp_writes_the_papers_result_file(tmp_path: Path) -> None:
    pq = pytest.importorskip("pyarrow.parquet")
    if not connectome.flywire_630.downloaded:
        pytest.skip("flywire-v630: source datasets not downloaded")
    sugar = [720575940624963786, 720575940630233916, 720575940637568838]
    arguments = {
        "path_res": tmp_path,
        "path_comp": data.completeness_630.path,
        "path_con": data.connectivity_630.path,
        "params": {"t_run": 100.0, "n_run": 3, "r_poi": 150.0},
    }
    shiu.run_exp("three_sugar", sugar, **arguments)
    stored = pq.read_table(tmp_path / "three_sugar.parquet")
    assert stored.schema.names == ["t", "trial", "flywire_id", "exp_name"]
    assert [str(kind) for kind in stored.schema.types] == ["double", "int64", "int64", "string"]
    assert set(stored["exp_name"].to_pylist()) == {"three_sugar"}
    assert set(stored["trial"].to_pylist()) == {0, 1, 2}
    times = stored["t"].to_numpy()
    assert 0 <= times.min() and times.max() < 0.1
    assert set(sugar) <= set(stored["flywire_id"].to_pylist())

    # An existing file is left alone unless asked.
    before = (tmp_path / "three_sugar.parquet").read_bytes()
    shiu.run_exp("three_sugar", sugar[:1], **arguments)
    assert (tmp_path / "three_sugar.parquet").read_bytes() == before
    shiu.run_exp("three_sugar", sugar, force_overwrite=True, **arguments)
    assert (tmp_path / "three_sugar.parquet").read_bytes() == before, "the same seed, the same file"
    with pytest.raises(KeyError):
        shiu.run_exp("unknown", [12345], **arguments)
