The user asked for a research process that runs largely by itself: read the research, write it into the vault, link it, and bring the simulation nearer the fly. Agreed on 2026-11-20: parked tickets may be worked; reading, notes, decisions and experiment files are the agent's to do; a change to the model goes in as a named variant, off by default, and the user chooses the default. The order: the model's footing first ([[Q014 cause of runaway|Q014]], [[Q016 resting state|Q016]], [[Q031 where glutamate excites|Q031]]), then the eye, then the legs, then flight.

This is the footing's first pass. No model was changed.

## Read

- **55 sources read for one matter**, each by a helper on a smaller model, into its own note as claims with the source's words: what a nervous system does when nothing is done to the fly, the electrical constants the model fixes, the strength and the sign of a connection, and what other models of the brain assume. About 1,500 claims. Every quote is in its source's text (`uv run vault check`, 0 problems). The workflow is written down: [[reading a source]].
- **Read by the agent itself, one passage:** [[Berg 2025]], the preprint of the MaleCNS article, for the factor between male and female synapse counts, which differs from the published version's (0.581 against 0.79).
- **How far:** every one is `stage: partial`: read for this matter and no other. Figures were looked at only where a text came from a PDF. Supplementary data files were not read.
- **Listed in the index for these questions and not read**, for want of a text on this machine: Liu 2013, Hallem 2006, Olsen 2008, Turner 2007, Sheeba 2007 and the others `uv run intake --list` names. **Listed for limitation B5 and not on this reading list:** the receptor transcriptomes ([[Davis 2020]], [[Ozel 2021]], [[Davie 2018]], [[Fendl 2020]], [[Cachero 2026]]); they are the next reading for Q031.
- **30 pages now say what the sources say together**, dated, each statement with its claims: the 23 subjects of the footing and the seven transmitters. Drafted by helpers from the claims and not from the sources. Read through by the agent: [[glutamate]] and [[spontaneous firing rate]], whole; the others by their reports and by the claims cited in the records below, each of which was opened. Their `In the project` sections link to the constants in the code.

## What the reading says, in short

- **The model's constants are settings, not measurements.** The threshold, the refractory period, the delay and the synaptic time constant are one model's choices repeated by the models that reuse it; no source read measured a threshold or a refractory period in a fly. Where constants were measured they differ several-fold between cell types and twofold within one.
- **The weight is the one free parameter**, chosen from one motor neuron's rate on another connectome ([[Shiu 2024#^c16]]). Every other group that runs a connectome as a network arranges its stability by hand.
- **The fly is never silent.** Named cell types fire at 1 to 30 spikes a second with nothing done to the fly, the receptor neurons among them; some are silent. There is no rate for the brain as a whole: the whole-brain recordings are of calcium.
- **Glutamate, where recorded in the fly, inhibits.** Two cell types. Excitation is inferred from receptors, for one pair of optic lobe cell types and for muscle. Most central neurons carry the message for both kinds of receptor.

## Run

Five experiments, written as files before they were run (`crates/drosophila-core/experiments/`): [[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]; [[findings]], entries 34 to 36.

- **The weight corrected for the dataset's higher counts does not end the runaway** at any ratio a source gives; at the project's own ratio the network is on its edge.
- **With only the nose's own spontaneous firing, `settled` rests at a low steady rate**, under the fly's for the one cell type that can be compared, and the published model runs away.
- **The model's taste result needs glutamate to inhibit in the central brain** and is indifferent to its sign elsewhere. This is the user's idea of a sign per group of senders, written as arms: the bench can already state it without new code.

## Changed

- Tickets [[Q014 cause of runaway|Q014]], [[Q016 resting state|Q016]] and [[Q031 where glutamate excites|Q031]]: what was read, what was run, the hypotheses' status, the next steps.
- [[saturation]] (hypotheses H2, H4, H6, H7 and section 5), [[limitations]] (B4, B5, B8), [[sign policy explained]] and [[glutamate]]: statements that were from memory now rest on claims, or say what the claims say in their place. The statement that glutamate "excites at the muscles" and "inhibits in most of the central brain" is replaced by what was read.
- The index: Kurmangaliyev 2020 added; seven sources marked for Q031.
- `tools/vault`: nothing. `tools/review` (`intake`): an article with no DOI and no PubMed number is no longer searched for at Europe PMC, which had answered with an unrelated record in eight notes.

## Not done

- **No decision note.** Nothing in the model changed, so there was nothing to decide; the claims are weighed by no decision yet, which `uv run vault check` reports for each source.
- **The helpers' statements were not all read against their texts.** The program checks each quote; a sample of statements was read, and every claim cited in the tickets and records was opened. Four citations of mine were wrong on first writing and were corrected against the claims.
- **For the user:** whether the receptors' own spontaneous firing goes into the model as a declared stand-in ([[Q016 resting state|Q016]], next step). It is in no preset.
