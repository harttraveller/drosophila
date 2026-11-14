# Findings

Things noticed about how the model behaves that are interesting or may be useful, with what each might mean and how to test it. This is the notebook; `fidelity.md` holds the measurements and their tables. Newest at the bottom. Add to it whenever a run shows something worth a second look, whether or not it was the point of the run.

Each entry says what was **seen**, what it **might mean**, and a **test**. Articles are cited as (Author Year) and listed in full, with what was checked, in `references.md`. "From memory" marks a statement about the fly that has not been checked at a source. Unless stated, results are for the `settled` preset on MaleCNS.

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

---

## 1. Sweet taste is not the strongest single input to feeding

2026-11-13, from the input-output atlas (`fidelity.md`, section 14).

- **Seen:** each sensory cell type on one side was driven alone and the feeding motor neuron MN9 was read. The sweet cells (LB3c right) rank eleventh of 23 inputs that reach the left MN9, at 20 Hz. First is LB3d, which the typing calls the high-salt taste cells, at 90 Hz. In `fidelity.md`, section 16, high salt on the proboscis gives a stronger proboscis extension than sugar (0.94 against 0.76) and also stops a walking fly.
- **Might mean:**
  - The label is an approximation. MaleCNS does not say what a taste cell detects. "High salt" for LB3d comes from matching cell types to FlyWire's annotation (`reference-review.md`, section 3.3). Entry 2 is evidence that the same cells counted as "sugar" in the published work.
  - Or the model is missing what makes high salt aversive. In the fly, low salt is attractive and high salt is avoided, through different taste neurons (Zhang, Ni and Montell 2013). A model with one kind of fast connection and guessed signs may get that competition wrong.
- **The user's framing (2026-11-14):** assume both are wrong. The project's aim is an environment in which typing and model can both be moved towards the fly, by designed experiments and by selection.
- **What it does not mean:** that salt is a punishment signal in this model. The atlas measures how strongly an input moves an output, not whether the fly likes it. Here it moves the feeding output, which is the opposite of avoidance.
- **Why it matters for the search:** a search rewarded for making MN9 fire would find these cells before the sweet ones.
- **Test:** drive LB3d and LB3c together at graded strengths and see whether LB3d ever reduces MN9, as the fly's high-salt cells would. Check the typing of LB3d against a source that recorded from these cells.

## 2. The published "sugar" neurons are a mixture

2026-11-13, from the reference review (`reference-review/A-models-and-data.md`).

- **Seen:** the 21 neurons the authors drive as "sugar" are, by today's typing in FlyWire, 9 sugar cells, 5 high-salt cells, 4 "putative attractive" cells and 2 sugar and low-salt cells; one is no longer in the table.
- **Might mean:** the published sugar result, which the kernel reproduces, is partly a result about cells now typed as high-salt. With entry 1, this suggests those cells drive feeding in the model on both connectomes.
- **Test:** on FlyWire v630, drive the 9 and the 5 separately and compare MN9.

## 3. The sugar response comes out on one side

2026-11-13 (`fidelity.md`, sections 4 and 13).

- **Seen:** sweet neurons on both sides drive the left MN9 at 43 Hz and the right MN9 not at all. An independent project reports the same on MaleCNS.
- **Might mean:** an asymmetry in this one animal's reconstruction, or in which neurons were typed. A fly extends its proboscis straight.
- **Test:** compare the input contacts of the two MN9 neurons, type by type.

## 4. The steering neurons are biased to the left

2026-11-13 (`fidelity.md`, section 15).

- **Seen:** the same current on the motion-sensitive cells of both eyes gives 100 Hz in the left DNa02 and 82 Hz in the right. The driven cells are equal in number or slightly more numerous on the right.
- **Might mean:** the bias is in the wiring of this animal, or in its reconstruction. The turn decoder's baseline exists to remove it.
- **Test:** the same on FlyWire, which is a different animal.

## 5. Wind and tilt give grooming and backing up, not balance

2026-11-13 and 2026-11-14 (`fidelity.md`, sections 15 and 16).

- **Seen:** driving the wind and gravity cells of both antennae switches on antennal grooming and head grooming, fires the landing neurons, and gives a backwards walking command of -0.15. Nothing that would correct a tilt.
- **Might mean:** these cells are one population in the annotation (475 cells called wind and gravity) and the harness drives them all alike. In the fly, different cells of this organ answer wind, gravity and sound, and touching the antenna is what starts grooming.
- **The stop is what the fly does when it grooms.** In the fly, grooming commands recruit ascending "Brake" neurons that stop walking and steady the standing legs; the command neurons for head grooming (the DNg12 types) are their main input at the front legs (Sapkal et al. 2024, full text). In the model under this stimulus the DNg12 types fire at 60 Hz, the Brake neurons (AN19A018) rise from 3 to 10 Hz, and the walking neurons fall silent (`fidelity.md`, section 16).
- **Test:** split the population by the subtypes in the neuron table's `synonyms` and drive each alone.

