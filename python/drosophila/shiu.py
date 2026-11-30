"""The published experiments of Shiu et al. (2024) on this project's kernel.

`run_exp` has the signature and writes the result file of the function of the same
name in the authors' `model.py`, so their notebooks and their `utils.py` work on
this kernel after one change: import from here instead of from `model` and `brian2`.

    from drosophila.shiu import run_exp, default_params as params, Hz

Two differences from the original:

- Values are plain numbers in milliseconds, millivolts and events per second. `ms`,
  `mV` and `Hz` are provided and equal 1, so `100 * Hz` still reads the same.
- Trials are seeded. The original draws its input from an unseeded generator, so
  no two of its runs agree spike for spike; here the same `seed` gives the same file.
"""

import tempfile
from collections.abc import Mapping, Sequence
from pathlib import Path

import numpy as np
import numpy.typing as npt

from drosophila import rs
from drosophila.literal import KernelName, Precision

type Ints = npt.NDArray[np.uint32]

ms = 1.0
mV = 1.0
Hz = 1.0

default_params: dict[str, float] = {
    "t_run": 1000 * ms,  # duration of a trial
    "n_run": 30,  # number of trials
    "v_0": -52 * mV,  # resting potential
    "v_rst": -52 * mV,  # reset potential after a spike
    "v_th": -45 * mV,  # threshold for spiking
    "t_mbr": 20 * ms,  # membrane time scale
    "tau": 5 * ms,  # synaptic time constant
    "t_rfc": 2.2 * ms,  # refractory period
    "t_dly": 1.8 * ms,  # delay from a spike to its effect
    "w_syn": 0.275 * mV,  # weight per synaptic contact
    "r_poi": 150 * Hz,  # rate of the Poisson input
    "r_poi2": 0 * Hz,  # rate of a second class of Poisson input
    "f_poi": 250,  # the Poisson input's weight, in units of w_syn
}
"""The constants of `model.py`, under the names it uses."""


def model_of(params: Mapping[str, float]) -> dict[str, float]:
    """The kernel's model constants for a set of the paper's parameters. `dt`, the
    step in milliseconds, is taken from the parameters if present (the paper's is 0.1)."""
    merged = default_params | dict(params)
    return {
        "dt": merged.get("dt", 0.1),
        "v_rest": merged["v_0"],
        "v_reset": merged["v_rst"],
        "v_threshold": merged["v_th"],
        "tau_membrane": merged["t_mbr"],
        "tau_synapse": merged["tau"],
        "refractory": merged["t_rfc"],
        "delay": merged["t_dly"],
        "weight": merged["w_syn"],
        "input_weight": merged.get("input_weight", merged["w_syn"] * merged["f_poi"]),
    }


def run_trials(
    graph: rs.Graph,
    exc: Sequence[int],
    exc2: Sequence[int] = (),
    slnc: Sequence[int] = (),
    params: Mapping[str, float] = default_params,
    *,
    seed: int = 0,
    n_proc: int = -1,
    kernel: KernelName = "lazy",
    precision: Precision = "f32",
) -> list[tuple[Ints, Ints]]:
    """
    Run the trials of one experiment and return every spike of each.

    As in the paper: the neurons in `exc` receive Poisson input at `r_poi` and those
    in `exc2` at `r_poi2`, both without a refractory period; the neurons in `slnc`
    fire but deliver nothing. Trial `k` is a fly with seed `seed + k`.

    Args:
        graph (rs.Graph): The network.
        exc (Sequence[int]): Rows of the neurons driven at `r_poi`.
        exc2 (Sequence[int]): Rows of the neurons driven at `r_poi2`.
        slnc (Sequence[int]): Rows of the silenced neurons.
        params (Mapping[str, float]): The paper's parameters; missing ones take
            their published values.
        seed (int): The seed of the first trial.
        n_proc (int): Threads to use; -1 or 0 for one per core.
        kernel (KernelName): Which kernel runs.
        precision (Precision): The floating-point width of the state.

    Returns:
        list[tuple[Ints, Ints]]: Per trial, the step and the neuron of every spike.
    """
    merged = default_params | dict(params)
    model = model_of(merged)
    trials = round(merged["n_run"])
    flies = rs.Population(
        graph,
        [seed + trial for trial in range(trials)],
        kernel=kernel,
        precision=precision,
        model=model,
    )
    for fly in range(trials):
        flies.drive(fly, list(exc), merged["r_poi"])
        flies.drive(fly, list(exc2), merged["r_poi2"])
        flies.set_silenced(fly, list(slnc))
        flies.log_spikes(fly, 2**62)
    flies.advance(round(merged["t_run"] / model["dt"]), threads=max(n_proc, 0))
    spikes: list[tuple[Ints, Ints]] = []
    for fly in range(trials):
        steps, neurons = flies.take_spikes(fly)
        spikes.append((np.frombuffer(steps, dtype="<u4"), np.frombuffer(neurons, dtype="<u4")))
    return spikes


