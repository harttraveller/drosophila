"""Command line: `validate`. See the package docstring."""

import argparse
import time
from collections.abc import Callable

from . import (
    actions,
    atlas,
    columns,
    counts,
    eye_map,
    flywire,
    legs,
    lineage,
    literature,
    malecns,
    pathways,
    rover,
)

EXPERIMENTS: dict[str, tuple[str, Callable[[], None]]] = {
    "actions": ("MaleCNS: the walking drive, and every action under every stimulus", actions.run),
    "atlas": ("MaleCNS: every sensory unit pulsed, every output unit read", atlas.run),
    "columns": ("MaleCNS: write the table of eye columns the core carries", columns.run),
    "counts": ("MaleCNS: write the table of contact counts against FlyWire's", counts.run),
    "eye-map": (
        "MaleCNS: write the Zhao 2025 measured ommatidial viewing directions",
        eye_map.run,
    ),
    "flywire": ("Shiu's published results on FlyWire v630, reproduced", flywire.run),
    "flywire-smell": ("the published model on FlyWire v783 with its nose firing", flywire.smell),
    "legs": ("MaleCNS: sugar on the legs against sugar at the proboscis", legs.run),
    "lineage": ("MaleCNS: write the preset `lineage` the core carries", lineage.run),
    "literature": ("write the literature harness for MaleCNS", literature.run),
    "reference": ("an independent MaleCNS figure, reproduced", malecns.reference),
    "rover": ("a 60 s closed loop with the two-wheel rover", rover.run),
    "signs": ("MaleCNS: histamine, monoamines and unpredicted neurons", malecns.signs),
    "onset": ("MaleCNS: how activity spreads, by region", malecns.onset),
    "sustainers": ("MaleCNS: which neurons keep firing after input ends", malecns.sustainers),
    "weights": ("MaleCNS: weight per contact and contact threshold", malecns.weights),
    "pathways": ("MaleCNS: four pathways of the literature harness against controls", pathways.run),
    "presets": ("MaleCNS: the two named models, and each addition switched off", malecns.presets),
    "step": ("a step of 0.5 ms against 0.1 ms", malecns.step),
    "width": ("32-bit against 64-bit state over 10 s", malecns.width),
}


def main() -> None:
    parser = argparse.ArgumentParser(prog="validate", description=__doc__)
    parser.add_argument("experiments", nargs="*", help="which to run; default is all")
    parser.add_argument("--list", action="store_true", help="print the experiments and exit")
    args = parser.parse_args()
    if args.list:
        for name, (about, _) in EXPERIMENTS.items():
            print(f"{name:12} {about}")
        return
    wanted: list[str] = args.experiments or list(EXPERIMENTS)
    unknown = [name for name in wanted if name not in EXPERIMENTS]
    if unknown:
        raise SystemExit(f"unknown experiment(s): {', '.join(unknown)}")
    for name in wanted:
        about, run = EXPERIMENTS[name]
        print(f"## {name}: {about}\n")
        started = time.perf_counter()
        run()
        print(f"\n({time.perf_counter() - started:.0f} s)\n")


if __name__ == "__main__":
    main()