## 6. Feeding stops walking

2026-11-14 (`fidelity.md`, section 16).

- **Seen:** with the walking neurons held on, sugar on the proboscis takes the forward command from 0.52 to 0.01. The walking neurons themselves fall from about 22 and 12 Hz to under 2 Hz, although their current is still on. When the sugar is removed the fly walks again. On a rewired graph sugar changes nothing (0.78 before, 0.79 during).
- **This reproduces a published result.** Sapkal et al. (2024, full text read) ran the same kind of model on the FlyWire brain: sugar taste neurons driven together with walking neurons, reading the same two descending types (their oDN1 and BDN2, MaleCNS's DNg97 and DNg100). They found both "tightly regulated" by the balance of walking and feeding drive, and that silencing one GABAergic neuron, Foxglove, releases them. In flies, Foxglove and a second neuron, Bluebell, are recruited to halt during feeding, and silencing them does not affect proboscis extension. So what is seen here is their result again, on a different connectome and a nerve cord they did not have, and it was not built in.
- **The pattern of who is recruited matches too.** With sugar the model's Bluebell (DNg60) fires and neither the Brake neurons nor the head grooming commands do; with wind on the antennae it is the reverse (`fidelity.md`, section 16). The article reports the same split in its model: sugar recruits Foxglove and Bluebell and not the grooming commands, head bristles the reverse.
- **Caution:** one preset, six flies, one control. Foxglove is not identified in MaleCNS: the neuron table carries the article's names for Bluebell and for the walking neurons but not for Foxglove.
- **Test:** find Foxglove. It should be a GABAergic neuron of the lower brain, downstream of the sugar neurons, with strong inhibitory input to DNg100 and DNg97; silencing it should bring the walk back while sugar is still on, as it does in the article's model. An ablation screen over the inhibitory inputs of DNg100 does this (plan phase 11).

## 7. A loom stops the walk and turns the fly away

2026-11-14 (`fidelity.md`, section 16).

- **Seen:** a looming object on the left takes the forward command to 0.02, gives a walking turn of -0.84 (to the right) and a full turn in flight to the right, and fires both the Giant Fiber jump and the other take-off neurons. On a rewired graph none of it happens.
- **Might mean:** the escape pathway in the model carries a direction, away from the threat, through the steering neurons. The plan had assumed the jump direction would have to be engineered. In the fly the direction of a take-off is known to be set in this pathway: two neurons downstream of a loom-detecting cell type promote opposite take-off directions (Dombrovski et al. 2023). The harness pools the take-off neurons into one event and so throws that away.
- **Test:** crossed sides; a loom from the front and from behind, reading DNp02, DNp04 and DNp11 separately.

## 8. Image motion turns the fly with it and speeds it up

2026-11-14 (`fidelity.md`, section 16).

- **Seen:** front-to-back motion on the left eye gives a full left turn, which is the direction that would hold the image still, and raises the forward command from 0.52 to 0.80. The landing neurons fire once.
- **Might mean:** the turn is the known steadying response. The speeding up and the landing event may be an effect of injecting current into several thousand motion cells at once (340 thousand spikes per second). The landing event is also something the fly would not do here: the landing neurons' visual responses are strongly reduced when a fly is not flying (Ache et al. 2019). The model has no flight state to gate them with.
- **Test:** a weaker injection; motion on both eyes at once (forward flight) against one eye.

## 9. Touch on a leg stops the walk and turns the fly towards it

2026-11-14 (`fidelity.md`, section 16).

- **Seen:** touch on the left front leg takes the forward command to 0.05 and gives a left turn of 0.95.
- **Might mean:** a turn towards a touched leg, or a side effect of driving every tactile neuron of that leg at 150 Hz. Not compared with a control yet. It may be the opposite of the fly in one respect: activating the leg's touch bristles in a still fly is reported to start leg movement, not stop it (a 2022 preprint, listed by title in `references.md`).
- **Test:** rewired graph and crossed sides; a hind leg.

## 10. The wiring holds one pair of walking neurons back

2026-11-14 (`fidelity.md`, section 16).

- **Seen:** under the same current, DNg100 fires at the rate the current alone gives (22 Hz at 8 mV) and DNg97 at 12 to 14 Hz. On a rewired graph both fire at the full rate. Also, the neuron dMS9, which the MaleCNS authors' table gives for pulse song, fires at 12 to 30 Hz whenever the walking neurons are driven.
- **Might mean:** activity that DNg100 starts in the nerve cord comes back and inhibits DNg97, so the two walking pathways are not independent in this graph. In the fly the two are not equal either: activating BDN2 (DNg100) gives much the stronger walking, only silencing BDN2 slows a walking fly, and the authors suggest oDN1 (DNg97) is redundant or used in particular contexts (Sapkal et al. 2024, full text). dMS9 may be part of walking circuits as well as song, or its place in the model's nerve cord is wrong.
- **Test:** drive each pair alone and read the other.

## 11. Under the published signs, four neurons start the runaway

2026-11-14 (`fidelity.md`, section 16).

- **Seen:** under `shiu`, a current that makes four descending neurons fire at about 16 Hz takes the whole network to a million spikes per second, where it stays. In that state the walking neurons are silent although still driven.
- **Might mean:** the runaway does not need a sensory input or many neurons. See `saturation.md`.

## 12. Standing is not a quiet input

2026-11-14 (`fidelity.md`, section 16, and a short run not in the experiment).

- **Seen:** all six legs touching the ground, as the harness encodes touch, gives 513 thousand spikes per second and stops the walk. It also drives the flight power motor neurons to 86 Hz and the jump muscle's motor neuron to 71 Hz.
- **Might mean:** the encoding is wrong for a steady state. The harness drives every tactile neuron of a leg at 150 Hz for as long as the leg touches. A fly's bristle neuron answers a deflection with a burst and its firing then decays while the deflection is held, and falls further with repetition (Corfas and Dudai 1990, on a bristle of the thorax). The model has no such decay, so the harness would have to supply it. The result is also the opposite of the fly, where contact on the legs stops flight (entry 13).
- **Why it matters:** the body of plan phase 5 will report leg contact on every tick. As it stands, a standing fly would be the most active state the `settled` brain has.
- **Test:** encode contact as a brief input at the moment of touch, and load as a separate small steady signal. Then repeat this entry.

## 13. The flight motor loop after a loom

2026-11-13 and 2026-11-14 (`fidelity.md`, sections 7 and 11, and a short run).

- **Seen:**
  - After a loom ends, the flight power motor neurons (DLMn, DVMn) keep firing at 37 Hz. Over 5 s it does not fade: 36.6, 37.6 and 37.4 Hz in successive stretches.
  - Leg contact does not stop it. With all six legs touching it rises to 87 Hz, and when the touch ends it is back at 36 Hz. Sugar does not change it.
  - If the legs are touching when the loom comes, nothing lasts afterwards: 1 Hz.
  - The landing neurons never fire in any of these.
- **The user's hypothesis (2026-11-14):** this is not unexpected, because flight is a continuous act. A population keeps a slowly fading record of recent threat, an "alarm". When it has faded the fly goes to land, and the flight motor circuit stops only once landing is confirmed.
- **My reading of the hypothesis:**
  - Reasonable for the fly, and better supported than I first wrote.
  - **Contact ends flight: confirmed, in a preprint.** In tethered flying flies, mechanical contact on the ends of the legs reliably stops flight, and the more legs in contact the more likely a landing (Kuo et al. 2026, not peer reviewed). That loss of contact starts flight is still from memory.
  - **An alarm that fades: confirmed in walking flies.** Repeated overhead shadows put flies into a lasting defensive state. Flies driven off food return after a delay that grows with the number of threats, and the authors fit it as a leaky integrator of threat (Gibson et al. 2015). That is the user's "population that tracks continued threat". It was measured in walking flies, not as a timer for flight.
  - **Landing needs the fly to be flying.** The landing neurons answer visual expansion only weakly when the fly is not in flight; one type is switched by octopamine and the other probably by feedback from the flight motor circuits (Ache et al. 2019). So a state of "being in flight" exists in the fly and gates what vision can trigger.
  - **The order of events is partly known and differs from the hypothesis.** Landing is started by vision, through the landing neurons, and finished by touch: a population of inhibitory ascending neurons gathers the legs' touch signals and helps the change from landing started by vision to flight ended by touch (Kuo et al. 2026). I found nothing saying that a fading alarm is what brings on landing.
- **What the model shows:** it has the first part and none of the rest. The loop does not fade and contact does not end it. That is expected, and is not evidence against the hypothesis: the model's longest time constant is 20 ms, so it has nowhere to keep an alarm for seconds, and nothing in it ends a loop of mutually exciting neurons (`saturation.md`, H7). The lasting activity is more likely the model's general failure to stop than a model of flight. The same thing happens in abdominal circuits after sugar.
- **The user's second hypothesis (2026-11-14):** plain leg contact raises the flight motor activity because it reads as something outside touching the fly, such as a hand, which a fly would try to escape faster. Contact may still end flight, but only together with some other circuit that signals an intended landing. It is too soon to conclude anything from so coarse a stimulus.
- **What the literature says to it:** in the fly, contact alone does stop flight reliably (Kuo et al. 2026), so an intended landing is not required. But the same work describes touch as completing a landing that vision began, which is close to the second half of the hypothesis. The model does the opposite of the fly here, and the article names where to look: the inhibitory ascending neurons. If the model has them with the wrong sign, or cannot use them because they must fire to act, contact would excite where it should inhibit.
- **What supports it:** the stimulus given was every touch bristle of the leg at 150 Hz, 1,665 neurons over the six legs. That is nearer to a leg being brushed all over than to standing. A fly's legs report at least three different things, and the neuron table separates them: touch (bristles), load (campaniform sensilla, only 12 labelled so) and joint position and movement (chordotonal organs and hair plates). Standing is mostly load.
- **Tests:**
  - Drive the load sensors and the touch bristles separately, after a loom and without one, and read the flight motor neurons and the landing neurons.
  - Find the ascending neurons that carry leg touch to the flight circuit in MaleCNS, and check their predicted transmitter and what silencing them does to this entry's result.
  - With contact encoded as in entry 12's test, does a touch end the loop?
  - Does visual expansion from below (`flow_lift`, not yet connected) fire the landing neurons, and does that end the loop?
  - An alarm needs a slow variable. Plan phase 10's mechanism (a slow gain driven by modulatory connections) is where one would live. The octopamine neurons are the first candidates: octopamine and tyramine regulate how flight is started and sustained (Brembs et al. 2007), and octopamine switches one landing neuron type into its flight state (Ache et al. 2019).

## 14. The turn command rebounds after a long turn

2026-11-14 (`fidelity.md`, section 16).

- **Seen:** after 5 s of full left turn, the turn command reads -0.95, -0.76, -0.44, -0.20 and -0.11 over the next 25 s with nothing sensed. The body spins the other way.
- **Cause:** the harness, not the brain. The turn decoder subtracts a baseline that follows the left-right difference with a time constant of 8 s, to remove the bias of entry 4. The baseline follows the raw difference, which reached six times the decoder's full scale, and takes 25 s to return.
- **Fix, not made:** let the baseline follow only while the difference is small, or limit how far it can move. It is in `backlog.md`.

## 15. The fly's reward system is in the graph and does nothing

2026-11-14, from the neuron table.

- **Seen:** MaleCNS has the mushroom body, where a fly's learning by reward and punishment happens: 4,064 Kenyon cells, 97 output neurons (MBON), and the dopamine neurons that teach them, 316 in the PAM cluster and 16 in PPL1.
- **What is known of the fly:**
  - Odours are represented sparsely by about 2,000 Kenyon cells, which converge on 34 output neurons of 21 types (MaleCNS has 4,064 Kenyon cells over both sides); activating output neurons attracts or repels the fly, depending on the type (Aso et al. 2014).
  - Dopamine neurons of the PAM cluster signal sugar reward (Liu et al. 2012). Dopamine neurons of the PPL1 cluster signal punishment (Claridge-Chang et al. 2009); shock, heat and the repellent DEET reach overlapping aversive dopamine neurons (Galili et al. 2014; Das et al. 2014).
  - Pairing an odour with activation of dopamine neurons weakens the synapses for that odour onto the output neurons, and only if the odour and the dopamine come in the right order (Hige et al. 2015).
  - Activating the dopamine neurons directly, with no real reward or punishment, is enough to write a memory (Claridge-Chang et al. 2009; Aso and Rubin 2016).
  - The 20 types of dopamine neuron each serve their own compartment and write memories with different rules: how much training, how fast it fades, how easily it is overwritten (Aso and Rubin 2016).
- **In the model:** nothing learns, because no connection ever changes. Under `shiu` dopamine is treated as fast excitation; under `settled` the dopamine neurons' connections are kept aside and unused. In the runaway state the Kenyon cells fire at 76 Hz, where in a fly their odour responses are kept sparse by inhibition from the neuron APL (Lin et al. 2014). MaleCNS has 16 neurons typed PPL1, where Claridge-Chang et al. count 12 cells in the cluster; the difference was not looked into.
- **Might mean:** a reward signal can be given directly at the PAM and PPL1 neurons, bypassing taste and its ambiguities (entry 1), as experimenters do. It needs a learning rule first: plan phase 9 puts that at the mushroom body, through the per-fly weight overlay.
- **Test (phase 9):** pair an odour with a current on PAM neurons under a rule that weakens active Kenyon cell to output neuron connections; then see whether the output neurons' response to that odour, and to no other, has changed. Compare with a shuffled graph.

## 16. Rest is not the absence of input

2026-11-14, raised by the user.

- **The point:** a network that falls silent when nothing is sensed is not thereby realistic. A fly in a void would not be still: with nothing under its legs it would start flying and look for the ground. A resting fly is always sensing something.
- **Seen so far:** the model is silent with no input, under every sign rule. With the one "resting" input tried, legs on the ground, it is the opposite of quiet (entry 12).
- **Might mean:** a realistic resting state needs two things the project does not have: the body's steady inputs encoded so that they are steady and small, and some source of ongoing activity inside the brain.
- **Test:** once the body exists, record the brain of a fly that stands in an empty arena for a minute and compare firing rates with published recordings.

## 17. Water does nothing

2026-11-14 (`fidelity.md`, section 16).

- **Seen:** water on the proboscis changes no action, walking or standing. It adds a few thousand spikes per second.
- **Might mean:** in the fly, whether water is drunk depends on thirst, which the model has no state for. Or the cells typed as water (LB3a) are not the ones.
- **Test:** the atlas row for LB3a; the same on FlyWire, where the published model's water-sensing neurons predict the neurons needed to start feeding (Shiu et al. 2024).

## 18. What the literature check changed

2026-11-14. The statements marked "from memory" were checked against PubMed and Consensus, from abstracts except where `references.md` says the full text was read. Most stood. These did not, or turned up something new:

- **The antennal lobe cell types made inhibitory in `settled` may really be excitatory.** `saturation.md` took `lLN1_bc`, predicted cholinergic, as a likely wrong prediction, since most local neurons there release GABA (Wilson and Laurent 2005). But a population of cholinergic, excitatory local neurons exists in the antennal lobe (Shang et al. 2007). So the prediction may be right, and the cause of the lasting activity after a smell may be elsewhere: these neurons' strength, or a missing brake. Whether `lLN1_bc` is that population is not known to me.
- **The mushroom body's brake is non-spiking, and local.** APL does not fire spikes (Amin et al. 2020), which supports hypothesis H4 of `saturation.md`. But its inhibition is local within the neuron, not one global signal, so a single gain for all Kenyon cells would not be a faithful stand-in. MaleCNS has one APL per side, predicted GABAergic.
- **The decoder for turns in flight reads an inhibitory neuron as if it were excitatory.** The fly's fast flight turns are commanded by an excitatory neuron (DNae014) and an inhibitory one (DNb01) on each side (Ros et al. 2024). The harness adds DNa15 and DNb01 of a side together. MaleCNS predicts DNb01 glutamatergic, which agrees with the article. Whether both neurons of one unit are on the same side, and whether DNa15 is the neuron the article calls DNae014, were not checked. The decoder's sign may be wrong.
- **The landing neurons should be silent in a fly that is not flying** (Ache et al. 2019). In the model they fire for image motion and for wind while the fly stands (entries 5 and 8). The harness has no flight state.
- **Touch receptors adapt slowly, not quickly** (Corfas and Dudai 1990). Entry 12 had said they answer the start of a touch and then fade; the decay is real but the receptor keeps firing.
- **Octopamine is not what starts flight** (Brembs et al. 2007); it regulates how flight starts and is sustained.
- **Three predicted signs agree with published identities**: APL (GABA), DNb01 (glutamate, inhibitory) and DNg60 (GABA, a halting neuron of Sapkal et al. 2024).
- **Still from memory:** that loss of leg contact starts flight.
- **The basis of the walking drive: settled the same day by reading the full text.** Activating oDN1 or BDN2 starts forward walking, BDN2 much more strongly; flies with the head removed still walk when either is activated; only silencing BDN2 slows a walking fly; and BDN2's activity follows forward speed and not turning (Sapkal et al. 2024). That BDN2 is DNg100 and oDN1 is DNg97 rests on the MaleCNS neuron table's `synonyms` column; the article's own identifier table was not available.
- **The harness's halting entry reads the wrong neuron for a full stop.** It reads DNg60, which is Bluebell. In the article Bluebell mainly suppresses turning, Foxglove suppresses forward walking, and the neurons that stop all walking are the Brake neurons. It is in the backlog.
