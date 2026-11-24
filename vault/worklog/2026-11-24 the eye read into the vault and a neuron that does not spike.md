The user said on 2026-11-24 to start on the eye ([[Q023 photoreceptor columns|Q023]]), the second matter in the agreed order after the model's footing. This is its first pass: the sources on this machine read, a design written, a neuron that does not spike built into the kernel as something a run switches on, and the first run of it. No preset was changed and no default moved.

## Read

- **36 sources read for one matter**, each by a helper on a smaller model, as [[reading a source]] says: the photoreceptor's response, the optics of an ommatidium, the map from eye to medulla, the cells of the lamina and medulla, the motion detectors, and models of the early visual system. 1,334 new claims; three of the notes ([[Davis 2020]], [[Fendl 2020]], [[Lappalainen 2024]]) had been read before for another matter and gained claims. Every quote is in its source's text (`uv run vault check`, 0 problems).
- **How far:** every one is `stage: partial`, read for this matter. Figures were not looked at where the text came from the publisher's XML. Supplementary data were not read.
- **To be handled as pointers:** [[Currier 2023]] is a review, and its reader wrote its 98 statements as claims. The pages that say what the sources say cite it only where no primary source on the page shows the thing, with the words "a review reports".
- **Not read:** the 46 sources the index lists for the eye that have no text on this machine, and the ones marked for behaviour only.
- **Author lines** the readers could not fill (five notes) were taken from the articles' own XML or first page.
- **Eight subjects of the eye now say what the sources say together** ([[photoreceptor response]], [[photoreceptor types]], [[ommatidial optics]], [[retinotopic map]], [[visual interneuron responses]], [[motion detection]], [[visual system model]], [[sensory adaptation]]), and six pages written for the footing have a dated addition ([[graded transmission]], [[histamine]], [[glutamate]], [[sign of transmission]], [[resting membrane potential]], [[membrane time constant]]). Drafted by helpers from the claims. Read through by the agent: [[photoreceptor response]] and [[visual interneuron responses]], whole; the others by their reports and by the claims cited in the notes below, each of which was opened.
- **[[D002 the lineage preset|D002]]** weighs the 152 new claims on its two subjects (37 bear on a rule; marks drafted by a helper) and says what they add. No rule changed.

## What the reading says, in short

- **The first cells of the eye do not spike, and pass on a fall as well as a rise.** Recorded: the outer photoreceptors, lamina cells, Mi1, Tm3, Tm1, Tm2, T4.
- **No source gives release against voltage for any of them**, or what a cell releases in the dark. Every model sets it by choice or by fitting.
- **For glutamate** ([[Q031 where glutamate excites|Q031]]): the sign is turned over between L1 and Mi1 or Tm3 and kept between L2 and Tm1 or Tm2, read from the voltages on the two sides. That fits glutamate inhibiting there. It is not a recording of the receptor.
- **Where a column looks**: a map exists for another fly, fitted between two animals. It is not taken in yet.

## Measured

