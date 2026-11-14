# Research and claims

Follow this whenever you learn something about the fly or about the model from a source (an article, a dataset, an experiment you ran), and whenever you find that an earlier statement in the repository is wrong or unsupported. The aim is that no document, comment or data file goes on saying something the project no longer believes.

## What counts as a claim

A statement about the fly, or about what the model does, that someone could act on. Claims live in more places than the docs:

- the agent docs in `meta/agent/docs/`;
- the `source` text of every entry in a harness file, and the generator that writes it (`tools/validate/drosophila_validate/literature.py`);
- the `claim` and `evidence` text of preset additions (`python/drosophila/preset.py`);
- comments and docstrings in code and tests;
- the plan and the backlog.

## Where each kind of thing goes

| What | Where |
|---|---|
| An article, with full citation, link, what it is cited for and how far it was read | `meta/agent/docs/references.md` |
| A measurement, with its table and the command that reproduces it | `meta/agent/docs/fidelity.md` |
| An observation, a hypothesis (yours or the user's) and the test for it | `meta/agent/docs/findings.md` |
| A place where the project departs from the published model, with why and the expected effect on fidelity | `meta/agent/docs/deviations.md` |
| Something that should be changed and is not being changed now | `meta/agent/docs/backlog.md` |

## Citing

- Cite as (Author Year) in the text. The full citation goes once, in `references.md`, with a DOI link.
- Read the source before citing it, through the literature connectors (PubMed, Consensus, bioRxiv, alphaXiv) where they are available. Record what you read: the abstract or the full text.
- Cite an article only for what the text you read says. If a table or another project attributes something to an article and you have not found it in the article, say that the attribution is theirs.
- Never fill in authors, pages, neuron names or any other detail the source did not give you.
- A statement about the fly that you could not check carries the words "from memory". A fact about the project's own code or data needs no marker.
- In a reply to the user, list the articles you used with their links.

## When something new is learned, or something old turns out wrong

1. **Record the source** in `references.md`, or update its entry if you read further than before.
2. **Find every place the claim appears**, and every place that says the thing it replaces. Search the whole repository, not only the file you are in: by the names of the neurons and cell types involved, by the key terms, by the article's author, and for the marker phrases ("from memory", "not checked", "unverified", "not consulted").
3. **Bring each place up to date.**
   - In living text (the plan, the backlog, `findings.md`, `deviations.md`, `saturation.md`, code comments, harness and preset text): rewrite it so it says what is now believed, with the citation.
   - In dated records (a section of `fidelity.md` that reports a run, a worklog entry): do not rewrite history. Add a dated note beside the old statement that says what changed and where to look.
   - In generated files: change the generator and regenerate. Do not edit the output by hand.
4. **If the correction bears on behaviour** (which neurons a harness entry drives or reads, a sign in a preset, a decoder), do one of two things: change it, with its tests, and re-run the experiments that depended on it; or leave it and add a backlog entry that names the claim, the file and what to re-run. Code must not contradict the docs without a backlog entry saying so.
5. **If the correction bears on a hypothesis**, update its status in `findings.md` or `saturation.md`: supported, contradicted or still open, and by what.
6. **Before finishing**, search once more for the marker phrases and for the old wording. What is still unverified stays marked.
7. **In the worklog**, list the places you searched and changed, and the claims that remain unverified.

## Checks that go with a change

- A change to a harness generator: `uv run validate literature`, then the tests. The harness's id changes whenever any of its text changes; where a doc quotes an id for a run, add a dated note with the new id and say whether anything computed changed.
- A change to any Python file: the Python directive applies.
- `uv run check` before calling the task done.
