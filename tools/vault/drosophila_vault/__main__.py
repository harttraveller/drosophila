"""`uv run vault check`, `build`, `rows <decision>` and `orphans`.

`check` reads every note of `vault/` and fails if a link leads nowhere, a claim lacks a field,
a quote is not in its source's text, a `code::` line no longer finds its text, a decision leaves
out a claim on one of its subjects, or a subject's list of claims is out of date. `build` writes
those lists. `vault/README.md` says how the notes are laid out.
"""

import argparse
import sys
from pathlib import Path

from drosophila_vault import build, celltype, check, notes


def find_repository(start: Path) -> Path:
    for path in (start, *start.parents):
        if (path / "vault").is_dir() and (path / "Cargo.toml").is_file():
            return path
    raise SystemExit("vault: run this from inside the drosophila repository")


def main() -> None:
    parser = argparse.ArgumentParser(
        prog="vault",
        description="Check the vault of notes, or write each subject's list of claims.",
    )
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("check", help="check that the vault holds together")
    build_parser = commands.add_parser("build", help="write each subject's list of claims")
    build_parser.add_argument(
        "--check", action="store_true", help="change nothing; fail if a list is out of date"
    )
    rows_parser = commands.add_parser("rows", help="add to a decision the claims it has not listed")
    rows_parser.add_argument("decision", help="the decision's id (D001) or its note's name")
    commands.add_parser("orphans", help="list the notes that nothing links to")
    type_parser = commands.add_parser(
        "cell-type", help="write what the dataset says of a cell type into its note"
    )
    type_parser.add_argument("names", nargs="+", help="the types, as the connectome names them")
    type_parser.add_argument(
        "--sources", type=Path, default=Path.home() / ".drosophila", help="where the tables are"
    )
    args = parser.parse_args()

    repository = find_repository(Path.cwd())
    root = repository / "vault"
    read = notes.read(root)
    if args.command == "build":
        changed = build.render(read)
        for path, text in changed.items():
            if not args.check:
                path.write_text(text, encoding="utf-8")
            print(
                ("out of date: " if args.check else "written: ") + str(path.relative_to(repository))
            )
        if not changed:
            print("every note is up to date")
        sys.exit(1 if args.check and changed else 0)

    if args.command == "rows":
        wanted = {args.decision, args.decision.removesuffix(".md")}
        decision = next(
            (n for n in read if n.kind == "decision" and wanted & {n.name, n.meta.get("id", "")}),
            None,
        )
        if decision is None:
            raise SystemExit(f"vault: no decision named {args.decision}")
        missing = build.missing_rows(decision, read)
        if missing:
            decision.path.write_text(build.with_rows(decision, missing), encoding="utf-8")
        print(f"{len(missing)} claims added to {decision.path.relative_to(repository)} as `open`")
        return

    if args.command == "cell-type":
        found = celltype.facts(args.sources, args.names)
        for name in args.names:
            if name in found:
                path = celltype.write(root / "cell-type", name, found[name])
                print(f"written: {path.relative_to(repository)}")
            else:
                print(f"no neuron of {celltype.DATASET} has the type {name}")
        sys.exit(0 if len(found) == len(set(args.names)) else 1)

    if args.command == "orphans":
        folder = ""
        for note in check.orphans(read):
            here = str(note.path.parent.relative_to(root))
            if here != folder:
                folder = here
                print(f"{folder}/")
            print(f"  {note.name}")
        return

    report = check.check(repository, read)
    for found in report.problems:
        print(f"{found.path}:{found.line}: {found.text}")
    claims = sum(len(note.claims) for note in read)
    print(f"\n{len(read)} notes, {claims} claims, {len(report.problems)} problems")
    for remark in report.remarks:
        print(f"  {remark}")
    sys.exit(1 if report.problems else 0)


if __name__ == "__main__":
    main()
