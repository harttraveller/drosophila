Every place where the simulated fly is known not to be the fly, in one list. Started 2026-11-15 at the user's request, from the project's documents and the work so far.

This page is an index, not the evidence. Each entry says what the limit is, what it does to results, where the detail is, and what would lift it. Measurements stay in [[fidelity]], observations in [[findings]], departures from the published model in [[deviations]], open questions in `vault/question/` (referred to by number), work that is only work in [[backlog]]. Articles are cited as (Author Year) and listed in [[references]]. "From memory" marks a statement about the fly that has not been checked at a source.

**Keeping it.** Add an entry when a limit is found or built in; an entry has a letter and a number so that other pages can point at it ([[limitations#^A3|A3]], [[limitations#^G2|G2]]), and numbers are not reused. When a limit is lifted, do not delete the entry: mark it **lifted**, with the date and what lifted it.

## Contents

- The ones that matter most
- A. The animal: what the data is of
- B. The neuron and the synapse
- C. The state of the brain
- D. What the fly has no state for
- E. Senses: from the world to neurons
- F. Actions: from neurons to the body
- G. The reduced body
- H. The jointed body
- I. The physics engine
- J. The world
- K. Time: the tick between brain and body
- L. How far the evidence goes
- M. Tools that limit what can be seen

---

## The ones that matter most

In the order I would expect them to change results if lifted. This ordering is a judgement, not a measurement.

1. **The brain has two states, silent and saturated** ([[limitations#^C1|C1]], [[limitations#^C2|C2]]). Everything shown so far is shown on a preset that removes the second by silencing 3,177 neurons, and that removes at least one published pathway with them ([[limitations#^C3|C3]]).
2. **Nothing in the model lasts longer than 20 ms** ([[limitations#^B6|B6]], [[limitations#^D1|D1]] to [[limitations#^D4|D4]]). No hunger, thirst, arousal, learning or flight state, and nothing that starts a behaviour from inside. A fly that is not driven stands still.
3. **Every neuron spikes, with the same constants** ([[limitations#^B1|B1]], [[limitations#^B2|B2]]). More than half of the neurons are in parts of the nervous system that in the fly signal with graded voltages.
4. **Sight is measured for the fly, not seen by it** ([[limitations#^E1|E1]] to [[limitations#^E4|E4]]). The path from the photoreceptors is dead in this model.
5. **Gains and scales in the harness are hand-set** ([[limitations#^E10|E10]], [[limitations#^F2|F2]]), and several senses are plainly too strong ([[limitations#^E5|E5]], [[limitations#^E6|E6]], [[limitations#^E8|E8]]).
6. **No brain drives the jointed body yet** ([[limitations#^H1|H1]]), and the body it would drive is a reduction of a model of a different animal ([[limitations#^A2|A2]], [[limitations#^H4|H4]], [[limitations#^H5|H5]], [[limitations#^H15|H15]]).
7. **The tick between brain and body is 20 ms** ([[limitations#^K1|K1]]), which is too long for feedback to hold a leg.

---

## A. The animal: what the data is of

- **A1. One animal.** The connectome is one adult male (MaleCNS v1.0: 166,700 neurons, 25.6 million connections). There is no second animal to say which of its features are the species' and which are this individual's or its reconstruction's. Two left-right asymmetries have already been met and neither is explained: the sugar response comes out on one side ([[Q005 one sided sugar response|Q005]]) and the steering neurons lean left ([[Q006 steering bias|Q006]]). *Would lift it:* the same experiments on a second connectome (FlyWire for the brain; the bench's presets and selectors are written for MaleCNS only, [[backlog]]). ^A1
- **A2. The brain is a male's and the body is not that male's.** Both bodies take their mass (0.98 mg) from the flybody model ([[Vaxenburg 2025|Vaxenburg et al. 2025]]), and the jointed body takes its legs, segment by segment, from it. From memory, that model was made from a female fly; this was not found at a source (the article's abstract and the repository's front page do not say). From memory, a female is larger and heavier than a male, and a male's front legs carry things a female's do not (sex combs; the male-specific taste cells [[LgLG5]] to [[LgLG8]], which MaleCNS has: Tastekin et al. 2026). So leg lengths, masses and the weight the legs must carry are probably those of a larger animal than the one whose motor neurons will drive them, and sex-specific parts of the body are missing or wrong. Whichever sex the model is, it is not the animal the connectome is of. *Where:* [[Q029 which animal is the body|Q029]]; [[deviations]], section [[deviations#8. The jointed body: stand-ins|8]]; `bodies/NOTICE.md`. *Would lift it:* a body scaled or measured for a male, at best the MaleCNS animal itself if its body was imaged. ^A2
- **A3. Transmitters are predictions.** The sign of every connection comes from a predicted transmitter for the source neuron. 3,177 neurons (588,262 connections) have no usable prediction; 7,891 are histaminergic and 541 release [[dopamine]], [[serotonin]] or [[octopamine]], none of which the published rule covers. *Where:* [[fidelity]], section 6. *Would lift it:* identities from experiment, type by type (plan phase 10's survey). ^A3
- **A4. What a sensory cell detects is taken from labels, some of them carried over from another dataset.** MaleCNS does not say what a taste cell tastes. The cells typed "high salt" drive feeding harder than the sweet ones, and the cells the published work drove as "sugar" are a mixture by today's typing ([[findings]], entries [[findings#1. Sweet taste is not the strongest single input to feeding|1]] and [[findings#2. The published "sugar" neurons are a mixture|2]]; [[Q004 high salt cells drive feeding|Q004]]). The cells typed as water do nothing ([[Q017 water does nothing|Q017]]). ^A4
- **A5. Named neurons of the literature are matched by name tables, not by the articles' own identifiers.** That BDN2 is [[DNg100]] and oDN1 is [[DNg97]] rests on a synonyms column ([[Q019 sapkal name correspondence|Q019]]). Foxglove is not identified at all ([[Q001 find foxglove|Q001]]). Whether DNa15 is the article's DNae014 was not checked ([[Q013 flight turn neurons|Q013]]). ^A5
- **A6. Photoreceptors R1 to R6 are not assigned to ommatidia in the dataset.** From memory these carry motion vision. Only R7 and R8 can be driven by the eye ([[Q023 photoreceptor columns|Q023]]). ^A6
- **A7. Where each ommatidium looks is this project's rule**, not the animal's measured optics: the dataset's lattice wrapped on a sphere at 5 degrees between neighbours, with one end guessed to be the front ([[deviations]], section [[deviations#4. Visual input at motion and loom cells|4]]; [[Q023 photoreceptor columns|Q023]]). ^A7
- **A8. Glia are left out**, and with them anything glia do. Neurons without an assigned superclass are left out as well. ^A8
- **A9. The leg motor neurons are not yet mapped to muscles.** 381 neurons in 38 types; 41 neurons in 19 types have only a number for a name, and the reading of the rest onto muscle groups is from memory ([[Q028 leg motor neurons|Q028]]). ^A9

## B. The neuron and the synapse

The model is that of Shiu et al. (2024): a leaky integrate-and-fire neuron with one kind of connection. The kernel reproduces it exactly ([[fidelity]], section [[fidelity#2. The kernel against Brian2|2]]), so these are limits of the model and not errors of the code.

- **B1. Every neuron is the same neuron.** One threshold, one rest, one membrane time (20 ms), one refractory period (2.2 ms) for all 166,700. Fewer than 1% of cell types have measured electrical properties ([[research and design]]). A threshold per cell type cannot even be expressed ([[backlog]], "What the kernel cannot express"). ^B1
- **B2. Every neuron spikes.** The early visual system (photoreceptors, lamina, medulla) signals with graded voltages; one reference project counts 95,501 of the 166,700 neurons as modelled wrongly for this reason ([[research and design]]). The mushroom body's brake, APL, does not spike either (Amin et al. 2020). In a spiking model these stages fall silent or act all-or-none. ^B2
- **B3. A neuron is a point.** No dendrites, no distance along a neurite, no local computation. APL's inhibition is local within the neuron ([[findings]], entry [[findings#18. What the literature check changed|18]]), which a point cannot do. ^B3
- **B4. One kind of connection: a fast push on the voltage**, in proportion to the number of contacts, with one weight per contact for the whole nervous system and one delay (1.8 ms) whatever the distance. The weight (0.275 mV) was fitted by the authors on another connectome, to one motor neuron's rate ([[Shiu 2024#^c16]]); `settled` uses 0.2 mV, chosen because it works. In the fly the effect of a connection also depends on the receiving cell's size and on where the contacts sit, and it changes with use ([[synaptic strength per contact]], [[short-term plasticity]]). The datasets count synapses differently, by a factor a source puts at 0.58 to 0.79 for this one ([[synapse count]]; [[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]). ^B4
- **B5. A neuron has one sign.** [[acetylcholine|Acetylcholine]] excites, [[GABA]] and [[glutamate]] inhibit, for every target. In the fly the effect depends on the receptor of the receiving cell. For [[glutamate]], recordings from the fly show inhibition in the two cell types tested, and excitation is inferred from receptors for one pair of cell types and for muscle, not recorded ([[glutamate]], read 2026-11-20; [[Q031 where glutamate excites|Q031]]). One receptor for [[acetylcholine]] excites one cell type and inhibits another ([[Rozenfeld 2019#^c10]]). That neurons release more than one transmitter is expected for peptides and monoamines and was tested and not found for one glutamate cell type ([[cotransmission]]). ^B5
- **B6. Nothing slow.** No modulation by [[dopamine]], [[serotonin]], [[octopamine]] or neuropeptides: their connections are treated as fast excitation (`shiu`) or set aside (`settled`). No gap junctions. No adaptation, no synaptic depression or facilitation, no plasticity. The longest time constant in the model is 20 ms, so nothing can be remembered for longer than a few tens of milliseconds except by a loop that keeps firing. ^B6
- **B7. Nothing stops a loop of mutually exciting neurons.** This follows from [[limitations#^B6|B6]] and is the general form of the runaway ([[saturation]], [[limitations#^H7|H7]]; [[fidelity]], section [[fidelity#7. Activity that outlasts its input|7]]). ^B7
- **B8. No activity from inside.** No pacemakers, no noise in the neuron, no spontaneous release. With no input the network is silent under every sign rule tested ([[Q016 resting state|Q016]]). In the fly, cells of many types fire with nothing done to it, the receptor neurons among them ([[spontaneous firing rate]], read 2026-11-20), and the sensory neurons of the model do not: they are silent until an experiment drives them. ^B8
- **B9. A stimulus is one of two artificial things.** Random events that each force a spike and remove the neuron's refractory period (the published way), or a held current (ours; [[deviations]], section [[deviations#2. A held current|2]]). Under one current a group of neurons fires in step, which probably overstates what it drives ([[Q015 currents in step|Q015]]), gives no spread between trials, and cannot fire slowly: the walking drive is a switch more than a dial ([[backlog]]). ^B9
- **B10. No sensory adaptation.** A receptor's response to a held stimulus decays in the fly (Corfas and Dudai 1990, for a bristle). Here a held stimulus is a held rate. ^B10
- **B11. A step of 0.1 ms is required.** At 0.5 ms readouts move by 2% to 18% ([[fidelity]], section [[fidelity#9. Step size|9]]). This is a cost, not an error, as long as 0.1 ms is used. ^B11

## C. The state of the brain

- **C1. Under the published signs, MaleCNS runs away.** Any input tested takes it from silence to about 1.2 million spikes a second, where it stays with the input removed. Four descending neurons are enough to start it ([[fidelity]], section [[fidelity#5. MaleCNS under the published signs does not come back to rest|5]]; [[findings]], entry [[findings#11. Under the published signs, four neurons start the runaway|11]]; [[Q014 cause of runaway|Q014]]). On FlyWire, the connectome the model was made for, the antennal lobe and mushroom body do the same when the olfactory receptor neurons fire at their resting rate, without the rest of the brain ([[findings#39. The published model runs away on FlyWire too, when the nose fires at its resting rate|finding 39]]). ^C1
- **C2. Everything behavioural is shown on `settled`, which is not a fit.** It is the published model with five declared changes; two of them (two antennal lobe cell types made inhibitory, the weight of 0.2 mV) have no source, and for the cell types the literature gives a reason for doubt (Shang et al. 2007; [[Q012 lln1 bc sign|Q012]]). Its weight came from a coarse sweep on one set of seeds ([[fidelity]], sections [[fidelity#11. The model presets|11]] and [[fidelity#12. Not done, and open|12]]). Since 2026-11-24 the direction of both has a reason: [[GLNO]]'s lineage is glutamatergic, and a local neuron of the antennal lobe that is predicted cholinergic is by staining far more likely GABAergic ([[findings#43. The antennal lobe saturates because a third of its local neurons are predicted to excite; in the fly nearly all inhibit, and the few that excite do it through electrical synapses|finding 43]]); the weight stands for a correction of contact counts that is now measured ([[fidelity]], section 26). ^C2
- **C3. `settled` silences every neuron with no transmitter prediction, and that cuts at least one published pathway**: sugar on the legs reaches its first relays and no further, and letting those neurons excite again restores it ([[findings]], entries [[findings#26. Sugar on the legs reaches its first relays and no further|26]] and 27; [[Q026 leg sugar goes nowhere|Q026]]). Other pathways may be cut the same way and not yet noticed. ^C3
- **C4. `settled` is silent between stimuli.** A fly's brain is not ([[Q016 resting state|Q016]]). ^C4
- **C5. Activity that outlasts its input.** After a loom the flight motor neurons fire at 37 Hz without end; a smell leaves activity under every sign choice ([[findings]], entry [[findings#13. The flight motor loop after a loom|13]]; [[fidelity]], section [[fidelity#7. Activity that outlasts its input|7]]). ^C5
- **C6. In a world the brain is near half its ceiling**, dominated by injected image motion: 676 to 735 thousand spikes a second against 11.5 thousand for the same fly walking in the dark ([[findings]], entry [[findings#28. In a world the brain is sixty times busier|28]]; [[Q009 image motion response|Q009]]). Results in a world are results of that state. ^C6

## D. What the fly has no state for

- **D1. No reason to walk.** The model's fly stands still. Walking in any result is started by a held current on two pairs of descending neurons, an experimenter's input that is off by default and labelled ([[deviations]], section [[deviations#3. The walking drive|3]]; [[Q016 resting state|Q016]]). ^D1
- **D2. No hunger, thirst, arousal, sleep, time of day or mating state.** The body keeps an energy reserve and a crop, and there are channels for energy, water, crop and time of day, but nothing connects them to the brain, and food does not restore energy (plan phase 10; [[backlog]]). ^D2
- **D3. No learning.** The mushroom body and its [[dopamine]] neurons are in the graph and nothing changes ([[findings]], entry [[findings#15. The fly's reward system is in the graph and does nothing|15]]; plan phase 9). ^D3
- **D4. No flight state.** The landing neurons fire in a standing fly, where in the fly their visual responses are gated by flight (Ache et al. 2019). `wing_state` is a channel with nothing connected ([[Q009 image motion response|Q009]]). ^D4
- **D5. One age, one temperature, one fly.** No development, no ageing, no effect of temperature on anything. ^D5

## E. Senses: from the world to neurons

- **E1. Motion is computed from geometry and injected at the motion cells** (T4, T5 and others), not computed by the eye from light. Contrast, stripe width and speed do not shape it as in a fly ([[deviations]], section [[deviations#4. Visual input at motion and loom cells|4]]). ^E1
- **E2. A loom and a small target are measured for compact objects only**, and injected at [[LC4]] and [[LPLC2]]. An approaching wall does not loom. ^E2
- **E3. The path from the photoreceptors goes nowhere.** Light on R7 and R8 fires them and nothing downstream ([[fidelity]], sections [[fidelity#6. Sign choices|6]] and [[fidelity#20. Seeing by photoreceptors, and the eye of the animal|20]]; [[findings]], entry [[findings#30. Light on the inner photoreceptors goes nowhere|30]]). It is off unless a run switches it on. Colour, polarised light and brightness as such therefore reach nothing. ^E3
- **E4. The fly's own movement is left in what the eyes report**, with nothing that predicts and removes it. Walking in a lit world is faster than in the dark for this reason ([[findings]], entry [[findings#24. Walking in a world is faster than walking in the dark|24]]). Whether that is a limit or the fly is not known ([[Q009 image motion response|Q009]]). ^E4
- **E5. Image motion is far too strong in open loop.** A slow drum holds the turn command at its limit; a drum makes the fly walk and leap ([[findings]], entries [[findings#22. The fly follows a turning drum at half its rate|22]] and [[findings#23. Image motion makes the fly walk, and leap|23]]; [[Q009 image motion response|Q009]]). ^E5
- **E6. Leg contact floods the brain and is switched off for the brain by default.** Six legs on the ground give half a million spikes a second and drive the flight motor neurons. The switch hides a runaway and is declared for that reason ([[findings]], entry [[findings#12. Standing is not a quiet input|12]]; [[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]; [[Q002 leg contact and flight|Q002]]). ^E6
- **E7. The antenna's 475 wind and gravity cells are driven as one population**, and give grooming and backing up, where in the fly different cells of that organ answer wind, gravity and sound ([[findings]], entry [[findings#5. Wind and tilt give grooming and backing up, not balance|5]]; [[Q007 antennal mechanosensory subtypes|Q007]]). ^E7
- **E8. The legs' movement sensors are driven all alike**, position, movement and vibration cells together, at up to 150 Hz, and this slows the walk ([[findings]], entry [[findings#19. The fly's own leg speed slows its walk|19]]; [[Q002 leg contact and flight|Q002]]). Joint angle and load have channels and no harness entry. The existing entry's element names should be reviewed against the jointed body's joints ([[Q028 leg motor neurons|Q028]]). ^E8
- **E9. Senses with a channel and nothing connected:** sound, temperature, humidity, carbon dioxide, heat and damage, airspeed, roll of the image, the direction of a loom, the speed of a target, leg load, joint angle, and the body's own state (energy, water, crop, wing state, time of day). The halteres and wing sensors are not connected ([[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]). ^E9
- **E10. Every gain is hand-set.** How many hertz or millivolts a unit of stimulus gives is this project's number in almost every entry of the harness, not a measurement. ^E10
- **E11. Pheromone taste is one element per leg** where the cells are of several kinds with opposite effects ([[backlog]]; Tastekin et al. 2026). ^E11

## F. Actions: from neurons to the body

- **F1. An action is a rate read from a few named neurons**, averaged over a window and scaled. The body then carries it out. With the reduced body, the motor neurons of the legs and wings are not what moves anything. ^F1
- **F2. Full scales and thresholds of the decoders are hand-set.** The pump runs at 5% of "full" when the fly drinks, which may be the decoder's scale and not the fly ([[Q025 pump rate|Q025]]). ^F2
- **F3. The turn decoder subtracts a slow baseline** (8 s) to remove the left bias of [[limitations#^A1|A1]]. It is a correction applied outside the nervous system for a bias whose cause is not known ([[Q006 steering bias|Q006]]; [[findings]], entry [[findings#14. The turn command rebounds after a long turn|14]]). ^F3
- **F4. Turns in flight may be read with the wrong sign**: an inhibitory neuron is added as if excitatory (Ros et al. 2024; [[Q013 flight turn neurons|Q013]]). ^F4
- **F5. The direction of an escape is thrown away.** The take-off neurons are pooled into one event (Dombrovski et al. 2023; [[Q008 escape direction|Q008]]). ^F5
- **F6. The body cannot do what the fly does with its two escapes, and whether their order is wrong is not known.** The slow take-off fires 40 ms before the Giant Fiber's jump, and the body, already pushing off, ignores the jump ([[findings]], entry [[findings#29. The take-off neurons beat the Giant Fiber, and the escape is a half-millimetre hop|29]]). This was written here as the reverse of the fly's order, on Card et al. 2008. The abstract of [[von Reyn 2014|von Reyn et al. 2014]] says the Giant Fiber circuit has the higher threshold, and that its spike, by its timing against the parallel circuits, can override a take-off under way and force the short one. So the parallel path acting first is something the fly does too. What the simulation lacks is the override, and a Giant Fiber whose single spike and its timing are what count ([[Q018 giant fiber 130 hz|Q018]]). Only the abstract was read. *Would lift it:* the article read; then [[backlog]], "A jump commanded during a take-off". ^F6
- **F7. Nothing reads wing power**, so no brain can keep a fly in the air, and a take-off is a hop of half a millimetre ([[Q024 wing power|Q024]]). ^F7
- **F8. Actions with a channel and nothing connected:** flight power, pitch and roll, wing extension, sine song, sidestepping, aggression, head and antenna movement, grooming of abdomen and wings, copulation, and the 36 leg muscle groups ([[backlog]]). Some connected actions have never been seen in any run: front leg rubbing, abdomen bending. ^F8
- **F9. The proboscis comes out for a looming ball** ([[Q027 proboscis on looming|Q027]]), which a fly would not do (from memory). ^F9

## G. The reduced body

The body for robotics: a point with a heading that carries out commands. Its stand-ins are declared and listed with every run ([[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]).

- **G1. The legs are a gait generator.** They step as two tripods at the rate a fly's would at the body's speed (by which fly's rate, and how far the tripod holds: [[limitations#^G8|G8]]). Stepping, coordination and posture are not the nervous system's doing. ^G1
- **G2. Flight is a stabiliser.** Pitch and roll are held at the commanded angles. With hover off (the default) there is no flight at all, only hops. ^G2
- **G3. The energy account is ours.** A reserve that falls with time, walking and flight, with unmeasured costs. ^G3
- **G4. Most physical constants were not read at their sources**: mass, [[walking speed]], turning rates, jump and flight speeds are quoted from reference projects ([[Q021 body constants|Q021]]). The stepping law was read at its sources on 2026-11-17 ([[D001 the stepping law of the gait stand-in|D001]]) and is [[limitations#^G8|G8]]. ^G4
- **G5. The head does not move** and the eyes are fixed to the body; the antennae are not moved either. ^G5
- **G6. Four supplied behaviours exist as switches**, off by default: hover, a flight limit, a walking urge, a steered jump. A run with one on is not a run of the fly. ^G6
- **G7. The gait stand-in steps by how fast the body goes and not by how fast it turns.** A body turning on the spot is below the speed at which the stand-in steps, so it turns with every foot down. Walking slowly on a tight curve, the outer legs would need steps twice as long as on a straight line (at 5 mm/s and 3 rad/s, 1.8 mm for the outer middle leg); the picture draws none longer than 1.2 mm, and those feet slide. And the law it uses for the time a foot is down (0.9328 times the speed to the power -1.025; [[limitations#^G8|G8]]) makes the body travel about 0.9 mm in a stance at any speed, so the ground between two footprints of a leg is 1.2 mm at 10 mm/s and 1.8 mm at 30 mm/s. In the fly that distance grows faster with speed: 1.2 mm at 10 mm/s and 2.2 mm at 30 mm/s ([[Mendes 2013]], [[Mendes 2013#^c07]]; our arithmetic from its fit; [[step length]]). Found 2026-11-15, when the stepping was drawn; the fly's figures added 2026-11-17. ^G7
- **G8. The stepping law is put together from two studies that did not measure alike, and its tripod is a fast walker's.** The time a foot is down is the fit of [[DeAngelis 2019]], from females at 34 °C, where "down" means a leg moving slower than 20 mm/s and not a foot on the ground; a fit from feet seen on glass at room temperature meets it at about 7 mm/s and gives longer stances above that, 46 ms against 29 ms at 30 mm/s ([[Mendes 2013]]; our arithmetic). The 30 ms a foot is in the air is in neither article: [[Mendes 2013]], to which it was traced, fits 36 ms less 0.13 ms for each mm/s. The legs step as two exact tripods at every speed; in the fly the left and right legs are half a cycle apart at every speed, but the legs of one side reach a tripod's timing only in fast walking. Where each is said: [[D001 the stepping law of the gait stand-in|D001]], [[stance duration]], [[swing duration]], [[interleg coordination]]. Lifting it: a decision on [[D001 the stepping law of the gait stand-in|D001]]'s open claims, or a body whose legs the nerve cord steps ([[limitations#^H1|H1]]). Found 2026-11-17, when the two articles were read. ^G8

## H. The jointed body

The body for research: legs with joints on the project's physics engine ([[deviations]], section [[deviations#8. The jointed body: stand-ins|8]]). Built 2026-11-15.

- **H1. No brain drives it yet.** There is no harness entry for a leg muscle ([[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]]). What the unmodified brain does with it is not yet measured. ^H1
- **H2. A leg has 8 hinges where the flybody model's has 11.** The joint at the body has one axis for the model's three, and the model's second hinge between coxa and femur is left out. What a fly's leg has was not checked at a source; from memory there is also a trochanter between coxa and femur. **Lifted 2026-11-15**: a leg has the model's 11 hinges, and the tool that writes the body checks them against MuJoCo's placing of the model. What a fly's leg has is still not checked at a source, and a joint of the fly that turns three ways is three hinges one after another here ([[limitations#^H15|H15]]). ^H2
- **H3. The axis at the body is hand-set**, upright, with a hand-set range. It is none of the model's three axes, and the same for all three pairs of legs, which in the fly differ. **Lifted 2026-11-15**: the joint at the body is the model's three hinges, with its axes and ranges, which differ between the pairs of legs. ^H3
- **H4. A muscle is a torque with a top speed.** No dependence on length, no activation delay, no stiffness, no tendon. Strength and top speed are hand-set and the same for all 72 groups. ^H4
- **H5. Twelve muscle groups to a leg, a pair to each driven hinge**, for a fly's fourteen or so muscles (from memory; six groups until 2026-11-15). A fly's muscle pulls across a joint, on a line of its own; a group here turns one hinge of a model of the joint. The groups of the coxa's hinges and of the femur's twist are named after the hinge with `_pos` and `_neg`, since what a hinge does to the foot differs between the pairs of legs. Nothing is there for the long tendon muscle or the tarsal muscles. ^H5
- **H6. The joint between tibia and tarsus is held by a spring**; the tarsal segments beyond it by the flybody model's springs. Nothing drives them. ^H6
- **H7. Joint ranges, springs and dampers are the flybody model's numbers.** Whether they were measured or tuned is not known to this project: the article was not read. ^H7
- **H8. Limp, it does not fall.** It rests on its joints' stops and the tip of its abdomen with 60% of its weight on its legs (74% with the hinges it had until 2026-11-15), and creeps for seconds. "The fly stayed up" is not evidence that anything held it. ^H8
- **H9. No adhesion at the feet**, which both published fly bodies have and a fly needs on anything but a level floor. ^H9
- **H10. Everything that is not a leg is one rigid part.** No wings, head, abdomen, proboscis or antennae that move. It does not fly, jump, take off or land, and it does not carry out the walking commands of [[limitations#^F1|F1]]. ^H10
- **H11. Its eyes and mouth are placed by the reduced body's geometry**, not by its own. ^H11
- **H12. Its energy falls with time only**; muscle work costs nothing. ^H12
- **H13. It cannot be tethered.** ^H13
- **H14. The three driven joints can hardly lift a front foot behind where it stands.** With the foot 0.45 mm back, about 0.03 mm or less; where it stands, 0.11 to 0.14 mm; 0.45 mm ahead, about half a millimetre. The middle feet manage 0.11 to 0.23 mm at the first two; the hind feet 0.35 mm or more everywhere. The flybody model's femur stands 0.15 rad from the top of its range (read in its model file), and it has three joints at the body to lift with where this body has one upright axis ([[limitations#^H2|H2]], [[limitations#^H3|H3]]). Whatever drives the muscle groups cannot give a front leg much of a swing ([[findings]], entry [[findings#31. The jointed body can hardly lift a front foot behind where it stands|31]]; [[Q028 leg motor neurons|Q028]]). **Lifted 2026-11-15** by the model's hinges ([[limitations#^H2|H2]]): a front foot 0.45 mm behind where it stands can be lifted about half a millimetre, and every foot two millimetres or more elsewhere along a step (`sim/stepping.rs`, the test `every_foot_can_be_lifted_anywhere_along_its_step`). ^H14
- **H15. A joint that turns more than one way is hinges one after another**, in the flybody model's order: three at the body, two at the femur. In the fly the joint at the body is one joint. Hinges in a row can lock when two of their axes come into line, which a joint that turns as one does not. ^H15
- **H16. The engine's dynamics with such joints are not checked against MuJoCo.** The links between the hinges have no mass; that the body is placed as MuJoCo places the model is checked each time the body is written, and that such a joint keeps its energy and moves as one with a featherweight part between its hinges is tested. The comparison of a whole run with MuJoCo is still of the test fly, whose joints are single hinges ([[backlog]]). ^H16
- **H17. The four joints of the tarsus are four sprung hinges.** The flybody model drives them together through a tendon. ^H17

## I. The physics engine

Our own, in the core. Compared with MuJoCo on two test bodies ([[body physics]], [[body engine review]], [[benchmarks]]).

- **I1. The ground and the joints' stops are springs with hand-set stiffness and damping.** The ground's damping is one number set for a fly's foot and is wrong for anything heavier. ^I1
- **I2. Contact is with a flat floor only, through spheres.** A leg passes through another leg and through the body. The world's things stop the fly as a whole, by the world's rule, and not its legs. No capsules, no contact between bodies. ^I2
- **I3. No air.** No drag and no lift; the flybody article's abstract says its authors needed models of fluid and adhesion forces to get walking and flight ([[Vaxenburg 2025|Vaxenburg et al. 2025]], abstract). ^I3
- **I4. Sliding friction is taken at the start of the step**, the one force that is. Walking failed at steps of 0.5 and 1 ms in the spike; the engine is used at 0.1 ms. ^I4
- **I5. The integration is of first order.** Freely swinging limbs gain or lose a fifth of their energy in a tenth of a second; held and damped joints are far from that. ^I5
- **I6. The reference is weak where it matters.** At a fly's real tarsal masses MuJoCo's own answer ranges from 6.4 to 13.2 mm/s with its settings; the golden file for that case is accepted to 15% ([[body physics]], section [[body physics#7. MuJoCo on a fly with tarsal segments as light as a real one's|7]]). ^I6
- **I7. Bit-for-bit repeatability is shown on one machine.** ^I7

## J. The world

- **J1. A flat floor in a round arena, with plain shapes.** No walls to climb, ceilings, uneven ground or places a fly would know (plan phase 12). ^J1
- **J2. Nothing has momentum.** A thing travels a set line; a thing that meets a fly pushes it for as long as it keeps coming; a fly moves nothing ([[backlog]], "Dynamics of pushed objects"). ^J2
- **J3. An odour thins with distance only.** No plume, and wind does not carry it. ^J3
- **J4. A fly that touches another tastes nothing of it.** The channel has a pheromone element with nothing behind it ([[limitations#^E11|E11]]). ^J4
- **J5. A surface gives image motion if a scenario marks it as patterned and none if not** ([[limitations#^E1|E1]]). What a thing looks like is a mark, not an appearance. ^J5
- **J6. No sound, temperature or humidity** as things in the world. ^J6

## K. Time: the tick between brain and body

- **K1. Brain and body exchange values once a tick, and a tick has been 20 ms.** A sense is held for a tick; an action is a rate over a window. A fly's fastest reflexes are quicker than that (from memory), and with the jointed body a rule that holds the fly standing needs about 2 ms ([[deviations]], section [[deviations#8. The jointed body: stand-ins|8]]; [[Q028 leg motor neurons|Q028]]). Since 2026-11-15 a simulation in the app can be opened at a tick of 5, 2 or 1 ms (the core takes any whole number of model steps); a tick of 1 ms costs about a tenth more time than one of 20 ms. The experiments, and everything measured so far, are at 20 ms: what the fly does at a shorter tick has not been measured against it. The 20 ms is the prototype rig's and has no reason from the fly; the tick is not a quantity of the fly at all, and it gives every loop through the body the same delay of one to two ticks where the fly's delays differ by path ([[Q030 the tick|Q030]]). ^K1
- **K2. Inside a tick the brain hears nothing new**, so anything that depends on the timing of sensory spikes within 20 ms is lost. ^K2

## L. How far the evidence goes

Limits on what the project can claim, as distinct from limits of the fly.

- **L1. Almost every behavioural result is one preset on one connectome**, with 6 to 12 seeds, on one machine (Apple M2 Max). ^L1
- **L2. Flies given only currents are identical whatever their seed**, so those results have no spread and no error bar ([[limitations#^B9|B9]]). ^L2
- **L3. The published model is validated on FlyWire by five experiments** the authors ship, and on MaleCNS against one independent result. One comparison figure came from a reference project's description ([[Q018 giant fiber 130 hz|Q018]]). ^L3
- **L4. Agreement with the literature is mostly qualitative**: a direction or an order of who is recruited (feeding stops walking; a loom turns the fly away). No response has been matched to a measured rate, latency or dose. ^L4
- **L5. The controls are a rewired graph, crossed sides and blank input.** A random harness, which the plan names, is not built. ^L5
- **L6. Many statements about the fly are from memory or from abstracts.** [[references]] says how far each article was read; the flybody article was not read beyond its abstract. The literature review after phase 8's first half is where this is to be put right. ^L6
- **L7. Silence is silence for a second.** Longer runs after an input ended were not made in the model validation ([[fidelity]], section [[fidelity#12. Not done, and open|12]]). ^L7
- **L8. The bench's expectations are about a mean over a window**, not a time course, a latency or an order of events ([[backlog]]). ^L8

## M. Tools that limit what can be seen

Not limits of the fly, but they bound what a person can check by looking.

- **M1. The app draws the reduced fly whatever the body.** The jointed legs cannot be seen. **Lifted 2026-11-15**: every view draws the core's figure, and a fly with jointed legs is drawn where the core says each of its parts is ([[app design]], section [[app design#8. What is built|8]]). ^M1
- **M2. The app shows one fly's senses and gauges**, and several flies cannot be placed from it. ^M2
- **M3. The bench has no measure of a leg**: joint angles, feet down, load. ^M3
- **M4. The jointed body, the engine, the world and the bench have no Python bindings.** ^M4
- **M5. A fly with the reduced body is drawn standing, with legs that do not move**, and the stepping of its gait stand-in is not shown. The drawn fly is the flybody model's size (about 3 mm), whichever body it has ([[limitations#^A2|A2]]). **Lifted 2026-11-15** as to the legs: they are drawn stepping ([[limitations#^M7|M7]]). The size still holds. ^M5
- **M6. The drawn proboscis and wings are pictures of two numbers**, how far out and whether in the air, using joints of the flybody model that neither body has. The drawn tip of the proboscis is not the point the core tastes with ([[limitations#^H11|H11]]). ^M6
- **M7. The stepping drawn for the reduced body is a picture of its gait stand-in, not of a fly's legs** (`crates/drosophila-core/src/sim/stepping.rs`; [[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]). That body has no legs. The core places the jointed body's legs from the stand-in's cycle: a foot that is down stays where it is on the ground, a foot that is up goes forward lifted by 0.1 mm (hand-set), and the six driven hinges are turned to put the foot there (three until the jointed body got the model's hinges, 2026-11-15). Six hinges can put a foot in one place in many ways; the angles drawn are the ones a search from the standing pose comes to, and are nobody's motor output. The drawn feet are not the feet the world tastes and touches with, which are fixed points of the reduced body's own frame. There is one picture a tick: at 20 mm/s a step's cycle is under four ticks, so in slow motion a swing is seen as one or two poses. In the air and standing the legs are drawn as they stand; they do not fold, and a fly that stops is drawn back on its standing feet within a tick. ^M7
