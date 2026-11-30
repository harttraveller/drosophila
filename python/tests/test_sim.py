"""The simulated fly of the Rust core, through its bindings: a brain, a harness and a
clock in one object, on the real graph with the literature harness."""

import json

import pytest
from drosophila import connectome, harness, preset, rs


@pytest.fixture(scope="module")
def settled() -> rs.GraphFile:
    policy = preset.SETTLED.policy()
    path = connectome.malecns.graph_path(policy)
    if not path.is_file():
        pytest.skip("the MaleCNS graph for the settled preset is not built")
    return rs.GraphFile.open(path)


def fly(file: rs.GraphFile, *, seed: int) -> rs.Fly:
    return rs.Fly(harness.literature(), file, model=preset.SETTLED.model, seed=seed)


def test_a_fly_walks_under_its_drive_and_stops_for_sugar(settled: rs.GraphFile) -> None:
    one = fly(settled, seed=1)
    assert (one.ticks, one.time_ms, one.tick_ms) == (0, 0.0, 20.0)
    assert (one.condition, one.precision, one.seed) == ("intact", "f32", 1)
    assert len(one.driven_neurons()) == 22_828

    walking = harness.sensors({"walk_drive": 0.5})
    feeding = harness.sensors({"walk_drive": 0.5, "taste_labellum.sugar": 1.0})
    out: dict[str, float] = {}
    for _ in range(30):
        out = harness.actuators(one.tick(walking))
    assert out["walk_forward"] > 0.3 and out["proboscis_extend"] == pytest.approx(0.0)
    for _ in range(30):
        out = harness.actuators(one.tick(feeding))
    assert out["walk_forward"] < 0.1 and out["proboscis_extend"] > 0.3
    assert (one.ticks, one.time_ms) == (60, 1200.0)
    assert one.spike_count > 0

    with pytest.raises(ValueError, match="2 sensor values were given"):
        one.tick([0.0, 1.0])
    with pytest.raises(ValueError, match="not a whole number of steps"):
        rs.Fly(harness.literature(), settled, tick_ms=20.05)


def test_a_recording_replays_exactly_and_a_changed_one_is_caught(settled: rs.GraphFile) -> None:
    one = fly(settled, seed=5)
    feeding = harness.sensors({"walk_drive": 0.5, "taste_labellum.sugar": 1.0})
    one.record(hash_every=10)
    assert one.recording
    one.warm_up(0.2)
    outputs = [one.tick(feeding) for _ in range(25)]
    text = one.finish_recording()
    assert text is not None and not one.recording and one.finish_recording() is None
    with pytest.raises(RuntimeError, match="straight after a reset"):
        one.record()

    recording = json.loads(text)
    assert (recording["seed"], recording["ticks"], recording["precision"]) == (5, 35, 32)
    assert recording["graph"] == settled.id
    assert recording["harness"] == rs.harness_id(harness.literature())
    assert [frame["tick"] for frame in recording["frames"]] == [0, 10]
    assert [mark["tick"] for mark in recording["marks"]] == [10]

    # A second fly, made with another seed, takes the recording's seed and
    # reproduces the run: random taste input included.
    other = fly(settled, seed=99)
    replayed = other.replay(text)
    assert replayed[10:] == outputs
    assert (other.seed, other.state_hash) == (5, one.state_hash)

    # The same recording with one input changed no longer reaches the same states.
    recording["frames"][1]["sensors"] = harness.sensors({"walk_drive": 0.5})
    with pytest.raises(rs.ReplayDiverged, match="after tick 20"):
        other.replay(json.dumps(recording))
    with pytest.raises(ValueError, match="made with condition"):
        rs.Fly(
            harness.literature(), settled, model=preset.SETTLED.model, condition="blank_input"
        ).replay(text)


def test_a_checkpoint_and_a_reset_bring_back_the_same_future(settled: rs.GraphFile) -> None:
    one = fly(settled, seed=2)
    feeding = harness.sensors({"walk_drive": 0.5, "taste_labellum.sugar": 1.0})
    for _ in range(15):
        one.tick(feeding)
    checkpoint = one.checkpoint()
    onward = [one.tick(feeding) for _ in range(15)]
    one.restore(checkpoint)
    assert one.ticks == 15
    assert [one.tick(feeding) for _ in range(15)] == onward

    twin = fly(settled, seed=2)
    twin.restore(checkpoint)
    assert [twin.tick(feeding) for _ in range(15)] == onward

    # Silencing the sweet neurons is kept through a reset, and the fly then does
    # not feed.
    sweet = settled.select({"subclass": ["labellar bristle"], "type": ["LB3b", "LB3c"]})
    one.set_silenced(sweet)
    one.reset()
    assert (one.ticks, one.time_ms) == (0, 0.0)
    out: dict[str, float] = {}
    for _ in range(30):
        out = harness.actuators(one.tick(feeding))
    assert out["proboscis_extend"] == pytest.approx(0.0)
    with pytest.raises(IndexError):
        one.set_silenced([10**9])

    # Resetting or restoring a fly clears any replay in progress.
    one.reset()
    one.record(hash_every=5)
    for _ in range(5):
        one.tick(feeding)
    rec = one.finish_recording()
    assert rec is not None
    one.start_replay(rec)
    one.reset()
    with pytest.raises(RuntimeError, match="no replay is in progress"):
        one.step_replay()
    one.start_replay(rec)
    one.restore(checkpoint)
    with pytest.raises(RuntimeError, match="no replay is in progress"):
        one.step_replay()
