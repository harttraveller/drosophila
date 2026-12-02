Things noticed about how the model behaves that are interesting or may be useful, with what each might mean and how to test it. This is the notebook; [[fidelity]] holds the measurements and their tables. Newest at the bottom. Add to it whenever a run shows something worth a second look, whether or not it was the point of the run.

Each entry says what was **seen** and what it **might mean**. What is still to be found out is not written here: each entry names its **open question**, a ticket in `vault/question/` that holds the hypotheses, what was tried and the next step. Articles are cited as (Author Year) and listed in full, with what was checked, in [[references]]. "From memory" marks a statement about the fly that has not been checked at a source. Unless stated, results are for the `settled` preset on MaleCNS.

## Contents

1. Sweet taste is not the strongest single input to feeding
2. The published "sugar" neurons are a mixture
3. The sugar response comes out on one side
4. The steering neurons are biased to the left
5. Wind and tilt give grooming and backing up, not balance
6. Feeding stops walking
7. A loom stops the walk and turns the fly away
8. Image motion turns the fly with it and speeds it up
9. Touch on a leg stops the walk and turns the fly towards it
10. The wiring holds one pair of walking neurons back
11. Under the published signs, four neurons start the runaway
12. Standing is not a quiet input
13. The flight motor loop after a loom
14. The turn command rebounds after a long turn
15. The fly's reward system is in the graph and does nothing
16. Rest is not the absence of input
17. Water does nothing
18. What the literature check changed
19. The fly's own leg speed slows its walk
20. A walking fly does not stop for food
21. The fly drinks, slowly
22. The fly follows a turning drum at half its rate
23. Image motion makes the fly walk, and leap
24. Walking in a world is faster than walking in the dark
25. A rewired brain leaps at random
26. Sugar on the legs reaches its first relays and no further
27. One addition of `settled` cuts the path from the legs to feeding
28. In a world the brain is sixty times busier
29. The take-off neurons beat the Giant Fiber, and the escape is a half-millimetre hop
30. Light on the inner photoreceptors goes nowhere

---

## 1. Sweet taste is not the strongest single input to feeding

