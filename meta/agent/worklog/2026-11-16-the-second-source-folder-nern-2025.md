# The second source folder: nern-2025 (2026-11-16)

The user fetched the second source of the literature campaign, `meta/research/review/nern-2025/`, and asked along the way for the https form of the Google Cloud Storage bucket the paper names, whether a figshare file was wanted, the `gcloud` form of a `gsutil` command, and a check of the folder. Nothing of the paper was reviewed.

## What was found and done

- **The bucket `gs://flyem-optic-lobe` is public** and lists over https (`https://storage.googleapis.com/flyem-optic-lobe/?delimiter=/`); a file is `https://storage.googleapis.com/flyem-optic-lobe/<path>`. `gcloud storage` needs `CLOUDSDK_AUTH_DISABLE_CREDENTIALS=True` to read it without signing in (tried with a listing).
- **A wrong size, mine.** The folder `v1.1/optic-lobe-v1.1-neuprint-tables/` was called "at least 20 MB" from a listing cut off at 6,000 files. It is 63,129 files and 31.28 GB. Said to the user.
- **The user's `gcloud` copy brought every file but the 14 larger than about 40 MB** (17.3 GB), with macOS "could not verify" messages; why was not established. With the user's word to go ahead, and their statement that disk space is no constraint, the 14 were fetched over https by a script in the session's scratch folder and every file's size was compared with the bucket's listing: 63,129 present, none of the wrong size. The first plan, to delete the two folders that were partial, was dropped: completing them cost less than it would have saved, and the neuron table carries `assignedOlHex1` and `assignedOlHex2` (a column of the eye for each neuron), which ticket Q023 wants.
- **The figshare file** (doi:10.6084/m9.figshare.24002001.v1, the transformation between the MaleCNS volume and the JRC2018M template brain) was not fetched: 16 GB, nothing in the review needs it yet, and the same file (the same number of bytes) is in the bucket at `transforms/MaleCNS_JRC2018M.h5`.
- **The folder's README** now gives the repository's commit (`dbafc73`, 2025-06-17), the directories of the two bucket folders, how the tables were completed, and what of the bucket was left and why.

## Left

The paper is a PDF only (no transcription yet), the article page's supplementary files were not looked for, and the index box for Nern 2025 is not ticked. None of the tables was opened.

No code changed; checks not run.
