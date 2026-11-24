---
kind: subject
type: quantity
aliases: [resting potential]
---
The voltage across a neuron's membrane when it is not being driven.

## What the sources say

*2026-11-20, from 18 sources.*

- **What was measured in the fly is a spread, not one number.** Recordings in fly neurons give rest from about −68 mV to about −40 mV, by cell type and by method (table). No source measures one value for "the fly".
- **They agree** that fly neurons rest well above the potassium reversal potential ([[Gouwens 2009#^c21]]: −97 mV in the solutions used, projection neurons far above it even after correction), and that a sodium leak is part of the reason ([[Gouwens 2009#^c22]], [[Gouwens 2009#^c26]]; [[Babski 2024#^c23]] says the same, stated without a measurement).
- **They differ by cell type, even within one preparation.** The three tibia flexor motor neurons of one leg rest at −68, −60 and −48 mV ([[Azevedo 2020#^c03]]), a 20 mV spread (our arithmetic), and the authors tie resting potential to anatomy, input resistance and spontaneous rate ([[Azevedo 2020#^c32]], an interpretation). Each type was stereotyped across flies ([[Azevedo 2020#^c31]]).

| Source | Cell type | Rest | Preparation and method | Claim |
|---|---|---|---|---|
| [[Azevedo 2020]] | tibia flexor motor neurons, fast / intermediate / slow | −68 / −60 / −48 mV (means, 15 / 11 / 14 cells) | in vivo whole-cell, fly not moving its leg; corrected by −13 mV | [[Azevedo 2020#^c03]] |
| [[Azevedo 2020]] | other flexor motor neurons, one cell each | −55 (silent), about −53 (12 Hz), about −51 mV (28 Hz) | same | [[Azevedo 2020#^c29]] |
| [[Gouwens 2009]] | antennal lobe projection neurons (mostly DM1) | −47.8 ± 1.6 mV raw whole-cell; −57.8 ± 1.5 mV needed to fire at the cell-attached rate (12 cells) | in vivo whole-cell, +13 mV junction potential subtracted | [[Gouwens 2009#^c16]] |
| [[Gouwens 2009]] | same | about −55 to −60 mV with olfactory input; about −65 mV without | estimate from firing rate and an equivalent-circuit model, corrected for seal conductance | [[Gouwens 2009#^c17]] |
| [[Liu 2015]] | thermosensory projection and local neurons | about −40 mV | in vivo, estimated by matching whole-cell to cell-attached spike rate; not corrected for the junction potential | [[Liu 2015#^c02]], [[Liu 2015#^c04]] |
| [[McCarthy 2011]] | large ventrolateral clock neurons | −57.0 ± 2.43 mV (trough, 5 cells); one cell oscillated −55 to −40 mV | brain explant, whole-cell | [[McCarthy 2011#^c07]], [[McCarthy 2011#^c04]] |
| [[Hurkey 2023]] | flight motoneurons | about −60 mV | dissected nerve cord, whole-cell, soma | [[Hurkey 2023#^c12]] |
| [[Babski 2024]] | octopaminergic descending neurons | −40 to −20 mV: an inclusion criterion, not a measurement | in vivo whole-cell | [[Babski 2024#^c22]] |

- **The methods are not the same, and the differences are of the size of the spread.** A junction potential of 13 mV was measured by [[Gouwens 2009#^c18]] and subtracted there and in [[Azevedo 2020#^c01]]; [[Liu 2015#^c04]] did not correct, and [[Kazama 2009#^c19]] did not correct its held voltages. A whole-cell patch can depolarise a cell through the seal conductance ([[Gouwens 2009#^c19]], [[Gouwens 2009#^c20]], [[Liu 2015#^c05]]), and [[Gouwens 2009#^c15]] saw firing rise at once on break-in. [[Azevedo 2020#^c02]] took rest from periods of a still leg; [[Groschner 2022#^c10]] took it as the most negative value in the first 2 minutes after break-in. For the Liu value, corrected as the other two did, we get about −53 mV (our arithmetic, assuming the same sign of correction).
- **Rest depends on what the cell is receiving.** Projection neurons rest about 5 to 10 mV lower with olfactory input removed than with it intact ([[Gouwens 2009#^c17]], our arithmetic). Blocking synaptic inhibition depolarised warm projection neurons by 6 ± 1 mV and warm-cool projection neurons by 8 ± 4 mV ([[Liu 2015#^c07]], [[Liu 2015#^c08]]). Silencing the glutamate-gated chloride channel GluClα in T4 neurons depolarised them by 11.94 mV in the dark ([[Groschner 2022#^c04]]). Rest did not change in EPG neurons after sleep deprivation ([[Ho 2022#^c03]], ex vivo).
- **Which ions set it.** In projection neurons, lowering external sodium hyperpolarised by about 10 mV, partly through TTX-sensitive and partly through TTX-insensitive channels ([[Gouwens 2009#^c22]], [[Gouwens 2009#^c23]]), also with the pump blocked ([[Gouwens 2009#^c25]]); lowering chloride did nothing ([[Gouwens 2009#^c24]]). The authors estimate a sodium-to-potassium permeability ratio of 0.080 and suggest NALCN as the leak ([[Gouwens 2009#^c26]]; an estimate resting on the assumption that only these two ions pass, and a suggestion).
- **What models assume.** The leaky integrate-and-fire models of the fly use one rest for every neuron: −52 mV in [[Shiu 2024#^c06]], [[An 2026#^c02]], [[Minnick 2026#^c02]] and [[Kakaria 2017#^c03]]; −55 mV in the passive lateral horn model of [[Liu 2022#^c30]]; −60 mV for the flight motoneuron model, set to match the recorded cells ([[Hurkey 2023#^c42]], [[Hurkey 2023#^c12]]); a leak reversal of −65.0 mV in the T4 model ([[Groschner 2022#^c19]]). A macaque cortex model, not of the fly, uses −65 mV ([[Schuecker 2017#^c07]]). Models with trained rest give each cell type its own: starting values with mean 0.5 in arbitrary units, trained further ([[Lappalainen 2024#^c18]], [[Lappalainen 2024#^c25]]), and a value drawn around 40 mV, trained ([[Ozdil 2026#^c05]]). Each cell type of [[Lappalainen 2024#^c05]] has one rest; merging cell types into three, with shared rest, gave predictions as poor as random parameters ([[Lappalainen 2024#^c36]]; a model of non-spiking optic lobe neurons).
- **Not settled by these.** Which of the recorded values is the rest of an intact fly neuron: the raw, the corrected or the estimated one. Whether any one value fits most central neurons. [[Pospisil 2024#^c21]] says the average voltage of the fly's neurons is not available; [[Pospisil 2024#^c20]] says differences in voltage between neurons can break the link between connectome and dynamics. [[Shiu 2024#^c52]] did not test the model's robustness to rest, because scaling the synaptic weight scales the distance between rest and threshold.

**Against the model's assumption** (one rest, −52 mV, for every neuron):

- The fly recordings that compare cell types or input conditions find differences, from −68 to −48 mV in one set of motor neurons ([[Azevedo 2020#^c03]]), and from −65 to −55 mV in one type of projection neuron by input ([[Gouwens 2009#^c17]]). One value for all neurons has no fly measurement behind it.
- The model's distance to threshold is 7 mV ([[An 2026#^c02]]). The recorded rests above would put cells from 3 mV below −45 mV (the slow motor neuron, −48 mV, [[Azevedo 2020#^c03]]) to 20 mV or more below it (our arithmetic, taking the model's −45 mV threshold, which none of these papers measured). Whether the fly's threshold is −45 mV is not in these claims.
- Cells at rest are not silent: projection neurons, flexor motor neurons and clock neurons fired spontaneously ([[Gouwens 2009#^c16]], [[Azevedo 2020#^c29]], [[McCarthy 2011#^c04]]), and warm projection neurons were under tonic inhibition ([[Liu 2015#^c07]]). This bears on a model that has no ongoing activity (Q016), though these are single cell types and mostly in dissected or fixed flies.

**For it:**

- The −52 mV lies inside the measured range: it is near the −51 to −55 mV of three of the single flexor motor neurons ([[Azevedo 2020#^c29]]) and the −53 mV of the corrected Liu value (our arithmetic above). The slow flexor motor neuron, at −48 mV and 3 mV from the model's threshold, is the nearest fly cell to the model's 7 mV gap in these claims ([[Azevedo 2020#^c03]]).
- [[Babski 2024#^c22]] and [[Liu 2015#^c02]] put rest far more depolarised (−40 to −20 mV; −40 mV) than any model here; one is a selection rule and the other an uncorrected estimate, so neither is a firm measurement against the model.

*Added 2026-11-24, from the 10 sources read for the eye.*

- **Photoreceptors rest lower than the single value of the model, in every fly recording given.** Dark resting potentials of R1-R6 in vivo, by sharp electrode (table). No source on this page records a photoreceptor near −52 mV. Taking the model's −52 mV, the recorded values lie 8 to 25 mV below it (our arithmetic, from [[Zheng 2006#^c01]]).

| Source | Cell type | Dark rest | Preparation and method | Claim |
|---|---|---|---|---|
| [[Zheng 2006]] | R1-R6, in the retina | −60 to −77 mV | in vivo, sharp electrode, 25 °C | [[Zheng 2006#^c01]] |
| [[Zheng 2006]] | R1-R6 axons in the lamina | −65 to −80 mV | in vivo, sharp electrode | [[Zheng 2006#^c03]] |
| [[Juusola 2001]] | R1-6, green-sensitive | −60 to −75 mV | in vivo, sharp electrode, 25 °C | [[Juusola 2001#^c01]] |
| [[Dau 2016]] | R1-R6, wild type | −61.8 ± 1.74 mV (SEM, 5 cells) | in vivo, sharp electrode, 19 °C | [[Dau 2016#^c02]] |
| [[Dau 2016]], [[Juusola 2017]], [[Song 2012]] | R1-R6 | below −50 mV; below −60 mV; below −60 mV | in vivo; cells were kept for study by this rule, so a floor, not a mean | [[Dau 2016#^c01]], [[Juusola 2017#^c01]], [[Song 2012#^c27]] |
| [[Fenk 2022]] | LC14 (a visual projection neuron) | −72.5 mV mean (6 cells, SD 5.5 mV) | whole-cell, in vivo | [[Fenk 2022#^c09]] |
| [[Zheng 2006]] | large monopolar cells (LMCs) | −40 to −70 mV | in vivo, sharp electrode | [[Zheng 2006#^c07]] |
| [[Behnia 2014]] | one medulla neuron per fly | near −60 mV with small injected current | in vivo whole-cell | [[Behnia 2014#^c22]] |
| [[Gruntman 2018]] | T4 | held at about −65 mV (not junction-corrected) | in vivo whole-cell; set by 0 to 3 pA of current | [[Gruntman 2018#^c03]] |

- **They agree on photoreceptors:** about −60 to −77 mV, across three groups, with the same kind of electrode. The Dau, Juusola and Song floors are selection rules and add no mean ([[Song 2012#^c27]]). Cells that were chosen because they responded above 40 to 50 mV are a selected sample.
- **What a light does to the photoreceptor is a depolarisation, measured in the fly.** A bright flash takes it up to about 75 mV in some cells ([[Juusola 2001#^c01]]); the response to a saturating pulse is above 40 mV ([[Dau 2016#^c01]]). Under steady bright light the mean level stays 25 to 40 mV above the dark rest ([[Juusola 2001#^c05]]). Rest is therefore not a threshold for a spike, and the cell moves tens of millivolts from it.
- **Lamina feedback bears on the photoreceptor's rest.** The histamine-less mutant rests about 6 mV more depolarised than wild type ([[Dau 2016#^c03]]), by 5.3 mV in the staircase experiment ([[Dau 2016#^c39]]); feeding it histamine brings the rest back to wild type ([[Dau 2016#^c36]]). Warming shibire TS1 flies above 27 °C hyperpolarises their photoreceptors 10 to 15 mV below wild type ([[Zheng 2006#^c17]]), and wild type fell 3.0 ± 5.2 mV and shibire 17.5 ± 6.2 mV from 20 to 30 °C ([[Zheng 2006#^c18]]). The authors of both explain this by excitatory feedback from lamina cells that is active in the dark ([[Dau 2016#^c28]], [[Zheng 2006#^c21]]; interpretations). The two manipulations differ (no histamine; vesicle release blocked by heat), and the sources do not say which cell supplies the feedback.
- **What the sources give for a model of the cell, as a model.** [[Song 2012#^c23]] has a chloride leak set the model's rest, and [[Song 2012#^c22]] starts its voltage at −70 mV, with the light channel's reversal at 0 mV ([[Song 2012#^c21]]). [[Zheng 2006#^c33]], a schematic account, gives −85 mV without feedback and −75 mV with it. [[Dau 2016#^c22]] says without feedback the cell rests low through its potassium conductances (an interpretation).
- **Rest of the cells after the photoreceptor.** LMCs rest from −40 to −70 mV, a 30 mV spread within one type ([[Zheng 2006#^c07]]). Their mean potential moved by less than 5 mV between darkness and naturalistic light ([[Zheng 2006#^c32]]). That bears on a unit that rests at a level and then moves with light: for this cell the move in mean is small. The T4 value is a held level chosen by the experimenters, with no corrected rest of the cell itself ([[Gruntman 2018#^c03]]); [[Gruntman 2018#^c04]] says the baseline was usually stable. Behnia holds between −50 and −60 mV and takes that range as the likely physiological rest, with no change in the light responses ([[Behnia 2014#^c22]]).
- **Models of the optic lobe set a leak level per cell, not one.** [[Borst 2025#^c10]] uses −50 mV for every neuron except L1 to L3, at −20 mV; it is a model parameter, fitted to calcium-imaging step responses of 13 cell types, not to voltage. [[Gruntman 2018#^c26]] uses −65 mV for T4, matching the level the cells were held at. [[Borst 2025#^c39]] says a sag in a response would need a rather hyperpolarised rest (an interpretation). [[Fendl 2020#^c38]] found Ih, a hyperpolarisation-activated channel, in the dendrite area of T4 and T5 in fixed brains; it says where the channel is and gives no voltage.
- **Not settled by these.** Whether the sharp-electrode photoreceptor values include any junction or seal error, which the claims do not say. A resting value for the cells between (L1 to L5, Mi, Tm, Mi1) is not here. The corrected rest of T4 and T5 is not here.

**Against the model's assumption** (one rest, −52 mV): photoreceptors rest at −60 to −77 mV in three groups of recordings ([[Zheng 2006#^c01]], [[Juusola 2001#^c01]], [[Dau 2016#^c02]]), LMCs over a 30 mV range ([[Zheng 2006#^c07]]), and a lamina-feedback manipulation moves a photoreceptor's rest by about 6 mV ([[Dau 2016#^c03]]). The optic-lobe models that give cells their own level ([[Borst 2025#^c10]], [[Gruntman 2018#^c26]]) agree in kind.

**For it:** none of these claims. The nearest is Behnia's −50 to −60 mV for a medulla neuron ([[Behnia 2014#^c22]]), which was held and not measured.

*Added later on 2026-11-24, from [[Weckstrom 2010]] and [[Mansour 2026]]: the first cells of the eye in two larger flies.*

- **Blowfly, in the dark, against the body** (sharp electrodes; means of cells kept only if below a limit, so the limits shape them): photoreceptor terminals in the lamina −60.3 ± 3.9 mV (SD, 32 cells; [[Weckstrom 2010#^c12]]), L1 and L2 −41.6 ± 8.1 mV (18; [[Weckstrom 2010#^c13]]), cells taken to be L3 −59 ± 8.4 mV (7; [[Weckstrom 2010#^c14]]).
- **The same cells across their own membranes.** The space around them in the lamina is 27.6 mV below the retina's ([[Weckstrom 2010#^c05]]), so the article puts the terminal at −33 mV, L1 and L2 at −14 mV and L3 at −31 mV ([[Weckstrom 2010#^c15]], by subtracting one mean from others). A voltage recorded against the body is therefore not the voltage a channel in that cell's membrane sees. The *Drosophila* recordings in the table above are against the body too; whether the same correction applies to them is not known to the project.
- **Housefly:** only the limits for keeping a recording, below −60 mV for photoreceptors and below −30 mV for lamina cells ([[Mansour 2026#^c01]], [[Mansour 2026#^c02]]).
- **L1 and L2 rest about 19 mV above the photoreceptor's terminal and about 17 mV above L3** (our arithmetic, from the three means). The model gives every cell one resting level.

## In the project

- One value for every neuron, which is also the value a neuron is reset to after a spike: [model.rs:68](../../crates/drosophila-core/src/kernel/model.rs#L68) `v_rest: -52.0,`
- [[limitations#^B1|limitation B1]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c02|c02]] *model*. Resting potential and reset potential are both -52 mV, and the spike threshold is -45 mV, so a neuron is 7 mV from threshold at rest.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c01|c01]] *definition*. Liquid junction potential: the membrane voltages are corrected by subtracting 13 mV, so the reported resting potentials are 13 mV more negative than the raw record.
- [[Azevedo 2020#^c02|c02]] *definition*. The intrinsic properties of the three motor neurons (resting potential, spontaneous firing rate, input resistance) were calculated from periods when the fly was not moving.
- [[Azevedo 2020#^c03|c03]] *measurement*. Resting membrane potential differs between the three tibia flexor motor neurons: −68 mV for the fast one, −60 mV for the intermediate one and −48 mV for the slow one.
- [[Azevedo 2020#^c28|c28]] *measurement*. A recording from a motor neuron in the R81A06-Gal4 line rested at −67 mV; passive flexion hyperpolarised it and extension caused an 8 mV EPSP.
- [[Azevedo 2020#^c29|c29]] *measurement*. Other flexor motor neurons, one example each, rested at −55 mV and did not spike at rest; at about −53 mV with a spontaneous rate of 12 Hz; at about −51 mV with 28 Hz and an input resistance of 486 MΩ.
- [[Azevedo 2020#^c30|c30]] *observation*. The other tibia flexor neurons recorded had no more extreme properties than the fast and the slow neurons shown, and showed the same relation of morphology, intrinsic properties and force.
- [[Azevedo 2020#^c31|c31]] *observation*. Each of the three motor neurons was stereotyped across flies in its anatomy, physiology and function.
- [[Azevedo 2020#^c32|c32]] *interpretation*. The authors conclude that a systematic relationship holds between a motor neuron's anatomy, input resistance, resting potential and spontaneous firing rate.

### [[Babski 2024]]

Female D. melanogaster, 2 to 3 days old, reared at 25 °C (recording temperature not stated); tdc2-Gal4 > GFP; in vivo whole-cell patch clamp (current clamp) of octopaminergic descending neurons, head-fixed, legs free (flailing) or on an air-floating ball; 16 VMmd, 19 VMlb and 6 VL neurons recorded, of which 7, 11 and 6 were confirmed descending.

- [[Babski 2024#^c22|c22]] *measurement*. Cells were accepted only if their membrane potential was between −40 and −20 mV.
- [[Babski 2024#^c23|c23]] *interpretation*. Fly neurons typically have membrane potential in the range of −40 to −20 mV, which the authors attribute to a persistent sodium conductance.

### [[Behnia 2014]]

Drosophila melanogaster, sex not stated, 1 to 2 days after eclosion, awake and immobilised, at room temperature (no number given); in vivo whole-cell current-clamp recording from the cell body of one medulla neuron per fly; light from a projector on a screen in front of the fly; voltage only, no spikes reported either way.

- [[Behnia 2014#^c22|c22]] *observation*. The recorded cells sit near -60 mV once a small current is injected, and the authors say that holding between -50 and -60 mV did not change the character of the light responses; they take that range to span the likely physiological resting potentials.

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c10|c10]] *model*. The leak reversal potential is -50 mV for every neuron, except L1 to L3, where it is -20 mV.
- [[Borst 2025#^c39|c39]] *interpretation*. A non-inactivating K-channel could produce the sag only if the cell's resting potential were rather hyperpolarized, whereas inactivating A-type K-channels could affect only the rebound.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c13|c13]] *observation*. All fly photoreceptors depolarise in response to light.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c04|c04]] *measurement*. At the start of tethered flight the spike rate and the membrane potential of RRN fell strongly and stayed low throughout flight.

### [[Dau 2016]]

Drosophila, wild-type Canton-S and the histamine-less null mutant hdc JK910, 3 to 7 days old females (in vivo), 19 ± 1 °C; sharp-electrode intracellular recordings from R1-R6 somata in the intact fly in current clamp, with a 525 nm LED; whole-cell patch clamp of dissociated ommatidia at 20 ± 1 °C; ERG; electron micrographs.

- [[Dau 2016#^c01|c01]] *measurement*. In darkness the resting potential of wild-type (Canton-S) R1-R6 photoreceptors recorded in vivo was below -50 mV, and the response to a saturating bright pulse was above 40 mV.
- [[Dau 2016#^c02|c02]] *measurement*. Dark-adapted wild-type R1-R6 photoreceptors rest at -61.8 ± 1.74 mV (mean ± SEM, 5 cells), in vivo.
- [[Dau 2016#^c03|c03]] *observation*. Photoreceptors of the histamine-less mutant hdc JK910 rest about 6 mV more depolarised than wild type in darkness, in vivo.
- [[Dau 2016#^c22|c22]] *interpretation*. Without the depolarising feedback conductances, a photoreceptor's resting potential in darkness settles to low values, hyperpolarised by its strong intrinsic potassium conductances.
- [[Dau 2016#^c28|c28]] *interpretation*. Interneuron feedback is an excitatory input to R1-R6 photoreceptors that is stronger in darkness, because the lamina cells receive less histamine and so are more depolarised than in light; hence a photoreceptor's resting potential is more depolarised with feedback than without.
- [[Dau 2016#^c36|c36]] *observation*. Feeding histamine to the mutant restores on- and off-transients in the ERG, and lowers the photoreceptors' resting potentials to the wild-type level (the rescued cells differ from the mutant's, p = 0.021, but not from wild type, p = 0.384).
- [[Dau 2016#^c39|c39]] *measurement*. The mutant's resting potential was about 5.3 mV higher than wild type's before stimulation in the staircase experiment (p = 0.013).

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c38|c38]] *observation*. Ih, a hyperpolarisation-activated channel, is found in the dendrite area of T4 and T5 (medulla layer 10 and lobula plate layer 1, as the article writes it).

### [[Fenk 2022]]

Female Drosophila melanogaster (and D. suzukii for one figure), reared at 25 °C; 36 to 60 hours old for patch clamp, 2 to 5 days old for flight and walking; head fixed to the thorax and tethered; whole-cell current clamp from LC14, HS and VS cells with the bath at 25 to 26 °C; retina position followed by tracking the deep pseudopupil under infrared light.

- [[Fenk 2022#^c09|c09]] *measurement*. The mean baseline membrane voltage of the six LC14 cells was −72.5 mV without optogenetic activation and −71.1 mV with it, with a standard deviation of 5.5 mV.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c15|c15]] *observation*. Firing rates of projection neurons generally rose immediately after the membrane patch was ruptured to go from cell-attached to whole-cell recording.
- [[Gouwens 2009#^c16|c16]] *measurement*. In current-clamp whole-cell mode, projection neurons with no injected current had a resting potential of −47.8 ± 1.6 mV (mean ± s.e.m.), and had to be held at −57.8 ± 1.5 mV to fire at the rate they had cell-attached (n = 12 cells).
- [[Gouwens 2009#^c17|c17]] *measurement*. The resting potential of projection neurons, after correcting for the seal conductance, is estimated at about −55 to −60 mV with spontaneous input from olfactory receptor neurons intact and about −65 mV with that input removed.
- [[Gouwens 2009#^c18|c18]] *measurement*. A junction potential of +13 mV was measured between the potassium aspartate internal solution and the saline, and subtracted from all membrane potentials.
- [[Gouwens 2009#^c19|c19]] *model*. An equivalent-circuit model predicts that going from cell-attached to whole-cell recording depolarizes a projection neuron by several millivolts through the seal conductance, by an amount that depends on the input resistance, the seal resistance and the ongoing synaptic current.
- [[Gouwens 2009#^c20|c20]] *interpretation*. The difference between whole-cell and cell-attached firing is attributed to the seal conductance, and the authors say this partly accounts for the depolarized resting potentials consistently reported for Drosophila neurons.
- [[Gouwens 2009#^c21|c21]] *observation*. Projection neurons rest well above the potassium reversal potential, which is −97 mV in the solutions used, even after correction for the seal conductance.
- [[Gouwens 2009#^c22|c22]] *measurement*. Lowering external sodium hyperpolarized the resting potential of projection neurons by about 10 mV (voltage-clamp ramp estimate).
- [[Gouwens 2009#^c23|c23]] *observation*. The hyperpolarization produced by lowering external sodium was partially blocked by tetrodotoxin and so is carried partly by TTX-sensitive and partly by TTX-insensitive channels.
- [[Gouwens 2009#^c24|c24]] *observation*. Lowering external chloride did not change the resting potential, and the authors conclude there is little chloride current at rest.
- [[Gouwens 2009#^c25|c25]] *observation*. Lowering external sodium still hyperpolarized the membrane when the sodium-potassium pump was blocked with digoxin, so the effect is unlikely to come from a change in pump current.
- [[Gouwens 2009#^c26|c26]] *interpretation*. Assuming that only sodium and potassium are permeant, the sodium-to-potassium permeability ratio of projection neurons at rest is estimated at 0.080, and a candidate for the sodium leak is the Drosophila homolog of the NALCN channel.
- [[Gouwens 2009#^c36|c36]] *definition*. In recordings with the pipette in place, a membrane potential for the sweeps of Figure 7 is defined as the trace low-pass filtered at 20 Hz to remove spikes and averaged over the four-second sweep.
- [[Gouwens 2009#^c37|c37]] *definition*. The cell-attached membrane potential was estimated as the whole-cell potential at which the cell's firing rate equalled its cell-attached rate.
- [[Gouwens 2009#^c38|c38]] *definition*. The resting potential from voltage ramps is the potential at which a straight-line fit of the current-voltage curve crosses zero, fitted below the range where large inward currents and escaping spikes begin.
- [[Gouwens 2009#^c39|c39]] *definition*. Resting potentials estimated from the zero-current point of voltage ramps were used to test ion dependence, and the antennae were removed in those experiments.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c04|c04]] *measurement*. In the dark, silencing GluClα in T4 depolarised the resting membrane potential by 11.94 mV on average.
    - supported by [[Groschner 2022#^c05]]
    - supported by [[Groschner 2022#^c07]]
- [[Groschner 2022#^c10|c10]] *definition*. The resting potential was taken as the most negative membrane potential in the first 2 minutes after break-in, in darkness and with no holding current, and only cells more negative than −25 mV were characterised further.
- [[Groschner 2022#^c19|c19]] *model*. The reversal potentials used for the model were −71 mV for glutamate, −21 mV for acetylcholine and −68 mV for GABA, with a leak reversal potential of −65.0 mV.
- [[Groschner 2022#^c29|c29]] *measurement*. The peak voltage response of T4 to the ON edge was 18.10 ± 0.77 mV in wild type (53 cells) and 13.63 ± 1.05 mV with GluClα silenced (30 cells, P = 0.0008).

### [[Gruntman 2018]]

Female D. melanogaster, 1 to 2 days old, reared in constant light at 24 °C; in vivo whole-cell current-clamp recordings from T4 cell bodies (split-GAL4 SS02344 driving GFP), head-fixed, left side of the brain, green LED display; 17 cells. The model is a passive conductance-based T4 on an EM reconstruction (NEURON), fitted to the recordings.

- [[Gruntman 2018#^c03|c03]] *measurement*. The membrane potential of recorded T4 cells was set to about −65 mV (not corrected for the liquid junction potential), which needed a constant hyperpolarising current of 0 to 3 pA.
- [[Gruntman 2018#^c04|c04]] *observation*. The baseline membrane potential of T4 was typically stable before the stimulus.
- [[Gruntman 2018#^c26|c26]] *model*. In the model the excitatory reversal potential is 0 mV, the inhibitory −70 mV and the resting potential −65 mV.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c03|c03]] *observation*. The resting membrane potential and the spike threshold of EPG neurons did not change after sleep deprivation.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c12|c12]] *measurement*. Resting membrane potential of the flight motoneurons in the dissected preparation is about -60 mV.
- [[Hurkey 2023#^c42|c42]] *model*. The leak conductance of a model motoneuron is 0.008624 µS, and its leak reversal potential is -60 mV.
- [[Hurkey 2023#^c43|c43]] *model*. The reversal potentials of the model are 55 mV for sodium and -72 mV for potassium.

### [[Juusola 1995a]]

Blowfly (Calliphora vicina), both sexes, adults, not Drosophila. Intracellular recordings from R1-6 photoreceptor somata, from large monopolar cells (LMC) of the lamina and (three times) from photoreceptor axon terminals, at room temperature, in the dark and at eight backgrounds of a point-like LED (555 nm) up to about 500,000 photons/s.

- [[Juusola 1995a#^c01|c01]] *measurement*. In blowflies, the dark-adapted photoreceptor responds to light steps of exponentially increasing intensity with graded depolarisations that saturate between 55 and 70 mV and then decay slowly to a plateau set by the light.
- [[Juusola 1995a#^c02|c02]] *measurement*. In blowflies, stable photoreceptor impalements had a maximum dark-adapted response of about 60 mV and an input resistance above 30 MΩ.
- [[Juusola 1995a#^c04|c04]] *observation*. In blowflies, the LMC is identified as L3 by a low dark resting potential and an off spike; LMC types differ in resting potential and input resistance. No resting potential is given in mV.
- [[Juusola 1995a#^c06|c06]] *measurement*. In blowflies, dark-adapted LMC on-transients saturated with 2-ms light steps of 200 photons/s, hyperpolarising the LMC 40 to 58 mV below its dark resting potential.
- [[Juusola 1995a#^c10|c10]] *measurement*. In blowflies, at a background of 500,000 photons/s the photoreceptor's contrast responses sit on a mean depolarisation of about 20 mV above its dark resting potential.
- [[Juusola 1995a#^c11|c11]] *measurement*. In blowflies, the mean photoreceptor potential rises with the background light and usually saturates 20 to 25 mV above the dark resting potential.
- [[Juusola 1995a#^c12|c12]] *observation*. In blowflies, the mean LMC potential hyperpolarises (in LMCs with large responses) at low backgrounds but, at high backgrounds, returns towards or beyond the dark resting potential.
- [[Juusola 1995a#^c13|c13]] *observation*. In blowflies, an LMC exposed to a change of background (a contrast step) within 300 ms returns its membrane potential towards the dark-adapted value, unlike a photoreceptor.
- [[Juusola 1995a#^c34|c34]] *interpretation*. In blowflies, cutting off the tonic transmitter release can depolarise the LMC by less than 10 mV; the off transient, which is larger and comes with a conductance increase, therefore cannot be explained by the closing of transmitter-gated channels alone.
- [[Juusola 1995a#^c41|c41]] *definition*. In the figures, zero on the voltage scale is each cell's dark resting potential.
- [[Juusola 1995a#^c54|c54]] *interpretation*. In blowflies, the power spectra and variance of the LMC noise indicate that there is tonic transmitter release affecting the LMCs even in darkness.

### [[Juusola 2001]]

Wild-type red-eyed Drosophila melanogaster, 1 to 7 days old, sex not stated, intact fly in vivo at 25°C; intracellular sharp-electrode recordings (current clamp) from green-sensitive R1-6 photoreceptors through a hole in the dorsal cornea; green LED point source of about 2°, five adapting backgrounds in about 1-log-unit steps (about 300 to 3 × 10^6 effective photons/s), Gaussian contrast stimuli and injected current.

- [[Juusola 2001#^c01|c01]] *measurement*. In the dark the resting potential of the photoreceptor is between −60 and −75 mV, and a bright 1-ms flash depolarises it, to a maximum of about 75 mV in some cells, before it returns towards rest.
- [[Juusola 2001#^c05|c05]] *measurement*. Under steady bright light the photoreceptor's mean potential levels off at 25 to 40 mV above the dark resting potential, and its voltage noise variance is much reduced.

### [[Juusola 2017]]

Adult Drosophila melanogaster, wild type (Canton-S and Berlin, red-eyed) and the histamine-free mutant hdc JK910, 2 to 10 days old, sex not stated; in vivo sharp-electrode recordings from R1-R6 photoreceptors at 19 or 25 °C (high-speed video of rhabdomeres at 21 °C), reared at 18 °C; and simulations of the authors' stochastic photoreceptor model.

- [[Juusola 2017#^c01|c01]] *measurement*. Cells that were kept for study typically rested below -60 mV in darkness and gave responses above 45 mV to saturating light pulses.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c03|c03]] *model*. Every model neuron has a resting potential of −52 mV.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c19|c19]] *definition*. In current clamp the projection neurons were held at about −50 or −60 mV by injected current of −10 to −40 pA, and the voltages were not corrected for a 13 mV liquid junction potential.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c04|c04]] *model*. Each neuron's voltage follows a first-order equation: the time constant times the rate of change of voltage equals minus the voltage plus the summed synaptic input, plus a resting potential, plus an external input. The authors call it mathematically equivalent to common firing-rate models.
- [[Lappalainen 2024#^c05|c05]] *model*. All neurons of one cell type share one time constant and one resting potential.
- [[Lappalainen 2024#^c18|c18]] *model*. Resting potentials start as draws from a Gaussian with mean 0.5 and variance 0.05, in arbitrary units.
- [[Lappalainen 2024#^c25|c25]] *model*. Resting potentials were additionally trained, for 150,000 iterations, with a penalty on the time-averaged response of the central cell of every type, so as to give configurations with activity that is neither zero nor exploding in any neuron.
- [[Lappalainen 2024#^c36|c36]] *model*. Merging all 37 excitatory, 22 inhibitory and 4 mixed cell types into three types, with shared time constants, resting potentials and unitary synapse strengths, gave predictions as poor as those of random parameters.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c02|c02]] *measurement*. The native resting potential of the thermosensory projection neurons and local neurons was estimated at about -40 mV, from the spontaneous spike rate in cell-attached mode matched by the spike rate in whole-cell mode.
- [[Liu 2015#^c03|c03]] *model*. For warm projection neurons, whose spontaneous spikes were typically not visible in cell-attached recordings, the resting potential was assumed to be about -40 mV and not measured.
- [[Liu 2015#^c04|c04]] *definition*. All membrane potentials reported are uncorrected for a liquid junction potential of -13 mV.
- [[Liu 2015#^c05|c05]] *observation*. In small neurons the seal conductance of a whole-cell recording can depolarise the cell a little, so a constant hyperpolarising current was often injected to bring the cell back to its native resting potential.
- [[Liu 2015#^c07|c07]] *measurement*. Blocking synaptic inhibition depolarised warm projection neurons by 6 ± 1 mV (mean ± s.e.m.), which the authors take to show that these cells are under tonic inhibition.
- [[Liu 2015#^c08|c08]] *measurement*. Blocking synaptic inhibition depolarised warm-cool projection neurons by 8 ± 4 mV (mean ± s.e.m.) with modest effects on their thermal responses.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c20|c20]] *model*. The synaptic reversal potential of the PN to LHN synapse is estimated to be about 45 mV above rest, so the uEPSPs (0.4 to 6.6 mV) are small beside the driving force.
- [[Liu 2022#^c30|c30]] *model*. The model's resting membrane potential is set to −55 mV.

### [[Mansour 2026]]

Housefly (Musca domestica, not Drosophila), female, adult, age not stated; in vivo, head-fixed, sharp-electrode intracellular recording from R1-R6 photoreceptors and from L1-L3 lamina monopolar cells (mostly L1 or L2, not stained), at 25 ± 1 °C, with a 3° point light source on the cell's receptive field; a few comparison numbers for Drosophila Canton-S are from the authors' earlier work. A model of the photoreceptor to LMC circuit, with no free parameters, is checked against the recordings.

- [[Mansour 2026#^c01|c01]] *measurement*. In the dark the resting potential of the R1-R6 photoreceptors of the housefly was more negative than −60 mV in the recordings that were kept, and their response to a 100 ms saturating light pulse was at least 45 mV.
- [[Mansour 2026#^c02|c02]] *measurement*. In the dark the resting potential of the lamina monopolar cells L1 to L3 of the housefly was more negative than −30 mV in the recordings that were kept, and their largest response was at least 20 mV.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c04|c04]] *measurement*. One representative lLNv oscillated in resting potential between -55 and -40 mV, with a burst of six to eight action potentials in the depolarised phase.
- [[McCarthy 2011#^c07|c07]] *measurement*. The mean resting potential of lLNv before glutamate was added was -57.0 ± 2.43 mV (n = 5).

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c02|c02]] *model*. The resting potential of every neuron is −52 mV.

### [[Nikolaev 2009]]

Drosophila melanogaster, females 4 days after eclosion, Oregon-R, Canton-S, ort6 and L2-shi(TS1) lines with controls; in vivo intracellular recordings from photoreceptors (R1 to R6) and large monopolar cells (LMCs, L1 to L3 not told apart) with the fly held in a brass holder, head at 19, 25 or 30 °C; naturalistic light series from a LED, 5 degrees across, at three mean levels.

- [[Nikolaev 2009#^c24|c24]] *measurement*. With L2 feedback reduced (30 °C), the mean voltage of L2-shi photoreceptors, measured in the soma over 1 to 20 s, is 3.0 mV more hyperpolarised than wild type (mean ± SD 0.8 mV, 6 cells).
- [[Nikolaev 2009#^c25|c25]] *measurement*. With L2 feedback reduced (30 °C), L2-shi LMCs are 11.0 mV more depolarised than wild-type LMCs over 1 to 20 s (mean ± SD 0.5 mV, 5 cells).
- [[Nikolaev 2009#^c37|c37]] *measurement*. Photoreceptor recordings were kept only if the resting potential in darkness was below -60 mV and the maximum response to bright naturalistic light above 35 mV; LMC recordings if the resting potential was below -30 mV and the maximum response above 15 mV at 19 to 25 °C (above 10 mV for ort6).

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c05|c05]] *model*. Resting potentials are first drawn from a normal distribution with mean 40 mV and standard deviation 5 mV, with a floor of 0 mV, and are then trained; neurons of the same cluster share one.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c20|c20]] *interpretation*. The best linear account of the nonlinear dynamics is proportional to the connectome only in a narrow set of situations; differences in voltage, reversal potential, conductance and membrane time constant between neurons can all break the proportionality.
- [[Pospisil 2024#^c21|c21]] *interpretation*. The parameters needed to evaluate the fly's dynamics, including average voltage, membrane time constants and postsynaptic currents of the synapse types, are not available.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c07|c07]] *model*. The reset potential is -65 mV and the leak potential is -65 mV.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c06|c06]] *model*. The resting potential is set to -52 mV.
- [[Shiu 2024#^c07|c07]] *model*. The reset potential after a spike is set to -52 mV, equal to the resting potential.
- [[Shiu 2024#^c52|c52]] *interpretation*. The robustness to resting potential and threshold was not tested, because scaling W_syn is the same as scaling the distance between rest and threshold.

### [[Song 2012]]

Drosophila melanogaster R1-R6 outer photoreceptors. Whole-cell voltage clamp of dissociated ommatidia from newly eclosed w1118 flies at room temperature (20 ± 1 °C), and intracellular voltage recordings in vivo with sharp electrodes from wild-type red-eye flies at 25 °C (19 °C for the species comparison). A stochastic model of 30,000 microvilli with a Hodgkin-Huxley cell body, compared with those recordings.

- [[Song 2012#^c21|c21]] *model*. The reversal potential of the light-sensitive channels is set to 0 mV, so each microvillus's current falls as the membrane depolarises.
- [[Song 2012#^c22|c22]] *model*. The model's membrane voltage is initialised at the resting potential of -70 mV.
- [[Song 2012#^c23|c23]] *model*. The conductance of the chloride leak sets the resting potential of the model cell, and the light-dependent conductance is not a separate part of the cell body, since the cascade stands for it.
- [[Song 2012#^c27|c27]] *measurement*. Cells chosen for the recordings had a dark-adapted resting potential below -60 mV and responses above 50 mV to saturating light impulses.

### [[Weckstrom 2010]]

Blowfly (Calliphora vicina), intact restrained animals; sex, age, temperature not stated. Intracellular and extracellular recording (single-electrode current clamp and voltage clamp) from photoreceptor somata and axon terminals and from large monopolar cells (LMCs) L1 to L3, with a 555 nm LED stimulus of 0.8 degrees; light in photons absorbed per R1-6 photoreceptor per second. Potentials are relative to the retinal extracellular space unless the claim says the body cavity.

- [[Weckstrom 2010#^c01|c01]] *definition*. The presynaptic membrane potential at the photoreceptor synapse is defined as the intracellular potential of the photoreceptor axon, relative to a reference, minus the extracellular potential (the field potential, FP) next to the synapse, relative to the same reference; the same holds for the membrane potential of the postsynaptic LMC.
- [[Weckstrom 2010#^c05|c05]] *measurement*. In the dark the extracellular space of a lamina cartridge is 27.6 mV (SD 3.5, n = 21) hyperpolarized relative to the extracellular space of the retina.
- [[Weckstrom 2010#^c06|c06]] *measurement*. In permeabilized cells (31 recordings) the potential of the extracellular space of a cartridge in the dark was about -20 to -30 mV.
- [[Weckstrom 2010#^c07|c07]] *measurement*. In the dark the potential of the extracellular space is about -30 mV relative to the body cavity.
- [[Weckstrom 2010#^c12|c12]] *measurement*. The dark resting potential of photoreceptor axon terminals in the lamina, relative to the retinal extracellular space and hence the hemolymph, is -60.3 mV (SD 3.9, n = 32).
- [[Weckstrom 2010#^c13|c13]] *measurement*. The dark resting potential of the LMCs L1 and L2, relative to the retinal extracellular space and hence the hemolymph, is -41.6 mV (SD 8.1, n = 18).
- [[Weckstrom 2010#^c14|c14]] *measurement*. The dark resting potential of putative L3 cells, relative to the retinal extracellular space and hence the hemolymph, is -59 mV (SD 8.4, n = 7).
- [[Weckstrom 2010#^c15|c15]] *measurement*. Subtracting the mean extracellular dark potential of -27.6 mV gives dark transmembrane potentials of -33 mV in the photoreceptor axon terminals, -14 mV in L1 and L2 and -31 mV in L3.
- [[Weckstrom 2010#^c16|c16]] *measurement*. Permeabilizing a photoreceptor soma in the retina depolarizes it from an initial resting potential of about -55 mV to zero relative to the reference in the retinal extracellular space, and its input resistance falls from over 25 MΩ to 1 to 2 MΩ.
- [[Weckstrom 2010#^c17|c17]] *observation*. In the one LMC shown in Figure 2, the original dark resting potential was -55 mV; permeabilization with DMSO moved it to a final -32 mV, taken to indicate the lamina extracellular space, while the hyperpolarizing light response gave way to a depolarizing one.
- [[Weckstrom 2010#^c30|c30]] *observation*. The electrode at the base of the eye, used as the usual reference, did not pick up the extracellular change near the stimulated photoreceptors, and its potential is taken as equal to the ground in the body cavity for all practical purposes.
- [[Weckstrom 2010#^c41|c41]] *interpretation*. The hyperpolarization of the extracellular space in the dark depolarizes the presynaptic membrane to -30 mV, into the operating range of the L-type Ca²⁺ channels thought to sustain transmitter release, and so promotes tonic synaptic activity.
- [[Weckstrom 2010#^c49|c49]] *interpretation*. The processes that hyperpolarize the lamina extracellular space in the dark are not identified; currents that maintain ionic gradients across glial membranes and electrogenic ion pumps in LMCs could contribute.

### [[Zheng 2006]]

Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.

- [[Zheng 2006#^c01|c01]] *measurement*. In the dark, the resting potential of a Drosophila photoreceptor recorded in the retina typically lies between -60 and -77 mV.
- [[Zheng 2006#^c03|c03]] *measurement*. The resting potential of a photoreceptor axon in the lamina varies from -65 to -80 mV, and a bright pulse gives a rapid pre-spike or an enhanced rise followed by a depolarisation of 10 to 40 mV.
- [[Zheng 2006#^c07|c07]] *measurement*. The resting potential of LMCs in the lamina varies from -40 to -70 mV.
- [[Zheng 2006#^c13|c13]] *observation*. In vivo, dark-adapted wild-type and ort P306 photoreceptors have similar resting potentials and similar membrane impedances, the impedance being read from the voltage to a -0.01 nA step.
- [[Zheng 2006#^c17|c17]] *measurement*. Warming shibire TS1 flies above 27 °C hyperpolarises their photoreceptors 10 to 15 mV below the resting potential of wild-type photoreceptors.
- [[Zheng 2006#^c18|c18]] *measurement*. On warming from 20 to 30 °C the dark resting potential of a wild-type photoreceptor drops by 3.0 ± 5.2 mV (n = 8) and that of a shibire TS1 photoreceptor by 17.5 ± 6.2 mV (n = 8).
- [[Zheng 2006#^c21|c21]] *interpretation*. The photoreceptor's more depolarised resting potential and faster voltage responses in wild type than in shibire TS1 at 28 °C are attributed at least partly to excitatory feedback from the lamina's interneurons, active in the dark as well as in light.
- [[Zheng 2006#^c32|c32]] *observation*. The mean membrane potential of LMCs changed less than 5 mV when stimulation was switched from darkness to naturalistic light of different luminance, so mean light intensity had only a small influence on the mean LMC output.
- [[Zheng 2006#^c33|c33]] *model*. In a schematic account with no feedback, phototransduction alone gives a 45 mV response from a resting potential of -85 mV (peaking near -40 mV); with feedback, the wild-type resting potential is -75 mV and the response peaks at -25 mV.

### [[Zheng 2009]]

Drosophila melanogaster, wild-type Oregon-R (head 25 °C) and Canton-S (head 19 °C), females 4 days after eclosion, in vivo; sharp intracellular microelectrodes in current clamp from R1-R6 photoreceptor somata and from lamina monopolar cells (LMCs, not sorted into L1/L2/L3); green LED light (peak 525 nm) over 4 log units, a repeated naturalistic contrast pattern; the voltage of photoreceptor and LMC were recorded separately and paired by time.

- [[Zheng 2009#^c06|c06]] *observation*. Photoreceptors selected for analysis had resting potentials in darkness more negative than −60 mV.
- [[Zheng 2009#^c07|c07]] *observation*. LMCs selected for analysis had resting potentials more negative than −30 mV, and maximum responses larger than 15 mV.
- [[Zheng 2009#^c12|c12]] *interpretation*. Smaller LMC responses may come from recordings in the cell body, where a response has to spread back from the synaptic zone, and not from a different kind of cell.
