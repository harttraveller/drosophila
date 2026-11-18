2026-11-14. Follow-up to the review of phases 3 and 4.

## Asked for

- A page on the runaway activity on MaleCNS, with hypotheses for its cause.
- A forward signal, and an abstract action set that covers what a fly can be seen to do.
- A note on the finding that sweet taste is not the strongest input to feeding, and from now on a record of anything interesting about the model.
- The flight hypothesis recorded if reasonable.
- The held current recorded as a departure from the published model, with why and what it should do to fidelity.

## Done

- **[[saturation|meta/agent/docs/saturation.md]]** (new): what the runaway is, what is measured about its cause, seven hypotheses with their status, and the next tests by cost.
- **[[findings|meta/agent/docs/findings.md]]** (new): seventeen entries, each with what was seen, what it might mean and a test. Includes the user's flight hypothesis and a first test of it in the model.
- **[[deviations|meta/agent/docs/deviations.md]]** (new): every departure from the published model, with the held current and the walking drive in detail.
- **Channel list 2** (`crates/drosophila-core/src/harness/channels.rs`): seven channels added at the end, so no earlier index or slot moves. Actuators `walk_sideways`, `flight_yaw`, `foreleg_reach`, `wing_threat`, `lunge`, `copulate`; sensor `walk_drive`. 67 channels, 256 sensor values, 96 actuator values.
- **The literature harness** (`tools/validate/drosophila_validate/literature.py`, regenerated file): `walk_drive` as a held current on [[DNg100]] and [[DNg97]]; eight more actions (take-off, landing, turn in flight, head grooming, front leg rubbing, song, abdomen bending, ingestion). 153 senses, 14 actions, id `bb5c4a477c1f3897`.
- **`uv run validate actions`** (new, `tools/validate/drosophila_validate/actions.py`): the drive, every action under eleven stimuli walking and standing, a minute of walking, and four stimuli against a rewired graph. Results in [[fidelity|fidelity.md]], section 16.
- **[[plan|plan.md]]**: rule 17 (everything in the Rust crate, Python is bindings); what was added to phase 4; "one path" as the first work of phase 5; the reduced body's action table; the "deciding to walk" row of section 2.
- **[[backlog|backlog.md]]**: "One path" rewritten for rule 17; a new entry for the harness flaws the first look showed.
- Tests: the channel list's second version is pinned in Rust and Python; the rig test now checks that the fly walks under the drive and stops for sugar. `uv run check` passes all eight steps (360 Python tests).

## Found

- With the drive on, the fly walks at about 15 mm/s, stops to feed on sugar and sets off again, and turns away from a loom. All four effects tested are absent on a rewired graph.
- Under `shiu` the drive on four neurons starts the runaway and the fly does not walk.
- All six legs touching, as encoded, is half a million spikes per second.
- The flight motor loop after a loom does not fade in 5 s and is not ended by leg contact.
- The turn decoder gives a 25 s rebound after a 5 s turn. Not fixed; in the backlog.

## Not done

