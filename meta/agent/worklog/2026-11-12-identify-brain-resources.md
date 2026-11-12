# 2026-11-12: identified the files needed to simulate the brain, and where they live

Requested by the developer while adding the `drosophila download` CLI command. Read-only: no repository code changed. No directive existed for this task.

Inputs read: `meta/agent/docs/research-and-design.md`, `meta/resource/Download - MaleCNS connectome.html`, `drosophila/util/web.py`, `drosophila/cli.py`, `drosophila/const.py`.

Checked live (HEAD requests, the public bucket listing, and the first 64 KB of each file; nothing was downloaded in full):

## MaleCNS v1.0 (primary), 1,109 MB in three files

Base: `https://storage.googleapis.com/flyem-male-cns/v1.0/connectome-data/flat-connectome/`. Public, no auth, `accept-ranges: bytes`, a range request returned 206. Sizes and MD5 (base64, from `x-goog-hash`):

| File | Bytes | MD5 | Columns |
|---|---|---|---|
| `connectome-weights-male-cns-v1.0-minconf-0.5.feather` | 1,051,241,946 | `8w6dzKJc/QIb8eez2XVZng==` | `body_pre`, `body_post`, `weight` (all int64) |
| `body-annotations-male-cns-v1.0-minconf-0.5.feather` | 14,483,314 | `UKdxh3DFciDxYLpPQxq4ng==` | 36, including `bodyId`, `type`, `superclass`, `class`, `subclass`, `somaSide`, `rootSide`, `flywireType`, `synonyms`, `receptorType`, `assignedOlHex1/2` |
| `body-neurotransmitters-male-cns-v1.0.feather` | 43,282,834 | `PYQrEv5cSe763lKNfdJKHw==` | `body`, `cell_type`, `predicted_nt`, `predicted_nt_confidence`, `celltype_predicted_nt`, `consensus_nt`, `ground_truth`, and counts |

The body ID column has a different name in each file: `body_pre`/`body_post`, `bodyId`, `body`.

The bucket folder also holds two weights files that the download page does not list: `...-minconf-0.5-traced-only.feather` (508,025,642 bytes) and `...-significant-only.feather` (502,169,298 bytes). Both add `type_pre` and `type_post` columns. Their contents were not inspected, so whether traced-only reproduces the 166,700-neuron / 25,582,938-edge graph is unknown.

## FlyWire v783 (validation only), 104 MB in two files

From the Shiu repository (MIT), pinned to commit `91bdd1e7dcf193f3e7ca5a8933497fcef63b7960`:

- `https://raw.githubusercontent.com/philshiu/Drosophila_brain_model/91bdd1e7dcf193f3e7ca5a8933497fcef63b7960/Completeness_783.csv` (3.33 MB)
- `https://raw.githubusercontent.com/philshiu/Drosophila_brain_model/91bdd1e7dcf193f3e7ca5a8933497fcef63b7960/Connectivity_783.parquet` (100,804,642 bytes)

No MD5 is served for these; a SHA-256 has to be computed once and pinned.

## Corrections to the research doc

- Section 3.2 gives the FlyWire connectivity file as 97 MB; it is 100.8 MB.
- Section 3.1 lists one weights file; two smaller variants exist (above).

The doc was not edited.

## Suggested path (reported to the developer, not implemented)

A pinned manifest of resources (url, size, md5), a verify-then-skip download loop, resume of `.part` files, and a separate later build step that turns the Feather files into the cached graph (needs `pyarrow`).

## Follow-up: reviewed `drosophila/data.py` and checked the developer's downloads

The developer implemented `drosophila/data.py` and `drosophila data download|delete`. Read-only review, no code changed.

- The three MaleCNS files in `~/.drosophila/` match the pinned sizes and MD5s above.
- SHA-256 of the FlyWire files as downloaded from the pinned commit:
  - `Completeness_783.csv`: `bbb847a4cc2caaa7a16349722d220c087317b946d148d4d592d94d250617a311`
  - `Connectivity_783.parquet`: `efeb23fb99098e9c390f6869969b2a121a2ee92c833cfc45ecb2c1d8e1af0347`
