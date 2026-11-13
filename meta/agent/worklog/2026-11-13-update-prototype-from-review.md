# 2026-11-13: updated the API prototype from the reference review

Requested by the developer after `meta/agent/docs/reference-review.md`. No directive existed for this task. Still a prototype: no kernel, nothing simulates.

Changed `drosophila/prototype/core.py` and `registration.py` (both rewritten; `__init__.py` docstring updated).

Corrections (review section 3):

- Populations are selected by exact MaleCNS annotation values with expected counts (`Population.where`, `count`, `sides`); `resolve` fails on no match or a drifted count. Fixed `LC10c`, `JO-CE`, `superclass = motor`, `LLPC1 = 72`, MDN = 4. Side is `somaSide`, falling back to `rootSide`.
- `Brain` inputs are owned by a source and combine (currents add, forced rates take the maximum), so channels sharing a population no longer overwrite each other.
- `drive` is defined as steady-state millivolts (nothing fires at 7 mV or below); `fire` as the population's own rate. `silence` is outgoing-only as in Shiu; `mute` stops spikes.
- `Model` is split into graph policy, sign table (with 0), excitatory and inhibitory gain, per-class gain, refractory rules, and declared `Addition`s. `Model.strandbeest()` declares its five deviations. `adaptation` was removed.
- `walk` reads forward from DNg100 and DNg97 (DNp09 at a fifth) and turn from DNa02 and DNa01, with a baseline and an evidence gate; leg motor pools are display only. `escape` is a spike-count event with a refractory period and a veto.
- Looming size is gated by growth. Tilt is marked proposed, with the grooming warning.

Additions (review sections 4 and 6):

- Stateful decoders as data: `Meter`, `Level`, `Difference`, `Event`, `Switch`, `WalkDecoder`, `BodyMapDecoder`; users can declare their own.
- `ScriptedBrain` for testing decoders without a kernel.
- `Condition` (ten named controls) on `Brain` and `Fly`; every `Actions` carries it.
- New channels: senses `touch`, `smell`; HS cells in `optic_flow`; actions `steer`, `groom`.
- `Fly`: `warm_up`, `calibrate`, `reset`, `checkpoint` / `restore`, `record` / `replay`, real-time pacing that runs slow instead of skipping, `realtime_factor`, `engineered()`.
- Sense slots: `timeout_ms`, `aggregate="mean"`, `gain`. Action sinks: `slew`, `every_ms`. `fly.act.escape.veto(ms)`.

Verified: the six demos run; 59 behaviour checks pass (a scratch script, not added to the repository, since the project has no test directory yet); pyright reports 0 errors on the package; ruff is clean.

Not done, by choice (each is in the review):

- Arbitration between actions.
- Bridge features: receipts from the body, a validity window on commands, a fault signal from the body.
- Per-leg types, flight and courtship actions, wind, sound, temperature and load senses.
- Several flies on one graph; running part of the nervous system.
- An internal-state API beyond the `Brain.scale` hook.
- Selectors for FlyWire.
- `research-and-design.md` was not edited; the review lists its corrections.

`core.py` is now about 1,390 lines after formatting and is a candidate for splitting.

## Follow-up: float equality in `level_mv`

The editor's ruff flagged `level == 0.0` in `level_mv` (RUF069, a preview rule
the command-line config does not enable). Replaced the clamp-then-compare with
an early `if level <= 0.0: return 0.0` and a `min(1.0, level)` on the way out.
Behaviour is unchanged; it was the only float equality in `drosophila/`.
