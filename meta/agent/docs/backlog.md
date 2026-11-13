# Backlog

Features worth doing that nobody has started. Newest at the bottom.

## Resume interrupted downloads

`web.download` deletes the `.part` file on any failure, including Ctrl-C, so the 1 GB connectome weights file restarts from zero after a dropped connection.

- Keep the `.part` file on failure and, on the next attempt, request the rest with `Range: bytes=<size of .part>-`, appending to it.
- Only append if the server answers 206; on a 200, start the file again.
- Google's bucket honours range requests (checked 2026-11-12). `raw.githubusercontent.com` was not checked.
- `Dataset.download` in `drosophila/data.py` already verifies size and SHA-256 afterwards, which catches a bad splice.

## Make the FlyWire validation files opt-in

`drosophila data download` fetches all five files. The two FlyWire v783 files (104 MB, `Completeness_783.csv` and `Connectivity_783.parquet`) are only needed to validate the kernel against the published Shiu firing rates, not to simulate the MaleCNS brain.

- Add a flag to `drosophila data download` so the default fetches only the three MaleCNS files.
- `drosophila/data.py` holds everything in one `sets` list; this needs the list split or each `Dataset` tagged by purpose.
