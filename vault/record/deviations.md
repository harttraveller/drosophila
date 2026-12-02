Every place where this project does something the model of Shiu et al. (2024) does not. Articles are cited as (Author Year) and listed in full in [[references]]. Each entry says what was added, why, whether it is on by default, and what it is expected to do to how closely the simulated fly matches a real one. "Expected" is a hypothesis unless a measurement is cited.

With every entry here left unused, the kernel is the published model: it matches Brian2 spike for spike and its state is bit for bit the plain model's ([[fidelity]], section [[fidelity#2. The kernel against Brian2|2]]). Add an entry when a departure is added.

## Contents

1. Summary table
2. A held current
3. The walking drive
4. Visual input at motion and loom cells
5. The `settled` preset
6. Parts that change nothing until used
7. The reduced body: stand-ins and supplied behaviours
8. The jointed body: stand-ins
9. The lineage preset
10. Neurons that do not spike
11. Outer photoreceptors the dataset lacks: a stand-in

---

## 1. Summary table

| Departure | Where | On by default | Expected effect on fidelity to the fly |
|---|---|---|---|
| A held current per neuron | Kernel | No. Used by harness entries of kind `current` | Mixed: closer for one neuron, further for a group. Section 2 |
| The walking drive | Literature harness, channel `walk_drive` | No. A run sets it as a stated condition; 0 is off | A condition of an experiment, not part of the fly. Section 3 |
| Stand-ins of the reduced body: gait, flight stabiliser, energy account | Body | Yes | Each carries out what the brain asks at a grain the body does not resolve. Section 7 |
| Supplied behaviours of the reduced body: hover, a flight limit, a walking urge, a steered jump | Body | No | Further: each takes a decision for the fly. Section 7 |
| Visual input at motion and loom cells | Literature harness | Yes, in that harness | Further at the eye, closer downstream. Section 4 |
| The `settled` preset: five changes to signs and weight | Model preset | No. The default is the published model | Unknown. Section 5 |
| The `lineage` preset: six rules for signs and weight, each with its evidence | Model preset | No (was `latest` from 2026-11-24 to 2026-12-01, now superseded as `latest` by `vision`; remains selectable by name) | Closer in its signs, by the evidence of each rule; not shown closer in what the network does. Section 9 |
| Neurons that do not spike: a graded neuron and the four constants of its release | Kernel | In `vision`, yes; off in `shiu`, `settled`, `lineage` | Closer in kind, since the fly's early visual cells do not spike. Constants are measured by no source. Section 10 |
| A stand-in for the outer photoreceptors the dataset lacks: one sender for each column with fewer than six | Kernel and bench | In `vision`, yes; off in `shiu`, `settled`, `lineage` | Closer in what reaches the lamina: every column is then held and lit as a whole one is. Not a photoreceptor: no feedback onto it, no adaptation. Section 11 |
| Graded phototransduction (`"phototransduction"`) and `Zhao 2025` measured eye optics (`EyeOptics`) | Sim (`eye.rs`, `lamina.rs`, `fly.rs`) | In `vision`, yes; off in `shiu`, `settled`, `lineage` and default scenarios | Closer in optics and graded receptor drive (`Dau 2016`, `Zhao 2025`); world light reaches `HS`/`H2`/`VS` without runaway, while emergent direction selectivity remains weak. Section 14 |
| Per-neuron `tau_membrane`, conductance-based shunting (`e_exc`, `e_inh`), and the `vision` preset | Kernel (`kinetics.rs`) and model preset (`presets/vision.json`) | In the desktop app, yes, since 2026-12-01: Simulate opens under `latest`, which points to `vision` (the user's choice). Elsewhere opt-in; off in `shiu`, `settled`, `lineage` | Closer in temporal kinetics, reversal-potential voltage bounds (`B12`), and photoreceptor-only vision (cutting full-world spiking 39–56×); direction selectivity still < 0.1 mV. Section 15 |
| Per-fly gain, weight overlay, silencing; modulatory edges kept in the graph file | Kernel and graph file | Neutral until used | None until used. Section 6 |
| A step of 0.5 ms | Model constant | No | Further: readouts move by 2% to 18% on MaleCNS ([[fidelity]], section [[fidelity#9. Step size\|9]]) |
| 32-bit state; the lazy kernel | Kernel | Yes | None measurable: same spike counts ([[fidelity]], sections [[fidelity#2. The kernel against Brian2\|2]] and [[fidelity#10. 32-bit against 64-bit state\|10]]) |

## 2. A held current

Decided 2026-11-13, during plan phase 4. Recorded here 2026-11-14.

**What the published model does.** A stimulus is random input events to chosen neurons at a given rate. Each event adds 68.75 mV to the neuron's voltage, about ten times the 7 mV between rest and threshold, so each event is a spike. A driven neuron loses its refractory period. In effect a driven neuron is replaced by a random spike train of the chosen rate, and nothing the network sends it changes that.

**What was added.** A neuron of a fly can be given a current, stated as the voltage above rest it would settle at with no other input. The equation gains one term: `dv/dt = (v_rest - v + g + i) / tau_membrane`. Below 7 mV the neuron does not fire from the current alone. Above it the neuron fires regularly, at a rate the equation sets (every 14.7 ms at 15 mV). The neuron keeps its threshold, reset and refractory period, and synaptic input adds to the current or works against it.

**Why.** Three uses needed it:

- **Signals that have a size, not a rate.** The harness connects a measurement (how fast a patch grows on the retina, in rad/s) to neurons through a gain. A current gives a graded response with a threshold. Reference projects that inject looming and image motion do it this way, and their gains are in millivolts.
- **Input the network can still shape.** A neuron under a current still listens. A neuron under random events does not. The walking drive (section 3) depends on this: sugar stops the walking neurons only because they are held by a current and not replaced by a spike train.
- **The prototype's encoders** were written against a current, and plan phase 4 ported them.

**How it was checked.** Brian2 runs the same equation, and the kernel matches it spike for spike (`crates/drosophila-core/tests/golden/held-current.json`). A fly that sets no current has the same state hash as before the term existed.

**Expected effect on fidelity.**

- **For one neuron: closer to the fly.** A sensory neuron in a fly is driven by a receptor current, which depolarises it by an amount that grows with the stimulus. A current is that. A forced spike train is further from it.
- **For a group of neurons: further from the fly, and in a known direction.** Every neuron given the same current fires at the same instants. Real neurons differ and are noisy, so their spikes are spread in time. Spikes that arrive together add up to more than spikes that arrive apart, so a group under a common current should drive its targets harder than the same group firing at the same rate in a fly. I expect downstream responses to be overstated. The Giant Fiber's 274 Hz under a loom ([[fidelity]], section [[fidelity#13. Phase 4: the literature harness against controls|13]]) is a candidate.
- **No variation between trials.** Flies given only currents are identical whatever their seed, so such results have no spread and cannot be given an error bar ([[fidelity]], section [[fidelity#13. Phase 4: the literature harness against controls|13]]).
- **No adaptation.** A real receptor's response decays under a constant stimulus: a fly's bristle neuron fires a burst and then slows while the bristle is held (Corfas and Dudai 1990). A held current does not decay.

**Open question:** [[Q015 currents in step|Q015]] (`vault/question/`), whether neurons held by one current overstate what they drive, and the test for it.

## 3. The walking drive

Added 2026-11-14.

**What was added.** A sensor value, `walk_drive`, from 0 to 1. The literature harness turns it into a held current on two pairs of descending neurons, [[DNg100]] and [[DNg97]]: 7 mV plus 4 mV times the value.

**Why.** The model is silent without input. Nothing in it fires by itself, so nothing starts a walk, and in a one-minute closed loop the fly stood still under both presets ([[fidelity]], section [[fidelity#15. Phase 4: a closed loop, and three questions from the review|15]]). A real fly starts walking from inside: arousal, hunger, the time of day. The model has none of these. The drive stands in for them.

**Why these neurons.** In the fly, activating either pair starts forward walking, [[DNg100]] (the article's BDN2) much more strongly, and it does so even in flies with the head removed. Only silencing BDN2 slows a walking fly, and its activity follows [[walking speed|forward speed]] (Sapkal et al. 2024, full text read). The drive is the same intervention as that experiment, held instead of pulsed. The same article notes that flies without a head have no inherent drive to walk as intact flies do, which is the thing this drive stands in for. That the article's names are these MaleCNS types is taken from the MaleCNS neuron table.

**What is ours and not the literature's.** That the urge to walk arrives at these neurons at all (in a fly it arrives from neurons upstream of them), that it is a current, and its size.

**What kind of thing it is.** An input an experimenter applies, like the activation experiment it copies, and not a part of the fly (`AGENTS.md`, "Fidelity before expected behaviour"). It was added because the fly stood still, which is the situation that rule is about: the fly standing still is the result, and the question it raises is [[Q016 resting state|Q016]]. So the drive is never on by default. Until 2026-11-14 the body reported an urge of 0.5 by itself; it no longer does. A run that sets the drive says so, and what it shows is "what the connectome does to a walk that was started for it", not that the fly walks.

**Expected effect on fidelity.**

- **Closer in what the fly does:** it walks, and the connectome then decides what interrupts the walk. Measured: sugar stops it and a loom turns it ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).
- **Not closer in why it walks.** The decision to walk is supplied, and the result must be labelled so. Anything that depends on when a fly chooses to walk or stop by itself is outside what this can show.
- **Skips a stage.** Whatever the fly's brain does upstream of these neurons to gate walking is bypassed.

## 4. Visual input at motion and loom cells

The literature harness does not drive the photoreceptors. Image motion is measured by the body and injected at the motion-sensitive cells (T4, T5 and others), and a looming object at [[LC4]] and [[LPLC2]]. Vision from the photoreceptors does not work in this model ([[fidelity]], section [[fidelity#6. Sign choices|6]]: light produces the photoreceptors' own spikes and nothing downstream once [[histamine]] inhibits, as it does in the fly).

- **Expected effect:** further from the fly at the eye, since the body does the eye's computation by hand. Closer downstream than the alternative, which is no visual behaviour at all.

How the body measures them, since plan phase 5 (`crates/drosophila-core/src/sim/eye.rs`):

- **The eye has the ommatidia of the MaleCNS animal**: 880 on the left and 892 on the right, each named by the column of the medulla it feeds, each casting one ray. Which ommatidia there are and how they neighbour each other is the dataset's. Where each one looks is this project's rule: the lattice wrapped on a sphere at 5 degrees between neighbours, about a middle that looks 70 degrees to the side, with the dorsal rim at the top (which the dataset shows) and one end taken to be the front (a guess). [[Q023 photoreceptor columns|Q023]].
- **Image motion is computed from geometry**: from how far away each ommatidium's surface is and how the fly and the surface move. A fly's eye computes it from changes of light. So contrast, the width of the stripes and their speed do not shape the response as they do in a fly, and a surface gives motion if it is marked as having a pattern and none if not.
- **A loom and a small target are measured for compact objects only** (balls, posts, other flies), from their size and speed. An approaching wall does not loom.
- **The fly's own movement is left in** what the eyes report.
- **The other path exists, and is off unless a run switches it on.** The same eye reports the light on each ommatidium, and the literature harness puts it on that ommatidium's R7 and R8 photoreceptors as random events at up to 100 a second. Three things about it are not the fly's. A photoreceptor does not spike: it holds a graded voltage and releases its transmitter steadily. The outer photoreceptors, R1 to R6, which carry motion vision in the fly (from memory), are not assigned to columns in the dataset and are not driven. And the rate is hand-set. As it stands the light goes no further than the photoreceptors ([[fidelity]], section [[fidelity#20. Seeing by photoreceptors, and the eye of the animal|20]]).

## 5. The `settled` preset

Five changes to the published model, each of which can be left out on its own. They and their measurements are in [[fidelity]], section [[fidelity#11. The model presets|11]], and the reasoning is in [[saturation]].

- **Expected effect: unknown.** The preset stops the network running away, which the published model on MaleCNS does not. But it also makes the network silent between stimuli, and a fly's brain is not silent. Two of the five changes (two cell types made inhibitory, and the weight of 0.2 mV) were chosen because they work and have no source in the literature. For the cell types the literature gives a reason for doubt: excitatory cholinergic local neurons do exist in the antennal lobe (Shang et al. 2007), so the prediction that `settled` overrides may be correct. It is not the default.

## 6. Parts that change nothing until used

- **A gain per neuron per fly**, which scales the synaptic input a neuron receives. Neutral by default. It is where slow chemical modulation will act (plan rule 16).
- **A weight overlay per fly**: a sparse list of edge changes on top of the shared graph. Empty by default. It is where learning will act (plan rule 15).
- **Silencing**: a neuron whose spikes reach no one. The published model has this too, for its silencing experiments.
- **Modulatory edges** are stored in the graph file as their own set under sign rules that say a transmitter is not fast. The kernel does not read them yet.

## 7. The reduced body: stand-ins and supplied behaviours

Sorted 2026-11-14, after the user's rule that nothing outside the nervous system may start, stop, choose or time a behaviour (`AGENTS.md`, "Fidelity before expected behaviour"). The body's parts are declared in `crates/drosophila-core/src/sim/body.rs` (`Parts`), and a run can list the ones in use.

**Stand-ins, on by default.** Each carries out something the brain asked for, at a grain the reduced body does not resolve. None decides anything.

| Part | What it stands for | What would replace it |
|---|---|---|
| Gait: the legs step as two tripods at the rate a fly's would at the body's speed | The stepping circuits of the nerve cord and the mechanics of the legs. The brain's command is read as a speed, and the steps follow from it | A body with joints, driven from the leg motor neurons (plan phase 8) |
| Flight stabiliser: pitch and roll are held at the commanded angles | The reflexes that hold a flying fly's attitude, and the mechanics of the wings | The same, with the haltere and wing sensors connected (plan phase 5, the table of senses) |
| Energy account: a reserve that falls with time, walking and flight | Metabolism | Measured costs ([[Q021 body constants\|Q021]]); it reaches the brain only through slow modulation (plan phase 10) |

**The gait is drawn** (2026-11-15, at the user's request; `crates/drosophila-core/src/sim/stepping.rs`). The reduced body has no legs, and a fly drawn sliding on still legs reads as wrong. So the core gives a picture of the gait stand-in on the jointed body's legs, through `Body::poses`: a foot the stand-in has down stays where it is on the ground while the body goes over it, a foot it has up goes forward along the same line lifted by half a sine of 0.1 mm (**hand-set**), and the three driven joints of the leg are turned, within their ranges, to put the foot there. It is not a further stand-in and decides nothing: nothing in a run reads it (the sensors, the feet the world uses and the state's hash are as before), it is the same for every fly, and it goes with the gait's switch (off, the legs are drawn still). What it is not is in [[limitations]], [[limitations#^M7|M7]]; what it showed about the stand-in is [[limitations#^G7|G7]] there.

**Supplied behaviours, off by default.** Each decides something a fly's nervous system decides. They are kept as switches for demonstrations. A run with one on is not a run of the fly alone and says so.

| Part | What it decides for the fly | Why it existed | What to do instead |
|---|---|---|---|
| Hover: the wings carry the body whenever no wing amplitude is commanded | That the wings go on beating | No harness entry reads wing power, so a jump could not become a flight | Read wing power from the brain ([[Q024 wing power\|Q024]]). Until then a jump is a hop |
| Flight limit: a flight ends after a set time | When a flight ends | With hover on, nothing ended a flight. It was on by default for one day, 2026-11-14, at 2 s, and the user had it switched off | Find what ends a flight in the fly and whether the model has it ([[Q002 leg contact and flight\|Q002]], [[Q020 alarm and landing\|Q020]]) |
| Walking urge: the body reports a value on `walk_drive` | That the fly wants to walk | The model's fly stands still | A run sets the walking drive itself, as a stated condition (section 3). The cause is [[Q016 resting state\|Q016]] |
| Steered jump: a jump goes to the side the fly is turning to | Which way an escape goes | Nothing read from the brain gives a jump a direction | Read the direction from the take-off neurons, if it is there ([[Q008 escape direction\|Q008]]). Until then a jump goes the way the body faces |

- **Expected effect of the defaults on fidelity:** closer. The simulated fly now does less: it does not fly, and it does not walk unless a run drives it. Each of those is a true statement about the model and the harness as they are.
- **One sense is switched off for the brain by default**: leg contact, because as encoded it floods the brain ([[Q002 leg contact and flight|Q002]]). That hides a runaway, and is listed here for that reason. It is reported by the body, shown in every run's list of what is engineered, and can be switched on.

## 8. The jointed body: stand-ins

2026-11-15 (plan phase 8, step 2). The second body, `crates/drosophila-core/src/sim/jointed.rs`: legs with joints, moved by the project's physics engine. It decides nothing: it has no gait, no posture it returns to and no rule that starts or stops anything. Whether the fly stands or steps with it is the nervous system's doing. A scenario chooses it with `"body": "jointed"`; the reduced body is the default and is not replaced.

| Stand-in | What it stands for | Numbers and where they are from | What would replace it |
|---|---|---|---|
| A muscle group is a torque in proportion to its drive, falling to nothing as the joint reaches a top speed its way | A muscle: its force, and that the force falls as it shortens faster. No dependence on length, no activation delay, no stiffness of its own | Strength 20,000 mg mm²/s² (20 µN mm) at full drive; top speed 100 rad/s. **Both hand-set.** A leg needs about 3,200 to carry a third of the body at a lever of a millimetre, so full drive is about six times that | Muscle properties from the literature, for each muscle; the review after this step |
| Six driven hinges to a leg, each with a pair of muscle groups of its own | A leg's 14 or so muscles (from memory), which pull across a joint and not about one axis of a model of it. The channel list has twelve groups to a leg: `leg_muscle` has lift and depress (the femur) and flex and extend (the tibia), and `leg_hinge_muscle`, added in version 4 of the list, has a `_pos` and a `_neg` for each of `coxa_abduct`, `coxa_twist`, `coxa` and `femur_twist`. `leg_muscle`'s protract and retract are read by nothing: no one hinge is protraction in all three pairs of legs | The hinges are the flybody model's and the groups are named after them. Which motor neurons belong to which is [[Q028 leg motor neurons\|Q028]] | Muscles that pull across the joint's axes as the fly's do, each with its own line of pull, when the motor neurons are mapped muscle by muscle |
| The joint at the body is three hinges one after another | The fly's joint between thorax and coxa, one joint that turns three ways | The flybody model's three hinges (`coxa_abduct`, `coxa_twist`, `coxa`), with its axes and ranges, in its order. The first two are links with no mass. **Until 2026-11-15** this was one upright, hand-set axis with a hand-set range; a front foot could then hardly be lifted ([[findings]], entry [[findings#31. The jointed body can hardly lift a front foot behind where it stands\|31]]), and the model's hinges were put back at the user's word | A joint that turns three ways as one, if the order of the hinges is ever shown to matter |
| The femur turns on the coxa about two hinges | The joints between coxa, trochanter and femur | The flybody model's two hinges there (`femur_twist`, `femur`), with its axes and ranges. **Until 2026-11-15** the twist was left out | The fly's own joints there, from the anatomy |
| The joint between tibia and tarsus is held by a spring | The tarsal muscles (MaleCNS names tarsus depressor and levator motor neurons, in the front legs) | As stiff as the servo the flybody model drives that joint with (40,000 mg mm²/s² a radian), from its model file | A driven joint, when there is a channel for it |
| The rest of each leg, and the body, are the flybody model's | The fly's own masses, sizes and joints | Read from that model's file as data ([[Vaxenburg 2025\|Vaxenburg et al. 2025]]; `bodies/NOTICE.md`). Everything that is not a leg is one rigid part | A model measured from the animal the connectome is of, if there is ever one. The connectome is a male's; what animal the flybody model is of is [[Q029 which animal is the body\|Q029]] ([[limitations]], [[limitations#^A2\|A2]]) |
| The ground is a spring; a joint's end is a spring | The cuticle's and the substrate's give; the joint's own stop | Ground 400,000 mg/s² with damping 48; stops 500,000 mg mm²/s² a radian with damping 500. **Hand-set**, in `physics/engine.rs` | Measured compliance |
| No adhesion at the feet | The pulvilli and claws, which hold a fly to what it stands on | None. Both published fly bodies have it | Adhesion at a pad ([[backlog]]) |

**What it does not carry out**, and says so in every result: the walking commands (`walk_forward`, `walk_turn` and the rest: with this body the legs are what walks), and a jump, a take-off, a landing and flight. A tether is not supported: a held fly is put back in its place every tick and its legs hang.

**What it does with every motor neuron silent** (measured, `tests/jointed.rs`; measured again 2026-11-15 with the model's eleven hinges): it sinks 0.45 mm in a second and 0.52 mm in three, and all but lies still, creeping a few thousandths of a millimetre a second and leaning to its right. Its legs carry 60% of its weight, the front pair 55%, and the tip of its abdomen the rest. Its legs carry that much because their joints have given until their stops took the load. So "the fly did not fall" is not, with this body, evidence that anything held it up. (With the 8 hinges it had at first it settled 0.29 mm lower with 74% on its legs.)

**What it can do** (the same tests): each of the 72 muscle groups turns its hinge its way (and lifting raises the foot and depressing lowers it); and a rule written in a test, which drives each pair against its joint's angle and speed at a tick of 2 ms, holds the fly standing with all six feet down. That rule is not in the body and is not the fly's.

**The tick matters with this body.** The brain and the body exchange values once a tick, and a tick has been 20 ms. A joint held by feedback through a 20 ms delay is not held: the test's reflex needs about 2 ms. What tick the fly's own reflexes need is part of [[Q028 leg motor neurons|Q028]].

## 9. The lineage preset

Added 2026-11-24 ([[D002 the lineage preset|D002]] has the evidence for each rule and what was weighed against it; [[fidelity]], section [[fidelity#30. The preset lineage|30]], what it measures). It is what the app's Simulate screen opens under when no preset is chosen, as `latest` (the user, 2026-11-24); an experiment names its own preset, and the built graph file is the published model's. Six departures from the published model, in the order the preset makes them. Any one can be left out by an arm of an experiment that gives a later rule ([[bench]]).

| Departure from the published model | What it stands for | What would replace it |
|---|---|---|
| Histamine inhibits (published: excites) | The histamine-gated chloride channels of the receiving cells | A sign by the receiving cell's receptors: some cells photoreceptors reach carry no histamine receptor ([[glutamate receptor calls by cell type]] is the like table for glutamate) |
| Dopamine, serotonin and octopamine neurons have no fast effect (published: excite) | Nothing: it leaves out what a point neuron of one sign cannot do | Slow modulation ([[limitations#^B6|limitation B6]]) |
| A neuron with no transmitter prediction takes its hemilineage's sign, where 90% of the lineage's predicted neurons share one fast transmitter (published: excites) | The neuron's own transmitter, which the dataset does not give | A prediction or a measurement for the neuron |
| An unpredicted neuron with no such lineage has no effect (published: excites) | Nothing is known of it. It silences about 2,600 neurons, 1,237 of them sensory or motor | Anything that says what they release |
| A local neuron of the antennal lobe that is predicted cholinergic or unpredicted inhibits (published: excites) | That by staining nearly all local neurons are GABAergic | The excitatory local neurons identified by cell type, with electrical synapses for what they do to projection neurons ([[Q012 lln1 bc sign|Q012]]) |
| A contact weighs 0.167 mV (published: 0.275) | That MaleCNS counts more synapses for a connection than the connectome the weight was fitted on: 0.275 times the ratio of the two counts | A correction resolved by where and what the synapse is; or a weight measured in the fly |

- **Expected effect.** In its signs, closer to the fly by the evidence each rule cites. In what the network then does it is not shown to be closer: it comes back to rest where the published model saturates, and it is silent with no input, which a fly's brain is not.
- **It is the same for every fly** and is written by a tool from the dataset (`uv run validate lineage`).

## 10. Neurons that do not spike

Added 2026-11-24 ([[graded neurons]] is the design; [[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]], the first run). A fly can mark neurons graded: [graded.rs:105](../../crates/drosophila-core/src/kernel/graded.rs#L105) `pub struct Release {`. Such a neuron keeps the published model's two equations and never fires; it releases by its voltage, all the time, and a receiving neuron's synaptic variable is drawn to the level its graded senders hold. No neuron is graded unless a run marks it, and no preset marks any. With none marked the model is the published one to the bit.

| Departure from the published model | What it stands for | What would replace it |
|---|---|---|
| A marked neuron has no threshold, reset or refractory period | The cells of the fly's eye that signal by graded voltage ([[visual interneuron responses]], [[photoreceptor response]]) | Nothing: this part is the fly's. Which neurons to mark is the open part: recordings exist for nine cell types |
| Release is the voltage above a fixed point, between zero and a ceiling: `release_rest` 20 mV, `release_span` 40 mV | The release of a tonic synapse against its presynaptic voltage, which no source read measures for any of these cells | A measured relation for each kind of cell, with whatever sets its working point in the dark ([[Q032 where a graded cell rests|Q032]]) |
| A millivolt of release is worth 10 spikes a second of a spiking neuron with the same contacts: `release_rate` | The gain of a graded synapse. Chosen so that a photoreceptor moves an L1 by as much as it moves itself, from one pair of recordings | A gain measured at more than one synapse and at steady state |
| Release moves in steps of 0.25 mV: `release_step` | Nothing: it is the grain of the arithmetic, and a finer step changes a target's voltage by less than a step is worth | Not needed |
| A graded neuron has the model's one rest, one time constant and no conductances | The cell's own membrane, which for a photoreceptor is 20 ms in the dark and 1 to 3 ms in light ([[Juusola 2001#^c41]]) | Constants by kind of cell; a floor and a ceiling to the voltage ([[limitations#^B12|limitation B12]]) |

- **Expected effect.** Closer in kind. In what the cells do, not shown closer and in one respect shown wrong: under these constants most cells of the lamina and medulla sit below the floor of their release in the dark ([[findings#45. With cells that do not spike, light reaches the medulla, and the lamina moves as the fly's does; one rule of release for every cell leaves most of them below where their release stops|finding 45]]).
- **It takes no decision for the fly, is the same for every fly, and is off unless a run switches it on.**
- **The light in the first run is not part of this**: it is a current held on the photoreceptors by the experimenter (section 2), and its results are labelled so.


## 11. Outer photoreceptors the dataset lacks: a stand-in

Added 2026-11-24 ([[outer photoreceptors]] is the design; [[fidelity]], section [[fidelity#33. The columns of the lamina, and the stand-in for their missing photoreceptors|33]], the counts and the first run). A column of the fly's lamina has six outer photoreceptors. MaleCNS holds a third of them, and more than half of its columns have none. A run can give the fly one sender for each column with fewer than six ([lamina.rs:281](../../crates/drosophila-core/src/sim/lamina.rs#L281) `pub fn install<R: Real>(`; [graded.rs:613](../../crates/drosophila-core/src/kernel/graded.rs#L613) `pub(super) struct Sender<R> {`), with `"stand_ins": ["outer photoreceptors"]` in a variant. No preset has it, and without it nothing is changed.

| Stand-in | What it stands for | Numbers and where they are from | What would replace it |
|---|---|---|---|
| One sender for each column with fewer than six outer photoreceptors: a graded cell that is not a neuron of the graph, with a current, a voltage and a release | The outer photoreceptors of that column that the dataset does not hold, together | That a whole column has six: the fly's anatomy, not a count from this dataset. The release rule and its constants are the graded neuron's (section 10) | The photoreceptors themselves, in a dataset whose lamina is whole |
| Its contacts onto the column's L1, L2, L3 and T1 are what six photoreceptors make in a whole column, times the share missing | The missing photoreceptors' synapses | 212, 221, 38 and 6 contacts: the medians over the dataset's 240 columns with exactly six. Written by no hand: the core works them out from the graph. The sign is the model's for the dataset's own photoreceptors | Each column's own contacts |
| An outer photoreceptor's column is read from where its contacts go | The column a photoreceptor's axon ends in, which the dataset does not state | `optic_column`, written by `uv run validate columns`; 3,343 of 3,377 placed | An assignment by the dataset's authors |
| Nothing reaches a sender, and it reaches no amacrine cell, no L4, and on the left side no L3 | Nothing: these are left out. A photoreceptor of the dataset receives 9 contacts on average and makes 2 onto amacrine cells and L4 | The dataset places none of those cells in a column | Columns for those cells |

- **Expected effect.** Closer in what the lamina receives: its cells are held in the dark and moved by light alike in every column ([[fidelity]], section [[fidelity#33. The columns of the lamina, and the stand-in for their missing photoreceptors|33]]). It does not make the eye work: with it every L1 and L2 is out of its range in the dark ([[findings#46. With every column given its photoreceptors, every L1 and L2 sits below where its release stops, and the only ones that were in range were the ones light could not reach|finding 46]]).
- **It takes no decision for the fly, is the same for every fly, and is off unless a run switches it on.**
- **Light is not part of it.** A variant's `light` is a current held on the photoreceptors of named columns and on their senders: an experimenter's input (section 2), and its results are labelled so.

## 12. Adaptive graded release and the blowfly cartridge field potential

Added 2026-11-30 ([[adaptive graded release]] is the design; [[fidelity]], section [[fidelity#34. Adaptive graded release (H2) and blowfly cartridge field potential (H5)|34]], the first run). Both mechanisms are opt-in and off in every preset; without them the kernel and its checkpoints are unchanged to the bit.

| Departure / stand-in | What it stands for | Numbers and where they are from | What would replace it |
|---|---|---|---|
| `release_adapt` (H2; [graded.rs:119](../../crates/drosophila-core/src/kernel/graded.rs#L119) `pub adapt: f64,`): each graded cell holds a slow baseline `a` (`da/dt = (u - a) / tau_adapt`) and releases from `u - a` | Re-setting of a graded synapse's operating point to steady voltage ([[Zheng 2006#^c32]], [[Zheng 2009#^c13]], [[Juusola 1995a#^c12]]) | `0.0` (off) by default. Experiment arms test 50, 100 and 250 ms (high-pass filtering: 50 to 100 ms in blowfly, [[Clark 2011#^c44]]; 30 ms in Mi1, [[Matulis 2020#^c38]]; slower 1.4 to 5.4 s re-setting in *Drosophila* LMCs, [[Zheng 2009#^c18]]). Same constant for every graded cell; no gain adaptation | Biophysical presynaptic/receptor adaptation and feedback dynamics ([[Nikolaev 2009#^c10]], [[Nikolaev 2009#^c23]]) plus reversal-potential voltage bounds ([[limitations#^B12|B12]]) |
| `"cartridge potential"` stand-in (H5; [lamina.rs:49](../../crates/drosophila-core/src/sim/lamina.rs#L49) `pub const CARTRIDGE_POTENTIAL`): each lamina cartridge tracks a slow spatial mean `f_c` of outer photoreceptors and subtracts `f_c` from its outer photoreceptors' voltages before release | The extracellular field potential of a lamina cartridge in the blowfly *Calliphora vicina* ([[Weckstrom 2010#^c01]]) | `tau_FP = 30.0 ms` ([[Weckstrom 2010#^c24]], blowfly dim steps) and hex radius 4 columns (diameter 9 columns ≈ 45° at 5° spacing, [[Weckstrom 2010#^c32]], blowfly). **All numbers are blowfly (*Calliphora*), not *Drosophila*** | Measurements of whether *Drosophila*'s lamina cartridge generates an extracellular field potential, and its actual amplitude, spatial pool and kinetics ([[limitations#^B13|B13]]) |

- **Expected effect.** H2 brings every lamina and medulla cell into its working range and reproduces ON/OFF polarity across `L1/L2 -> Mi1/Tm3/Tm1/Tm2/Mi4/Mi9/Tm9 -> T4/T5`, but causes dark hyperactivity in spiking visual projection neurons (55 Hz) and central brain (9.2 Hz; [[findings#47. Adaptive graded release moves every ON and OFF visual cell in the fly's direction, at the cost of driving the dark brain to nearly a million spikes a second|finding 47]]). H5 reproduces blowfly wide-field transient adaptation and single-column contrast enhancement without fixing the dark floor on its own.
- **Neither takes a decision for the fly; both are the same for every fly and off unless a run switches them on.**

## 13. Half-wave rectified graded release

Added 2026-11-30 ([[rectified graded release]] is the design; [[fidelity]], section [[fidelity#35. Rectified graded release in the optic lobe and Q031 excitatory glutamate|35]], the first run). Opt-in and off in every preset; without any rectified neuron the kernel and its checkpoints (`GRADED\x00\x01`–`\x03`) are bit for bit unchanged.

| Departure from the published model | What it stands for | Numbers and where they are from | What would replace it |
|---|---|---|---|
| `GradedKind::Rectified` ([graded.rs:78](../../crates/drosophila-core/src/kernel/graded.rs#L78) `pub enum GradedKind {`; `graded_rectified` in `Variant`): a graded neuron releases from `u - baseline` with `rest = 0` (`Release::of_rectified`), emitting nothing at or below its baseline and using the same `step`, `span`, `rate`, and `adapt` | Half-wave rectification between membrane voltage and presynaptic calcium/release in medulla and lobula interneurons ([[Yang 2016#^c39]], [[Yang 2016#^c44]], [[Yang 2016#^c48]]; [[Currier 2023#^c65]]; [[Borst 2025#^c09]]) | Zero new constants; threshold fixed at `0 mV` above baseline. Experiment arms keep `ol_sensory`, `L1`–`L3`, and `Mi9` tonic ([[Yang 2016#^c37]], [[Clark 2011#^c13]], [[Groschner 2022#^c08]], [[Fendl 2020#^c29]]) and rectify deeper `ol_intrinsic` types | Measured voltage-to-release curves per cell type, and identification of which optic-lobe intrinsic types actually spike (e.g., `Lawf2`, [[Currier 2023#^c53]]) |

- **Expected effect.** Eliminates the 55 Hz dark visual-projection flood of section 12 (down 124× to 0.442 Hz, whole brain 11,400 spikes/s) while keeping all ON/OFF visual polarities intact ([[findings#48. Half-wave rectifying medulla and lobula graded outputs cuts the dark spiking flood by 120× while preserving ON/OFF pathways and testing Q031 excitatory glutamate|finding 48]]).
- **Takes no decision for the fly, is the same for every fly, and is off unless a run switches it on.**

## 14. Measured eye optics and graded phototransduction

Added 2026-11-30 ([[eye geometry and phototransduction]] is the design; [[fidelity]], section [[fidelity#36. Seeing through the eye: Zhao 2025 optics and graded phototransduction in a striped drum|36]], the first run). Both are opt-in and off in every preset and default scenario so no existing recording, snapshot or preset changes.

| Stand-in / optics | What it stands for | Numbers and where they are from | What would replace it |
|---|---|---|---|
| `EyeGeometry::Measured` ([eye.rs:229](../../crates/drosophila-core/src/sim/eye.rs#L229) `pub enum EyeGeometry {`; `crates/drosophila-core/annotations/eye-directions-malecns-v1.0.csv`, written by `uv run validate eye-map`) | Measured viewing unit vectors of the compound eye's 1,772 ommatidia | Thin-plate spline fit (`0.221°` 5-fold CV mean error) to [[Zhao 2025]]'s 778 female micro-CT right-eye viewing vectors (`ucl_rot_sm`), aligned to MaleCNS's 892 right / 880 left columns with the chiasm horizontal flip verified on MaleCNS `T4a`–`T4d` `Mi9 -> Mi4` axes | Micro-CT viewing directions measured directly from a male *D. melanogaster* eye ([[limitations#^A2|limitation A2]]) |
| `EyeOptics::acceptance_deg` ([eye.rs:241](../../crates/drosophila-core/src/sim/eye.rs#L241) `pub struct EyeOptics {`): 7-ray degree-5 2D isotropic Gaussian quadrature per ommatidium | Spatial light integration across each ommatidium's angular acceptance function | `0.0°` (single ray) by default; `5.7°` FWHM from motion-detector models ([[Behnia 2014#^c50]], [[Matulis 2020#^c53]]) or `7.70°`/`9.47°` measured in vivo ([[Juusola 2017#^c27]], [[Juusola 2017#^c28]]) | Full optical PSF, pupil adaptation and rhabdomere microsaccades ([[Juusola 2017#^c20]], [[Fenk 2022#^c05]]) |
| `"phototransduction"` stand-in ([lamina.rs:56](../../crates/drosophila-core/src/sim/lamina.rs#L56) `pub const PHOTOTRANSDUCTION`; `Phototransduction` on `sim::Fly`): maps each column's `ommatidium` world radiance `L in [0, 1]` to receptor current `V_max * L / (L + L_half)` on every photoreceptor (`R1-R6`, `R7`, `R8`) and stand-in sender of that column, zeroing the spiking `ommatidium` harness channel | Compressive graded phototransduction in fly photoreceptors ([[Currier 2023#^c13]], [[Song 2012#^c32]]) | `V_max = 30.0 mV` (`Dau 2016#^c07`, `Juusola 2001#^c05`: 22–40 mV steady bright plateau), `L_half = 0.25`; zero in darkness. No quantum-bump noise, no spectral separation between R1–R6 and R7/R8, no light-dependent membrane speed-up ([[Juusola 2001#^c41]]) | Biophysical microvillar phototransduction with spectral tuning, noise and light-dependent conductance ([[Song 2012]], [[Song 2017]]) |

- **Expected effect.** Connects world light directly into the graded MaleCNS optic lobe through measured ommatidial optics without runaway, driving `HS`, `H2`, and `VS` above stationary-drum firing; true direction selectivity and optomotor turning do not yet emerge because all optic-lobe cells still share one membrane time constant and purely additive current synapses ([[findings#49. Real Zhao 2025 eye optics and graded phototransduction drive the optic lobe and lobula plate from a striped drum without runaway, but direction selectivity does not yet emerge from uniform-tau additive graded cells|finding 49]]).
- **Takes no decision for the fly, is the same for every fly, and is off unless a run switches it on.**

## 15. Per-neuron membrane kinetics, conductance-based shunting, and the vision preset

Added 2026-12-01 ([[shunting and cell kinetics]] is the design; [[fidelity]], section [[fidelity#37. Per-neuron membrane kinetics and conductance-based shunting on MaleCNS|37]], the measurements). Both kernel mechanisms are opt-in and neutral until set, leaving `shiu`, `settled`, `lineage`, and all baseline `bench_kernel` hashes bit-for-bit unchanged. At the user's request ("ideally the photoreceptor vision preset mode is the default"), the `vision` preset (`crates/drosophila-core/presets/vision.json`) is what `latest` points to so the desktop app's Simulate screen opens with real photoreceptor vision feeding the brain by default (`lineage`, `settled`, and `shiu` remain selectable in the model bar; existing experiments keep their explicit bases).

| Departure / preset rule | What it stands for | Numbers and where they are from | What would replace it |
|---|---|---|---|
| Per-neuron `tau_membrane` ([kinetics.rs:86](../../crates/drosophila-core/src/kernel/kinetics.rs#L86) `pub(super) struct MembraneKinetics<R> {`; `tau_membrane` in `Variant`) | Cell-type-specific membrane time constants ([[limitations#^B1|limitation B1]]) | Default `20.0 ms`; in `vision`, `100.0 ms` on sustained flanking motion inputs (`L3`, `Mi4`, `Mi9`, `Tm9`, `CT1`, `C3`; [[Behnia 2014#^c43]], [[Gruntman 2018#^c29]], [[Gruntman 2018#^c30]]) | Measured somatic/dendritic time constants per cell type and per-cell-type adaptation |
| Conductance-based shunting ([kinetics.rs:189](../../crates/drosophila-core/src/kernel/kinetics.rs#L189) `pub(super) struct Conductance<R> {`; `conductance` in `Variant`) | Passive synaptic conductance division and reversal-potential voltage bounds ([[limitations#^B4|B4]], [[limitations#^B12|B12]]) | Relative to `v_rest`: `e_exc = +44.0 mV`, `e_inh = -6.0 mV` on `T4a`–`T4d` and `T5a`–`T5d` ([[Groschner 2022#^c19]]: `E_ACh = -21 mV`, `E_Glu = -71 mV`, `E_leak = -65.0 mV`); resting driving force matches the published additive weight without rescaling | Per-transmitter (`ACh`, `Glu`, `GABA`, `His`) reversal potentials and conductance-calibrated synaptic weights across all optic-lobe and central-brain types |
| The `vision` preset (`crates/drosophila-core/presets/vision.json`; `Variant::LATEST_IS = "vision"`) | End-to-end photoreceptor-driven vision replacing geometry-measured visual injection in the desktop app | Extends `lineage`; switches `ommatidium: true` and `flow_yaw`/`flow_pitch`/`loom_*`/`target_size` `false`; enables `Zhao 2025` `measured` optics (`5.7°` blur), `"outer photoreceptors"`, `"phototransduction"`, `release_adapt = 100 ms`, graded/rectified optic lobes, slow flanking `tau_m = 100 ms`, and `Groschner 2022` `T4`/`T5` shunting | Per-cell-type sustained vs transient adaptation and first-synapse conductance gain so full direction selectivity and optomotor/looming behaviours emerge from photoreceptors |

- **Expected effect.** Eliminates the fake geometry-measured visual flood in the desktop app (`715k` to `12.8k spikes/s` in `escape`, `718k` to `18.3k` in `feed`), feeds real world light through the simulated eyes into the brain, bounds `T4`/`T5` voltages inside `[−6, +44] mV`, and keeps `lineage`/`settled`/`shiu` untouched. Emergent direction selectivity remains `< 0.1 mV` ([[findings#50. Conductance-based shunting bounds optic-lobe voltages and eliminates the ~12–15 Hz dark ripple, while emergent direction selectivity remains below 0.1 mV|finding 50]]).
- **Takes no decision for the fly, is the same for every fly, and can be switched off by selecting `lineage`, `settled`, or `shiu`.**