def run_exp(
    exp_name: str,
    neu_exc: Sequence[int],
    path_res: str | Path,
    path_comp: str | Path,
    path_con: str | Path,
    params: Mapping[str, float] = default_params,
    neu_slnc: Sequence[int] = (),
    neu_exc2: Sequence[int] = (),
    n_proc: int = -1,
    force_overwrite: bool = False,
    *,
    seed: int = 0,
) -> None:
    """
    Run one of the paper's experiments and store its spikes as the paper does.

    Writes `<path_res>/<exp_name>.parquet` with one row per spike: `t` (seconds),
    `trial`, `flywire_id` and `exp_name`. Needs `pyarrow`.

    Args:
        exp_name (str): Name of the experiment, and of the file.
        neu_exc (Sequence[int]): FlyWire IDs of the neurons driven at `r_poi`.
        path_res (str | Path): Folder for the result file.
        path_comp (str | Path): The paper's list of neurons (`Completeness_*.csv`).
        path_con (str | Path): The paper's connectivity table (`Connectivity_*.parquet`).
        params (Mapping[str, float]): The paper's parameters, as plain numbers.
        neu_slnc (Sequence[int]): FlyWire IDs of the neurons to silence.
        neu_exc2 (Sequence[int]): FlyWire IDs of the neurons driven at `r_poi2`.
        n_proc (int): Threads to use; -1 for one per core.
        force_overwrite (bool): Whether to run again if the result file exists.
        seed (int): The seed of the first trial.

    Raises:
        KeyError: Raised if an ID is not in the list of neurons.
    """
    import pyarrow as pa
    import pyarrow.parquet as pq

    path_save = Path(path_res) / f"{exp_name}.parquet"
    if path_save.is_file() and not force_overwrite:
        print(f">>> Skipping experiment {exp_name} because {path_save} exists")
        return

    with tempfile.TemporaryDirectory() as directory:
        built = Path(directory) / "flywire.graph"
        rs.build_flywire("flywire", Path(path_comp), Path(path_con), built, rs.flywire_policy())
        file = rs.GraphFile.open(built)
    body_ids = file.body_ids()
    row_of = {body_id: row for row, body_id in enumerate(body_ids)}

    print(f">>> Experiment:      {exp_name}")
    print(f"    Output file:     {path_save}")
    print(f"    Excited neurons: {len(neu_exc) + len(neu_exc2)}")
    if neu_slnc:
        print(f"    Silenced neurons: {len(neu_slnc)}")
    spikes = run_trials(
        file.graph(),
        [row_of[body_id] for body_id in neu_exc],
        [row_of[body_id] for body_id in neu_exc2],
        [row_of[body_id] for body_id in neu_slnc],
        params,
        seed=seed,
        n_proc=n_proc,
    )

    seconds_per_step = model_of(params)["dt"] / 1000.0
    ids = np.asarray(body_ids, dtype=np.int64)
    table = pa.table({
        "t": np.concatenate([steps for steps, _ in spikes]) * seconds_per_step,
        "trial": np.concatenate([
            np.full(len(steps), trial, dtype=np.int64) for trial, (steps, _) in enumerate(spikes)
        ]),
        "flywire_id": ids[np.concatenate([neurons for _, neurons in spikes])],
    })
    table = table.append_column("exp_name", pa.array([exp_name] * table.num_rows, pa.string()))
    path_save.parent.mkdir(parents=True, exist_ok=True)
    pq.write_table(table, path_save, compression="brotli")
