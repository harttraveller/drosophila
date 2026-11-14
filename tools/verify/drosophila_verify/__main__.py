"""Check a graph file against the source tables it was built from.

    verify-graph <graph file> --sources <directory>

Everything in the file is re-derived from the source tables, following
`meta/agent/docs/graph-file-format.md` and nothing else, and compared with what
is stored. One line is printed per check. The exit code is 0 only if all pass.

The source files are looked up in the directory by the names the manifest records.
"""

import argparse
import resource
import sys
import time
from pathlib import Path

from drosophila_verify.verifier import verify


def main() -> None:
    parser = argparse.ArgumentParser(
        prog="verify-graph",
        description="Check a drosophila graph file against the source tables it was built from.",
    )
    parser.add_argument("graph", type=Path, help="the graph file to check")
    parser.add_argument(
        "--sources",
        type=Path,
        required=True,
        help="the directory that holds the source files the manifest names",
    )
    arguments = parser.parse_args()
    graph: Path = arguments.graph
    sources: Path = arguments.sources
    if not graph.is_file():
        raise SystemExit(f"verify-graph: {graph} is not a file")
    if not sources.is_dir():
        raise SystemExit(f"verify-graph: {sources} is not a directory")

    started = time.monotonic()
    report = verify(graph, sources)
    for line in report.lines():
        print(line)
    failed = report.failed()
    verdict = "PASS" if report.ok else f"FAIL ({len(failed)} of {len(report.outcomes)} checks)"
    print(f"{verdict}  {graph.name}  {time.monotonic() - started:.1f} s, peak {_peak_gb():.2f} GB")
    sys.exit(0 if report.ok else 1)


def _peak_gb() -> float:
    """The peak resident memory of this process. macOS reports bytes, Linux kilobytes."""
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    return peak / (1 << 30) if sys.platform == "darwin" else peak / (1 << 20)


if __name__ == "__main__":
    main()