- **What the dataset holds of the eye** ([[fidelity]], section [[fidelity#31. What MaleCNS holds of the eye's first cells|31]]; `scripts/eye-cells/survey.py`): 95,501 neurons of the optic lobes with 10.9 million connections out of them; 3,377 outer photoreceptors of about 10,600; more than half of the L1 and L2 cells have none.

## Built

- **A design, written first**: [[graded neurons]].
- **In the kernel** (`crates/drosophila-core/src/kernel/graded.rs`): a fly can mark neurons graded. Such a neuron never fires and releases by its voltage; only changes of release travel. Four constants, the same for every graded neuron, measured by no source ([[deviations]], section [[deviations#10. Neurons that do not spike|10]]).
- **Checked**: against Brian2 on five new golden files, spike for spike and to a billionth of a millivolt; dense against lazy; and a fly with no graded neuron gives the same result hashes as before ([[benchmarks]]).
- **In the bench**: `graded` in a variant, the constants under `model`, and `read_voltage` in an experiment ([[bench]]).
- **Not in any preset, not in the Python package, not in the app.**

## Run

- **`light-through-graded-cells.json`**, written before the kernel code ([[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]]; [[findings#45. With cells that do not spike, light reaches the medulla, and the lamina moves as the fly's does; one rule of release for every cell leaves most of them below where their release stops|finding 45]]). Light is a current held on the photoreceptors: an experimenter's input.
- **Light reaches the cells after the photoreceptors for the first time.** L1, L2 and Tm3 move as the fly's do. Mi1 and Tm1 do not. 8 of 15 expectations met.
- **The constants I proposed contradict each other**: a cell releasing at the middle of its range, through a connection of unit gain, holds the next cell at the floor of its own release. Most cells of the lamina and medulla are there in the dark. I could have worked that out from the design before the run and did not. Nothing was changed after the run to make Mi1 rise.
- **The brain is not silent in the dark** with graded cells: their release at rest makes the neurons after them fire.

## Changed

- Tickets: [[Q023 photoreceptor columns|Q023]] (what was read, counted and built; two more steps); [[Q032 where a graded cell rests|Q032]] opened.
- [[limitations]]: A6, B2 and E3 say what is now so; B12 added (a voltage has no floor).
- [[deviations]], section 10; [[backlog]], "Graded neurons: what is left"; [[benchmarks]].
- The "In the project" sections of the eight subjects and of [[graded transmission]].

## Not done

- **The eye still does not see.** Half of the columns have no photoreceptor to light, and nothing turns light into a photoreceptor's voltage. Both are named as next steps and neither is designed.
- **No decision note for graded cells**: there is nothing yet that could be proposed as a preset.
- **The helpers' statements were not all read against their texts.** The program checks each quote; the claims cited in the records and the design were each opened, and four statements of mine were corrected against them.
- **The receptors' spontaneous firing as a declared stand-in** ([[Q016 resting state|Q016]]), decided earlier the same day, is not built.
- **For the user:** the older recordings of the fly's first visual synapse that [[Q032 where a graded cell rests|Q032]] needs are not in the index; they have to be found and fetched.

## Later the same day

- **The recordings [[Q032 where a graded cell rests|Q032]] needs were looked for.** Thirteen sources on the first visual synapse and the lamina's wiring are now in the index, with citations as PubMed gives them. Four are open and were fetched by `uv run intake`; three were read into the vault by helpers: [[Juusola 1995a]] (74 claims), [[Zheng 2009]] (50), [[Freifeld 2013]] (36). Nikolaev 2009 is fetched and not read.
- **What they show**: the first synapse does not have one gain or one working point. In the blowfly its gain runs from about 13 in the dimmest light to about 1 in the brightest, and the lamina cell's mean potential comes back to its dark level as the light rises; in *Drosophila* the relation re-sets within seconds. The graded cell as built has a fixed curve, which is what these rule out.
- **Three abstracts** (cited as abstracts in [[references]]) say the curve of release against voltage has been measured in larger flies, with numbers unlike the ones I chose. Those articles are not open, and are for the user to fetch: Laughlin 1987 and Uusitalo 1995a first.
- [[D002 the lineage preset|D002]] weighs eight more claims.
- **Later still:** Nikolaev 2009 arrived and was read (47 claims): the re-setting of the first synapse needs both the histamine receptor's full sensitivity and the feedback from L2. D002 weighs three more claims, eleven in all.
- **After the user found Laughlin 1987 and Uusitalo 1995a paywalled:** no open copy of either is listed anywhere a public index knows. Six open sources that cite them were added to the index in their place; one, [[Mansour 2026]] (the housefly), could be fetched by a program and was read (48 claims). The others are free to read, and their publishers do not let a program download them, so they are for the user to save: Weckström 2010 first.
- **After the user saved Weckström 2010:** transcribed from the journal's PDF and read by a helper ([[Weckstrom 2010]], 53 claims; the numbers looked at on the page, those of the potentials in the dark a second time by the agent). In the blowfly the space around the photoreceptors' terminals has a potential of its own, 27.6 mV below the retina's in the dark and up to about 20 mV higher in light, and the terminal releases by its voltage against that space: release in the dark and the re-setting of the synapse are both put down to it, with no synapse involved. The model has one ground for every neuron ([[limitations]], B13, new). [[Q032 where a graded cell rests|Q032]] has the numbers, three of Laughlin 1987's among them at second hand, and a fifth hypothesis; [[D002 the lineage preset|D002]] weighs two more claims. Not found in it: where release stops, and anything about *Drosophila*. Nothing in the code changed.
