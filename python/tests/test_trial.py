"""`drosophila test`: the trial runner, its display and the command."""

import asyncio
import json
from pathlib import Path

import numpy as np
import pytest
from drosophila import connectome, rs, trial
from drosophila.cli import drosophila as commands
from drosophila.trial_view import QUIET, TrialView, bar, grid_text, shade


def small_plan(rate: float = 2000.0, seed: int = 3, grid: trial.Grid | None = None) -> trial.Plan:
    """Six neurons: 0 and 1 are driven, each drives the next two hard, 5 hears nothing."""
    graph = rs.Graph.from_edges(6, [0, 0, 1, 2, 3], [2, 3, 3, 4, 4], [900, 900, 900, 900, -300])
    return trial.Plan(
        graph=graph,
        graph_id="0" * 64,
        dataset="six neurons",
        stimulus="random",
        driven=[0, 1],
        rate=rate,
        seed=seed,
        groups={"all neurons": list(range(6)), "driven": [0, 1], "silent": [5], "output": [4]},
        recorded=[3, 4],
        body_ids=[10, 11, 12, 13, 14, 15],
        grid=grid,
    )


def small_grid() -> trial.Grid:
    """Three cells across, two down: the driven neurons top left, the silent one
    bottom right, two cells empty."""
    return trial.Grid(width=3, height=2, cells=[[0, 1], [], [2, 3], [4], [], [5]])


def test_a_trial_reports_each_stretch() -> None:
    run = trial.Trial(small_plan(), stretch_ms=10.0, sample=2)
    frames = list(run.frames(0.25))
    assert len(frames) == 25
    assert [round(frame.time) for frame in frames[:3]] == [10, 20, 30]
    assert run.time == pytest.approx(250.0)
    assert run.sample == [3, 4]
    assert sum(frame.spikes for frame in frames) == run.spikes > 500
    assert run.speed > 0

    last = frames[-1]
    assert set(last.rates) == {"all neurons", "driven", "silent", "output"}
    assert last.rates["silent"] == 0
    # Two neurons at 2,000 events per second each: close to 2,000 spikes per second.
    driven = np.mean([frame.rates["driven"] for frame in frames])
    assert 1500 < driven < 2500
    assert len(last.raster) == 2
    assert any(frame.raster[0] for frame in frames)

    steps, neurons = run.recorded_spikes()
    assert len(steps) == len(neurons) > 0
    assert set(neurons.tolist()) <= {3, 4}
    assert steps.tolist() == sorted(steps.tolist())

    # A last stretch may be shorter than the others.
    short = trial.Trial(small_plan(), stretch_ms=10.0)
    assert [frame.time for frame in short.frames(0.0153)] == pytest.approx([10.0, 15.3])


def test_the_same_plan_gives_the_same_file(tmp_path: Path) -> None:
    paths = [tmp_path / "one.npz", tmp_path / "deep" / "two.npz", tmp_path / "three.npz"]
    for path, seed in zip(paths, (3, 3, 4), strict=True):
        run = trial.Trial(small_plan(seed=seed))
        run.run(0.2)
        run.save(path)
    one, two, three = (np.load(path) for path in paths)
    assert np.array_equal(one["step"], two["step"])
    assert np.array_equal(one["neuron"], two["neuron"])
    assert not np.array_equal(one["step"], three["step"]), "another seed, another run"

    described = json.loads(str(one["run"]))
    assert described == json.loads(str(two["run"]))
    assert described["seed"] == 3
    assert described["steps"] == 2000
    assert described["driven"] == [0, 1]
    assert described["model"] == rs.shiu_model()
    assert len(described["state_hash"]) == 16
    # Each spike carries the dataset's identifier of its neuron.
    assert set(one["body_id"].tolist()) <= {13, 14}
    assert one["body_id"].tolist() == [10 + neuron for neuron in one["neuron"].tolist()]


def test_a_brain_without_input_is_silent() -> None:
    run = trial.Trial(small_plan(rate=0.0))
    run.run(0.1)
    assert run.spikes == 0
    steps, neurons = run.recorded_spikes()
    assert len(steps) == len(neurons) == 0


