## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cell.2017.06.032
- Directory: paper/
- **Not fetched yet: it needs the user.** It is not in PMC and the journal's site refuses a plain fetch. Wanted from the article page: the PDF and every supplemental file.

### Data: BABAM and the Fly Bowl screen

- Page: https://kristinbranson.github.io/BABAM
- Directory: data/babam/, from http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/ :
    - `BehaviorData.mat` (27,896,142 bytes): the behaviour statistics of the screen.
    - `SupervoxelClusteringData.mat` (48,933,880 bytes).
    - `AverageAnatomyData.zip` (26,179,889,978 bytes, the size the server gives): the average expression image of each GAL4 line. Not unpacked. Its listing reads through to the end: 6,468 entries in a folder `AverageAnatomyData20141028/`, 2,159 `.mat` files and 4,308 `.png` pictures, 29.1 GB unpacked.
- The sizes of all three files are those the server gives. No checksum is published. None was opened; they are MATLAB files, to be read with a plain reader.
- Not fetched: the list of statistics, https://research.janelia.org/bransonlab/FlyBowl/BehaviorResults/behaviorlist.html.

### Repo

- Link: https://github.com/kristinbranson/BABAM
- Commit: c98256a3add96fbed0c1606e752c882e52071336 (2023-05-17)
- Directory: repo/BABAM/ (20 MB)
- No licence file. MATLAB. Not run.
