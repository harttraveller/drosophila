The user asked whether the vault should have a folder for neurotransmitters, and, while it was being made, added that [[glutamate]] appears to be excitatory in some brain regions and inhibitory in others.

- **`vault/transmitter/`**, seven notes, the transmitters the connectome's tables name: [[acetylcholine]], [[GABA]], [[glutamate]], [[histamine]], [[dopamine]], [[serotonin]], [[octopamine]]. `uv run vault transmitter` writes each note's section "In the connectome" from the MaleCNS tables (neurons the table settles on it, cell types predicted to use it, the types with most such neurons). One test.
- Each note says what sign each built-in policy of the model gives it, with a link to the line of `policy.rs`, and which limitations bear on it. None has claims: no source on a transmitter has been read into the vault. Statements about the fly in them are marked "from memory".
- A cell type's note now links to the transmitters predicted for it; the 117 cell-type notes were written again.
- The mentions tool links a transmitter by its name in running text: 567 links. `GABAergic` and `glutamate-gated` are not linked.
- **[[Q031 where glutamate excites|Q031]] opened** (raised by the user): where [[glutamate]] excites and where it inhibits in the fly, and what one sign costs the model. The user's statement is recorded in the [[glutamate]] note and in the ticket as theirs, not checked at a source. The index already lists four open-access sources for it (Liu 2013, Li 2016, Molina-Obando 2019, Sustar 2026), none fetched.
- Seen while generating: the cell types with most [[glutamate]] neurons are columnar cells of the visual system (L1 1,776, Mi9 1,775), which is where a reference project put the failure of vision from the photoreceptors.

`uv run check python` passes.
