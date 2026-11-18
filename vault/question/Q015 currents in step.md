---
id: Q015
title: Do neurons held by one current overstate what they drive?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---
Every neuron given the same held current fires at the same instants. Does that make downstream responses larger than the same firing rate would in a fly?

## Why it matters

Looming, image motion and the walking drive are all given as currents. Their results have no spread between flies, and may be too strong.

## What is known

- Spikes that arrive together add up to more than spikes that arrive apart. The Giant Fiber's 274 Hz under a loom is a candidate ([[deviations]], section [[deviations#2. A held current|2]]).
- Flies given only currents are identical whatever their seed ([[fidelity]], section [[fidelity#13. Phase 4: the literature harness against controls|13]]).

## Tried

- Nothing yet.
- 2026-11-16, later: the topic of whole-brain models was searched in a separate session (`meta/research/review/whole-brain.md`, "Notes for the reviewer"). Leads from abstracts as that search read them, none yet read by the project: nothing was found on what a held current does to a driven population against Poisson drive. The abstracts of [[von Reyn 2014]] and Ache 2019 describe the Giant Fiber's part in escape as the timing of a single spike, so the rates compared here (133 Hz and 274 Hz) may both be far from the fly whichever way it is driven.

## Next step

- Drive the loom cells once by current and once by random events at the rate the current produces, and compare the Giant Fiber.
- If the current gives more, add a spread to each neuron's current, drawn from the fly's seed, and compare again.

## When answered, update

- [[deviations]], section [[deviations#2. A held current|2]]
- [[backlog]], the bullet on neurons firing in step
- [[fidelity]], section [[fidelity#13. Phase 4: the literature harness against controls|13]] (dated note)
