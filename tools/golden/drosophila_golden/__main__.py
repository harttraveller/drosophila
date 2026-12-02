"""Command line: `generate-golden`. See the package docstring."""

import argparse
import json
from collections.abc import Callable
from pathlib import Path

from drosophila import connectome
from drosophila.oracle import Model

from . import brian
from .cases import (
    Case,
    autapse_case,
    current_case,
    graded_cases,
    random_case,
    real_piece,
    small_cases,
)

type Json = dict[str, object]


def find_root(start: Path) -> Path:
    """The repository root: the nearest parent holding the Cargo workspace and `meta/`."""
    for path in (start, *start.parents):
        if (path / "Cargo.toml").is_file() and (path / "meta").is_dir():
            return path
    raise SystemExit("generate-golden: run this from inside the drosophila repository")


def golden_directory() -> Path:
    return find_root(Path.cwd()) / "crates" / "drosophila-core" / "tests" / "golden"


def makers() -> dict[str, Callable[[], Case]]:
    """Every case by name, each built only when asked for."""
    cases: dict[str, Callable[[], Case]] = {}
    for case in (*small_cases(), autapse_case(), current_case(), *graded_cases()):
        cases[case.name] = lambda case=case: case
    for seed in (1, 2, 3):
        cases[f"random-20-seed-{seed}"] = lambda seed=seed: random_case(seed)
    cases["real-piece-sugar"] = lambda: real_piece(connectome.malecns.graph_path())
    return cases


def document(case: Case, model: Model, result: brian.Result) -> Json:
    """A case and Brian2's result, as the JSON object the tests read."""
    out: Json = {
        "name": case.name,
        "description": case.description,
        "provenance": case.provenance,
        "brian2": brian.version(),
        "model": {
            "dt": model.dt,
            "v_rest": model.v_rest,
            "v_reset": model.v_reset,
            "v_threshold": model.v_threshold,
            "tau_membrane": model.tau_membrane,
            "tau_synapse": model.tau_synapse,
            "refractory": model.refractory,
            "delay": model.delay,
            "weight": model.weight,
            "input_weight": model.input_weight,
        },
        "neurons": case.neurons,
        "steps": case.steps,
        "sources": [edge[0] for edge in case.edges],
        "targets": [edge[1] for edge in case.edges],
        "counts": [edge[2] for edge in case.edges],
        "event_steps": [event[0] for event in case.events],
        "event_neurons": [event[1] for event in case.events],
        "every_step": list(case.every_step),
        "exempt": list(case.exempt),
        "silenced": list(case.silenced),
        "spike_steps": result.spike_steps.tolist(),
        "spike_neurons": result.spike_neurons.tolist(),
        "v": result.v.tolist(),
        "g": result.g.tolist(),
    }
    if case.currents:
        # Only where there are any, so that the files of the published model stay
        # byte for byte what they were before currents existed.
        out["current_neurons"] = [neuron for neuron, _ in case.currents]
        out["current_mv"] = [millivolts for _, millivolts in case.currents]
    if case.graded:
        # Likewise only where there are any.
        out["graded"] = list(case.graded)
        if case.rectified:
            out["rectified"] = list(case.rectified)
        release_doc: dict[str, float] = {
            "release_rest": case.release.rest,
            "release_span": case.release.span,
            "release_rate": case.release.rate,
            "release_step": case.release.step,
        }
        if case.release.adapt > 0.0:
            release_doc["release_adapt"] = case.release.adapt
        out["release"] = release_doc
    if case.tau_membrane:
        out["tau_neurons"] = [neuron for neuron, _ in case.tau_membrane]
        out["tau_ms"] = [tau_ms for _, tau_ms in case.tau_membrane]
    if case.release_adapt:
        out["adapt_neurons"] = [neuron for neuron, _ in case.release_adapt]
        out["adapt_ms"] = [adapt_ms for _, adapt_ms in case.release_adapt]
    if case.conductance:
        out["cond_neurons"] = [neuron for neuron, _, _ in case.conductance]
        out["cond_e_exc"] = [e_exc for _, e_exc, _ in case.conductance]
        out["cond_e_inh"] = [e_inh for _, _, e_inh in case.conductance]
    if case.v_leak:
        out["v_leak_neurons"] = [neuron for neuron, _ in case.v_leak]
        out["v_leak_mv"] = [mv for _, mv in case.v_leak]
    if result.v_trace is not None and result.g_trace is not None:
        out["v_trace"] = result.v_trace.tolist()
        out["g_trace"] = result.g_trace.tolist()
    return out


def render(value: Json) -> str:
    """One key per line, each array on its own line: readable, and small diffs."""
    lines = [f"  {json.dumps(key)}: {json.dumps(item)}" for key, item in value.items()]
    return "{\n" + ",\n".join(lines) + "\n}\n"


def main() -> None:
    parser = argparse.ArgumentParser(prog="generate-golden", description=__doc__)
    parser.add_argument("--only", nargs="+", metavar="NAME", help="write only these cases")
    parser.add_argument(
        "--check", action="store_true", help="compare with the stored files; write nothing"
    )
    args = parser.parse_args()

    directory = golden_directory()
    available = makers()
    wanted: list[str] = args.only or list(available)
    unknown = [name for name in wanted if name not in available]
    if unknown:
        raise SystemExit(f"unknown case(s): {', '.join(unknown)}; known: {', '.join(available)}")

    model = Model()
    differing: list[str] = []
    for name in wanted:
        try:
            case = available[name]()
        except OSError as error:
            # The piece of the real graph needs the built graph file.
            print(f"{name}: skipped ({error})")
            continue
        result = brian.run(case, model)
        if len(result.spike_steps) < case.min_spikes:
            raise SystemExit(
                f"{name}: Brian2 produced {len(result.spike_steps)} spikes, fewer than the "
                f"{case.min_spikes} this case needs to test anything"
            )
        text = render(document(case, model, result))
        path = directory / f"{name}.json"
        if args.check:
            same = path.is_file() and path.read_text() == text
            differing += [] if same else [name]
            print(f"{name}: {'same' if same else 'DIFFERS'}")
        else:
            directory.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
            print(
                f"{name}: {case.neurons} neurons, {len(case.edges)} edges, "
                f"{len(result.spike_steps)} spikes, {len(text) / 1024:.0f} kB"
            )
    if differing:
        raise SystemExit(f"{len(differing)} golden file(s) differ from what Brian2 gives now")


if __name__ == "__main__":
    main()
