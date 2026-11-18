2026-11-15. The user, leaving for the store: "add model configuration to the app (settled, shui, strandbeest, etc)", once what was in hand was done (the tick's comparison: [[fidelity|fidelity.md]], section [[fidelity#22. The tick: the five experiments at 20 ms and at 1 ms|22]]; [[Q030 the tick|Q030]]).

## Done

- **Simulate has a Model row**: a switch of the presets the core carries, with the chosen one's own account of itself under it, and a "Constants" fold with the model's ten constants (step, rest, reset and threshold voltages, the two time constants, refractory period, delay, the weight of a contact and of an input event). A constant can be typed over and applied; it is then marked as set by hand, with what the preset gives. "Back to the preset" clears them. Choosing a preset clears them too.
- **Nothing is changed in a running simulation.** A choice opens the same scenario and seed again under the model asked for, as the body and the tick do, and stays for what is opened next.
- **Backend**: `open_session` takes `model`, constants by name, laid over the presets of `base` (which it took already). The description says what was set and every constant as it runs. A saved run keeps what was set by hand and is checked with it. `status` lists the presets, as it did.
- **Core**: `Model::get`, and the unit and meaning of each constant beside its name, so that the page does not carry a copy of them.
- **The header** says the model, and how many constants are set by hand.
- **Test**: the presets told; the published model's constants; a misspelt constant refused; `settled` with a weight of 0.31 is the core's own fly of that variant after 50 ticks of walking; saved, its `meta.json` has the weight and the recording replays exactly.
- **Looked at** in a headless browser, with real clicks: shiu chosen, a weight typed and applied, kept over a reload, cleared by choosing settled. Through the backend: a time constant of nothing, a negative step, a step of 0.3 ms, a threshold under the reset and a delay of nothing are each refused by the core with its reason.

## Not done: the Strandbeest model

It is not offered, because the core cannot run it, and I did not offer part of it under its name. It needs a firing threshold for the Kenyon cells alone and a sign for unpredicted neurons taken from their class's majority; the kernel has one threshold for all neurons and no rule says the second. The Python package refuses it for the same two reasons. It is in the backlog with what it would take. A weight of 0.31 mV, which is one of its five parts, can be set by hand today.

## Decisions that are mine

- The default is still `settled`.
- A preset's name is shown as the core has it (`shiu`, `settled`).
- A constant set by hand is drawn in the experimenter's colour: it is something the person at the app did to the model.

## Checks

`uv run check`: all 14 steps pass.