def test_neurons_are_binned_by_position() -> None:
    nan = float("nan")
    points = np.array([
        [0.0, 5.0, 0.0],  # top left
        [100.0, 5.0, 0.0],  # top right
        [nan, nan, nan],  # no position: in no cell
        [50.0, 9.0, 40.0],  # the y axis plays no part
        [99.0, 0.0, 40.0],
        [100.0, 0.0, 40.0],  # the far edge belongs to the last cell
        [1.0, 0.0, 1.0],
    ])
    grid = trial.layout(points, width=4, height=2)
    assert (grid.width, grid.height) == (4, 2)
    assert grid.cells == [[0, 6], [], [], [1], [], [], [3], [4, 5]]

    # One neuron, or none, still gives a grid of the size asked for.
    alone = trial.layout(points[:1], width=3, height=2)
    assert alone.cells == [[0], [], [], [], [], []]
    assert trial.layout(points[2:3], width=3, height=2).cells == [[] for _ in range(6)]


def test_a_trial_reports_the_rate_of_each_grid_cell() -> None:
    run = trial.Trial(small_plan(grid=small_grid()))
    frames = list(run.frames(0.2))
    for frame in frames:
        assert len(frame.grid) == 6
        assert frame.grid[1] is None and frame.grid[4] is None, "empty cells have no rate"
        assert frame.grid[5] == 0, "the silent neuron's cell is quiet"
        # The cell of the two driven neurons fires at the rate reported for them.
        assert frame.grid[0] == pytest.approx(frame.rates["driven"])
    assert all(frame.grid[0] for frame in frames)
    assert any(frame.grid[2] for frame in frames)
    # A grid changes what is reported, not what happens.
    plain = trial.Trial(small_plan())
    plain.run(0.2)
    assert run.flies.state_hash(0) == plain.flies.state_hash(0)
    # Rates over the whole trial are those of the named groups, with or without it.
    assert run.mean_rates() == plain.mean_rates()
    assert set(run.mean_rates()) == {"all neurons", "driven", "silent", "output"}
    assert 1500 < run.mean_rates()["driven"] < 2500
    assert trial.Trial(small_plan()).mean_rates()["driven"] == 0
    assert [frame.grid for frame in trial.Trial(small_plan()).frames(0.02)] == [[], []]


def test_grid_cells_are_shaded_by_rate() -> None:
    assert shade(0.0) == QUIET
    shades = [shade(rate) for rate in (0.5, 5.0, 20.0, 100.0)]
    assert len({QUIET, *shades}) == 5, "every step has its own colour"

    text = grid_text(small_grid(), [50.0, None, 1.0, 0.0, None, 0.0])
    assert text.plain == "• •\n• •\n"
    styles = [str(span.style) for span in text.spans]
    assert styles == [shade(50.0), shade(1.0), QUIET, QUIET]


def test_bars_grow_with_the_rate() -> None:
    assert bar(0.0).count("█") == 0
    assert bar(1000.0).count("█") == len(bar(0.0))
    assert 0 < bar(1.0).count("█") < bar(25.0).count("█") < bar(100.0).count("█")


def test_the_display_follows_a_trial_to_its_end() -> None:
    async def watch() -> tuple[bool | None, str, str]:
        view = TrialView(trial.Trial(small_plan()), 0.3)
        async with view.run_test() as pilot:
            await view.workers.wait_for_complete()
            await pilot.pause()
            summary = str(view.query_one("#summary").render())
            rates = str(view.query_one("#rates").render())
            await pilot.press("q")
        return view.return_value, summary, rates

    produced_spikes, summary, rates = asyncio.run(watch())
    assert produced_spikes is True
    assert "six neurons" in summary
    assert "2 neurons at 2000 Hz" in summary
    assert "done: the brain runs" in summary
    for name in ("all neurons", "driven", "silent", "output"):
        assert name in rates


type Box = tuple[int, int, int, int]
"""A widget's place on screen: x, y, width, height."""


