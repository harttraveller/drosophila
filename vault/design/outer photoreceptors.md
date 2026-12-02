What stands in for the outer photoreceptors the dataset does not hold, so that light can be put on every column of the eye. Designed on 2026-11-24 for [[Q023 photoreceptor columns|Q023]], step 4, after the user said to go on with the eye. It is a stand-in in the sense of the project's rules: it supplies a part of the fly the data lacks, decides nothing, is declared here and in [[deviations]], is the same for every fly, and is off unless a run switches it on. No preset has it. **Built and run the same day**: it does what is said here, and section 8 says what the run gave.

## Contents

1. What is missing
2. What the dataset does give
3. The stand-in
4. How the kernel carries it
5. Light, in an experiment
6. The experiment, written before the code
7. What it is not
8. What it gave

## 1. What is missing

- **A column of the lamina has six outer photoreceptors in the fly**, R1 to R6, all looking at one point ([[Weckstrom 2010#^c02]], for the blowfly; [[photoreceptor types]]). They are what the motion pathway sees by.
- **MaleCNS has 3,377 of about 10,600** ([[fidelity]], section [[fidelity#31. What MaleCNS holds of the eye's first cells|31]]), and gives none of them a column.
- **So light on the photoreceptors reaches less than half of the lamina.** With cells that do not spike ([[graded neurons]]) the columns without photoreceptors differ from the others in the dark as well: nothing releases onto their lamina cells.

## 2. What the dataset does give

Counted by `scripts/eye-cells/cartridges.py` on the published MaleCNS graph file; the numbers are in [[fidelity]], section 33.

- **A column for the neurons of fifteen cell types.** The dataset's annotation table gives two hex coordinates (`assignedOlHex1`, `assignedOlHex2`) to L1, L2, L5, T1, C3, Mi1, Mi4, Mi9, Tm1, Tm2, Tm9 and Tm20 on both sides, and to L3, C2 and Tm4 on the right only: 23,720 neurons. Until now the project had read only the authors' spreadsheet of L1, R7 and R8.
- **A photoreceptor's column can be read from its contacts.** Each R1-R6 neuron is given the column that most of its contacts onto L1, L2, L3 and T1 go to. For 3,343 of the 3,377 there is such a column, and for half of them every such contact goes to it; for 19 less than 80% does. This is an inference of the project's, not the dataset's statement.
- **Few columns are whole.** Of 892 columns on the right 367 have no outer photoreceptor and 164 have exactly six; on the left 579 of 879 have none and 76 have six. 39 columns have more than six, up to eleven; the dataset's bodies of the type are then presumably pieces of fewer cells.
- **What six photoreceptors put on their column's cells**, in the 240 columns with exactly six: 212 contacts onto L1 (median), 221 onto L2, 38 onto L3, 6 onto T1.
- **Left out by the stand-in, because the dataset gives their cells no column:** the amacrine cells (Lai, 1.5 contacts from a photoreceptor on average), L4 (0.6), and L3 on the left side.
- **What comes back onto a photoreceptor** is 9 contacts on average, most from L4 and L2.

## 3. The stand-in

- **One sender for each column that has fewer than six outer photoreceptors.** It stands for the missing ones together: they look at one point and receive one light, so they would do the same thing.
- **It is a graded cell with no inputs.** Its voltage follows the current that light puts on it, by the same equation and time constant as any neuron's, and it releases by the same rule and constants as a graded neuron ([[graded neurons]], section 4). Whatever is later changed in that rule changes it too.
- **Its contacts** onto the column's L1, L2, L3 and T1 are the median that six photoreceptors make in the columns that have exactly six, times the share that is missing, to the nearest contact: a column with none gets the whole median, a column with four gets a third of it. The sign is the one the run's model gives the dataset's own photoreceptors.
- **Nothing reaches it.** The contacts back onto a photoreceptor are not stood in for.
- **A column with six or more gets nothing.**
- **Numbers that are choices:** that a whole column has six (the anatomy, not a count from this dataset); the median, where a mean or each column's own neighbours could have been taken. Nothing is fitted to a response.

## 4. How the kernel carries it

- **A sender is not a neuron of the graph.** The fly's neurons stay the dataset's, in number and in order, so that every table, selector, recording and picture means what it meant. A sender has a current, a voltage, the release it last sent, and a list of targets with signed contacts.
- **It goes through the same path as a graded neuron's release**: its changes of release are put in transit with the others and reach its targets' pulls a delay later.
- **It is stepped at every step in both kernels**, with the arithmetic of a neuron that receives nothing. There are at most 1,771 of them.
- **Checked by equality.** A fly with senders must give, on the neurons they share, the same voltages to the last bit as a fly whose graph has those senders as graded neurons. The graded neuron is itself checked against Brian2.
- **A fly with no sender is what it was**: same step, same checkpoint, same result hashes.

## 5. Light, in an experiment

- **A variant has `stand_ins`**, a list of names; `"outer photoreceptors"` is the one there is. Off when absent.
- **A variant has `light`**: a current, in millivolts, on every photoreceptor of the named columns of a side, or of all columns, and on those columns' senders. It is an experimenter's input, as a held current is, and a result obtained with it says so. A photoreceptor the dataset gives no column and none could be inferred for gets no light this way.
- **A neuron's column is a text column of the neuron table**, `optic_column`, added in memory when a MaleCNS file is opened: the dataset's for the fifteen types, the spreadsheet's for R7 and R8, the inferred one for R1-R6. A second, `outer_photoreceptors`, says how many outer photoreceptors the neuron's column has in the dataset, so that an experiment can read columns with six apart from columns with none. `eye_column` is unchanged.
- **How much light is how much current** is not part of this. The current is still set by hand ([[Q023 photoreceptor columns|Q023]], step 5).

## 6. The experiment, written before the code

`crates/drosophila-core/experiments/light-on-every-column.json`. The cells of the optic lobes are graded in every arm, under the preset `lineage`. What is compared is the cells of columns with six photoreceptors of their own and the cells of columns with none.

- **Without the stand-in**, in the dark, L1 and L2 of the columns with none should sit higher than those of the columns with six, since nothing inhibits them; and light should move only the latter.
- **With it**, the two groups should sit at the same level in the dark and fall alike in light.
- **Light on one column** should move that column's L1 and L2. What it does to the others is measured and not predicted.
- **Not a statement about the fly.** These say that the stand-in does what it is declared to do. What the medulla's cells then do is measured, by the same two groups, and belongs to [[Q032 where a graded cell rests|Q032]].

## 7. What it is not

- **Not a photoreceptor.** No phototransduction, no adaptation, no feedback from the lamina, no coupling to its neighbours. A real photoreceptor of the dataset has the feedback its contacts give it; a sender has none, so a column that is stood in for is not the same as a whole one.
- **Not where a column looks.** Which direction a column's light comes from is [[Q023 photoreceptor columns|Q023]], step 1.
- **Not complete.** The amacrine cells, L4 and the left side's L3 get nothing from it.
- **Not in the Python package or the app.**

## 8. What it gave

2026-11-24. The code: [lamina.rs:138](../../crates/drosophila-core/src/sim/lamina.rs#L138) `pub struct Lamina {` for the columns and the stand-in, [graded.rs:1060](../../crates/drosophila-core/src/kernel/graded.rs#L1060) `pub(super) fn step_senders(` for the kernel's part, [annotations.rs:77](../../crates/drosophila-core/src/data/annotations.rs#L77) `pub fn optic_columns(` for each neuron's column.

- **Checked as designed.** In the dense kernel a fly with senders gives, on its neurons, the same voltages to the last bit as a fly whose graph has each sender as a graded neuron; the lazy kernel agrees to a billionth of a millivolt (`crates/drosophila-core/tests/senders.rs`). A fly with no sender has the checkpoint and the result hashes it had ([[benchmarks]]).
- **The run** ([[fidelity]], section [[fidelity#33. The columns of the lamina, and the stand-in for their missing photoreceptors|33]]): L1 and L2 of a column with no photoreceptor come within 3 mV of those of a whole column, dark and lit. 11 of 14 expectations met; the three not met are small movements where none was predicted.
- **What it showed about the eye** ([[findings#46. With every column given its photoreceptors, every L1 and L2 sits below where its release stops, and the only ones that were in range were the ones light could not reach|finding 46]]): with every column whole, every L1 and L2 is below where its release stops. That is [[Q032 where a graded cell rests|Q032]], and it is now the same in every column.
- **Changed from the design:** nothing.
- **Still left out:** the amacrine cells, L4, the left side's L3, anything back onto a sender; the Python package and the app; a recording does not hold the senders or their light ([[backlog]]).
