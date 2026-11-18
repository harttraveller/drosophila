Date: 2026-11-13

## Request

"Can you do phase 3 and 4 now then?" This entry covers phase 3 of [[plan|meta/agent/docs/plan.md]]. The user was away; choices the plan left open were made and are listed below.

Directive checked: [[python development|meta/agent/directives/python-development.md]].

## What was done

- `tools/validate/` (`drosophila-validate`, command `validate`): nine experiments, each printing the tables recorded in [[fidelity|meta/agent/docs/fidelity.md]]. Depends on `pyarrow` to read the published result files.
- `python/drosophila/shiu.py`: `run_exp` with the signature and the Parquet result file of the authors' function, and `run_trials` beneath it. Trials are seeded.
- `python/drosophila/preset.py`: `shiu` and `settled`, the second as five additions that each record a claim and its evidence and can be left out one at a time.
- `drosophila test --preset shiu|settled` replaces `--sign`.
- [[fidelity|meta/agent/docs/fidelity.md]]: created. Twelve sections.
- Kernel, for phase 4: a held current per neuron (`Fly::set_current`), in both kernels, the oracle, the bindings, and a twelfth golden file run in Brian2 with a current term added to the equations.

## Results

See [[fidelity|fidelity.md]]. In one line each:

- FlyWire v630: five of five published experiments inside the authors' spread.
- MaleCNS: an independent result reproduced within noise.
- MaleCNS under the published signs saturates after any input and stays saturated.
- Three removable causes: unpredicted neurons as excitatory, two antennal lobe cell types, the weight.
- 32-bit state is safe. A 0.5 ms step changes MaleCNS readouts by 2% to 18%.
- `uv run check` passes all eight steps: 121 Rust tests, 307 Python tests.

## Choices made without the user

- **The library default stays `shiu`**, as plan decision 3 says, although phase 3 shows it cannot hold a closed loop on MaleCNS. `settled` is offered beside it. Changing the default is left to the user.
- **`settled` uses a weight of 0.2 mV and makes [[lLN1_bc]] and [[GLNO]] inhibitory.** Both are engineering choices supported by our own measurements and by one reference project, not by the literature.
- **Decision 5**: 0.1 ms stays the default; 0.5 ms is a declared approximation.
- **A held current was added to the kernel.** The published model has none. Phase 4's encoders, as the prototype defines them, need it.
- The published file `sugarR.parquet` was treated as a 200 Hz run, from the rate of its driven neurons, not as the default 150 Hz its name suggests.

## Not done

- A fit. The preset's weight comes from a sweep in steps of 0.05 mV.
- The literature on the two antennal lobe cell types.
- Runs longer than 1 s after an input ended.
- The reference figure for [[LC4]] to the Giant Fiber was taken from another project's description, not from the authors' output.
- `tools/validate` has no tests of its own; ruff and pyright cover it, and its figures are in [[fidelity|fidelity.md]].
