# 2026-11-12: cloned reference repositories into `.local/reference`

Requested by the developer, who supplied a list of 44 GitHub URLs. No directive existed for this task.

- Cloned 42 repositories with `--depth 1`. The directory now holds 48 clones (6 were already there) and takes about 6.0 GB. `.local` is gitignored.
- Directory names are the repository name, as with the existing clones, except where names collide. macOS is case-insensitive, so `fly-brain` (6 owners) and `flybrain`/`FlyBrain` (3 owners, plus the existing `flybrain` from annel0) are cloned as `<owner>--<repo>`, e.g. `eonsystemspbc--fly-brain`. The existing `flybrain` was left as it was.
- Not cloned:
  - `eganeganegan/flydoom`: GitHub returns 404. The account exists but has no public repository of that name, so it is private, renamed or deleted.
  - `virtualflybrain`: an organisation URL, not a repository.
- Git LFS was left at its default. Largest clones: `NeuroFly` (1.1 GB), `fly_connectome_data_tutorial` (601 MB), `Lulzx--fly-brain` (522 MB).
