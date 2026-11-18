"""Run every check in the repository: `uv run --all-extras check`.

Steps, in order: rustfmt, clippy, Rust tests, rebuild of the Python extension,
ruff lint, ruff format, pyright, pytest, the vault's notes; then the desktop app: its frontend's
packages, the frontend's type check and build, and rustfmt, clippy and tests for
the app's own Cargo workspace in `tauri/`. Every step runs even if an earlier one
fails, unless `--fail-fast` is given, and the exit code is non-zero if any failed.

The app's steps need `pnpm`. Its Rust steps come after the frontend is built,
because the window embeds the built frontend.

    check                 run everything
    check rust            only the Rust steps
    check python          only the Python steps (rebuilds the extension first)
    check app             only the desktop app's steps
    check clippy pytest   only the named steps
    check --fix           let rustfmt and ruff rewrite files instead of reporting
    check --list          print the steps and exit
"""

import argparse
import os
import shlex
import subprocess
import sys
import time
from dataclasses import dataclass
from pathlib import Path
from typing import Literal

type Group = Literal["rust", "python", "app"]

# Every directory that may hold Python. All of it is linted, formatted and type-checked.
PYTHON_PATHS = ["python", "tools", "scripts"]

# The desktop app's Cargo workspace.
APP = "tauri/Cargo.toml"

# Every directory of Python tests: the package's own, then each tool's.
TEST_PATHS = ["python/tests", "tools/verify/tests", "tools/review/tests", "tools/vault/tests"]


@dataclass(frozen=True)
class Step:
    name: str
    group: Group
    command: list[str]
    fix: list[str] | None = None
    """Replaces `command` under `--fix`. Steps without one run unchanged."""


def find_root(start: Path) -> Path:
    """The repository root: the nearest parent holding the Cargo workspace and `meta/`."""
    for path in (start, *start.parents):
        if (path / "Cargo.toml").is_file() and (path / "meta").is_dir():
            return path
    raise SystemExit("check: run this from inside the drosophila repository")


def steps() -> list[Step]:
    py = [sys.executable, "-m"]
    return [
        Step(
            "rustfmt",
            "rust",
            ["cargo", "fmt", "--all", "--check"],
            fix=["cargo", "fmt", "--all"],
        ),
        Step(
            "clippy",
            "rust",
            ["cargo", "clippy", "--workspace", "--all-targets", "--", "-D", "warnings"],
        ),
        Step("cargo-test", "rust", ["cargo", "test", "--workspace"]),
        # Rebuilds `drosophila.rs` from the current Rust sources, so the Python
        # steps below never run against a stale extension.
        Step(
            "build",
            "python",
            ["uv", "sync", "--all-extras", "--reinstall-package", "drosophila"],
        ),
        Step(
            "ruff",
            "python",
            [*py, "ruff", "check", *PYTHON_PATHS],
            fix=[*py, "ruff", "check", "--fix", *PYTHON_PATHS],
        ),
        Step(
            "ruff-format",
            "python",
            [*py, "ruff", "format", "--check", *PYTHON_PATHS],
            fix=[*py, "ruff", "format", *PYTHON_PATHS],
        ),
        Step("pyright", "python", [*py, "pyright", *PYTHON_PATHS]),
        Step("pytest", "python", [*py, "pytest", *TEST_PATHS, "-q"]),
        # The notes of `vault/`: links, claims and their quotes, decisions (`vault/README.md`).
        Step("vault", "python", [*py, "drosophila_vault", "check"]),
        # The desktop app. Its Cargo workspace is apart from the repository's.
        Step("ui-install", "app", ["pnpm", "--dir", "tauri/ui", "install", "--frozen-lockfile"]),
        Step("ui", "app", ["pnpm", "--dir", "tauri/ui", "build"]),
        Step("ui-test", "app", ["pnpm", "--dir", "tauri/ui", "test"]),
        Step(
            "app-fmt",
            "app",
            ["cargo", "fmt", "--manifest-path", APP, "--all", "--check"],
            fix=["cargo", "fmt", "--manifest-path", APP, "--all"],
        ),
        Step(
            "app-clippy",
            "app",
            ["cargo", "clippy", "--manifest-path", APP, "--workspace", "--all-targets", "--"]
            + ["-D", "warnings"],
        ),
        Step("app-test", "app", ["cargo", "test", "--manifest-path", APP, "--workspace"]),
    ]


def select(all_steps: list[Step], wanted: list[str]) -> list[Step]:
    if not wanted:
        return all_steps
    known = {s.name for s in all_steps} | {s.group for s in all_steps}
    unknown = [w for w in wanted if w not in known]
    if unknown:
        raise SystemExit(f"check: unknown step or group: {', '.join(unknown)}")
    chosen = [s for s in all_steps if s.name in wanted or s.group in wanted]
    # The Python steps test the compiled extension, so build it when any of them is asked for.
    needs_build = any(s.name in {"pyright", "pytest"} for s in chosen)
    if needs_build and not any(s.name == "build" for s in chosen):
        chosen.insert(0, next(s for s in all_steps if s.name == "build"))
    return [s for s in all_steps if s in chosen]


def main() -> None:
    parser = argparse.ArgumentParser(prog="check", description="Run every check in the repository.")
    parser.add_argument("only", nargs="*", help="step or group names; default is everything")
    parser.add_argument("--fix", action="store_true", help="let rustfmt and ruff rewrite files")
    parser.add_argument("--fail-fast", action="store_true", help="stop at the first failure")
    parser.add_argument("--list", action="store_true", help="print the steps and exit")
    args = parser.parse_args()

    root = find_root(Path.cwd())
    chosen = select(steps(), args.only)
    if args.list:
        for step in chosen:
            print(f"{step.name:12} {step.group:7} {shlex.join(step.command)}")
        return

    # PyO3's build script needs to find the interpreter the extension is built for.
    env = os.environ | {"PYO3_PYTHON": sys.executable}
    results: list[tuple[str, bool, float]] = []
    for step in chosen:
        command = step.fix if args.fix and step.fix else step.command
        print(f"\n== {step.name}: {shlex.join(command)}", flush=True)
        start = time.perf_counter()
        ok = subprocess.run(command, cwd=root, env=env, check=False).returncode == 0
        results.append((step.name, ok, time.perf_counter() - start))
        if not ok and args.fail_fast:
            break

    print("\n== summary")
    for name, ok, seconds in results:
        print(f"{'ok  ' if ok else 'FAIL'} {name:12} {seconds:6.1f} s")
    skipped = len(chosen) - len(results)
    if skipped:
        print(f"{skipped} step(s) not run after the first failure")
    raise SystemExit(0 if all(ok for _, ok, _ in results) and not skipped else 1)


if __name__ == "__main__":
    main()
