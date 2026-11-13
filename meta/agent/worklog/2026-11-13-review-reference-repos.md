# 2026-11-13: reviewed all 48 reference repositories against the API prototype

Requested by the developer. No directive existed for this task.

- Output: `meta/agent/docs/reference-review.md` (synthesis: misunderstandings, what the prototype is missing, reference details, design improvements, questions to settle, and an index of all 48 repositories).
- Supporting material: `meta/agent/docs/reference-review/A..H-*.md`, the eight batch reports with `path:line` evidence for every finding.
- Method: eight subagents each read the code of one batch under `.local/reference/` from a shared brief. Nothing in those repositories was built, run or modified. The subagents each wrote a worklog; those six files were folded into this entry and removed.
- Checked directly by the parent session: the Shiu equations in `Drosophila_brain_model/model.py`, and six reviewer claims against source (`closed-loop-fly` readout gate, `Lulzx--fly-brain` forward and turn sets, `flyverse-core` sign table, `fly-craftax` Brian2 probe notes, `doomfly` refractory rule, the DNp09 label in `2025malecns`). All held.
- MaleCNS selector counts in the document were computed by a subagent from the cached files in `~/.drosophila/` (pyarrow from the local uv cache; not a project dependency).
- Numbers quoted from the repositories are their own measurements and were not rerun.

One disagreement between reviewers is recorded, not resolved: whether Brian2 drops or holds synaptic input that arrives at a refractory neuron. Three projects tested against Brian2 and found it dropped; two reviewers read the source the other way without running it. The document treats "dropped" as correct and lists a Brian2 run as the first experiment.

Not changed: the prototype code and `research-and-design.md`. The document lists the corrections each needs.