def test_the_display_draws_the_grid_when_the_plan_has_one() -> None:
    async def watch(width: int) -> tuple[str, str, Box, Box]:
        view = TrialView(trial.Trial(small_plan(grid=small_grid())), 0.1)
        async with view.run_test(size=(width, 40)) as pilot:
            await pilot.pause()
            before = str(view.query_one("#grid").render())
            await view.workers.wait_for_complete()
            await pilot.pause()
            after = str(view.query_one("#grid").render())
            rates, grid = (view.query_one(name).region for name in ("#rates", "#grid"))
            await pilot.press("q")
        return (
            before,
            after,
            (rates.x, rates.y, rates.width, rates.height),
            (grid.x, grid.y, grid.width, grid.height),
        )

    before, after, rates, grid = asyncio.run(watch(140))
    # The shape is there before the first stretch and keeps its place afterwards.
    assert before.splitlines()[:2] == ["• •", "• •"]
    assert after.splitlines()[:2] == ["• •", "• •"]
    # On a wide terminal the grid sits beside the rate bars, each at its full size.
    assert rates[2] > 45 and rates[3] >= 4
    assert grid[2] >= 3 and grid[3] >= 2
    assert (grid[0], grid[1]) == (rates[0] + rates[2], rates[1])
    # On a narrow one it moves under the bars instead of being cut off.
    _, _, rates, grid = asyncio.run(watch(90))
    assert grid[0] == rates[0] and grid[1] >= rates[1] + rates[3]
    assert grid[2] >= 3 and grid[3] >= 2

    async def without() -> int:
        view = TrialView(trial.Trial(small_plan()), 0.02)
        async with view.run_test() as pilot:
            await view.workers.wait_for_complete()
            found = len(view.query("#grid"))
            await pilot.press("q")
        return found

    assert asyncio.run(without()) == 0


def test_the_command_runs_the_real_brain(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    if not connectome.malecns.downloaded:
        pytest.skip("malecns-v1.0: source datasets not downloaded")
    monkeypatch.setattr(connectome, "graphs_directory", tmp_path / "graphs")
    output = tmp_path / "sugar.npz"
    commands.test(0.06, stimulus="sugar", display=False, seed=5, output=output)
    printed = capsys.readouterr().out
    assert "Building malecns-v1.0.superclass-shiu-min1.graph" in printed
    assert "stimulus sugar: 34 neurons at 150 Hz; seed 5; kernel lazy" in printed
    assert "MN9 (proboscis)" in printed
    assert f"spikes written to {output}" in printed

    saved = np.load(output)
    described = json.loads(str(saved["run"]))
    assert described["dataset"] == "malecns-v1.0 (superclass-shiu-min1)"
    assert (described["steps"], described["seed"], len(described["driven"])) == (600, 5, 34)
    assert described["spikes"] > 300
    assert len(saved["step"]) == len(saved["body_id"])

    # The plan names the parts of the nervous system and the known populations.
    file = rs.GraphFile.open(connectome.malecns.graph_path())
    plan = trial.plan(file, dataset="malecns", stimulus="random", neurons=50, seed=1)
    assert len(plan.driven) == 50
    assert set(plan.driven) <= set(file.select({"role": ["sensory"]}))
    assert plan.driven != trial.plan(file, dataset="malecns", neurons=50, seed=2).driven
    for name in ("optic lobe", "nerve cord", "motor", "MN9 (proboscis)", "sugar neurons"):
        assert plan.groups[name], name
    assert len(plan.recorded) == 815 + 1316
    assert len(trial.plan(file, dataset="malecns", stimulus="light").driven) == 6098

    # Cell bodies are recorded for 84% of the neurons; they fill the brain across
    # the top of the grid and the nerve cord below, with an empty row between.
    grid = plan.grid
    assert grid is not None
    assert (grid.width, grid.height) == (42, 18)
    placed = [neuron for cell in grid.cells for neuron in cell]
    assert len(placed) == len(set(placed)) == 140_638
    occupied = [[bool(grid.cells[row * 42 + column]) for column in range(42)] for row in range(18)]
    assert sum(map(sum, occupied)) == 329
    assert sum(occupied[3]) > 35, "the brain spans the width, optic lobe to optic lobe"
    assert not any(occupied[5]), "the neck: no cell bodies"
    assert all(not any(row[:10]) and not any(row[32:]) for row in occupied[7:]), "the cord"

    points = np.frombuffer(file.neuron_points("somaLocation"), dtype="<f8").reshape(-1, 3)
    assert len(points) == file.neuron_count
    assert int((~np.isnan(points[:, 0])).sum()) == 139_662
    with pytest.raises(ValueError, match="not lists of 64-bit integers"):
        file.neuron_points("type")
    with pytest.raises(ValueError, match="no column 'nowhere'"):
        file.neuron_points("nowhere")


def test_the_command_fails_clearly_without_data(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(connectome, "graphs_directory", tmp_path / "graphs")
    broken = tmp_path / "graphs" / "malecns-v1.0.superclass-shiu-min1.graph"
    broken.parent.mkdir()
    broken.write_bytes(b"this is not a graph file")
    with pytest.raises(SystemExit, match=r"drosophila test: .*magic"):
        commands.test(0.01, display=False, output=tmp_path / "out.npz")
    assert not (tmp_path / "out.npz").exists()
