# Open questions

One file per open research question, so that everything known about a question is in one place. A question is something the project does not know yet about the fly or about the model and that affects what it should do. Engineering work whose answer is known goes in `meta/agent/docs/backlog.md` instead.

**Parked, 2026-11-14.** With the user: the open questions wait for a literature campaign and for a simulation on which a hypothesis is quick to test (`meta/agent/docs/backlog.md`, "Resolving the open questions"). Keep opening tickets and adding what is learned; do not start working one off without asking.

**2026-11-17.** This folder was `meta/agent/questions/` and is now `vault/question/`. The folder of sources, `meta/research/review/`, is now `vault/source/`, and each source's `README.md` is now a note named for its key (`vault/source/seki-2010/seki-2010.md`). Dated lines in the tickets keep the path they were written with.

## Rules

- **A question lives here and nowhere else.** Other documents refer to it by number ("see Q007") and do not restate it.
- **One screen.** A ticket says what is asked, why it matters, what is known with citations, what was tried with dates, the next step, and the places to update when it is answered. Long evidence stays in `meta/agent/docs/fidelity.md` or its own page and is linked.
- **"When answered, update" is filled in when the question is opened**, while it is clear where the claim appears. It is the list the research directive (`meta/agent/directives/research.md`) asks for.
- **Opening one:** take the next number, copy the layout below, add a line to the table.
- **Working on one:** add a dated line under "Tried" for each attempt, including the ones that found nothing.
- **Closing one:** write the answer in two or three lines at the top under a heading "Answer", with the date; move the results where they belong (measurements to `fidelity.md`, articles to `references.md`, corrections to every place under "When answered, update"); set `status: answered`; move the file to `answered/`; change its line in the table. A question that stops mattering is closed the same way with `status: dropped` and the reason.
- **Hypotheses carry who raised them** (`raised-by: user` or `agent`).

To list the open ones: search this folder for `status: open`.

## Layout of a ticket

```markdown
---
id: Q000
title: The question, as a question
status: open            # open, answered or dropped
opened: YYYY-MM-DD
kind: experiment        # literature, experiment or both
raised-by: agent        # agent or user
needs: what must exist first, if anything
---

# Q000: The question, as a question

Two or three sentences that say what is not known.

## Why it matters
## What is known
## Tried
## Next step
## When answered, update
```

## Questions

| | Question | Status | Kind | Raised by |
|---|---|---|---|---|
| [Q001](Q001-find-foxglove.md) | Which MaleCNS neuron is Foxglove? | open | experiment | agent |
| [Q002](Q002-leg-contact-and-flight.md) | What should leg contact do to flight, and why does the model do the opposite? | open | both | user |
| [Q003](Q003-loss-of-contact-starts-flight.md) | Does losing contact with the ground start flight in the fly? | open | literature | agent |
| [Q004](Q004-high-salt-cells-drive-feeding.md) | Are the cells typed "high salt" really high-salt cells, and why do they drive feeding? | open | both | agent |
| [Q005](Q005-one-sided-sugar-response.md) | Why does the sugar response come out on one side? | open | experiment | agent |
| [Q006](Q006-steering-bias.md) | Is the left bias of the steering neurons in the animal or in the reconstruction? | open | experiment | agent |
| [Q007](Q007-antennal-mechanosensory-subtypes.md) | What does each kind of antennal wind and gravity cell do in the model? | open | experiment | agent |
| [Q008](Q008-escape-direction.md) | Does the model's escape carry a direction? | open | both | agent |
| [Q009](Q009-image-motion-response.md) | How much of the response to image motion survives a weaker stimulus and a flight state? | open | experiment | agent |
| [Q010](Q010-touch-turns-the-fly.md) | Does touch on a leg turn the fly towards it? | open | experiment | agent |
| [Q011](Q011-walking-pathways-coupled.md) | Are the two walking pathways coupled in the model, and what is dMS9 doing? | open | experiment | agent |
| [Q012](Q012-lln1-bc-sign.md) | Is `lLN1_bc` excitatory or inhibitory in the fly? | open | literature | agent |
| [Q013](Q013-flight-turn-neurons.md) | Which neurons make a left turn in flight? | open | literature | agent |
| [Q014](Q014-cause-of-runaway.md) | What makes MaleCNS run away under the published model? | open | both | agent |
| [Q015](Q015-currents-in-step.md) | Do neurons held by one current overstate what they drive? | open | experiment | agent |
| [Q016](Q016-resting-state.md) | What is a realistic resting state for the model? | open | both | user |
| [Q017](Q017-water-does-nothing.md) | Why does water on the proboscis do nothing? | open | experiment | agent |
| [Q018](Q018-giant-fiber-130-hz.md) | Is 130 Hz the published Giant Fiber rate for the LC4 experiment on FlyWire? | open | literature | agent |
| [Q019](Q019-sapkal-name-correspondence.md) | Do the MaleCNS types match the neurons named in Sapkal et al. 2024? | open | literature | agent |
| [Q020](Q020-alarm-and-landing.md) | Is there a fading alarm that ends a flight? | open | both | user |
| [Q021](Q021-body-constants.md) | Are the reduced body's physical constants right at their sources? | open | literature | agent |
| [Q022](answered/Q022-leg-taste-cells.md) | Which leg taste cells carry sugar, and which carry each other taste? | answered 2026-11-14 | literature | agent |
| [Q023](Q023-photoreceptor-columns.md) | Which photoreceptors belong to which ommatidium, and where does each ommatidium look? | open | both | user |
| [Q024](Q024-wing-power.md) | What should the harness read to know that the wings are beating? | open | both | agent |
| [Q025](Q025-pump-rate.md) | Why does the fly pump at a twentieth of the full rate when it drinks? | open | both | agent |
| [Q026](Q026-leg-sugar-goes-nowhere.md) | Why does sugar on the legs neither stop the model's fly nor bring its proboscis out? | open | experiment | agent |
| [Q027](Q027-proboscis-on-looming.md) | Why does the model's fly put its proboscis out when a ball looms? | open | experiment | agent |
| [Q028](Q028-leg-motor-neurons.md) | Which leg motor neuron moves which joint which way, how hard, and at what tick can the brain hold a leg? | open | both | agent |
| [Q029](Q029-which-animal-is-the-body.md) | Which animal is the body, and how far is it from the male the connectome is of? | open | literature | agent |
| [Q030](Q030-the-tick.md) | What should stand where the tick stands: how long does a fly take from a change at a sense to a change at a muscle, path by path? | open | both | user |
