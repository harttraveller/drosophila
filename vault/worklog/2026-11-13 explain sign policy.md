Date: 2026-11-13

## Request

Summarise a conversation about the graph file and the sign policy as a page in the agent docs, so a later reader with the same questions reaches the same understanding. It may later become user-facing documentation.

## What was done

- Wrote [[sign policy explained|meta/agent/docs/sign-policy-explained.md]] as questions and answers, in the order they were asked: what the build produces, why the sign policy is not an activation function, why it is a build-time choice, what `shiu` and `cautious` are and where they differ, why modulators get 0, how certain the other signs are, and how to change the policy.
- The neuron and connection counts per transmitter are from the manifest of the default MaleCNS graph built today.
- The three reported effects of sign choices are other projects' own figures, taken from [[reference review|reference-review.md]] section 3.5 and marked as not reproduced by us.

## Not done

- Nothing was added to the public `docs/` site.
- The earlier questions in the same session about Rapier and the Python oracle are not in the page; they are separate topics.

## Follow-up: model limit against dataset limit, and modulation in the plan

The user asked whether the lack of modulation is a limit of the dataset. It is a limit of the model, which we control; the dataset limits how well a mechanism can be filled in. They asked for that distinction in the page, and for the plan to make a point of leaving room for a second kind of connection and of doing the research later, with the aim of the most accurate simulation possible.

- [[sign policy explained|sign-policy-explained.md]]: added "Is that a limit of the dataset, or of the model?" and rewrote the last section as "How will modulators be modelled?".
- [[plan|plan.md]]:
  - Rule 16: a connection can be of more than one kind; the graph file keeps modulatory connections as a second set; every neuron has a gain that is neutral by default.
  - Phase 2 gains "room for modulation": the second edge set in the file format and the per-neuron gain, with a bit-identity test when unused.
  - Phase 10 (modulation): a literature survey first, then sign overrides from it, then mechanisms one system at a time, each declared, sourced and tested against controls.
  - Phase 1 notes that a sign of 0 currently removes those connections from the file, to change in phase 2.
  - The "not in the first version" list and the summary mention phase 10.

Nothing was implemented. The file format, the builder and the verifier are unchanged.
