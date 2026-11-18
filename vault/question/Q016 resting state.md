---
id: Q016
title: What is a realistic resting state for the model?
status: open
opened: 2026-11-14
kind: both
raised-by: user
needs: plan phase 5 for the recording; the literature part can start now
---
The model is silent with no input. A fly's brain is not, and a fly is never without input. What should the brain of a standing fly be doing?

## Why it matters

Silence between stimuli is what makes `settled` look unlike a brain, and it is the user's reason for keeping the published model as the default.

## What is known

- Silent under every sign rule with no input. With legs on the ground as now encoded, half a million spikes per second ([[findings]], entries [[findings#12. Standing is not a quiet input|12]] and [[findings#16. Rest is not the absence of input|16]]).
- Two things are missing: the body's steady inputs encoded as steady and small, and any source of ongoing activity inside the brain ([[saturation]], section [[saturation#5. What neither state tells us|5]]).
- The same limit is noted in print: the model gives every neuron a basal rate of zero, so no tonic inhibition can be released, and the authors drive one inhibitory premotor neuron at 100 Hz to supply it (Tastekin et al. 2026, text read).

## Tried

- 2026-11-15: not an attempt at the question, an observation that bears on it ([[findings|findings.md]], entry [[findings#33. Under the published model the fly stops walking and grooms without end; the user finds it more like a fly|33]]). The user finds the fly under `shiu` more like a fly than under `settled`. Measured: with the walking drive held, `settled` walks and does nothing else; `shiu` does not walk and commands grooming and song without end, in its saturated state, yet still answers a looming ball once and at no other time. Each preset shows one of the model's two states; neither is rest.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[8 behaviour|docs/literature-sources/8-behaviour.md]], "Notes for the reviewer"): no collection of firing rates of named neurons in a resting fly was found; the whole-brain recordings are calcium imaging. [[Li 2026]] (a preprint) fits a FlyWire-constrained whole-brain model to recorded spontaneous activity. [[Dallmann 2026]] (a preprint) describes central brain neurons that start walking and carry a graded walking drive ([[limitations|limitations.md]], [[limitations#^D1|D1]]). For what a fly left alone does: [[McKenzie-Smith 2025]] deposits pose and behaviour labels for 47 flies over up to seven days each; Qiao 2018 gives about 13% of waking time spent grooming (against 94% to 97% under `shiu`, [[findings|findings.md]], entry [[findings#33. Under the published model the fly stops walking and grooms without end; the user finds it more like a fly|33]]).
- 2026-11-16, later: the topic of whole-brain models was searched in a separate session (`meta/research/review/whole-brain.md`, "Notes for the reviewer"). Leads from abstracts as that search read them, none yet read by the project: three sources on the model's side and two open datasets. [[Li 2026]] fits a FlyWire whole-brain model to spontaneous calcium recordings; [[An 2026]] runs the published model in "silent and spontaneously active network states", so a recipe for a spontaneously active state of that very model may exist; Higuchi 2022 simulates a "resting state". To compare against: DANDI 000727 (609.6 GB, whole-brain imaging with walking) and the Dryad set of [[Aimon 2023]] (963 MB, activity by region at rest and in spontaneous and forced walking). All of it is calcium imaging. Firing rates of named neurons exist only cell type by cell type, and no brain-wide spike rate was found to set against the model's 11.5 thousand or 1.2 million spikes a second.

## Next step

- Collect published firing rates of identified neurons in resting or walking flies to compare with.
- Once the body exists, record the brain of a fly standing in an empty arena for a minute.

## When answered, update

- [[findings]], entry [[findings#16. Rest is not the absence of input|16]]
- [[saturation]], section [[saturation#5. What neither state tells us|5]]
- [[plan]], decision 3
