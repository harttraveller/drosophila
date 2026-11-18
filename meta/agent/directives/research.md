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
| A measurement, with its table and the command that reproduces it | `vault/record/fidelity.md` |
| An observation, a hypothesis (yours or the user's) and the test for it | `vault/record/findings.md` |
| A place where the project departs from the published model, with why and the expected effect on fidelity | `vault/record/deviations.md` |
| A place where the simulated fly is known not to be the fly, in one line with where the detail is and what would lift it | `vault/record/limitations.md` |
| Something that should be changed and is not being changed now, where the answer is known | `meta/agent/docs/backlog.md` |
| Something the project does not know yet: a question, the hypotheses about it, what was tried and the next step | A ticket in `vault/question/` |

## Open questions

`vault/question/README.md` has the rules and the layout. The ones that matter most:

- A question lives in its ticket and nowhere else. Other documents refer to it by number and do not restate it. Do not leave a "to test" or "not checked" line in a doc: open a ticket and write its number there.
- Before starting research, look for a ticket on the subject. Work from it, and add a dated line under "Tried" for what you did, including what found nothing.
- A ticket's "When answered, update" list is written when the ticket is opened. It is step 2 of the procedure below, done in advance.
- When a question is answered, close the ticket as its README says, and carry out that list.
- A hypothesis the user proposes gets a ticket with `raised-by: user`.

## Reading a source into the vault

A pilot from 2026-11-17 (`vault/README.md` has the layout and the rules for writing a claim). It adds a step between fetching a source and using it:

1. Read the whole source, with no feature in mind, and write everything it shows as claims in its note (`vault/source/<key>/<Author Year>.md`), each with a quote from the transcription.
2. File each claim under the subjects it is about; make a subject's note only when none already means the same.
3. `uv run vault build`, then `uv run vault check`: every quote must be found in the transcription.
4. For each decision whose subjects the source touches, `uv run vault rows <decision>`: the new claims appear there as `open`, to be weighed.
5. Write what the sources now say together under "What the sources say" on each subject the source changed, dated.

Before deciding how something is built, read the note of each subject it touches and account for every claim there in a decision's table, used or set aside with the reason. A search of the transcriptions is not a substitute: it finds what is worded like the query.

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
7. **Tickets.** If what you learned answers or bears on an open question, update its ticket. If it leaves something unknown, open one.
8. **In the worklog**, list the places you searched and changed, the tickets opened, changed or closed, and the claims that remain unverified.

## Checks that go with a change

- A change to a harness generator: `uv run validate literature`, then the tests. The harness's id changes whenever any of its text changes; where a doc quotes an id for a run, add a dated note with the new id and say whether anything computed changed.
- A change to any Python file: the Python directive applies.
- `uv run check` before calling the task done.
