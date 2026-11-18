---
id: Q026
title: Why does sugar on the legs neither stop the model's fly nor bring its proboscis out?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---
With the leg taste cells the literature names connected, the model's fly walks across sugar as if it were not there. A fly stops and feeds.

## Why it matters

It is what stands between the fly and feeding by itself, which is one third of the gate of plan phase 5. And it is a clean case for the project's aim: a published pathway, traced neuron by neuron, that the model does not carry.

## What is known

- Fly: on a floor of sugar, flies all but stop walking (Thoma et al. 2016, text read). [[leg sugar cells|Leg sugar cells]] that end in the cord suppress walking; those that ascend start feeding (the same, abstract).
- Fly, traced in MaleCNS: from [[LgLG4]] through [[AN01B004]] to Bract I and II and on to [[MN9]]; to Foxglove, which suppresses forward walking; through [[AN05B106]] to the pump's [[MN11D]] (Tastekin et al. 2026, text read).
- Model, the bare brain ([[fidelity]], section [[fidelity#18. Sugar on the legs|18]]; `uv run validate legs`): the first relays fire as traced. [[LgLG4]] drives [[AN01B004]] at 49 Hz, [[AN05B106]] at 80 Hz, Dandelion at 63 Hz and [[DNg103]] at 121 Hz; [[LgLG3]] drives Dandelion at 265 Hz; [[LgAG2]] drives [[DNg103]] at 92 Hz. Beyond them, nothing: [[MN9]] 2 Hz from [[LgLG4]] alone and 0 from the three together, [[MN11D]] 0. Sugar at the proboscis gives [[MN9]] 22 Hz in the same run.
- Model, in a world ([[fidelity]], section [[fidelity#18. Sugar on the legs|18]]): on a floor of sugar the fly walks 198 mm in 10 s, against 194 mm on a plain floor. Its proboscis does not move. A fly that is not driven to walk starts walking when it stands on sugar.
- The article's own simulation of MaleCNS uses the published sign rule and 0.275 mV per contact (Tastekin et al. 2026, text read). This project's `settled` preset gives neurons with no usable transmitter prediction no effect, and uses 0.2 mV.

## Hypotheses

- **H1. The path runs through neurons that `settled` has silenced**: ones with no usable transmitter prediction, or monoamine neurons. Then the preset removes a real pathway.
- **H2. 0.2 mV per contact is too little for a path of this many steps.** The article counts 7 steps from [[LgLG4]] to its strongest effect on the motor neurons.
- **H3. [[DNg103]] holds it back.** It is predicted GABAergic, fires at 121 to 148 Hz here, and feeds back on the taste cells and their partners.
- **H4. The path needs a release from inhibition**, which a model with nothing firing at rest cannot give (Tastekin et al. 2026, text read). That is [[Q016 resting state|Q016]].
- **H5. The typing is not right**, or this project has matched the wrong cells: the driven cells were selected by type name only.

## Tried

- 2026-11-14: `uv run validate legs`, 12 flies; the `feed`, `floor-sugar` and `floor-plain` scenarios, 24 runs each; each of the three sugar types alone on a floor of sugar, 4 runs each. All under `settled`.
- 2026-11-14: the hypotheses as arms of one experiment, `crates/drosophila-core/experiments/sugar-on-the-legs.json` ([[fidelity|fidelity.md]], section [[fidelity#19. The experiment bench: first runs|19]]). **H1 is supported, for the unpredicted neurons and not the monoamines**: with them excitatory [[MN9]] fires at 64 Hz and the pump at 127 Hz. H2 explains a little (4 Hz). H3 explains nothing. H4 and H5 were not tested. Not followed further: the questions are parked.
- 2026-11-14: a screen over 60 unpredicted types on paths from the leg cells to [[MN9]], each given its excitation back alone: none restores [[MN9]] (0.5 Hz at most). And in a world with image motion at a tenth of its gain, sugar slows the fly by 16 mm in 10 s ([[fidelity|fidelity.md]], section [[fidelity#19. The experiment bench: first runs|19]], last part).
- 2026-11-16: the `floor-sugar` scenario on the published graph with no preset (`shiu`), two seeds, a scratch experiment that was not kept ([[findings|findings.md]], entry [[findings#33. Under the published model the fly stops walking and grooms without end; the user finds it more like a fly|33]], the note of this date). On sugar [[MN9]] fires at 87 Hz and the fly ingests; on a plain floor 1.4 Hz, and with [[LgLG3]], [[LgLG4]] and [[LgAG2]] silenced 1.4 Hz, to the last digit the same as the plain floor. Under `settled` in the same runs [[MN9]] is silent on both floors. So the published model carries this path on MaleCNS, through these cells, and does so while in its saturated state (1.2 million spikes a second). It agrees with H1. The fly does not walk on either floor under `shiu`, so nothing is learned about the stop.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[7 chemical senses and touch|docs/literature-sources/7-chemical-senses-and-touch.md]], "Notes for the reviewer"): Pool 2014 (a standing GABAergic gate on the feeding motor neurons) and Mann 2013 (mechanosensory inhibition of the start of feeding) bear on H4.

## Next step

0. Which of the unpredicted neurons carry the path. One at a time is not enough (see Tried): screen sets of them, by supertype or class, or take them away one at a time from the arm in which all of them excite. Then whether those can be given a sign from the literature without the runaway coming back.
1. Find Bract I and II, Roundup and the neurons the article calls Sink and Synch in MaleCNS (the article's Table S1, or the `synonyms` column), and read them in `legs`: where exactly does the signal stop?
2. Run `legs` with each addition of `settled` switched off, and at 0.275 mV (H1, H2).
3. Silence [[DNg103]] (H3).
4. Hold a tonic rate on the premotor neurons, as the article does (H4).

## When answered, update

- [[fidelity]], section [[fidelity#18. Sugar on the legs|18]], and the gate in section 17
- [[findings]], entries [[findings#20. A walking fly does not stop for food|20]] and [[findings#26. Sugar on the legs reaches its first relays and no further|26]]
- `python/drosophila/preset.py`, if an addition of `settled` is the cause; [[saturation]]
- [[plan]], phase 5, stage 4
- [[Q016 resting state|Q016]], if H4
