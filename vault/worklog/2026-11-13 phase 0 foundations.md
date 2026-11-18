Date: 2026-11-13

Plan: [[plan|meta/agent/docs/plan.md]], phase 0. Directive followed: [[python development|meta/agent/directives/python-development.md]] (added by the user part-way through).

## What was done

**Cargo workspace**

- Root `Cargo.toml` over `crates/*` and `python`, excluding `scripts/`. The release profile moved to the root. `python/Cargo.lock` moved to the root; the old `python/target/` was deleted.
- `crates/drosophila-core`: skeleton crate with `version()` and one test.
- `python/src/lib.rs`: a `rs` module exposing `core_version()`, with a stub in `python/drosophila/rs.pyi`. Before this the compiled module was empty and `import drosophila.rs` failed.

**One check command**

- `tools/check/` (package `drosophila-check`, script `check`): rustfmt, clippy, cargo test, a rebuild of the extension, ruff, ruff format, pyright, pytest over `python/`, `tools/` and `scripts/`. Registered in the root `pyproject.toml` dev group. `uv run check`; `--fix`, `--fail-fast`, `--list`, and step or group names as arguments.
- A "Checks" section in `AGENTS.md`.

**Tests**

- `python/tests/test_package.py`: four smoke tests.
- `python/tests/test_prototype.py`: the prototype's behaviour checks, which until now lived only in a temporary directory, as 40 typed pytest tests.

**Fixes to existing files**

- The move into `python/` had left imports rewritten to `from python.drosophila...` in `__main__.py`, `cli.py` and `data.py`, which broke the installed `drosophila` command. Changed back to `from drosophila...`.
- `ruff format` reflowed the two prototype files to the 100-column limit.
- `Side` and `Aggregate` literal types moved to `python/drosophila/literal.py`.

**[[research and design|research-and-design.md]] corrected** against review section 3 by a subagent: 56 marked corrections, a notice at the top, "superseded" notes on sections 2, 8 to 12, 15 and 16.

**Three technical tests**, each run by a subagent; programs and raw results in `scripts/spike-tauri-ipc/`, `scripts/spike-eye-raycast/`, `scripts/spike-rapier/`. Answers and their consequences are in the plan under phase 0. In short:

- Tauri raw-byte channels carry the planned traffic with about 30 times headroom.
- The eye by ray casting costs under 3% of real time per fly up to 1,000 objects; parry's cylinder ray cast is wrong at fly scale and must be replaced by our own.
- Rapier replays exactly with `enhanced-determinism` and a fixed insert order; world units should be mm, mg, s; it is too slow for many articulated flies.

## Not done, and limits

- All three tests ran on one loaded M2 Max under macOS. Linux and Windows were not tested; "x86-64" for Rapier means a macOS build under Rosetta.
- MuJoCo was not measured.
- The prototype files still use `typing.Any` in about 40 places. Left as they are pending the user's answer, since the prototype is a sketch.
- `python -m drosophila` does nothing (the module imports `app` without calling it); the installed `drosophila` command works. Not changed.
- `Cargo.lock` and `uv.lock` are git-ignored. For an application and for reproducible results they would normally be committed. Not changed.
- `python/uv.lock` is a stale leftover from before the workspace. Not removed.
- Nothing was committed.

## Closing state

- `scripts/spike-rapier/run_all.py` was brought in line with the Python directive by the subagent that wrote it: full annotations, named literal types, a validated JSON type at the file boundary, no `Any`, casts, `# type: ignore` or `# noqa`. Its output was checked byte for byte against the earlier version with the subprocess calls faked.
- The session's temporary path, which contains the user's directory name, was removed from the three test directories: 150 occurrences in `scripts/spike-rapier/results.json` replaced by `<scratch>`, and the run commands in two `main.rs` header comments.
- `uv run check` passes: all eight steps, 44 Python tests, exit code 0.
