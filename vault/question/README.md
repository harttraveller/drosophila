# Open questions

One file per open research question, so that everything known about a question is in one place. A question is something the project does not know yet about the fly or about the model and that affects what it should do. Engineering work whose answer is known goes in [[backlog]] instead.

**Parked on 2026-11-14, taken up on 2026-11-20.** The open questions waited for a literature campaign and for a simulation on which a hypothesis is quick to test ([[backlog]], "Resolving the open questions"). Both now exist in part, and the user said on 2026-11-20 that the tickets may be worked: in the order the model's footing ([[Q014 cause of runaway|Q014]], [[Q016 resting state|Q016]], [[Q031 where glutamate excites|Q031]]), then the eye, then the legs, then flight, which waits for its sources. A ticket is worked as [[vault interaction]] says, and what it changes in the model goes in as a named variant that is off by default, with a decision note; the user chooses what becomes the default.

**2026-11-17.** This folder was `meta/agent/questions/` and is now `vault/question/`. The folder of sources, `meta/research/review/`, is now `vault/source/`, and each source's `README.md` is now a note named as the source is cited ([[Seki 2010]]). Every note's file is now named as a title, with spaces ([[Q021 body constants]]). Dated lines in the tickets keep the path they were written with.

## Rules

- **A question lives here and nowhere else.** Other documents refer to it by number ("see [[Q007 antennal mechanosensory subtypes|Q007]]") and do not restate it.
- **One screen.** A ticket says what is asked, why it matters, what is known with citations, what was tried with dates, the next step, and the places to update when it is answered. Long evidence stays in [[fidelity]] or its own page and is linked.
- **"When answered, update" is filled in when the question is opened**, while it is clear where the claim appears. It is the list the research directive ([[research and claims]]) asks for.
- **Opening one:** take the next number, copy the layout below, add a line to the table. The file is named with the number and a few plain words ([[Q021 body constants]]); the question itself is the `title` in the front matter, and the note has no heading of the first level (`vault/README.md`, "Names, titles and front matter").
- **Working on one:** add a dated line under "Tried" for each attempt, including the ones that found nothing.
- **Closing one:** write the answer in two or three lines at the top under a heading "Answer", with the date; move the results where they belong (measurements to [[fidelity]], articles to [[references]], corrections to every place under "When answered, update"); set `status: answered`; move the file to `answered/`; change its line in the table. A question that stops mattering is closed the same way with `status: dropped` and the reason.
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
| [[Q001 find foxglove\|Q001]] | Which MaleCNS neuron is Foxglove? | open | experiment | agent |
| [[Q002 leg contact and flight\|Q002]] | What should leg contact do to flight, and why does the model do the opposite? | open | both | user |
| [[Q003 loss of contact starts flight\|Q003]] | Does losing contact with the ground start flight in the fly? | open | literature | agent |
| [[Q004 high salt cells drive feeding\|Q004]] | Are the cells typed "high salt" really high-salt cells, and why do they drive feeding? | open | both | agent |
| [[Q005 one sided sugar response\|Q005]] | Why does the sugar response come out on one side? | open | experiment | agent |
| [[Q006 steering bias\|Q006]] | Is the left bias of the steering neurons in the animal or in the reconstruction? | open | experiment | agent |
| [[Q007 antennal mechanosensory subtypes\|Q007]] | What does each kind of antennal wind and gravity cell do in the model? | open | experiment | agent |
| [[Q008 escape direction\|Q008]] | Does the model's escape carry a direction? | open | both | agent |
| [[Q009 image motion response\|Q009]] | How much of the response to image motion survives a weaker stimulus and a flight state? | open | experiment | agent |
| [[Q010 touch turns the fly\|Q010]] | Does touch on a leg turn the fly towards it? | open | experiment | agent |
| [[Q011 walking pathways coupled\|Q011]] | Are the two walking pathways coupled in the model, and what is dMS9 doing? | open | experiment | agent |
| [[Q012 lln1 bc sign\|Q012]] | Is [[lLN1_bc]] excitatory or inhibitory in the fly? | open | literature | agent |
| [[Q013 flight turn neurons\|Q013]] | Which neurons make a left turn in flight? | open | literature | agent |
| [[Q014 cause of runaway\|Q014]] | What makes MaleCNS run away under the published model? | open | both | agent |
| [[Q015 currents in step\|Q015]] | Do neurons held by one current overstate what they drive? | open | experiment | agent |
| [[Q016 resting state\|Q016]] | What is a realistic resting state for the model? | open | both | user |
| [[Q017 water does nothing\|Q017]] | Why does water on the proboscis do nothing? | open | experiment | agent |
| [[Q018 giant fiber 130 hz\|Q018]] | Is 130 Hz the published Giant Fiber rate for the [[LC4]] experiment on FlyWire? | open | literature | agent |
| [[Q019 sapkal name correspondence\|Q019]] | Do the MaleCNS types match the neurons named in Sapkal et al. 2024? | open | literature | agent |
| [[Q020 alarm and landing\|Q020]] | Is there a fading alarm that ends a flight? | open | both | user |
| [[Q021 body constants\|Q021]] | Are the reduced body's physical constants right at their sources? | open | literature | agent |
| [[Q022 leg taste cells\|Q022]] | Which leg taste cells carry sugar, and which carry each other taste? | answered 2026-11-14 | literature | agent |
| [[Q023 photoreceptor columns\|Q023]] | Which photoreceptors belong to which ommatidium, and where does each ommatidium look? | open | both | user |
| [[Q024 wing power\|Q024]] | What should the harness read to know that the wings are beating? | open | both | agent |
| [[Q025 pump rate\|Q025]] | Why does the fly pump at a twentieth of the full rate when it drinks? | open | both | agent |
| [[Q026 leg sugar goes nowhere\|Q026]] | Why does sugar on the legs neither stop the model's fly nor bring its proboscis out? | open | experiment | agent |
| [[Q027 proboscis on looming\|Q027]] | Why does the model's fly put its proboscis out when a ball looms? | open | experiment | agent |
| [[Q028 leg motor neurons\|Q028]] | Which leg motor neuron moves which joint which way, how hard, and at what tick can the brain hold a leg? | open | both | agent |
| [[Q029 which animal is the body\|Q029]] | Which animal is the body, and how far is it from the male the connectome is of? | open | literature | agent |
| [[Q030 the tick\|Q030]] | What should stand where the tick stands: how long does a fly take from a change at a sense to a change at a muscle, path by path? | open | both | user |
| [[Q031 where glutamate excites\|Q031]] | Where in the fly does [[glutamate]] excite and where does it inhibit, and what does giving it one sign cost the model? | open | both | user |
| [[Q032 where a graded cell rests\|Q032]] | Where does a graded cell sit in the dark, and what does it release there? | open | both | agent |