- `Fly` in Python has none of the additions. They are in the Rust path only (rule 17).
- The four pathways of [[fidelity|fidelity.md]], section [[fidelity#13. Phase 4: the literature harness against controls|13]] were not re-run on the new harness; its old entries are unchanged.
- No literature connectors (PubMed, bioRxiv, alphaXiv, Consensus) were available in the session. Sources were checked by web search where the docs say so, and statements from memory are marked.
- The quick runs behind [[findings|findings.md]] entries [[findings#12. Standing is not a quiet input|12]] and [[findings#13. The flight motor loop after a loom|13]] (rates of individual neuron types) were scratch scripts and are not in `tools/validate`.

## Later the same day

- [[backlog|backlog.md]]: an entry for reward and punishment as a direct input.
- [[findings|findings.md]]: the user's second hypothesis on leg contact and flight added to entry 13 with a test (load sensors against touch bristles); the "assume both are wrong" framing added to entry 1.
- [[plan|plan.md]]: phase 11, an experiment library (published experiments as tests, a runner, a score, ablation and activation screens); the reinforcement input placed in phase 9, decided to wait for the first learning rule.
- [[backlog|backlog.md]]: the load-against-touch experiment for leg contact.

## Literature check

With PubMed and Consensus available after a reload of the session.

- [[references|references.md]] (new): 28 articles with full citations, DOI links, what each is cited for and how far it was checked (abstracts only).
- Every statement marked "from memory" in [[findings|findings.md]], [[saturation|saturation.md]] and [[backlog|backlog.md]] was checked and given a citation, corrected, or left marked. One remains: that loss of leg contact starts flight.
- [[findings|findings.md]], entry [[findings#18. What the literature check changed|18]] lists what the check changed. The main ones: the antennal lobe cell types `settled` makes inhibitory may really be excitatory; the decoder for turns in flight reads an inhibitory neuron as excitatory; leg contact does stop flight in the fly, through inhibitory ascending neurons, where the model does the opposite.
- [[deviations|deviations.md]]: the basis for the walking drive is stated as what it is, an entry in the MaleCNS authors' table that the cited article's abstract does not confirm.
- No code or harness file was changed.

## The walking drive's basis, and a workflow for research

- **Read the full text of Sapkal et al. 2024** (PubMed Central). It settles the walking drive: activating either neuron pair starts forward walking, [[DNg100]]'s much more strongly. It also shows that the "feeding stops walking" result is a published one, from the same kind of model on FlyWire, and gives expected outcomes for several more comparisons. A short run of four of them agrees with the article ([[fidelity|fidelity.md]], section [[fidelity#16. The walking drive and the fly's actions|16]], last part).
- **A sweep for stale statements** found places the earlier literature check had not reached, now updated:
  - the `source` text of four harness entries (`walk_drive`, `walk_halt`, `flight_yaw`, `takeoff`) in `tools/validate/drosophila_validate/literature.py`; the harness was regenerated and its id is now `7f6a07ea4c645081`. Nothing computed changed;
  - the evidence text of the antennal lobe addition in `python/drosophila/preset.py`;
  - [[fidelity|fidelity.md]], sections [[fidelity#7. Activity that outlasts its input|7]] and [[fidelity#16. The walking drive and the fly's actions|16]] (dated notes), and the action table in [[plan|plan.md]].
- **Searched:** `meta/agent/docs/`, `python/drosophila/`, `tools/validate/`, for the neuron names involved ([[DNg100]], [[DNg97]], DNg60, DNb01, DNa15, [[lLN1_bc]], [[AN19A018]]) and for "from memory", "not checked", "unverified", "not consulted".
- **[[research and claims|meta/agent/directives/research.md]]** (new) and a section in `AGENTS.md`: how a new or corrected fact is cited, recorded and propagated.
- `uv run check` passes all eight steps.

Left as they are, with backlog entries: the `walk_halt` entry reads Bluebell and not the Brake neurons; the walking drive treats the two walking types alike; the decoder for turns in flight adds an inhibitory neuron; take-off discards its direction; `python/drosophila/fly.py` still labels DNg60 "halting" (the Python path is to be replaced).

Still unverified: that loss of leg contact starts flight ([[findings|findings.md]], entries [[findings#13. The flight motor loop after a loom|13]] and [[findings#18. What the literature check changed|18]]); the 130 Hz Giant Fiber figure taken from a reference project's description ([[fidelity|fidelity.md]], section [[fidelity#3. The published results on FlyWire|3]]); which MaleCNS type is the article's Foxglove.

## Open questions as tickets

Asked for by the user, so that a question's whole context is in one place.

- **`meta/agent/questions/`** (new): `README.md` with the rules, the layout of a ticket and an index; twenty tickets, [[Q001 find foxglove|Q001]] to [[Q020 alarm and landing|Q020]], migrated from the docs; an `answered/` folder for closed ones.
- **Scattered copies replaced by ticket numbers** in [[findings|findings.md]] (every "Test" line; entry 13's two hypotheses and their literature moved to [[Q002 leg contact and flight|Q002]] and [[Q020 alarm and landing|Q020]]), [[saturation|saturation.md]], [[deviations|deviations.md]], [[backlog|backlog.md]] (the leg contact section moved to [[Q002 leg contact and flight|Q002]]), [[plan|plan.md]], [[references|references.md]], [[fidelity|fidelity.md]] (a note) and a comment in `tools/validate/drosophila_validate/flywire.py`.
- **[[research and claims|meta/agent/directives/research.md]]** and **`AGENTS.md`**: the ticket rules.
- [[saturation|saturation.md]] stays the page for [[Q014 cause of runaway|Q014]] and keeps its own table of next tests.
- `uv run check` passes all eight steps.

Open after this: all twenty. Left out on purpose: the phase 9 learning test in [[findings|findings.md]], entry [[findings#15. The fly's reward system is in the graph and does nothing|15]], which is planned work and not an open question.
