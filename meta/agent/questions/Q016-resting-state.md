---
id: Q016
title: What is a realistic resting state for the model?
status: open
opened: 2026-11-14
kind: both
raised-by: user
needs: plan phase 5 for the recording; the literature part can start now
---

# Q016: What is a realistic resting state for the model?

The model is silent with no input. A fly's brain is not, and a fly is never without input. What should the brain of a standing fly be doing?

## Why it matters

Silence between stimuli is what makes `settled` look unlike a brain, and it is the user's reason for keeping the published model as the default.

## What is known

- Silent under every sign rule with no input. With legs on the ground as now encoded, half a million spikes per second (`findings.md`, entries 12 and 16).
- Two things are missing: the body's steady inputs encoded as steady and small, and any source of ongoing activity inside the brain (`saturation.md`, section 5).
- The same limit is noted in print: the model gives every neuron a basal rate of zero, so no tonic inhibition can be released, and the authors drive one inhibitory premotor neuron at 100 Hz to supply it (Tastekin et al. 2026, text read).

## Tried

- 2026-11-15: not an attempt at the question, an observation that bears on it (`findings.md`, entry 33). The user finds the fly under `shiu` more like a fly than under `settled`. Measured: with the walking drive held, `settled` walks and does nothing else; `shiu` does not walk and commands grooming and song without end, in its saturated state, yet still answers a looming ball once and at no other time. Each preset shows one of the model's two states; neither is rest.

## Next step

- Collect published firing rates of identified neurons in resting or walking flies to compare with.
- Once the body exists, record the brain of a fly standing in an empty arena for a minute.

## When answered, update

- `findings.md`, entry 16
- `saturation.md`, section 5
- `plan.md`, decision 3
