"""`uv run vault check`, `build`, `rows <decision>` and `orphans`.

`check` reads every note of `vault/` and fails if a link leads nowhere, a claim lacks a field,
a quote is not in its source's text, a `code::` line no longer finds its text, a decision leaves
out a claim on one of its subjects, or a subject's list of claims is out of date. `build` writes
those lists. `vault/README.md` says how the notes are laid out.
"""

import argparse
import sys
from collections import Counter
from pathlib import Path

from drosophila_vault import build, celltype, check, mentions, notes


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
    transmitter_parser = commands.add_parser(
        "transmitter", help="write what the dataset says of each transmitter into its note"
    )
    transmitter_parser.add_argument(
        "--sources", type=Path, default=Path.home() / ".drosophila", help="where the tables are"
    )
    mention_parser = commands.add_parser(
        "mentions", help="find where a note is mentioned and not linked"
    )
    mention_parser.add_argument("--write", action="store_true", help="link the ones beyond doubt")
    mention_parser.add_argument("--judge", action="store_true", help="list the ones to be judged")
    mention_parser.add_argument("--accept", type=Path, help="link the listed ones a reader kept")
    mention_parser.add_argument(
        "--dismiss",
        action="store_true",
        help="record the doubtful ones still listed as not mentions",
    )
    mention_parser.add_argument(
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

    if args.command == "transmitter":
        for name, lines in celltype.transmitter_facts(args.sources).items():
            aliases = tuple(
                value for value, note in celltype.NAMED.items() if note == name != value
            )
            path = celltype.write(root / "transmitter", name, lines, "transmitter", aliases)
            print(f"written: {path.relative_to(repository)}")
        return

    if args.command == "mentions":
        found = mentions.find(read, root)
        sure = [m for m in found.mentions if m.sure]
        judged = [m for m in found.mentions if not m.sure]
        if args.judge:
            for mention in judged:
                print(mentions.key(mention, root))
            return
        if args.accept:
            kept = Counter(args.accept.read_text(encoding="utf-8").split("\n"))
            chosen: list[mentions.Mention] = []
            for mention in judged:
                line = mentions.key(mention, root)
                if kept[line] > 0:
                    kept[line] -= 1
                    chosen.append(mention)
            print(f"{len(chosen)} links written in {mentions.write(chosen)} notes")
            return
        if args.dismiss:
            total = mentions.dismiss(judged, root)
            print(f"{len(judged)} turned down; {total} on record in {mentions.DISMISSED}")
            return
        if args.write:
            print(f"{len(sure)} links written in {mentions.write(sure)} notes")
            return
        for label, group in (("beyond doubt (--write)", sure), ("to be judged (--judge)", judged)):
            kinds = Counter(m.kind for m in group)
            print(f"{len(group)} {label}: " + ", ".join(f"{k} {n}" for k, n in kinds.most_common()))
        print(
            f"{sum(found.cited.values())} citations of {len(found.cited)} sources that have no note:"
        )
        print("  " + ", ".join(f"{name} ({n})" for name, n in found.cited.most_common(25)))
        print(f"{sum(found.files.values())} names of files that are not notes")
        tables = args.sources / celltype.ANNOTATIONS
        if tables.is_file():
            types = celltype.type_names(args.sources)
            named = {token: n for token, n in found.tokens.items() if token in types}
            print(f"{len(named)} cell types of {celltype.DATASET} named in code, with no note:")
            ordered = sorted(named.items(), key=lambda item: -item[1])
            print("  " + ", ".join(f"{name} ({n})" for name, n in ordered[:40]))
        return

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