2026-11-13, from the input-output atlas ([[fidelity]], section [[fidelity#14. Phase 4: the input-output atlas|14]]).

- **Seen:** each sensory cell type on one side was driven alone and the feeding motor neuron [[MN9]] was read. The sweet cells ([[LB3c]] right) rank eleventh of 23 inputs that reach the left [[MN9]], at 20 Hz. First is [[LB3d]], which the typing calls the high-salt taste cells, at 90 Hz. In [[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]], high salt on the proboscis gives a stronger proboscis extension than sugar (0.94 against 0.76) and also stops a walking fly.
- **Might mean:**
  - The label is an approximation. MaleCNS does not say what a taste cell detects. "High salt" for [[LB3d]] comes from matching cell types to FlyWire's annotation ([[reference review]], section 3.3). Entry 2 is evidence that the same cells counted as "sugar" in the published work.
  - Or the model is missing what makes high salt aversive. In the fly, low salt is attractive and high salt is avoided, through different taste neurons (Zhang, Ni and Montell 2013). A model with one kind of fast connection and guessed signs may get that competition wrong.
- **The user's framing (2026-11-14):** assume both are wrong. The project's aim is an environment in which typing and model can both be moved towards the fly, by designed experiments and by selection.
- **What it does not mean:** that salt is a punishment signal in this model. The atlas measures how strongly an input moves an output, not whether the fly likes it. Here it moves the feeding output, which is the opposite of avoidance.
- **Why it matters for the search:** a search rewarded for making [[MN9]] fire would find these cells before the sweet ones.
- **Open question:** [[Q004 high salt cells drive feeding|Q004]].

## 2. The published "sugar" neurons are a mixture

2026-11-13, from the reference review ([[A models and data]]).

- **Seen:** the 21 neurons the authors drive as "sugar" are, by today's typing in FlyWire, 9 sugar cells, 5 high-salt cells, 4 "putative attractive" cells and 2 sugar and low-salt cells; one is no longer in the table.
- **Might mean:** the published sugar result, which the kernel reproduces, is partly a result about cells now typed as high-salt. With entry 1, this suggests those cells drive feeding in the model on both connectomes.
- **Open question:** [[Q004 high salt cells drive feeding|Q004]].

## 3. The sugar response comes out on one side

2026-11-13 ([[fidelity]], sections [[fidelity#4. An independent result on MaleCNS|4]] and [[fidelity#13. Phase 4: the literature harness against controls|13]]).

- **Seen:** sweet neurons on both sides drive the left [[MN9]] at 43 Hz and the right [[MN9]] not at all. An independent project reports the same on MaleCNS.
- **Might mean:** an asymmetry in this one animal's reconstruction, or in which neurons were typed. A fly extends its proboscis straight.
- **Open question:** [[Q005 one sided sugar response|Q005]].

## 4. The steering neurons are biased to the left

2026-11-13 ([[fidelity]], section [[fidelity#15. Phase 4: a closed loop, and three questions from the review|15]]).

- **Seen:** the same current on the motion-sensitive cells of both eyes gives 100 Hz in the left [[DNa02]] and 82 Hz in the right. The driven cells are equal in number or slightly more numerous on the right.
- **Might mean:** the bias is in the wiring of this animal, or in its reconstruction. The turn decoder's baseline exists to remove it.
- **Open question:** [[Q006 steering bias|Q006]].

## 5. Wind and tilt give grooming and backing up, not balance

2026-11-13 and 2026-11-14 ([[fidelity]], sections [[fidelity#15. Phase 4: a closed loop, and three questions from the review|15]] and [[fidelity#16. The walking drive and the fly's actions|16]]).

- **Seen:** driving the wind and gravity cells of both antennae switches on antennal grooming and head grooming, fires the landing neurons, and gives a backwards walking command of -0.15. Nothing that would correct a tilt.
- **Might mean:** these cells are one population in the annotation (475 cells called wind and gravity) and the harness drives them all alike. In the fly, different cells of this organ answer wind, gravity and sound, and touching the antenna is what starts grooming.
- **The stop is what the fly does when it grooms.** In the fly, grooming commands recruit ascending "Brake" neurons that stop walking and steady the standing legs; the command neurons for head grooming (the DNg12 types) are their main input at the front legs (Sapkal et al. 2024, full text). In the model under this stimulus the DNg12 types fire at 60 Hz, the Brake neurons ([[AN19A018]]) rise from 3 to 10 Hz, and the walking neurons fall silent ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).
- **Open question:** [[Q007 antennal mechanosensory subtypes|Q007]].

## 6. Feeding stops walking

2026-11-14 ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).

- **Seen:** with the walking neurons held on, sugar on the proboscis takes the forward command from 0.52 to 0.01. The walking neurons themselves fall from about 22 and 12 Hz to under 2 Hz, although their current is still on. When the sugar is removed the fly walks again. On a rewired graph sugar changes nothing (0.78 before, 0.79 during).
- **This reproduces a published result.** Sapkal et al. (2024, full text read) ran the same kind of model on the FlyWire brain: sugar taste neurons driven together with walking neurons, reading the same two descending types (their oDN1 and BDN2, MaleCNS's [[DNg97]] and [[DNg100]]). They found both "tightly regulated" by the balance of walking and feeding drive, and that silencing one GABAergic neuron, Foxglove, releases them. In flies, Foxglove and a second neuron, Bluebell, are recruited to halt during feeding, and silencing them does not affect proboscis extension. So what is seen here is their result again, on a different connectome and a nerve cord they did not have, and it was not built in.
- **The pattern of who is recruited matches too.** With sugar the model's Bluebell (DNg60) fires and neither the Brake neurons nor the head grooming commands do; with wind on the antennae it is the reverse ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]). The article reports the same split in its model: sugar recruits Foxglove and Bluebell and not the grooming commands, head bristles the reverse.
- **Caution:** one preset, six flies, one control. Foxglove is not identified in MaleCNS: the neuron table carries the article's names for Bluebell and for the walking neurons but not for Foxglove.
- **Open question:** [[Q001 find foxglove|Q001]], which neuron of MaleCNS is Foxglove. Silencing it is the decisive test.

## 7. A loom stops the walk and turns the fly away

2026-11-14 ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).

- **Seen:** a looming object on the left takes the forward command to 0.02, gives a walking turn of -0.84 (to the right) and a full turn in flight to the right, and fires both the Giant Fiber jump and the other take-off neurons. On a rewired graph none of it happens.
- **Might mean:** the escape pathway in the model carries a direction, away from the threat, through the steering neurons. The plan had assumed the jump direction would have to be engineered. In the fly the direction of a take-off is known to be set in this pathway: two neurons downstream of a loom-detecting cell type promote opposite take-off directions (Dombrovski et al. 2023). The harness pools the take-off neurons into one event and so throws that away.
- **Open question:** [[Q008 escape direction|Q008]].

## 8. Image motion turns the fly with it and speeds it up

2026-11-14 ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).

- **Seen:** front-to-back motion on the left eye gives a full left turn, which is the direction that would hold the image still, and raises the forward command from 0.52 to 0.80. The landing neurons fire once.
- **Might mean:** the turn is the known steadying response. The speeding up and the landing event may be an effect of injecting current into several thousand motion cells at once (340 thousand spikes per second). The landing event is also something the fly would not do here: the landing neurons' visual responses are strongly reduced when a fly is not flying (Ache et al. 2019). The model has no flight state to gate them with.
- **Open question:** [[Q009 image motion response|Q009]].

## 9. Touch on a leg stops the walk and turns the fly towards it

2026-11-14 ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).

- **Seen:** touch on the left front leg takes the forward command to 0.05 and gives a left turn of 0.95.
- **Might mean:** a turn towards a touched leg, or a side effect of driving every tactile neuron of that leg at 150 Hz. Not compared with a control yet. It may be the opposite of the fly in one respect: activating the leg's touch bristles in a still fly is reported to start leg movement, not stop it (a 2022 preprint, listed by title in [[references]]).
- **Open question:** [[Q010 touch turns the fly|Q010]].

## 10. The wiring holds one pair of walking neurons back

2026-11-14 ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).

- **Seen:** under the same current, [[DNg100]] fires at the rate the current alone gives (22 Hz at 8 mV) and [[DNg97]] at 12 to 14 Hz. On a rewired graph both fire at the full rate. Also, the neuron dMS9, which the MaleCNS authors' table gives for pulse song, fires at 12 to 30 Hz whenever the walking neurons are driven.
- **Might mean:** activity that [[DNg100]] starts in the nerve cord comes back and inhibits [[DNg97]], so the two walking pathways are not independent in this graph. In the fly the two are not equal either: activating BDN2 ([[DNg100]]) gives much the stronger walking, only silencing BDN2 slows a walking fly, and the authors suggest oDN1 ([[DNg97]]) is redundant or used in particular contexts (Sapkal et al. 2024, full text). dMS9 may be part of walking circuits as well as song, or its place in the model's nerve cord is wrong.
- **Open question:** [[Q011 walking pathways coupled|Q011]].

## 11. Under the published signs, four neurons start the runaway

2026-11-14 ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).

- **Seen:** under `shiu`, a current that makes four descending neurons fire at about 16 Hz takes the whole network to a million spikes per second, where it stays. In that state the walking neurons are silent although still driven.
- **Might mean:** the runaway does not need a sensory input or many neurons. See [[saturation]].
- **Open question:** [[Q014 cause of runaway|Q014]].

## 12. Standing is not a quiet input

2026-11-14 ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]], and a short run not in the experiment).

- **Seen:** all six legs touching the ground, as the harness encodes touch, gives 513 thousand spikes per second and stops the walk. It also drives the flight power motor neurons to 86 Hz and the jump muscle's motor neuron to 71 Hz.
- **Might mean:** the encoding is wrong for a steady state. The harness drives every tactile neuron of a leg at 150 Hz for as long as the leg touches. A fly's bristle neuron answers a deflection with a burst and its firing then decays while the deflection is held, and falls further with repetition (Corfas and Dudai 1990, on a bristle of the thorax). The model has no such decay, so the harness would have to supply it. The result is also the opposite of the fly, where contact on the legs stops flight ([[Kuo 2026|Kuo et al. 2026]], a preprint).
- **Why it matters:** the body of plan phase 5 will report leg contact on every tick. As it stands, a standing fly would be the most active state the `settled` brain has.
- **Open question:** [[Q002 leg contact and flight|Q002]].

## 13. The flight motor loop after a loom

2026-11-13 and 2026-11-14 ([[fidelity]], sections [[fidelity#7. Activity that outlasts its input|7]] and [[fidelity#11. The model presets|11]], and a short run).

- **Seen:**
  - After a loom ends, the flight power motor neurons (DLMn, DVMn) keep firing at 37 Hz. Over 5 s it does not fade: 36.6, 37.6 and 37.4 Hz in successive stretches.
  - Leg contact does not stop it. With all six legs touching it rises to 87 Hz, and when the touch ends it is back at 36 Hz. Sugar does not change it.
  - If the legs are touching when the loom comes, nothing lasts afterwards: 1 Hz.
  - The landing neurons never fire in any of these.
- **Two hypotheses from the user (2026-11-14)**, with what the literature says to each, are in their tickets: that a fading alarm ends a flight ([[Q020 alarm and landing|Q020]]), and that plain leg contact reads as a threat and ends flight only together with an intended landing ([[Q002 leg contact and flight|Q002]]).
- **What the model shows:** flight that sustains itself, and nothing that ends it. The loop does not fade and contact does not end it. That is expected, and is not evidence against either hypothesis: the model's longest time constant is 20 ms, so it has nowhere to keep an alarm for seconds, and nothing in it ends a loop of mutually exciting neurons ([[saturation]], H7). The lasting activity is more likely the model's general failure to stop than a model of flight. The same thing happens in abdominal circuits after sugar.
- **Open questions:** [[Q002 leg contact and flight|Q002]] (what leg contact should do to flight), [[Q003 loss of contact starts flight|Q003]] (does loss of contact start flight), [[Q020 alarm and landing|Q020]] (a fading alarm and landing).

## 14. The turn command rebounds after a long turn

2026-11-14 ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).

- **Seen:** after 5 s of full left turn, the turn command reads -0.95, -0.76, -0.44, -0.20 and -0.11 over the next 25 s with nothing sensed. The body spins the other way.
- **Cause:** the harness, not the brain. The turn decoder subtracts a baseline that follows the left-right difference with a time constant of 8 s, to remove the bias of entry 4. The baseline follows the raw difference, which reached six times the decoder's full scale, and takes 25 s to return.
- **Fixed 2026-11-14:** the baseline now holds still while the turn command is at full scale, so a long hard turn leaves no rebound ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]], last part). A turn inside full scale is still absorbed over 8 s. Whether the bias the baseline exists for is real is [[Q006 steering bias|Q006]].

## 15. The fly's reward system is in the graph and does nothing

2026-11-14, from the neuron table.

- **Seen:** MaleCNS has the mushroom body, where a fly's learning by reward and punishment happens: 4,064 Kenyon cells, 97 output neurons (MBON), and the [[dopamine]] neurons that teach them, 316 in the PAM cluster and 16 in PPL1.
- **What is known of the fly:**
  - Odours are represented sparsely by about 2,000 Kenyon cells, which converge on 34 output neurons of 21 types (MaleCNS has 4,064 Kenyon cells over both sides); activating output neurons attracts or repels the fly, depending on the type (Aso et al. 2014).
  - [[dopamine|Dopamine]] neurons of the PAM cluster signal sugar reward (Liu et al. 2012). [[dopamine|Dopamine]] neurons of the PPL1 cluster signal punishment (Claridge-Chang et al. 2009); shock, heat and the repellent DEET reach overlapping aversive [[dopamine]] neurons (Galili et al. 2014; Das et al. 2014).
  - Pairing an odour with activation of [[dopamine]] neurons weakens the synapses for that odour onto the output neurons, and only if the odour and the [[dopamine]] come in the right order (Hige et al. 2015).
  - Activating the [[dopamine]] neurons directly, with no real reward or punishment, is enough to write a memory (Claridge-Chang et al. 2009; Aso and Rubin 2016).
  - The 20 types of [[dopamine]] neuron each serve their own compartment and write memories with different rules: how much training, how fast it fades, how easily it is overwritten (Aso and Rubin 2016).
- **In the model:** nothing learns, because no connection ever changes. Under `shiu` [[dopamine]] is treated as fast excitation; under `settled` the [[dopamine]] neurons' connections are kept aside and unused. In the runaway state the Kenyon cells fire at 76 Hz, where in a fly their odour responses are kept sparse by inhibition from the neuron APL ([[Lin 2014|Lin et al. 2014]]). MaleCNS has 16 neurons typed PPL1, where Claridge-Chang et al. count 12 cells in the cluster; the difference was not looked into.
- **Might mean:** a reward signal can be given directly at the PAM and PPL1 neurons, bypassing taste and its ambiguities (entry 1), as experimenters do. It needs a learning rule first: plan phase 9 puts that at the mushroom body, through the per-fly weight overlay.
- **Test (phase 9):** pair an odour with a current on PAM neurons under a rule that weakens active Kenyon cell to output neuron connections; then see whether the output neurons' response to that odour, and to no other, has changed. Compare with a shuffled graph.

## 16. Rest is not the absence of input

2026-11-14, raised by the user.

- **The point:** a network that falls silent when nothing is sensed is not thereby realistic. A fly in a void would not be still: with nothing under its legs it would start flying and look for the ground. A resting fly is always sensing something.
- **Seen so far:** the model is silent with no input, under every sign rule. With the one "resting" input tried, legs on the ground, it is the opposite of quiet (entry 12).
- **Might mean:** a realistic resting state needs two things the project does not have: the body's steady inputs encoded so that they are steady and small, and some source of ongoing activity inside the brain.
- **Open question:** [[Q016 resting state|Q016]].

## 17. Water does nothing

2026-11-14 ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).

- **Seen:** water on the proboscis changes no action, walking or standing. It adds a few thousand spikes per second.
- **Might mean:** in the fly, whether water is drunk depends on thirst, which the model has no state for. Or the cells typed as water ([[LB3a]]) are not the ones.
- **Open question:** [[Q017 water does nothing|Q017]].

## 18. What the literature check changed

2026-11-14. The statements marked "from memory" were checked against PubMed and Consensus, from abstracts except where [[references]] says the full text was read. Most stood. These did not, or turned up something new:

- **The antennal lobe cell types made inhibitory in `settled` may really be excitatory.** [[saturation]] took [[lLN1_bc]], predicted cholinergic, as a likely wrong prediction, since most local neurons there release [[GABA]] (Wilson and Laurent 2005). But a population of cholinergic, excitatory local neurons exists in the antennal lobe (Shang et al. 2007). So the prediction may be right, and the cause of the lasting activity after a smell may be elsewhere: these neurons' strength, or a missing brake. Whether [[lLN1_bc]] is that population is not known ([[Q012 lln1 bc sign|Q012]]).
- **The mushroom body's brake is non-spiking, and local.** APL does not fire spikes (Amin et al. 2020), which supports hypothesis H4 of [[saturation]]. But its inhibition is local within the neuron, not one global signal, so a single gain for all Kenyon cells would not be a faithful stand-in. MaleCNS has one APL per side, predicted GABAergic.
- **The decoder for turns in flight reads an inhibitory neuron as if it were excitatory.** The fly's fast flight turns are commanded by an excitatory neuron (DNae014) and an inhibitory one (DNb01) on each side (Ros et al. 2024). The harness adds DNa15 and DNb01 of a side together. MaleCNS predicts DNb01 glutamatergic, which agrees with the article. Whether both neurons of one unit are on the same side, and whether DNa15 is the neuron the article calls DNae014, were not checked. The decoder's sign may be wrong ([[Q013 flight turn neurons|Q013]]).
- **The landing neurons should be silent in a fly that is not flying** (Ache et al. 2019). In the model they fire for image motion and for wind while the fly stands (entries 5 and 8). The harness has no flight state ([[Q009 image motion response|Q009]]).
- **Touch receptors adapt slowly, not quickly** (Corfas and Dudai 1990). Entry 12 had said they answer the start of a touch and then fade; the decay is real but the receptor keeps firing.
- **[[octopamine|Octopamine]] is not what starts flight** (Brembs et al. 2007); it regulates how flight starts and is sustained.
- **Three predicted signs agree with published identities**: APL ([[GABA]]), DNb01 ([[glutamate]], inhibitory) and DNg60 ([[GABA]], a halting neuron of Sapkal et al. 2024).
- **Still from memory:** that loss of leg contact starts flight ([[Q003 loss of contact starts flight|Q003]]).
- **The basis of the walking drive: settled the same day by reading the full text.** Activating oDN1 or BDN2 starts forward walking, BDN2 much more strongly; flies with the head removed still walk when either is activated; only silencing BDN2 slows a walking fly; and BDN2's activity follows [[walking speed|forward speed]] and not turning (Sapkal et al. 2024). That BDN2 is [[DNg100]] and oDN1 is [[DNg97]] rests on the MaleCNS neuron table's `synonyms` column; the article's own identifier table was not available ([[Q019 sapkal name correspondence|Q019]]).
- **The harness's halting entry read the wrong neuron for a full stop.** It read DNg60, which is Bluebell. In the article Bluebell mainly suppresses turning, Foxglove suppresses forward walking, and the neurons that stop all walking are the Brake neurons. Fixed the same day: `walk_halt` now reads the Brake neurons ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]], last part).

## 19. The fly's own leg speed slows its walk

2026-11-14 ([[fidelity]], section [[fidelity#15. Phase 4: a closed loop, and three questions from the review|15]], last part, and a short run).

- **Seen:** with the walking drive at 0.5 the forward command is 0.45. Reporting the fly's own leg speed back to it, as the rover does with its wheel speed, lowers it: 0.43 at a leg speed of 0.2, 0.34 at 0.4, 0.15 at 1.0. It comes back when the report stops. In the rover loop the two settle at a forward command of about 0.37.
- **Might mean:** a negative feedback from the legs' movement sensors onto the walking command, which would steady [[walking speed]]. Or only that the encoding is too strong: every chordotonal neuron of every leg is driven alike, at up to 150 Hz, and position, movement and vibration cells are not told apart. One reference project saw proprioceptive drive shift unrelated pathways by 37 to 81% ([[reference review]]).
- **Why it matters:** the body of plan phase 5 will report joint movement. Whether that should reach the brain, and how strongly, is the same question as for leg contact.
- **Open question:** [[Q002 leg contact and flight|Q002]].

## 20. A walking fly does not stop for food

2026-11-14 ([[fidelity]], sections [[fidelity#17. Phase 5: the fly in a world|17]] and [[fidelity#18. Sugar on the legs|18]]).

- **Seen:** driven to walk, the fly crosses a patch of sugar in about 0.7 s and does nothing. On a floor that is all sugar it walks as far as on a plain one.
- **First cause, removed:** the harness had no taste on the legs. A fly's legs touch food first, and sugar on the legs is what stops it and brings the proboscis out (Thoma et al. 2016). The cell types were not known to this project until the user supplied the article that proposes them (Tastekin et al. 2026, text read); they are connected now.
- **What remains:** with them connected, nothing changes. See entry 26.
- **Not done about it:** letting the proboscis taste food it is only standing over would have made the fly feed. That would be an engineered behaviour (`AGENTS.md`).
- **Open question:** [[Q026 leg sugar goes nowhere|Q026]].

## 21. The fly drinks, slowly

2026-11-14 ([[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]], `drink`).

- **Seen:** a drop of sugar at the proboscis brings it out in 0.3 s, holds it out while the drop is there, and it goes back within a second of the drop's removal. The pump runs at about 5% of its full rate.
- **Might mean:** the pump motor neurons are driven weakly by sugar in this model, or the decoder's scale is wrong: its full scale was hand-set.
- **Open question:** [[Q025 pump rate|Q025]].

## 22. The fly follows a turning drum at half its rate

2026-11-14 ([[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]], `turn` and `follow`).

- **Seen:** with the fly's turning fed back to its eyes, it settles at 0.47 of the drum's rate, a little more to the left than to the right. With the feedback cut (a fixed tether), a drum at 57 degrees per second holds the turn command at its limit. With the eyes crossed it turns the other way at full rate.
- **Might mean:** the sense is far too strong for an open loop, and the closed loop hides that, as a strong reflex does. A fly follows a drum at less than its rate (from memory; no source read). The strength comes from the harness's gain on image motion, which is hand-set.
- **The asymmetry** goes with the left bias of the steering neurons (entry 4; [[Q006 steering bias|Q006]]).
- **Open question:** [[Q009 image motion response|Q009]].

## 23. Image motion makes the fly walk, and leap

2026-11-14 ([[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]], `follow` and `turn`).

- **Seen:** a turning drum, with no walking drive, gives a forward command of about 0.3. And the fly leaps: three times in ten seconds when the drum turns left, never when it turns right, and nine times on average with the eyes crossed, when it is spinning at full rate.
- **Might mean:** image motion injected at thousands of motion cells reaches the walking neurons and the Giant Fiber. A real fly does not jump at a turning drum (from memory). The one-sidedness may again be the bias of entry 4.
- **Open question:** [[Q009 image motion response|Q009]].

## 24. Walking in a world is faster than walking in the dark

2026-11-14 ([[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]]).

- **Seen:** the walking drive at 0.5 gives a forward command of 0.45 with nothing to see, and 0.80 in an arena with a floor that has a grain.
- **Why:** the fly's own movement moves the image front to back on both eyes, and image motion raises the walking command (entry 8). The body's eyes report that motion as it is; the plan had expected to remove the self-generated part, and it was left in, since a fly sees it.
- **Might mean:** a positive feedback between walking and seeing, bounded here by the decoder's range. Whether a fly has it, and what holds it in check, is not known to this project.
- **Open question:** [[Q009 image motion response|Q009]].

## 25. A rewired brain leaps at random

2026-11-14 ([[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]]).

- **Seen:** on a graph connected at random, with the walking drive, the body leaps 6 times in 6 s in `escape` and 14.5 ± 1.2 times in 20 s in `feed`, whatever is in the world. The intact brain leaps once, when the ball comes.
- **Why it matters:** it shows what the `answered` score is for. Counting leaps while the ball is coming would give the rewired brain a point on every run.
- **Open question:** none.

## 26. Sugar on the legs reaches its first relays and no further

2026-11-14 ([[fidelity]], section [[fidelity#18. Sugar on the legs|18]]).

- **Seen:** driving the leg cells proposed to taste sugar fires the second-order neurons the literature traces from them, strongly: [[AN01B004]], [[AN05B106]], Dandelion, [[DNg103]] (Tastekin et al. 2026, text read). The motor neuron that extends the proboscis and the pump's stay silent, and the walking neurons are not held back. Sugar at the proboscis, in the same model, does reach them.
- **Also seen:** a fly standing on sugar, not driven to walk, starts walking.
- **Might mean:** the `settled` preset has cut the path (it silences every neuron with no usable transmitter prediction), or the weight is too low for a long path, or [[DNg103]]'s inhibition is too strong, or the path works by releasing an inhibition that a silent model does not have. The agreement at the first step says the cells are probably the right ones.
- **Why it matters:** it is a published pathway that the model does not carry, with every neuron on it named. It is the kind of case the project is for.
- **Open question:** [[Q026 leg sugar goes nowhere|Q026]].

## 27. One addition of `settled` cuts the path from the legs to feeding

2026-11-14 ([[fidelity]], section [[fidelity#19. The experiment bench: first runs|19]]).

- **Seen:** with every other part of `settled` kept, letting the neurons with no usable transmitter prediction excite again takes [[MN9]] from 0 to 64 Hz and the pump from 0 to 127 Hz under sugar on the legs. Nothing else tried does.
- **Might mean:** the relays between the leg cells' partners and the motor neurons are among the 3,177 neurons whose transmitter is not predicted. `settled` silences all of them because, taken together, they are the largest cause of the runaway ([[fidelity]], section [[fidelity#6. Sign choices|6]]). So the runaway and this pathway are in the same set of neurons, and a cure for one that is cruder than the cause costs the other.
- **Why it matters:** it is the first case where a choice made to stop the network running away is shown to remove a published pathway. It says the next model should treat those neurons one type at a time.
- **Open question:** [[Q026 leg sugar goes nowhere|Q026]], with [[Q014 cause of runaway|Q014]].

## 28. In a world the brain is sixty times busier

2026-11-14 ([[fidelity]], section [[fidelity#19. The experiment bench: first runs|19]]).

- **Seen:** a walking brain alone fires 11.5 thousand spikes per second. The same fly in an arena fires 676 thousand (735 thousand since the eyes became the animal's own), and its walking neuron BDN2 fires at 55 Hz where the drive alone gives 24.
- **Why:** the eyes. Image motion is injected as a current into every motion cell of both eyes, and the fly's own walking supplies the motion. With that injection at a tenth of its gain the network fires 114 thousand spikes per second and the walking neurons return to about the rate the drive alone gives.
- **Might mean:** results in a world are results of a brain near half its ceiling, dominated by one sense. That would explain why sugar on the legs holds walking back in the bare brain and not at all in a world.
- **Open question:** [[Q009 image motion response|Q009]].

## 29. The take-off neurons beat the Giant Fiber, and the escape is a half-millimetre hop

2026-11-14 ([[fidelity]], sections [[fidelity#19. The experiment bench: first runs|19]] and [[fidelity#21. What playback showed about the escape|21]]). Rewritten the same day after the run was played back tick by tick.

- **Seen:** when a ball comes at the fly, the take-off command fires 0.20 s after the ball appears and the Giant Fiber's jump command 40 ms after that. The body is already pushing off for the gentle take-off and ignores the jump. With nothing reading wing power the take-off is a hop of half a millimetre lasting 20 ms. Silencing the Giant Fiber changes nothing but the jump command.
- **Also seen:** the fly is clear of the ball because it keeps walking, not because it leaves the ground. And its proboscis comes a fifth of the way out for about 0.4 s as the ball looms ([[Q027 proboscis on looming|Q027]]).
- **Might mean:** the harness drives the take-off neurons and the Giant Fiber from the same looming signal with gains that put the slow path first. In the fly the Giant Fiber's escape is the faster of the two ways off the ground (Card et al. 2008), so the order here is the reverse of the fly's.
- **Why it matters:** the escape "works" by the score and does very little in the world. The score counts leaving the ground; it does not ask how far or which way.
- **How it was found:** by looking. The tables of sections 17 and 19 had been read as a 27 mm jump.
- **Open questions:** [[Q008 escape direction|Q008]], [[Q027 proboscis on looming|Q027]].
- **Note, 2026-11-16.** "The reverse of the fly's" may be wrong. By the abstract of [[von Reyn 2014|von Reyn et al. 2014]] the Giant Fiber circuit has a higher activation threshold than the parallel take-off circuits, and its spike can override a take-off already under way to force the short one. So the slow path acting first is not by itself unlike the fly; the body ignoring the later jump is. See [[limitations|limitations.md]], [[limitations#^F6|F6]], which was rewritten.

## 30. Light on the inner photoreceptors goes nowhere

2026-11-14 ([[fidelity]], section [[fidelity#20. Seeing by photoreceptors, and the eye of the animal|20]]).

- **Seen:** with the light on each ommatidium put on its R7 and R8 photoreceptors, they fire at the rate the light sets and no cell that carries motion fires at all. A drum turning round the fly turns it by nothing. Making [[histamine]] excitatory does not change that.
- **Might mean:** these are the wrong photoreceptors for motion, which in the fly comes through R1 to R6 (from memory); the dataset ties only R7 and R8 to ommatidia. And the model cannot do what a photoreceptor does, which is to hold a graded signal and to act by releasing its targets from a standing inhibition.
- **Why it matters:** the path is there and measured, so a better model of the eye has somewhere to be tested. It also shows the cost of the other path: everything the simulated fly does by sight today comes from measurements made for it.
- **Open question:** [[Q023 photoreceptor columns|Q023]].

## 31. The jointed body can hardly lift a front foot behind where it stands

2026-11-15. Found while placing the jointed body's legs for a picture of the reduced body's gait (`crates/drosophila-core/src/sim/stepping.rs`), which asks where a foot can be put with the three joints the body drives.

- **Seen:** with the joint at the body, the femur and the tibia turned anywhere in their ranges and the tarsus as it stands, a front foot 0.45 mm behind its standing place can be lifted about 0.03 mm or less; at its standing place 0.11 to 0.14 mm; 0.45 mm ahead of it about half a millimetre. A middle foot: 0.11 to 0.16 mm, 0.17 to 0.23 mm, 0.4 mm or more. A hind foot: 0.35 mm or more at all three, and over a millimetre by the grid. (The lower figures are what a solver reaches starting from the standing pose, the higher a search over a grid of angles; neither is exact.) A step of the reduced body's gait is about 0.9 mm, so 0.45 mm back is where a foot leaves the ground. Letting the sprung joint at the tarsus turn as well gives a front foot about 0.24 mm there.
- **Might mean:** it is this body's reduction and not the model it is made from. In the flybody model's file the femur's hinge runs from -0.15 to 2 rad about its default, so the femur stands 0.15 rad from the end of its range that raises the foot, in that model as here. But that model has three hinges at the body, and this body has one, about an upright axis that is none of them ([[deviations]], section [[deviations#8. The jointed body: stand-ins|8]]). An upright axis swings a foot forwards and back and cannot raise it. What raises a fly's front foot in a step was not looked up.
- **Why it matters:** it bears on plan phase 8, step 3. Whatever the motor neurons do, the `lift` group of a front leg has almost nothing to give at the back of a step, so a front leg of this body would drag or be pulled forward by the tibia alone. A first run of the brain with this body would show that and it would be the body's doing. It is a reason to give the legs the model's joints at the body before that run, or to read the run with this in mind.
- **Open question:** [[Q028 leg motor neurons|Q028]].
- **Note, 2026-11-15, later.** The user chose to give the legs the model's joints, and it was done the same day: three hinges at the body and two at the femur, as the flybody model has them ([[deviations|deviations.md]], section [[deviations#8. The jointed body: stand-ins|8]]). A front foot 0.45 mm behind where it stands can now be lifted about half a millimetre, and every foot two millimetres or more elsewhere along a step. What is said above is of the body as it was.

## 32. A shorter tick changes where the fly goes and when it leaps, not what the experiments conclude

2026-11-15 ([[fidelity]], section [[fidelity#22. The tick: the five experiments at 20 ms and at 1 ms|22]]). Asked by the user: does the tick change results.

- **Seen:** the five experiments run at a tick of 1 ms give the same verdict on all 22 expectations as at 20 ms. On the brain alone nothing changes, to the last digit. In a world, rates change by about a hundredth; the fly's heading and so where it ends up change by tens of per cent; the escape comes up to 30 ms sooner.
- **Might mean:** the experiments so far are open loop where it matters: a stimulus is held and a rate is read over seconds. The tick is the delay round the loop through the body, and little in them goes round that loop but walking. A fly's path is sensitive to everything, so it shows the difference first. The tick has no reason from the fly (it was the prototype rig's), so neither number is the fly's.
- **Why it matters:** results about rates and about whether a behaviour happens can be trusted across ticks; results about where, how far and how soon cannot, and those are what closed-loop work (the jointed body, steering, pursuit) will measure. A latency read at 20 ms is no finer than 20 ms.
- **Open question:** [[Q030 the tick|Q030]].

## 33. Under the published model the fly stops walking and grooms without end; the user finds it more like a fly

2026-11-15. The user, having chosen `shiu` on Simulate for the first time (the model can be chosen there since today): "Shiu behaves so much more like I would expect a fly to behave." Looked at the same day, through the app's backend and with a scratch experiment on the bench (the escape scenario, published graph, two seeds; the file was not kept).

- **Seen, in the empty arena with the walking drive held at 0.5 for six seconds:** under `settled` the fly walks 120 mm (walk_forward 0.80) and commands nothing else. Under `shiu` it walks half a millimetre: the brain commands grooming of the front legs 97% of the time and courtship song 55%, with a little proboscis and turning, and walking forwards not at all. With nothing held, both stand and both brains are silent.
- **Seen, in the escape scenario:** under `shiu` the brain fires 1.22 million spikes a second (744 thousand under `settled`), the figure of its runaway state (entry 11). The fly walks 9 mm in six seconds where `settled` walks 129, grooms 94% of the time, and still leaps once when the ball comes and at no other time, as under `settled`. A rewired brain under `shiu` is as busy (1.17 million), walks 231 mm and leaps eleven or twelve times, ten of them with no ball. With its senses cut off the `shiu` brain is silent and the fly does nothing.
- **Might mean:** what looks more like a fly is a fly that stays where it is and does something other than march in a line. Under `shiu` that comes with a brain in its saturated state: the grooming and the song are held on near their limits for the whole run, by whatever input started the state, here the urge to walk. That is one thing done without end, not a fly choosing between things. But it is not noise either: the answer to the ball is as specific as under `settled`, and the rewired brain does not have it. And `settled` is no better a fly for being quiet: it walks as long as it is driven and does nothing else because 3,177 neurons are silenced in it ([[limitations]], [[limitations#^C1|C1]] to [[limitations#^C3|C3]]).
- **Why it matters:** it is the user's eye against the project's rule, and both are right. A fly that looks right is not evidence. But a real fly is never silent and does not walk without end (from memory), so the observation says something `settled` has lost. The model has two states, silent and saturated, and each preset shows one. Neither is a resting fly.
- **Not looked at:** whether the grooming and song under `shiu` change with what is sensed once the state has begun; what the reduced body shows of a grooming command (it keeps the number and draws nothing).
- **Open question:** [[Q016 resting state|Q016]], [[Q014 cause of runaway|Q014]].
- **Note, 2026-11-16.** The user said what it was that looked like a fly: it "was reacting the way I would've expected a fly to react, which was, kind of just sitting there, but extending its mouth when presented with sugar/food and not walking away from it, and still jumping out of the way of an incoming obstacle." Measured the same day with two scratch experiments on the bench (published graph, no preset against `settled`, two seeds, the walking drive held at 0.5; the files were not kept):
  - *On a floor of sugar (`floor-sugar`, 10 s):* under `shiu` the motor neuron of the proboscis, [[MN9]], fires at 87 Hz, the proboscis is out 99% of the time and the fly ingests (0.50 of the patch's unit). On a plain floor: 1.4 Hz, 5%, nothing. With the [[leg sugar cells]] silenced ([[LgLG3]], [[LgLG4]], [[LgAG2]]) on sugar: 1.4 Hz, 5%, nothing, the same as the plain floor to the last digit. Under `settled`: [[MN9]] silent on both floors, nothing ingested, and the fly walks 197 mm on sugar and 192 mm on the plain floor.
  - *A patch of sugar 15 mm ahead (`feed`, 20 s):* under `shiu` the fly moves 1.1 mm, never reaches the patch, and the run is the same with the patch taken away. Under `settled` it walks 390 mm and does not feed.
  - *Grooming and song* are held on in every `shiu` arm, sugar or none (grooming 0.96 to 0.98, song 0.55; song rises to 0.78 on sugar).
  - *So:* the proboscis on sugar is the sugar's doing, through the leg cells the literature names, and `settled` does not have it (entries 26 and 27: the path runs through neurons `settled` silences). The user saw a real difference, and the sentence above that what is seen is "one thing done without end" is true of the grooming and the song and not of the feeding or the leap. That the fly does not walk away from the sugar is not the sugar's doing: under `shiu` it does not walk anywhere. The reply first given to the user, that what was on the screen was mostly a fly standing still, was wrong as to the proboscis.
  - *The user, later the same day, more exactly:* under `settled` "the fly just runs forward randomly no matter what"; under `shiu` "it will jump out of the way when a looming object comes at it, but then keep moving and turning a bit, sometimes slightly extending out its mouth like a nervous tic", and "it all together feels more organic", with the caution that this may be anthropomorphising. The tic agrees with the measurement: away from sugar the proboscis command is on about 5% of the time under `shiu` and never under `settled`. The moving and turning after a leap was not measured.
  - *What it bears on:* two published responses (the leap from a loom, feeding on sugar at the legs) are specific under the published model while the brain is in its saturated state, and one of them is absent under the preset every other result uses. A next model has to keep both and lose the grooming without end. [[Q026 leg sugar goes nowhere|Q026]] has the numbers.

## 34. Correcting the weight for the dataset's higher synapse counts does not end the runaway; at the project's own ratio the network sits on its edge

2026-11-20 ([[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]). The test of hypothesis H2 of [[saturation]], written as an experiment after the sources were read.

- **Read:** the weight of 0.275 mV per contact is the published model's one free parameter ([[Shiu 2024#^c15]]), chosen so that sugar-sensing neurons at 100 Hz gave about 80% of the motor neuron's greatest firing ([[Shiu 2024#^c16]]), and that model is of FlyWire. The dataset's authors scale male connection weights to compare them with FlyWire v783: by 0.79 in the published article ([[Berg 2026#^c13]]) and by 0.581 in its preprint ([[Berg 2025#^c01]]), for the same step. The male CNS has 1.49 times the synapses of FAFB's newer synapse set ([[Scheffer 2025#^c03]]), and flies raised and prepared alike differ by up to 30% ([[Scheffer 2025#^c05]]).
- **Seen:** with the published signs, half a second after sugar has ended the network fires 839 thousand spikes a second with the weight times 0.79; 629 thousand divided by 1.49; 487 thousand times 0.581; and, divided by 1.9, this project's own ratio against the graph the weight was fitted on, 152 thousand with a spread of 188 thousand over twelve flies. The sugar pathway works at all of them ([[MN9]] at 61, 45, 41 and 29 Hz).
- **Might mean:** no ratio a source gives brings the network back to rest. The published ratios compare MaleCNS with FlyWire's newer synapse set, not with the older one the weight was fitted on, and the authors' own two versions differ by a third, so the correction the model needs is not known to better than that. The project's 1.9 puts the network at the boundary between dying out and growing, which is not a fix: which side a fly falls on then depends on the seed. H2 is part of the cause and nothing read makes it the whole.
- **Why it matters:** `settled` uses 0.2 mV "because it works" ([[limitations#^B4|limitation B4]]). Weights of 0.145 to 0.22 mV now each have a reason from the datasets, and `settled`'s lies among them. The authors' own rule for choosing the weight (80% of the motor neuron's greatest firing at 100 Hz of sugar) has not been applied to MaleCNS; it is the next arm to write.
- **Open question:** [[Q014 cause of runaway|Q014]].

## 35. Given only the nose's own spontaneous firing, the settled preset rests at a low, steady rate and the published model runs away

2026-11-20 ([[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]).

- **Read:** olfactory receptor neurons fire with no odour, at 3.44 Hz in one glomerulus ([[Kazama 2009#^c02]]) and about 2.2 Hz in another ([[Tobin 2017#^c38]]), and their projection neurons fire at 1 to 5 spikes a second because of it ([[Kazama 2009#^c01]], [[Gouwens 2009#^c11]]). The model has no such firing: its sensory neurons are silent until an experiment drives them.
- **Seen:** with every olfactory receptor neuron firing at random at 3.44 Hz and nothing else done, `settled` gives projection neurons at 0.63 Hz, local neurons of the antennal lobe at 4.7 Hz, Kenyon cells silent, descending neurons at 0.04 Hz and about 3,200 spikes a second beyond the receptor neurons' own. At 2.2 Hz, projection neurons at 0.26 Hz. The published model, given the same, goes to 1.23 million spikes a second.
- **Might mean:** this is the first state of the model that is neither silence nor saturation and that comes from something measured in the fly and not from a stimulus. It is low: the projection neurons are under the fly's range. In the fly a projection neuron receives about 75 spontaneous synaptic events a second ([[Kazama 2009#^c04]]) through a synapse that depresses when the receptor neurons fire rapidly ([[Kazama 2009#^c23]], [[Kazama 2009#^c24]]); the model's weight of 0.2 mV per contact with no depression may be too weak at rest and too strong when driven. And the nose is one sense of many: the legs, the antennae's mechanoreceptors and the eyes have resting activity of their own that no source read so far gives as a rate.
- **Why it matters:** [[Q016 resting state|Q016]] asked what a resting brain should be doing. Part of the answer is not in the brain: it is the receptors' own firing, which is a property of the fly that can be measured, cited and given to every fly alike. Whether to give the model its receptors' spontaneous rates as a declared stand-in is the user's choice ([[limitations#^B8|limitation B8]]); it is in no preset. A background forced on every neuron, which is what other users of the model have done ([[Minnick 2026#^c43]], [[An 2026#^c15]]), is a different thing: it has no counterpart in the fly and here adds 100 to 200 thousand spikes a second of its own.
- **Not looked at:** whether inhibition becomes visible on this resting state (the bitter result, the halt at food), and what a resting fly's other receptors do.
- **Open question:** [[Q016 resting state|Q016]].

## 36. The model's taste result needs glutamate to inhibit in the central brain, and does not care what it does elsewhere

2026-11-20 ([[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]). The user's hypothesis H1 of [[Q031 where glutamate excites|Q031]], that glutamate's sign differs by region and could be given by the sending neuron's group, written as arms.

- **Read:** where glutamate was applied to a fly neuron and the cell recorded, it inhibited, through a chloride channel: T4 cells of the optic lobe in the living fly ([[Groschner 2022#^c01]]) and the large lateral clock neurons of the central brain in an explant ([[McCarthy 2011#^c31]], [[McCarthy 2011#^c33]]). The output of [[L1]], the glutamate cell with most neurons in the dataset, inhibits its targets through GluClα ([[Molina-Obando 2019#^c32]]). No source read measures glutamate exciting a fly neuron. It is inferred for one pair in the optic lobe, Dm8 onto Tm5c, from the receptors Tm5c expresses ([[Karuppudurai 2014#^c13]]), and concluded for muscle ([[Sustar 2026#^c09]]). About 80% of central brain neurons carry RNA for both the inhibitory channel and an excitatory receptor ([[Eckstein 2024#^c22]]).
- **Seen:** under `settled`, bitter abolishes the proboscis motor neuron's answer to sugar (22.8 Hz to 0). Making the glutamate neurons of the nerve cord, of the ascending and descending neurons or of the motor neurons excitatory changes nothing. Making those of the optic lobes excitatory lowers the answer to sugar to 15.2 Hz and raises the network's firing eightfold with no light on the eye; bitter still abolishes it. Making those of the central brain excitatory (6,705 neurons) sends the network to 2 million spikes a second.
- **Might mean:** in the central brain the model depends on glutamate inhibiting, for stability as well as for this result, and the two recordings from the fly agree with that sign there. Elsewhere this experiment cannot tell: the taste pathway does not pass through those neurons. And in the optic lobe the sources already show both signs inside one region, inhibition at [[L1]]'s and Mi9's targets and likely excitation at Dm8's, so a sign per region would be wrong for one of them whichever is chosen. The sign goes with the receiving cell.
- **Why it matters:** it bears on the design the user proposed on 2026-11-20 (a transmitter name per group of senders, such as "glutamate-optic", each with its own sign). The mechanism fits the code as it is and is the right place for a sign that is known for a whole sending cell type, such as Dm8 if its excitation is confirmed. It cannot hold what the sources say of the optic lobe, where one region has both signs; that needs the receiving cell type, and the table it would be read from (which cell types express which glutamate receptors) is not in the vault. It also shows a second thing: [[L1]]'s sign in the model is the fly's. What stops light from the photoreceptors reaching the motion cells ([[findings#30. Light on the inner photoreceptors goes nowhere|finding 30]]) is then not the sign but that [[L1]] and its targets signal by graded voltage from a resting level ([[Molina-Obando 2019#^c04]], [[Groschner 2022#^c08]]), which a silent, spiking model has no way to do ([[limitations#^B2|B2]], [[limitations#^B8|B8]]).
- **Open question:** [[Q031 where glutamate excites|Q031]]; [[Q023 photoreceptor columns|Q023]].

## 37. The runaway is the brain's own: taking away the nerve cord does not end it, and the authors' rule for the weight gives the published weight again

2026-11-20 ([[fidelity]], section [[fidelity#24. The runaway: the loop through the nerve cord, and the authors' rule for the weight|24]]). Two of the tests [[saturation]] listed as next.

- **Seen, the cord:** with the ascending neurons silenced, or the descending neurons, or every neuron of the nerve cord, the published model on MaleCNS still goes to 1.13 to 1.20 million spikes a second after 300 ms of sugar and stays there, the central brain at 33 Hz a neuron in every arm.
- **Seen, the weight:** the authors chose the weight from one output, the proboscis motor neuron's rate at 100 Hz of sugar ([[Shiu 2024#^c16]]), which is about 67 Hz on FlyWire. On MaleCNS that rate is reached between 0.25 and 0.275 mV.
- **Might mean:** hypothesis H5 is wrong: the loop through the cord is not what sustains the activity. MaleCNS's brain alone, the part that corresponds to FlyWire, runs away under rules that leave FlyWire quiet. And H2 has to be said more carefully. By the measure the authors used, a pathway's output, MaleCNS is not a connectome with twice the input: the same weight gives nearly the same answer. By the measure of stability it needs half the weight ([[findings#34. Correcting the weight for the dataset's higher synapse counts does not end the runaway; at the project's own ratio the network sits on its edge|finding 34]]). No single weight satisfies both, which was already measured ([[fidelity]], section [[fidelity#8. Weight per contact and contact threshold|8]]) and now has its reason: the feedforward path to the motor neuron and the recurrent loops of the central brain do not scale alike between the two connectomes. What differs is then something about the recurrent connections of the brain: their signs (H1, H3), their counts (the extra contacts may not be spread evenly; a comparison by connection, not by neuron, has not been made), or cells whose restraint the model cannot express (H4).
- **Why it matters:** it takes one hypothesis off the list and points the next test at the central brain's loops: which cell classes fire first in the 100 ms it takes to saturate, and how the contact counts of the brain's recurrent connections compare with FlyWire's, type by type.
- **Open question:** [[Q014 cause of runaway|Q014]].

## 38. MaleCNS's extra contacts sit in the brain's loops more than on its paths out

2026-11-20 ([[fidelity]], section [[fidelity#25. Where MaleCNS's extra contacts are, and a correction class by class|25]]). The test [[findings#37. The runaway is the brain's own: taking away the nerve cord does not end it, and the authors' rule for the weight gives the published weight again|finding 37]] pointed to.

- **Seen:** over 99,810 matched pairs of cell types, MaleCNS's brain has 1.54 times FlyWire's contacts. It is not even. Onto the brain's motor neurons 1.37 times, from the visual projection neurons 1.25. Between central types that contact each other both ways 1.69; from a type onto itself 2.39; from and onto the local neurons of the antennal lobe about 2; from Kenyon cells and from dopamine neurons about 2.5.
- **Seen:** scaling just the outputs of those three classes to FlyWire's counts, at the published weight, halves the saturated network's firing (636 thousand spikes a second for 1.21 million) and leaves the sugar pathway at full strength. With the weight also divided by 1.54 it comes to 417 thousand. It does not come to rest.
- **Might mean:** this is why one weight cannot serve both the pathway and stability on MaleCNS: the recurrent connections carry more of the excess than the feedforward ones. Whether that is the male, the fly, or the two ways of imaging and of finding synapses, the comparison cannot say; the sources say the count depends on the method of imaging and varies from one compartment of the brain to another ([[Scheffer 2025#^c01]], [[Scheffer 2025#^c03]]). The classes with the largest excess are the ones the runaway lives in ([[saturation]], section [[saturation#3. What is known about the cause|3]]: Kenyon cells and the antennal lobe's local neurons). And it is still not the whole cause: with the counts corrected as far as a scale per class can, the antennal lobe keeps firing, which is where hypothesis H3 ([[Q012 lln1 bc sign|Q012]]) and the brakes that do not spike (H4) come in.
- **Why it matters:** a correction of counts by pair of cell types towards the connectome the weight was fitted on is a change with a reason from the data, the same for every fly, and it could be a graph policy. It would be a named variant, off by default. It needs code in the graph builder; the bench's rule is a scale for a group.
- **Not looked at:** the comparison by pair of types as a correction (only three classes were scaled); the optic lobe, where few types pass the test of equal cell numbers; FlyWire with its newer synapse set.
- **Open question:** [[Q014 cause of runaway|Q014]].

## 39. The published model runs away on FlyWire too, when the nose fires at its resting rate

2026-11-21 ([[fidelity]], section [[fidelity#26. The runaway: counts pair by pair, signs carried from FlyWire, and FlyWire with its nose firing|26]]).

- **Seen:** on FlyWire v783, the connectome the published model was made for, with its own signs and weight, driving the olfactory receptor neurons at 2.2 Hz (their resting rate in the fly, [[Tobin 2017#^c38]]) gives 474 thousand spikes a second: projection neurons at 83 Hz, local neurons of the antennal lobe at 129 Hz, Kenyon cells at 31 Hz. At 20 Hz it is 543 thousand. In the fly the projection neurons fire at 1 to 5 spikes a second at rest ([[Kazama 2009#^c01]]).
- **Seen:** it stays in about 10,500 of 138,639 neurons. On MaleCNS the same state takes the whole central brain to 33 Hz a neuron.
- **Might mean:** the runaway has two parts, and only one of them is about MaleCNS. The antennal lobe and the mushroom body saturate under the published model on any connectome as soon as their input is not silent: it was not seen in the published work because that work drives taste and mechanosensory neurons, and it agrees with the one other group that reports it ([[Minnick 2026#^c28]]: the antennal lobe of a third connectome sustains itself with no input). The record's statement that the runaway is "not a property of the published model on the connectome it was built for" was true of sugar and is not true of smell. What MaleCNS adds is the spread to the rest of the brain ([[findings#40. On MaleCNS the spread of the runaway hangs on the sign of a handful of cell types, most of them without a transmitter prediction|finding 40]]).
- **Why it matters:** the part that is in the model is the part no correction of MaleCNS can reach. It points at what the antennal lobe has in the fly and not in the model: a receptor synapse that depresses with use ([[Kazama 2009#^c23]], [[Kazama 2009#^c28]]), local neurons whose sign is in doubt ([[Q012 lln1 bc sign|Q012]]), and inhibition that does not wait for a spike. And it bears on rest: the receptor neurons' own firing cannot be given to the published model until this is dealt with ([[findings#35. Given only the nose's own spontaneous firing, the settled preset rests at a low, steady rate and the published model runs away|finding 35]]).
- **Not looked at:** whether the activity outlasts its input on FlyWire; which connections of the antennal lobe carry it there; FlyWire v630.
- **Open question:** [[Q014 cause of runaway|Q014]], [[Q012 lln1 bc sign|Q012]].

## 40. On MaleCNS the spread of the runaway hangs on the sign of a handful of cell types, most of them without a transmitter prediction

2026-11-21 ([[fidelity]], section [[fidelity#26. The runaway: counts pair by pair, signs carried from FlyWire, and FlyWire with its nose firing|26]]). Hypotheses H1, H2 and H3 of [[saturation]], tested with the cell types the two connectomes share.

- **Seen, counts:** bringing three quarters of the contacts of MaleCNS's brain to FlyWire's counts, cell type pair by cell type pair, leaves 407 thousand spikes a second after sugar has ended. Counts are not the cause by themselves.
- **Seen, signs:** the two datasets give the same sign to the matched cell types for 98.3% of their output contacts. 122 MaleCNS types excite under the published rule where FlyWire's files have the type as inhibitory. Making those inhibitory, with nothing else changed, takes the network after sugar from 1.2 million spikes a second to 45 thousand; with FlyWire's counts as well, to none, and the sugar pathway works ([[MN9]] at 57 Hz).
- **Seen, which:** of the 122, four each bring the whole runaway back when given their excitation again: [[GLNO]] (4 neurons), ALBN1 (2), AN07B004 (2) and GNG572 (3). Four more do so in half the flies. Three of the first four have no usable transmitter prediction in MaleCNS, and the published rule makes every such neuron excitatory.
- **Might mean:** this is hypothesis H1 with names. The published rule's "everything else excites" was written for a dataset in which these cells had a prediction, and they were predicted inhibitory there. On MaleCNS they have none, become excitatory, and eleven neurons are enough to carry activity from the taste pathway into the whole brain. It also says why `settled` works: it gives the unpredicted neurons no effect and makes [[GLNO]] inhibitory, found by trial ([[fidelity]], section [[fidelity#11. The model presets|11]]). FlyWire's label is not the fly: it is another prediction, for AN07B004 the two predictions disagree outright, and FlyWire's own later annotations disagree with the published model's files for three of the eight (the two motor neurons and GNG572). But for the unpredicted types it is the only evidence there is, and it is evidence for inhibition.
- **Seen, the limit:** after smell, a looming object, image motion and the walking drive in turn, the same arms still fire at 340 to 1,020 thousand spikes a second, in the antennal lobe and the mushroom body. That part is the model's ([[findings#39. The published model runs away on FlyWire too, when the nose fires at its resting rate|finding 39]]).
- **Why it matters:** a variant that gives the unpredicted cell types the sign of their FlyWire counterpart is a smaller and better founded change than `settled`'s silencing of all 3,177 unpredicted neurons, which cuts a published pathway ([[limitations#^C3|limitation C3]]). It is a candidate for a named variant, off by default, with the transmitter of each of the eight types read at a source first.
- **Open question:** [[Q014 cause of runaway|Q014]].

## 41. The neurons with no transmitter prediction are mostly inhibitory by lineage; signed that way, the whole runaway comes down to one cell type of the antennal lobe

2026-11-24 ([[fidelity]], section [[fidelity#27. The unpredicted neurons signed by their lineage, and what is then left|27]]).

- **Read:** neurons of one hemilineage mostly share one fast transmitter ([[Eckstein 2024#^c14]]).
- **Seen, the default is wrong in the worst direction:** the published rule makes every neuron without a usable prediction excitatory. Of the unpredicted neurons whose lineage has one clear transmitter, 329 of 539 unique neurons belong to GABA lineages and 57 to glutamate lineages (corrected 2026-11-30 from 331/569/61 which double-counted 30 neurons present in both `itoleeHl` and `trumanHl`); about one predicted neuron in eight is GABA. FlyWire's files say the same of the unpredicted neurons that have a counterpart there: 794 inhibitory to 602 excitatory.
- **Seen, the rule that follows:** an unpredicted neuron takes its lineage's sign; one that no lineage speaks for has no effect; counts are brought to FlyWire's per receiving cell. With that, MaleCNS under the published model answers sugar at the labellum (the proboscis motor neuron at 53 Hz, against 23 under `settled` and 67 on FlyWire), bitter stops it, and the network is silent when the sugar ends. It does this with AN07B004 left excitatory, as the dataset's ground truth has it, though that type alone could bring the runaway back at the published counts.
- **Seen, what is left:** after smell and the other senses the antennal lobe still fires without end, and making one more cell type inhibitory, the 30 local neurons [[lLN1_bc]], ends that too (545 spikes a second). That is `settled`'s one change with no source, and both datasets predict the type excitatory.
- **Seen, what it does not give back:** sugar on the legs reaches its first relays and not the proboscis, as under `settled`. It arrives only in an arm that is saturated, so whether that pathway exists in a stable network is still open ([[Q026 leg sugar goes nowhere|Q026]]).
- **Might mean:** the runaway on MaleCNS is now accounted for by three things of very different standing. The unpredicted neurons' sign has a reason from the fly. The counts have a reason from the two datasets. And the third is a single question about one cell type, where the predictions say excitatory and the network says it cannot be, at least not in a model without the antennal lobe's other restraints: the receptor synapse that depresses ([[Kazama 2009#^c23]]) and inhibition that does not wait for a spike. The saturation of the antennal lobe on FlyWire ([[findings#39. The published model runs away on FlyWire too, when the nose fires at its resting rate|finding 39]]) is very likely the same thing; it was not tested there.
- **Why it matters:** it is the shape of a variant to replace `settled`: fewer neurons silenced (about 2,600 of the 3,177, in place of all), every remaining change with a stated reason, and a stronger answer to sugar. It is not yet a preset: it does nothing for the antennal lobe without the unsourced override, and it loses nothing `settled` has only if that override is kept.
- **Open question:** [[Q012 lln1 bc sign|Q012]], [[Q014 cause of runaway|Q014]].

## 42. Where the eye's glutamate can be signed from receptors it is excitatory, and in the model it makes no difference

2026-11-24 ([[glutamate receptor calls by cell type]]; [[fidelity]], section [[fidelity#28. Glutamate by the receiving cell, in the eye|28]]). Hypothesis H2 of [[Q031 where glutamate excites|Q031]], with the data the user fetched.

- **Read from the data of [[Davis 2020]]:** of 77 profiled cell types, 66 have the inhibitory glutamate channel called on, and each of those that is a neuron has excitatory receptor genes on beside it. The transcripts give no sign for them. Ten have the channel called off, among them [[L1]], Dm9, Tm9, T1 and all the photoreceptors.
- **Seen in the connectome:** the inner photoreceptors R7 and R8 get more than half of all their input from one glutamate cell type, Dm9, which lacks the channel itself and takes glutamate from Dm8. So the first loop of colour vision in the fly, photoreceptor to Dm8 to Dm9 and back to the photoreceptor, is one the model signs inhibitory at two of its steps where the receptors say excitatory.
- **Seen in the model:** reversing those signs changes nothing at all, to the last digit. The photoreceptors fire, their histamine silences what they reach, and nothing after that fires in either arm.
- **Might mean:** the receiver-based sign is now known for a small, important set of connections, and it is the opposite of the model's there. It cannot matter until the cells of the eye have a level to rise and fall from: in the fly they are held at a resting level and signal by departures from it ([[Molina-Obando 2019#^c04]], [[Groschner 2022#^c08]]). That makes the order of the eye's work plain: graded cells with a resting level first ([[limitations#^B2|B2]], [[limitations#^B8|B8]]), and the signs of this table with them, since a resting level with the wrong sign would be worse than silence.
- **Why it matters:** it settles what the receptor data can and cannot give. A table of signs by receiving cell cannot be built for the brain from transcripts, because nearly every cell has both kinds of receptor. It can be built for the cells that lack the inhibitory channel, and that list is short and is in the eye.
- **Open question:** [[Q031 where glutamate excites|Q031]], [[Q023 photoreceptor columns|Q023]].

## 43. The antennal lobe saturates because a third of its local neurons are predicted to excite; in the fly nearly all inhibit, and the few that excite do it through electrical synapses

2026-11-24 ([[fidelity]], section [[fidelity#29. The antennal lobe: its local neurons' signs, on FlyWire and on MaleCNS|29]]). Three sources read for [[Q012 lln1 bc sign|Q012]]: [[Chou 2010]], [[Seki 2010]], [[Yaksi 2010]].

- **Read:** by staining, the large majority of the antennal lobe's local neurons are GABAergic, a few are cholinergic and a larger minority are neither ([[Chou 2010#^c04]]): of about 56 cells of one line, 42 GABA-positive and 2 cholinergic; of about 103 of another, 54 and 1 ([[Chou 2010#^c08]], [[Chou 2010#^c09]]). Of the cells of a third line, 94.5% GABA-positive and 0.8% cholinergic ([[Seki 2010#^c03]]). A large number of local neurons are glutamatergic ([[Chou 2010#^c05]]).
- **Read:** the excitatory local neurons do not excite projection neurons through chemical synapses. Blocking chemical transmission leaves the projection neuron's response to them ([[Yaksi 2010#^c21]]), a mutation of the gap-junction gene abolishes it ([[Yaksi 2010#^c28]]), and the connection is concluded to be electrical ([[Yaksi 2010#^c27]]). Their cholinergic synapses go onto inhibitory local neurons ([[Yaksi 2010#^c36]], [[Yaksi 2010#^c37]]), and a major function of theirs is concluded to be the recruiting of GABAergic inhibition ([[Yaksi 2010#^c76]]).
- **Seen:** both connectomes predict about a third of the local neurons cholinergic (137 of 420 in MaleCNS; 166 of 429 excitatory in the published model's FlyWire files, with two thirds of the local neurons' output contacts). With those signs the model's lobe saturates on FlyWire at the receptor neurons' resting rate, projection neurons at 83 Hz. With every local neuron inhibitory, on FlyWire, the projection neurons follow the drive: 0.1, 2 and 18 Hz at 2.2, 20 and 100 Hz of receptor firing.
- **Seen:** on MaleCNS, with the lineage rule and the counts, the same change leaves the lobe quiet at rest and silent after every sense. So does `settled`'s override of the one type [[lLN1_bc]], which on FlyWire is not enough.
- **Might mean:** the question of Q012 was too narrow. It is not one cell type whose sign is in doubt: it is the predicted transmitter of a whole class. About ten to thirty times more local neurons are predicted cholinergic than staining finds (a third, against one to four in a hundred). And for the few that are cholinergic, the model's rule is still wrong for their largest effect, because the excitation they give projection neurons is electrical and the model has no electrical synapses ([[limitations#^B6|B6]]), while their chemical output lands on cells that inhibit.
- **Why it matters:** it completes the account of the runaway. Its three parts are now each traced to a source or to data: the unpredicted neurons' default sign ([[findings#41. The neurons with no transmitter prediction are mostly inhibitory by lineage; signed that way, the whole runaway comes down to one cell type of the antennal lobe|finding 41]]), the contact counts ([[findings#38. MaleCNS's extra contacts sit in the brain's loops more than on its paths out|finding 38]]), and the antennal lobe's local neurons. The rule the sources support for the last is that a local neuron of the antennal lobe inhibits unless it is known to excite; it would be wrong for the one to four in a hundred that are cholinergic, whose types are not identified in the connectome.
- **Not settled:** which connectome types are the excitatory local neurons, and whether [[lLN1_bc]] is among them. What the local neurons with neither marker do: glutamate from local neurons is taken as inhibitory in a study not read here (Liu and Wilson 2013, listed and without text). And the resting rate: in every stable arm the projection neurons fire below the fly's 1 to 5 spikes a second, which points at the receptor neurons' synapse being too weak at rest in the model, or at the missing electrical coupling.
- **Open question:** [[Q012 lln1 bc sign|Q012]], [[Q014 cause of runaway|Q014]], [[Q016 resting state|Q016]].

## 44. A preset with a reason for each of its signs is as stable as the settled preset and answers sugar half as strongly; how the counts are corrected decides that answer

2026-11-24 ([[D002 the lineage preset|D002]]; [[fidelity]], section [[fidelity#30. The preset lineage|30]]).

- **Seen:** the preset `lineage` (unpredicted neurons by lineage or without effect, the antennal lobe's local neurons inhibitory, histamine inhibitory, no fast effect from the monoamines, the weight times the ratio of the two connectomes' counts) meets the same 16 of 22 expectations as `settled` on the five standing experiments, comes back to rest after every sense, and lets bitter stop the answer to sugar.
- **Seen:** its answer to sugar at the labellum is 11 Hz at the proboscis motor neuron, against 22 under `settled`. With the same signs it is 19 Hz at the published weight, 22 at `settled`'s 0.2 mV, 6 with one factor for each pair of superclasses, and 44 with the counts brought to FlyWire's pair of cell types by pair. On FlyWire the published model gives 67.
- **Seen:** the fly halts less at food under it: walking falls to 0.14 with sugar at the proboscis (0.01 under `settled`) and to 0.55 with sugar on the legs (0.19).
- **Might mean:** the signs are no longer what limits the model on MaleCNS; the strength of connections is. One factor for all contacts is the correction that can be defended and it is too blunt: the paths to motor neurons carry less of MaleCNS's excess than the brain's loops ([[findings#38. MaleCNS's extra contacts sit in the brain's loops more than on its paths out|finding 38]]), so one factor that calms the loops starves the paths. The correction by pair of cell types gives the pathway back and cannot be trusted as it stands: it turns MaleCNS's wiring into FlyWire's, and some of its scales are in the hundreds because cell types are split differently in the two datasets. And the benchmark itself is soft: the published weight was fitted to this one motor neuron on another connectome with another set of sugar cells ([[Shiu 2024#^c16]]).
- **Why it matters:** `settled`'s 0.2 mV, chosen because it works, does as well on every measure here as the weight that has a reason. That is not evidence for 0.2 mV. It says the model's one free parameter cannot be fixed from the datasets to better than about a factor of 1.5, and that what the fly does at food is inside that margin.
- **Open question:** [[Q014 cause of runaway|Q014]] for what remains of it: the correction of counts.

## 45. With cells that do not spike, light reaches the medulla, and the lamina moves as the fly's does; one rule of release for every cell leaves most of them below where their release stops

2026-11-24 ([[graded neurons]]; [[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]]). Light here is a current held on the photoreceptors, an experimenter's input.

- **Seen:** with the cells of the optic lobes marked graded, a step of light on the photoreceptors lowers L1 and L2 by 10 to 12 mV in the mean and raises Tm3 by about 1 mV, as in the fly. Mi1 does not rise and Tm1 does not fall. Under the preset as it is, nothing past the photoreceptors moves ([[findings#30. Light on the inner photoreceptors goes nowhere|finding 30]]).
- **Seen:** the result does not hang on the one number that was fitted. Halving and doubling `release_rate` gives the same pattern.
- **Seen:** the two predictions that belong to the mechanism hold. With no release at rest nothing rises with light. With L1 made excitatory, Mi1 and Tm3 fall with light.
- **Seen:** in the dark the graded cells are not at rest. With every optic lobe cell graded, L2, Mi1, Tm1 and Tm2 sit on average more than 20 mV below rest, where their release stops, and the L1 cells that have photoreceptors are held there by the photoreceptors' release at rest alone.
- **Seen:** the brain is no longer silent in the dark: the release of the graded cells at rest makes the neurons after them fire, 1.5 spikes a second for a neuron of the central brain on average.
- **Might mean:** the design's two assumptions cannot both stand. A cell that releases at the middle of its range at rest, through a connection strong enough to move its target by as much as it moves itself, uses up the target's whole range below rest before anything happens. In the fly each cell is in its working range in the dark; something sets that, cell by cell, which one rule for all does not: a resting level of its own for each cell type (one model gives L1 to L3 a leak level 30 mV above the others', [[Borst 2025#^c10]]), a release that follows change and forgets a steady level, or currents that pull a cell back ([[Borst 2025#^c12]]). The sources read give no release against voltage for any of these cells, so none of these can be set from a measurement yet.
- **Might mean:** Mi1's failure to rise is partly the same thing (the L1 cells that light reaches have nothing left to withdraw) and partly the inner photoreceptors, which reach Mi1 directly and inhibit it. It is not explained cell by cell.
- **Why it matters:** this is the first run in which light on the model's photoreceptors changes anything after them, and it shows that the sign rule and release at rest are enough for the lamina and not for the medulla. It also shows that marking only some cells graded is worse than marking none: their release at rest drives the spiking cells between them to 590,000 spikes a second in the dark.
- **Not done:** nothing was changed to make Mi1 rise. The constants are the ones written down before the run.
- **Open question:** [[Q032 where a graded cell rests|Q032]].

## 46. With every column given its photoreceptors, every L1 and L2 sits below where its release stops, and the only ones that were in range were the ones light could not reach

2026-11-24 ([[outer photoreceptors]]; [[fidelity]], section [[fidelity#33. The columns of the lamina, and the stand-in for their missing photoreceptors|33]]). The cells of the optic lobes are graded, which no preset has; light is a current held on the photoreceptors, an experimenter's input; and the missing outer photoreceptors are stood in for, which is declared in [[deviations]], section 11.

- **Seen:** the stand-in gives a column without photoreceptors what a whole column has. Its L1 sits at −36.8 mV in the dark against −39.2 in a whole column, and at −73.2 against −75.2 in light.
- **Seen:** that puts every L1 and every L2 of the eye more than 35 mV below rest in the dark. Their release stops 20 mV below rest, so in the dark they release nothing, and light, which lowers them further, changes nothing they send.
- **Seen:** before the stand-in, the L1 cells of the columns without photoreceptors were 3 mV below rest, inside their range. They were the only L1 cells that could have passed a signal on, and no light reached them. What moved Tm3 in the first run ([[findings#45. With cells that do not spike, light reaches the medulla, and the lamina moves as the fly's does; one rule of release for every cell leaves most of them below where their release stops|finding 45]]) was therefore not the pathway working in whole columns.
- **Seen:** the sign from L1 to Mi1 does work, as a steady effect. Giving the empty columns their photoreceptors lowers their L1 by 33 mV and raises their Mi1 by 6.5 mV, in the dark.
- **Seen:** light on one column moves the L1 and L2 of that column by 22 to 38 mV and those of other columns by 0.2 mV or less.
- **Seen:** Mi1 of a lit column falls by about 2 mV, in a column lit through the stand-in and in one lit through its own six photoreceptors. In the fly it rises.
- **Might mean:** the whole of the gap between the lamina moving and the medulla not moving is the working point. Six photoreceptors' release at rest is worth 35 mV on an L1 under the constants as designed, and the range below rest is 20 mV. This is the design's contradiction of finding 45, now in every column and not in half of them.
- **Might mean:** Mi1's fall in a lit column is the inner photoreceptors, which reach it directly and inhibit it under this sign rule, as in the first run's arm without release at rest. Not separated out.
- **Why it matters:** the eye can now be lit column by column and read column by column, so what is tried for the working point ([[Q032 where a graded cell rests|Q032]]) can be judged on single whole columns and not on means over cells of which half were unreachable.
- **Not done:** nothing was changed to bring the cells into range.
- **Open question:** [[Q032 where a graded cell rests|Q032]].

## 47. Adaptive graded release moves every ON and OFF visual cell in the fly's direction, at the cost of driving the dark brain to nearly a million spikes a second

2026-11-30 ([[adaptive graded release]]; [[fidelity]], section [[fidelity#34. Adaptive graded release (H2) and blowfly cartridge field potential (H5)|34]]). The cells of the optic lobes are graded, which no preset has; `"outer photoreceptors"` and (in the H5 arms) `"cartridge potential"` stand-ins are declared in [[deviations]], sections 11 and 12; light is a `+20 mV` current held from 0.6 to 1.1 s (experimenter's input).

- **Seen (H2, adaptive graded release):** giving every graded cell a single baseline time constant (`release_adapt` = 50, 100, or 250 ms; `da/dt = (u - a) / tau_adapt`) lifts L1, L2 and every medulla cell back into its release range in the dark without fitting any cell-type parameter. At light onset (`[0.62, 0.72] s`, `tau = 100 ms`), **every** recorded cell type moves in the fly's direction (`L1` −17.8 mV, `L2` −14.1 mV, `Mi1` +5.9 mV, `Tm3` +8.2 mV, `Tm1` −3.0 mV, `Tm2` −1.7 mV), and the unrecorded downstream ON and OFF pathways separate cleanly all the way to the motion detectors (`Mi4` +2.4 mV, `T4` +2.5 mV; `Mi9` −1.0 mV, `Tm9` −1.0 mV, `T5` −1.9 mV), with opposite-sign rebounds at light offset. The same sign pattern holds at 50, 100 and 250 ms. Flipping L1 to excitatory reverses `Mi1` and `Tm3` (both fall to light); setting `release_rest = 0` abolishes disinhibition.
- **Seen (H5, blowfly cartridge extracellular field potential, [[Weckstrom 2010]]):** subtracting a 30 ms, ~45° spatial mean of outer photoreceptors (`"cartridge potential"`) makes wide-field lamina responses transient (`L1` −12.4 mV peak at 60 ms, back to −1.2 mV late, +11.2 mV OFF rebound) while keeping single-column responses (`18_19`) nearly 3× deeper and sustained (−36.9 mV). Alone, H5 does **not** lift L1/L2 out of their dark floor (−36 / −64 mV), so medulla responses remain absent. Combined with H2 downstream (`100 ms`), single-column light drives strong, spatially enhanced medulla responses (`Mi1 of 18_19` +13.8 mV ON / −15.4 mV OFF; `Tm1 of 18_19` −24.7 mV ON / +25.2 mV OFF).
- **Seen (dark spiking flood under H2):** restoring `release_rest = 20 mV` (equivalent to 200 Hz spiking) to all 95,501 optic-lobe cells drives spiking `visual_projection` neurons from 3.3 Hz (fixed release) to 54.6 Hz in total darkness, the central brain from 1.45 to 9.18 Hz, and the whole network from 102,000 to 930,000 spikes/s, triggering spontaneous walking and flight-yaw commands in complete darkness and swamping the central-brain effect of wide-field light.
- **Seen (slow multi-hop dark settling):** at `tau_adapt = 100 ms`, recurrent medulla baselines are still drifting upward at 1.4 s; at 50 ms they settle around 1.0 to 1.2 s.
- **Might mean:** adaptive release (H2) directly resolves the dark release-floor contradiction of findings 45 and 46 inside the optic lobe, confirming that the MaleCNS wiring and `lineage` signs carry the full ON (`L1 -> Mi1/Tm3/Mi4 -> T4`) and OFF (`L2/L3 -> Tm1/Tm2/Mi9/Tm9 -> T5`) polarity separation once cells can signal both increments and decrements. At the same time, giving every optic-lobe cell — including lobula/lobula-plate outputs onto spiking projection neurons — the same 200 Hz-equivalent tonic dark release floods the spiking brain. In the fly, visual projection neurons do not receive 200 Hz of tonic drive in darkness, and many deeper optic-lobe cell types either rest near low/zero release (rectifying ON/OFF signals) or spike rather than releasing tonically.
- **Why it matters:** for the first time in the project, light on the photoreceptors drives the entire early visual circuit (`R1-R6 -> L1/L2/L3 -> Mi1/Tm3/Tm1/Tm2/Mi4/Mi9/Tm9 -> T4/T5`) with the fly's ON and OFF polarities, and spatial contrast enhancement via extracellular pooling is demonstrable column by column. Yet the dark spiking flood shows why neither H2 nor graded optic lobes belong in a preset yet: the interface between graded optic-lobe cells and spiking visual projection neurons, together with `release_rest` / `release_rate` and which deeper optic-lobe types are truly tonic vs rectifying/spiking, must be settled first.
- **Not done:** no constant was tuned to suppress dark spiking; both mechanisms remain opt-in and off in every preset.
- **Open question:** [[Q032 where a graded cell rests|Q032]].

## 48. Half-wave rectifying medulla and lobula graded outputs cuts the dark spiking flood by 120× while preserving ON/OFF pathways and testing Q031 excitatory glutamate

2026-11-30 ([[rectified graded release]]; [[fidelity]], section [[fidelity#35. Rectified graded release in the optic lobe and Q031 excitatory glutamate|35]]). Opt-in `graded_rectified` + `release_adapt = 100 ms` with `"outer photoreceptors"` (and `"cartridge potential"` in the H5 arms); light is a `+20 mV` current from `0.6` to `1.1 s` (experimenter's input). Off in every preset.

- **Read:** in the fly, photoreceptors, `L1`–`L3`, and `Mi9` release tonically/linearly in darkness ([[Juusola 1995a#^c54]], [[Dau 2016#^c28]], [[Yang 2016#^c37]], [[Clark 2011#^c13]], [[Clark 2011#^c14]], [[Groschner 2022#^c08]], [[Fendl 2020#^c29]]), whereas medulla interneurons (`Mi1`, `Tm3`, `Tm1`, `Tm2`) strongly half-wave rectify where voltage becomes presynaptic calcium ([[Yang 2016#^c39]], [[Yang 2016#^c40]], [[Yang 2016#^c41]], [[Yang 2016#^c44]], [[Yang 2016#^c48]]; [[Currier 2023#^c65]]; [[Borst 2025#^c09]], [[Borst 2025#^c10]]).
- **Seen (cause of Finding 47 and resolution):** connectome DC arithmetic shows that the dark flood of [[findings#47. Adaptive graded release moves every ON and OFF visual cell in the fly's direction, at the cost of driving the dark brain to nearly a million spikes a second|finding 47]] comes from deeper medulla/lobula outputs (`T4a`–`T4d`, `T5a`–`T5d`, `T2`/`T2a`, `T3`, `Tm3`, `Tm4`, `Tm5Y`) releasing tonically onto spiking VPNs (`6,059` spiking neurons > +7 mV in dark, max +4,783 mV). Uniformly lowering `release_rest` to 5 mV leaves `3,366` spiking neurons > +7 mV and drives dark VPNs at `6.66 Hz` (`HSN` 235 Hz, `LPLC2` 95 Hz; `175,120 spikes/s`) while weakening ON/OFF responses 2–3×. Restricting tonic release to photoreceptors, `L1`–`L3`, and `Mi9` (`13,200` cells) and half-wave rectifying all other `ol_intrinsic` cells (`82,301` cells, `rest = 0` at their adapted baseline) cuts dark `visual_projection` firing **123.6×** (`54.6` to `0.442 Hz`), `cb_intrinsic` **81.2×** (`9.18` to `0.113 Hz`), and whole-brain spiking **81.6×** (`930,480` to `11,400 spikes/s`), with `HSN`, `LPLC2`, `LC4`, and `LC10a` at `0.0 Hz` in the dark onset window.
- **Seen (ON/OFF pathways & controls):** every recorded type (`L1`, `L2`, `Mi1`, `Tm3`, `Tm1`, `Tm2`) and downstream `L3`, `L5`, `Mi4`, `Mi9`, `Tm9`, `T4`, `T5` keeps its exact fly ON/OFF polarity (`Tm1` ON drop grows 75%, −5.29 vs −3.01 mV); single-column H5 contrast enhancement holds (`Mi1 of 18_19` +10.25 vs +1.32 mV wide-field; `Tm1 of 18_19` −19.15 vs −3.51 mV); and the paired `L1 excitatory` control cleanly inverts `Mi1` (−6.20 mV), `Tm3` (−7.69 mV), `L5` (−9.23 mV), and abolishes `T4` ON depolarisation (−0.09 mV).
- **Seen (spiking VPN response latency & residual dark oscillation):** inside `[0.62, 0.72] s`, `visual_projection` rose only `+0.049 Hz` (`0.442` to `0.491 Hz`, missing the +0.5 Hz expectation for that window). The multi-hop graded cascade reaches spiking VPNs at `0.80–0.88 s` (200–280 ms after onset), where `visual_projection` rises `+0.51 Hz` above dark and `LC4` jumps to `18.3 Hz` (A1), `31.3 Hz` (Q031), and `84.1 Hz` (A2). In darkness, a mild ~12–15 Hz ripple (±1.5 mV in `T4`/`T5`, brief bursts in `VS`/`H2`/`HSN`) persists from the ~20 tonic-driven VPNs and recurrent loops (`L2`/`Tm1`/`Tm2` also drift slowly through 1.4 s).
- **Seen (Q031 optic-lobe excitatory glutamate on live pathways):** applying the receptor calls of [[Davis 2020]] (`L1`, `Dm9`, `Tm9`, `T1`, `R1-R6`, `R7*`, `R8*`) plus `Tm5c` ([[Karuppudurai 2014#^c13]]) on top of live ON/OFF pathways lowers dark whole-brain firing by another 26% (`8,400` vs `11,400 spikes/s`; VPNs `0.337` vs `0.442 Hz`), strengthens ON hyperpolarisation in `Tm9` (peak −2.38 vs −1.50 mV) and `T5` (peak −3.31 vs −1.76 mV), enlarges `Tm5c` OFF rebound 2.9× (+3.13 vs +1.08 mV), sustains `Dm9` OFF depolarisation (+14 to +21 mV), and leaves `L1`/`Mi1`/`Tm3` intact. This is the first test where [[Q031 where glutamate excites|Q031]]'s optic-lobe receptor calls act on active visual cells (compare [[findings#42. Where the eye's glutamate can be signed from receptors it is excitatory, and in the model it makes no difference|finding 42]], where every cell was silent).
- **Why it matters:** the dark spiking flood that blocked connecting the simulated eye to a graded optic lobe is resolved without tuning any parameter, directly from the biological distinction between tonic early cells (`PR`, `L1`–`L3`, `Mi9`) and half-wave rectified medulla/lobula outputs. Connecting the real eye geometry ([[Zhao 2025]]) and photoreceptor phototransduction ([[Q023 photoreceptor columns|Q023]], steps 1, 5, 6) can now be tested on a quiet brain whose ON and OFF pathways are alive.
- **Not done:** no default or preset was changed; whether the residual ~12–15 Hz dark ripple comes from missing reversal-potential voltage bounds (H4) or from the remaining 20 tonic-driven VPNs was not yet separated.
- **Open questions:** [[Q032 where a graded cell rests|Q032]], [[Q031 where glutamate excites|Q031]], [[Q023 photoreceptor columns|Q023]].

## 49. Real Zhao 2025 eye optics and graded phototransduction drive the optic lobe and lobula plate from a striped drum without runaway, but direction selectivity does not yet emerge from uniform-tau additive graded cells

2026-11-30 ([[eye geometry and phototransduction]]; [[fidelity]], section [[fidelity#36. Seeing through the eye: Zhao 2025 optics and graded phototransduction in a striped drum|36]]). Tethered fly viewing a rotating or stationary striped drum (`turn.json`, `2.0 s`, 2 seeds) through photoreceptors alone (all geometry-measured visual features switched off), using `Zhao 2025` measured ommatidial optics, `5.7°` Gaussian acceptance blur (`Behnia 2014#^c50`), graded phototransduction (`Dau 2016#^c07`, `Juusola 2001#^c05`), `"outer photoreceptors"`, `release_adapt = 100 ms`, and rectified medulla/lobula graded release (`graded_rectified`). All opt-in and off in every preset.

- **Verified from MaleCNS anatomy (`Mi9 -> Mi4` on `T4a`–`T4d`):** on both MaleCNS medullas, `+(hex1 + hex2)` points dorsal (`T4c` `+2.68`/`+2.84`, `T4d` `−3.08`/`−3.15`) and `+(hex1 - hex2)` points anterior (`T4a` front-to-back `−1.72`/`−1.80`, `T4b` back-to-front `+1.89`/`+1.94`), confirming that `Eyes::new`'s earlier guessed front sign was right and identifying the exact chiasm horizontal reflection against [[Zhao 2025]]'s lens coordinates ([[Zhao 2025#^c16]]).
- **Seen (world light reaches the visual system without runaway):** unlike the spiking `intact` baseline (`HS = H2 = VS = 0.00 Hz`, `visual_projection = 0.016 Hz`), real optics + graded phototransduction depolarise `R1-R6` to `+17.45 mV`, hyperpolarise `L1` (`−43.2 mV`) and `L2` (`−52.3 mV`), and drive motion-dependent firing above the stationary drum in `HS` (`5.9 -> 7.3–9.8 Hz` L, `6.4 -> 9.9–10.1 Hz` R), `H2_R` (`21.8 -> 27.0 Hz`), `VS` (`23.1 -> 27.1 Hz` L, `30.5 -> 36.4 Hz` R), and `visual_projection` (`0.436 -> 0.509 Hz`), while whole-brain spiking stays quiet (`24,857 spikes/s` vs `130,583` in spiking `intact`). Adding `5.7°` Gaussian acceptance blur reduces high-frequency edge flicker relative to 1-ray pinhole (`visual_projection` `0.509` vs `0.603 Hz`, `spikes` `24,857` vs `27,833`).
- **Seen (no robust direction selectivity or optomotor turning yet; 3 of 9 expectations met):** comparing left-turning (`+1 rad/s`) vs right-turning (`−1 rad/s`) drums produces negligible mean voltage separation in `T4a_L` (`−6.24` vs `−6.22 mV`), `T4a_R` (`−8.94` vs `−8.94 mV`), and `T4b_R` (`−11.48` vs `−11.48 mV`), a tiny `+0.11 mV` shift in `T4b_L` (`−8.21` vs `−8.32 mV`), a `+3.25 Hz` (`+6.25 Hz` post-transient) lean in `H2_R` within 2-seed variance, an inverted `HS_L` (`7.33` vs `9.75 Hz`), and no optomotor following (`turn_gain = −0.021`). Reversing glutamate onto `Mi1`/`Tm2`/`T4`/`T5` (`q031_left/right`) depolarises `Mi1` (`−20.3 -> +13.6 mV`) and `T4` (`+1.6…+4.0 mV`) and doubles `HS_R` (`23.2 Hz`), but worsens directional selectivity (`H2_R` inverts), confirming `L1 -> Mi1` and `Mi9 -> T4` inhibition must stay inhibitory.
- **Might mean:** two specific biophysical properties missing from the current model directly prevent `T4`/`T5` elementary motion detection even with exact connectome wiring and real eye optics: (1) **uniform time constants** (`tau_membrane = 20 ms`, `release_adapt = 100 ms`; [[limitations#^B1|limitation B1]]) give the fast central arms (`Mi1`/`Tm3`, `Tm1`/`Tm2`) and slow flanking arms (`Mi4`/`Mi9`, `L3`/`Tm9`/`CT1`) identical temporal filtering rather than the ~50–150 ms fast/slow delay asymmetry measured in the fly ([[Behnia 2014]], [[Gruntman 2018]], [[Arenz 2017]]); (2) **additive current synapses** ([[limitations#^B4|B4]], [[limitations#^B12|B12]]) lack multiplicative/shunting conductance division at `T4`/`T5` (`Mi9` leading and `Mi4` trailing shunting inhibition; [[Gruntman 2018]], [[Groschner 2022]]), so the time-averaged voltage sum over a periodic grating is mathematically direction-blind and only weak output rectification remains.
- **Why it matters:** the end-to-end world -> optics -> phototransduction -> lamina -> medulla -> lobula plate -> spiking brain pipeline now runs stably and deterministically on MaleCNS without a single geometry-measured visual cheat, and pins down the exact next biophysical step required for emergent motion vision: cell-type-specific membrane/synaptic kinetics and conductance-based shunting inhibition at `T4`/`T5`.
- **Not done:** no parameter was tuned to force direction selectivity or turning; measured optics, acceptance blur, and phototransduction all remain opt-in and off in every preset.
- **Open questions:** [[Q023 photoreceptor columns|Q023]], [[Q032 where a graded cell rests|Q032]], [[Q031 where glutamate excites|Q031]].

## 50. Conductance-based shunting bounds optic-lobe voltages and eliminates the ~12–15 Hz dark ripple, while emergent direction selectivity remains below 0.1 mV

2026-12-01 ([[shunting and cell kinetics]]; [[fidelity]], section [[fidelity#37. Per-neuron membrane kinetics and conductance-based shunting on MaleCNS|37]]). Opt-in per-neuron `tau_membrane` and conductance-based shunting (`e_exc`, `e_inh`) tested in `emergent-direction-selectivity.json` (`turn.json`, `2.0 s`, seed 0, photoreceptors alone) and in `escape.json`/`feed.json` under `lineage`.

- **Seen (conductance bounds resolve [[Q032 where a graded cell rests|Q032]] H4 and the ~12–15 Hz dark ripple of [[findings#48. Half-wave rectifying medulla and lobula graded outputs cuts the dark spiking flood by 120× while preserving ON/OFF pathways and testing Q031 excitatory glutamate|finding 48]]):** applying `e_exc = +44 mV, e_inh = -20 mV` across `ol_intrinsic` (`-6 mV` on `T4`/`T5`) moves `L1` and `L2` from unphysiological `−43.2` / `−52.3 mV` to `−13.4` / `−13.6 mV`, collapses `L2`'s `±4.43 mV` oscillation to `±0.0098 mV` (`450×`), collapses `T4a_L` SD from `±1.28` to `±0.031 mV`, and halves whole-brain spiking (`25,326` to `11,878 spikes/s`). However, at the additive-calibrated `release_rate = 10 Hz/mV`, the 6 outer photoreceptors' tonic resting conductance (`~42 mV` against `e_inh = −20 mV`) puts `L1`/`L2` at `G_tot ≈ 3.1`, attenuating their contrast gain by `1/G_tot² ≈ 1/10` and silencing post-transient `HS`/`H2` (`0.00 Hz`).
- **Seen (`T4`/`T5` shunting + slow flanking `tau_m = 100 ms`, `0 of 5` quantitative expectations met):** restricting [[Groschner 2022#^c19]] shunting (`+44` / `−6 mV`) to `T4`/`T5` preserves `L1`/`L2` contrast gain, bounds `T4`/`T5` within `[−6, +44] mV`, cuts `H2`/`VS` noise `4–10×`, and nudges 3 of 4 `T4` groups (`T4a_L`, `T4b_L`, `T4b_R`) in the preferred direction (`+0.014` to `+0.077 mV` post-transient, with `H2_L` `2.0×` higher for its preferred direction, `4.29` vs `2.14 Hz`), but falls well short of the `0.1 mV` / `0.5 Hz` thresholds and shows no consistent optomotor following.
- **Seen (full-world stability under `lineage`):** replacing geometry-measured visual injection with photoreceptor vision (`vision` preset: `lineage` + `Zhao 2025` optics + `5.7°` blur + `"outer photoreceptors"` + `"phototransduction"` + graded/rectified optic lobe + slow flanking `tau_m` + `T4`/`T5` shunting) drops whole-brain firing `39–56×` in `escape` (`715,134` to `12,794 spikes/s`) and `feed` (`717,690` to `18,319 spikes/s`), eliminates the spurious standing `act:land = 1.00` ([[limitations#^D4|D4]], [[limitations#^C6|C6]]), keeps `leaps = 0` without a loom, and allows feeding (`MN9 = 2.00 Hz`, `time_on_food = 0.84 s`).
- **Might mean:** two concrete biophysical reasons explain why emergent direction selectivity is still weak (`< 0.1 mV`): (1) applying uniform `release_adapt = 100 ms` to the sustained flanking cells (`L3`, `Mi4`, `Mi9`, `Tm9`) adds `+40°` high-pass phase lead at the drum's `1.91 Hz` stripe frequency that cancels most of the `−50°` low-pass phase lag of `tau_m = 100 ms` (in the fly, `L3`, `Mi4`, `Mi9`, `Tm9` are sustained low-pass, whereas `L1`, `L2`, `Mi1`, `Tm3` are transient band-pass; [[Behnia 2014]], [[Gruntman 2018]], [[Borst 2025]]); (2) `L1`/`L2` synaptic gain under conductance shunting requires either per-cell-type sustained vs transient adaptation or conductance-appropriate `L1`/`L2` synaptic gain (`Juusola 1995a#^c45`: `4–13×` gain at the first synapse, not `1×`).
- **Why it matters:** per-neuron `tau_membrane` and conductance-based shunting are now Brian2-verified kernel primitives, H4 is confirmed as the cause of the dark ~12–15 Hz ripple, and the desktop app now defaults (at the user's request) to the `vision` preset so world light through the simulated eyes actually drives the fly's brain without saturating it.
- **Not done:** no constant was tuned to force direction selectivity; per-cell-type `release_adapt` (sustained flanking cells without fast high-pass adaptation) and first-synapse conductance gain remain open next experiments.
- **Open questions:** [[Q023 photoreceptor columns|Q023]], [[Q032 where a graded cell rests|Q032]].

## 51. Lamina-only high-pass filtering silences spurious motor bursts while revealing how tonic L1 inhibition pins rectified Mi1 and Mi4 below threshold

2026-12-01 ([[shunting and cell kinetics]], section [[shunting and cell kinetics#9. Per-neuron release adaptation and graded stepping speed|9]]; [[fidelity]], section [[fidelity#38. Per-neuron release adaptation, sustained flankers, and graded cascade gain|38]]). Opt-in per-neuron `release_adapt` tested in `sustained-flankers-motion.json` (`vision` base, `turn.json`, `2.0 s`, seed 0) and two follow-up diagnostics (`sustained-alive-mi4` and `graded-gain-shunt`).

- **Seen ([[Borst 2025#^c42]]–[[Borst 2025#^c43]] lamina-only high-pass):** setting `model.release_adapt = 0 ms` (so photoreceptors, `L3`, and all medulla/lobula cells are sustained) and giving `release_adapt = 100` or `50 ms` only to `L1`/`L2`/`L4`/`L5` eliminated every spurious motor burst (`leaps`, `act:takeoff`, `act:jump`, `act:abdomen_bend`, `act:song.pulse`, `act:proboscis_extend` all dropped to `0.000`), cut whole-brain firing to `9,656–10,062 spikes/s`, lifted `T5` into positive voltages (`+0.47` to `+0.96 mV`), and nudged `HS_L` (`85.5` vs `85.2 Hz`; `86.3` vs `85.8 Hz` at `50 ms`) and `HS_R` (`95.3` vs `94.7 Hz`; `94.8` vs `94.3 Hz`) in the preferred direction (`0 of 6` quantitative expectations met).
- **Seen (why `T4` stayed silent when `Mi1`/`Mi4` did not adapt):** tonic inhibitory `L1` (`80` resting steps of glutamate) hyperpolarised non-adapting `Mi1` to `−19.0 mV` and `Mi4` to `−10.7 mV` (or `−8.78` / `−5.92 mV` under whole-OL shunting), well below their `0 mV` half-wave rectification threshold (`release = 0`), starving `T4` of both central ON excitation (`Mi1`) and trailing-edge GABA shunting (`Mi4`).
- **Seen (live tonic `Mi4` + higher global `release_rate`):** keeping `Mi4`/`CT1`/`C3` tonic and sustained (`0 ms`, `tau_m = 100 ms`) with `50 ms` adaptation on transient central cells (`tonic_mi4_50ms`) gave `0` spurious leaps and leaned `T4a_L`, `T4b_L`, `T5a_L` (`+0.074 mV`), `T5b_L`, and `HS_L` in the preferred direction. Raising the unmeasured global `release_rate` from `10` to `25 Hz/mV` (`T4`/`T5` shunting only) drove **all four horizontal LPTC groups higher in their biological preferred direction** (`HS_L` `16.8` vs `16.2 Hz`; `HS_R` `30.2` vs `15.7 Hz`; `H2_L` `10.5` vs `8.00 Hz`; `H2_R` `5.00` vs `2.00 Hz`) and pushed `T5a_R`/`T5b_R` past `+0.12–0.14 mV` — while blowing additive `L1` up to `−158 mV` (`194k spikes/s`). Adding whole-OL shunting at `25 Hz/mV` bounded `L1` (`−17.6 mV`) and kept spikes quiet (`12.9k/s`) with `HS_L`/`HS_R` still preferring front-to-back motion, but `80` resting steps of tonic inhibition from `Mi4`/`CT1`/`C3`/`Mi9` against `0`-step rectified `Mi1`/`Tm3` pinned `T4` near `e_inh = −6 mV` (`−4.18` to `−4.44 mV`).
- **Might mean:** the missing biophysical ingredient is the per-cell-type leak/resting potential offset of [[Borst 2025#^c10]] (`E_leak = −20 mV` in `L1`–`L3` vs `−50 mV` elsewhere, with a shared release threshold at `−50 mV`, [[Borst 2025#^c09]]): in the real fly, ambient photoreceptor histamine pulls `L1`–`L3` down near their release threshold rather than flooding `Mi1`/`Mi4` with 80 tonic steps of inhibition, so `Mi1`/`Tm3`/`Mi4` sit near `0 mV` without needing fast adaptation just to escape artificial dark inhibition, and `Mi4` does not pin `T4` at `e_inh`.
- **Why it matters:** per-neuron `release_adapt` is now Brian2-verified (`graded-per-neuron-adapt`, `< 1e-9 mV`), graded vision runs `2.63×` faster (`58.1 s -> 22.1 s` per sim-s on `vision`), and the experiments isolate the exact resting-point asymmetry (`E_leak` / tonic vs rectified balance) blocking clean multi-mV direction selectivity in `T4`/`T5`.
- **Not done:** no constant was tuned to force direction selectivity; `vision.json` was left unchanged pending a principled test of per-cell-type `E_leak` offsets ([[Borst 2025#^c10]]).
- **Open questions:** [[Q023 photoreceptor columns|Q023]], [[Q032 where a graded cell rests|Q032]].

## 52. Borst 2025 lamina leak potential (+30 mV on L1–L3) drives Mi9 and Tm9 without spurious motor bursts, while unscaled wide-field optic-lobe inhibitors crush medulla and T4/T5 cells

2026-12-01 ([[shunting and cell kinetics]], section [[shunting and cell kinetics#10. Per-neuron leak reversal potential|10]]; [[fidelity]], section [[fidelity#39. Per-neuron leak potential (Borst 2025) and wide-field optic-lobe fan-in on MaleCNS|39]]). Opt-in per-neuron leak reversal potential (`Fly::set_v_leak`, `Variant::v_leak`) verified against Brian2 (`graded-v-leak`, `< 1e-9 mV`) and tested on MaleCNS in `lamina-leak-potential.json` (`turn.json`, `2.0 s`, seed 0, photoreceptors only) plus two follow-up diagnostics (`diag-borst-operating-point` and `diag-widefield-voltages`).

- **Seen (pure [[Borst 2025]] resting architecture at `release_rate = 10`):** giving `L1`–`L3` `v_leak = +30 mV` (`E_leak = −20 mV` vs `−50 mV` elsewhere, [[Borst 2025#^c10]]), half-wave rectifying every `ol_intrinsic` cell at `u = 0 mV` ([[Borst 2025#^c09]]) with zero synthetic `release_adapt` and `release_rest = 0 mV`, and applying whole-`ol_intrinsic` conductance shunting (`+44 / −20 mV`, `−6 mV` on `T4`/`T5`) eliminated every spurious motor burst (`leaps`, `takeoff`, `jump`, `abdomen_bend`, `proboscis_extend`, `song.pulse` all `0.000`), halved whole-brain firing (`7,592` vs `14,050 spikes/s` in `vision`), lifted `L1`/`L2`/`L3` above `0 mV` (`+0.91 / +0.085 / +13.0 mV` vs `−37.0 / −43.1 / −4.64 mV`), and naturally depolarised `Mi9` (`+1.78 mV`) and `Tm9` (`+0.634 mV`) via `L3` without tonic medulla release. However, `Mi1` (`−1.50 mV`), `Tm3` (`−1.99 mV`), `Tm1` (`−2.15 mV`), `T4` (`−1.38` to `−1.67 mV`), and `T5` (`−1.68` to `−1.98 mV`) all sat below `0 mV` and `HS` was silent (`0 Hz`; `0 of 6` expectations met).
- **Seen (two exact connectome bottlenecks):**
  1. **Photoreceptor-to-lamina fan-in mismatch:** under uniform synaptic weights (`weight = 0.16748`), `R1-R6` makes ~`135–145` histaminergic contacts onto `L1`/`L2` (4× its ~`34` contacts onto `L3`). Raising `release_rate` from `10` to `25–40 Hz/mV` slammed `L1`/`L2` to `−8.3` / `−11.9 mV`, switching off `L2`'s cholinergic drive onto `Tm1`/`Tm2`/`Tm4`/`L5`.
  2. **Unscaled wide-field / multi-columnar inhibitors (the smoking gun):** holding `L1`/`L2`/`L3` in their positive biological operating range (`+6.56 / +4.69 / +5.07 mV`, via `L1`/`L2` input gain `0.25`) still left `Mi1` (`−7.61 mV`), `Tm1` (`−2.82 mV`), `T4a` (`−2.48 mV`), and `T5a` (`−2.82 mV`) negative. Measuring the wide-field inhibitory optic-lobe cells exposed why: in a single-compartment point-neuron model with uniform leak conductance (`G_leak = 1`, [[limitations#^B3|B3]], [[limitations#^B4|B4]]), multi-columnar and pan-retinal inhibitory interneurons integrate excitatory contacts across dozens to 800 columns simultaneously (`CT1`: 1 cell/side, `77,156` excitatory contacts -> **`+17.7 mV`**; `Dm4`: 51 cells, `354` -> **`+11.2 mV`**; `Dm12`: 139 cells, `335` -> **`+10.9 mV`**; `Dm17`: 4 cells, `6,430` -> **`+9.92 mV`**; `Dm6`: 33 cells, `2,456` -> **`+6.47 mV`**; `Dm15`: 243 cells, `124` -> **`+5.24 mV`**; `Pm2b`: 59 cells, `3,567` -> **`+3.45 mV`**; `Pm2a`: 110 cells, `2,452` -> **`+2.95 mV`**), whereas columnar cells receive only `122–130` excitatory contacts. Those saturated wide-field GABA/glutamate inhibitors then dump full-strength inhibition onto every columnar medulla cell and onto `T4`/`T5` (`CT1 -> T4a/T5a`, `Pm2a/b -> Mi1/Tm1`, `Dm6/12/15 -> L2/L3/Tm1/Tm2`), crushing the entire motion pathway below threshold.
- **Might mean:** a whole-eye single-compartment graded optic lobe with uniform synaptic weights and uniform leak conductance cannot match [[Borst 2025]] or [[Lappalainen 2024]] without accounting for two real biophysical properties of wide-field optic-lobe neurons: (1) passive membrane area scaling (`G_leak ∝ A`, `C_m ∝ A`, keeping `tau_m` fixed while scaling input resistance `R_in = 1/G_leak` inversely with dendritic surface area / synaptic fan-in, absorbed by per-type input gains in [[Borst 2025#^c08]]); and (2) electrotonic compartmentalisation of pan-retinal amacrine cells such as `CT1`, whose ~800 columnar terminals act as electrically independent local compartments rather than one global summing node ([[Lappalainen 2024#^c03]], [[Lappalainen 2024#^c55]], [[Lappalainen 2024#^c70]]).
- **Why it matters:** per-neuron `v_leak` is now a Brian2-verified kernel primitive, and this experiment pinpoints the exact structural reason why the whole-eye MaleCNS optic lobe under uniform leak collapses under wide-field inhibition — giving a concrete, falsifiable biophysical target for the next task rather than tuning synaptic weights by hand.
- **Not done:** no parameter was tuned to force `T4`/`T5` firing or direction selectivity; `v_leak` remains opt-in and `vision.json` was left unchanged.
- **Open questions:** [[Q023 photoreceptor columns|Q023]], [[Q032 where a graded cell rests|Q032]].
