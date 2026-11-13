"""Driver for the Rapier spike: builds every feature combination for arm64 and x86_64
(run under Rosetta), runs the experiments and writes results.json next to this file.

    python3 run_all.py                 # everything
    python3 run_all.py build q1 q2     # only some stages (results.json is updated in place)

Stages: build, q1 (determinism), q1mm (the same pile at millimetre scale), q2 (live edits),
q3 (articulated fly), q3b (cheapest stable articulated configuration), q4 (queries).
Environment: SPIKE_SCRATCH (scratch directory for binaries and traces; defaults to
<system temp dir>/drosophila-spike-rapier), CARGO_TARGET_DIR (defaults to
<scratch>/target-spike-rapier).
Standard library only.
"""

import json
import os
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import time
from collections.abc import Callable
from typing import Literal, TypeIs

type Arch = Literal["arm64", "x86_64"]
type Formulation = Literal["impulse", "multibody"]
type Profile = Literal["naive-defaults", "baseline", "tuned"]
# What the experiment binary prints and what results.json holds.
type Json = dict[str, Json] | list[Json] | str | int | float | bool | None
type JsonObject = dict[str, Json]
# One command-line argument of the experiment binary, before it is turned into text.
type Arg = str | int | float
# One build: architecture plus comma-separated cargo features ("" = default features).
type Combo = tuple[Arch, str]

HERE = os.path.dirname(os.path.abspath(__file__))
SCRATCH = os.environ.get(
    "SPIKE_SCRATCH", os.path.join(tempfile.gettempdir(), "drosophila-spike-rapier")
)
TARGET = os.environ.get("CARGO_TARGET_DIR", os.path.join(SCRATCH, "target-spike-rapier"))
BIN = os.path.join(SCRATCH, "spike-bin")
TRACES = os.path.join(SCRATCH, "spike-traces")
RESULTS = os.path.join(HERE, "results.json")

TRIPLE: dict[Arch, str] = {"arm64": "aarch64-apple-darwin", "x86_64": "x86_64-apple-darwin"}
COMBOS: list[Combo] = [
    ("arm64", ""),
    ("arm64", "enhanced-determinism"),
    ("arm64", "parallel"),
    ("arm64", "parallel,enhanced-determinism"),
    ("arm64", "simd8"),
    ("arm64", "simd8,parallel"),
    ("arm64", "simd8,enhanced-determinism"),
    ("x86_64", ""),
    ("x86_64", "enhanced-determinism"),
    ("x86_64", "parallel"),
    ("x86_64", "parallel,enhanced-determinism"),
    ("x86_64", "simd8"),
]
THREADS: list[int] = [1, 2, 4, 12]


def name(arch: Arch, feats: str) -> str:
    return f"{arch}+{feats or 'default'}"


def binary(arch: Arch, feats: str) -> str:
    return os.path.join(BIN, name(arch, feats))


def threads_for(feats: str) -> list[int]:
    """Thread counts to try: several for a `parallel` build, otherwise just one."""
    return THREADS if "parallel" in feats else [1]


# ---------------------------------------------------------------------------------------
# JSON: the json module hands back untyped values; these check the shape and give it a type.
def is_list(value: object) -> TypeIs[list[object]]:
    return isinstance(value, list)


def is_dict(value: object) -> TypeIs[dict[object, object]]:
    return isinstance(value, dict)


def as_json(value: object) -> Json:
    """Returns `value` (as decoded by the json module) typed as JSON, or raises TypeError."""
    if value is None or isinstance(value, (str, int, float)):  # bool is an int
        return value
    if is_list(value):
        return [as_json(item) for item in value]
    if is_dict(value):
        out: JsonObject = {}
        for key, item in value.items():
            if not isinstance(key, str):
                raise TypeError(f"JSON object key is not a string: {key!r}")
            out[key] = as_json(item)
        return out
    raise TypeError(f"not a JSON value: {type(value).__name__}")


def obj(value: Json) -> JsonObject:
    assert isinstance(value, dict), f"expected a JSON object, got {type(value).__name__}"
    return value


def num(value: Json) -> int | float:
    assert isinstance(value, (int, float)), f"expected a number, got {type(value).__name__}"
    return value


def text(value: Json) -> str:
    assert isinstance(value, str), f"expected a string, got {type(value).__name__}"
    return value


def at(value: Json, *path: str) -> Json:
    """`value[path[0]][path[1]]...` through nested JSON objects."""
    for key in path:
        value = obj(value)[key]
    return value


def grouped(labels: dict[str, str]) -> list[Json]:
    """Groups the keys that share a label; largest group first, ties in list order."""
    groups: dict[str, list[str]] = {}
    for key, label in labels.items():
        groups.setdefault(label, []).append(key)
    return [[*group] for group in sorted(groups.values(), key=lambda g: (-len(g), g))]


def load() -> JsonObject:
    if os.path.exists(RESULTS):
        with open(RESULTS) as f:
            raw: object = json.load(f)
        return obj(as_json(raw))
    return {}


def save(res: JsonObject) -> None:
    with open(RESULTS, "w") as f:
        json.dump(res, f, indent=1, sort_keys=True)
        f.write("\n")


def run(binpath: str, *args: Arg) -> JsonObject:
    """Runs one experiment process and returns its JSON output (or an error record)."""
    cmd = [binpath, *(str(a) for a in args)]
    p = subprocess.run(cmd, capture_output=True, text=True, check=False)
    argv: list[Json] = [*cmd[1:]]
    if p.returncode != 0:
        return {"error": p.stderr.strip()[-400:], "argv": argv}
    raw: object = json.loads(p.stdout)
    out = obj(as_json(raw))
    out["argv"] = argv
    return out


def read_trace(path: str) -> list[str]:
    with open(path) as f:
        return f.read().split()


def first_div(a: list[str], b: list[str]) -> int | None:
    for i, (x, y) in enumerate(zip(a, b)):
        if x != y:
            return i + 1  # 1-based: the state after this many steps is the first to differ
    return None if len(a) == len(b) else min(len(a), len(b)) + 1


# ---------------------------------------------------------------------------------------
def stage_build(res: JsonObject) -> None:
    os.makedirs(BIN, exist_ok=True)
    builds: JsonObject = {}
    env = dict(os.environ, CARGO_TARGET_DIR=TARGET)
    for arch, feats in COMBOS:
        cmd = ["cargo", "build", "--release", "--target", TRIPLE[arch]]
        if feats:
            cmd += ["--features", feats]
        t0 = time.time()
        p = subprocess.run(cmd, cwd=HERE, env=env, capture_output=True, text=True, check=False)
        compiles = p.returncode == 0
        build_s = round(time.time() - t0, 1)
        features: list[Json] = [*feats.split(",")] if feats else []
        rec: JsonObject = {
            "arch": arch,
            "features": features,
            "compiles": compiles,
            "build_s": build_s,
            "command": " ".join(cmd),
        }
        if compiles:
            shutil.copy2(
                os.path.join(TARGET, TRIPLE[arch], "release", "spike-rapier"), binary(arch, feats)
            )
        else:
            errs: list[Json] = [l for l in p.stderr.splitlines() if l.startswith("error")]
            rec["error"] = errs[:3]
        builds[name(arch, feats)] = rec
        print("build", name(arch, feats), "ok" if compiles else "FAILED", build_s, "s", flush=True)
    res["builds"] = builds
    lock = open(os.path.join(HERE, "Cargo.lock")).read()
    versions: JsonObject = {}
    for crate in [
        "rapier3d",
        "parry3d",
        "nalgebra",
        "glam",
        "glamx",
        "simba",
        "wide",
        "rayon",
        "bincode",
    ]:
        # Every version of the crate in the lock file (the text after its `name = ` line).
        found = re.finditer(rf'(?<=name = "{crate}"\nversion = ")[^"]+', lock)
        versions[crate] = [m.group() for m in found]
    rustc = subprocess.run(["rustc", "-V"], capture_output=True, text=True, check=False)
    cpu = subprocess.run(
        ["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True, check=False
    )
    res["meta"] = {
        "versions": versions,
        "rustc": rustc.stdout.strip(),
        "host": f"{platform.system()} {platform.release()} {platform.machine()}",
        "cpu": cpu.stdout.strip(),
        "note": "x86_64 binaries were run under Rosetta 2 on this arm64 host; Linux was not tested.",
    }


def built(res: JsonObject) -> list[Combo]:
    """The builds that compiled, as recorded by the build stage."""
    builds = obj(res["builds"])
    return [(a, f) for a, f in COMBOS if obj(builds[name(a, f)])["compiles"]]


# ---------------------------------------------------------------------------------------
def determinism(res: JsonObject, cmd: str, snapshot_at: int, with_orders: bool) -> JsonObject:
    """Shared by q1 (`det`) and q2 (`edits`)."""
    os.makedirs(TRACES, exist_ok=True)
    combos = built(res)
    runs: dict[str, JsonObject] = {}
    traces: dict[str, list[str]] = {}

    def go(key: str, binpath: str, *args: Arg) -> None:
        path = os.path.join(TRACES, f"{cmd}-{key}.trace".replace("/", "_"))
        out = run(binpath, cmd, "--trace", path, *args)
        if key.count("|") > 1:
            out.pop("checkpoints", None)
        if key != name("arm64", "") + "|t1":
            # Identical in every run; keep one copy (the reference run) to keep the file small.
            out.pop("probes", None)
            out.pop("wake_probes", None)
        runs[key] = out
        if "error" not in out:
            traces[key] = read_trace(path)
        print(cmd, key, out.get("final_hash", out.get("error")), flush=True)

    for arch, feats in combos:
        b, n = binary(arch, feats), name(arch, feats)
        threads = threads_for(feats)
        for t in threads:
            go(f"{n}|t{t}", b, "--threads", t)
        t0 = threads[0]
        go(f"{n}|t{t0}|second-process", b, "--threads", t0)
        go(f"{n}|t{t0}|repeat3-in-process", b, "--threads", t0, "--repeat", 3)
        go(f"{n}|t{t0}|snapshot-restore", b, "--threads", t0, "--snapshot-at", snapshot_at)
        if len(threads) > 1:
            go(
                f"{n}|t{threads[-1]}|snapshot-restore",
                b,
                "--threads",
                threads[-1],
                "--snapshot-at",
                snapshot_at,
            )
        if with_orders:
            go(f"{n}|t{t0}|order-shuffled", b, "--threads", t0, "--order", "shuffled")
            go(f"{n}|t{t0}|order-reversed", b, "--threads", t0, "--order", "reversed")

    comparisons: list[Json] = []

    def compare(what: str, a: str, b: str) -> None:
        if a not in traces or b not in traces:
            return
        d = first_div(traces[a], traces[b])
        rec: JsonObject = {
            "what": what,
            "a": a,
            "b": b,
            "identical": d is None,
            "first_divergent_step": d,
        }
        if "snapshot" in what or "process" in what:
            rec["final_snapshot_bytes_identical"] = (
                runs[a]["final_snapshot_fnv"] == runs[b]["final_snapshot_fnv"]
            )
        comparisons.append(rec)

    per_build: JsonObject = {}
    for arch, feats in combos:
        n = name(arch, feats)
        threads = threads_for(feats)
        base = f"{n}|t{threads[0]}"
        compare("separate processes", base, base + "|second-process")
        compare("snapshot/restore vs uninterrupted", base, base + "|snapshot-restore")
        for t in threads[1:]:
            compare(f"threads {t} vs 1", base, f"{n}|t{t}")
        if len(threads) > 1:
            compare(
                f"snapshot/restore at {threads[-1]} threads vs uninterrupted",
                base,
                f"{n}|t{threads[-1]}|snapshot-restore",
            )
        if with_orders:
            compare("insertion order shuffled vs natural", base, base + "|order-shuffled")
            compare("insertion order reversed vs natural", base, base + "|order-reversed")
        rep = runs.get(base + "|repeat3-in-process", {})
        per_build[n] = {
            "in_process_repeats_identical": rep.get("in_process_repeats_identical"),
            "in_process_repeat_first_divergence": rep.get("in_process_repeat_first_divergence"),
        }
    ref = name("arm64", "")
    for arch, feats in combos:
        n = name(arch, feats)
        threads = threads_for(feats)
        if n != ref:
            compare("vs arm64+default", f"{ref}|t1", f"{n}|t{threads[0]}")
        if arch == "x86_64" and (("arm64", feats) in combos):
            for t in threads:
                compare(
                    f"x86_64 (Rosetta) vs arm64, same features, {t} thread(s)",
                    f"{name('arm64', feats)}|t{t}",
                    f"{n}|t{t}",
                )
        if "parallel" in feats:
            serial = feats.replace("parallel,", "").replace(",parallel", "").replace("parallel", "")
            if (arch, serial) in combos:
                compare(
                    "parallel build (1 thread) vs non-parallel build",
                    f"{name(arch, serial)}|t1",
                    f"{n}|t1",
                )
    # Equivalence classes over the baseline runs (no order change, no snapshot).
    baseline = {
        key: tr[-1] + ":" + text(runs[key]["trace_digest"])
        for key, tr in traces.items()
        if key.count("|") == 1
    }
    return {
        "runs": dict(runs),
        "per_build": per_build,
        "comparisons": comparisons,
        "bit_identical_groups_of_baseline_runs": grouped(baseline),
    }


def stage_q1(res: JsonObject) -> None:
    res["q1_determinism"] = determinism(res, "det", 1234, True)


def stage_q1mm(res: JsonObject) -> None:
    """The same pile read as millimetres / milligrams / seconds at dt = 1 ms (the scale the
    drosophila world runs at): which parameters let it rest, and is it still reproducible?"""
    b = binary("arm64", "")
    settings: list[tuple[str, list[Arg]]] = [
        ("rapier defaults except gravity/dt (contact 30/60 Hz, speed cap 400 mm/s)", []),
        (
            "contact 150/300 Hz, speed cap 1e5 mm/s",
            ["--contact-hz", 150, "--static-contact-hz", 300, "--max-linvel", "1e5"],
        ),
        (
            "contact 300/600 Hz, speed cap 1e5 mm/s",
            ["--contact-hz", 300, "--static-contact-hz", 600, "--max-linvel", "1e5"],
        ),
        (
            "contact 1000/1000 Hz, speed cap 1e5 mm/s",
            ["--contact-hz", 1000, "--static-contact-hz", 1000, "--max-linvel", "1e5"],
        ),
    ]
    rest: list[Json] = []
    for label, args in settings:
        r = run(b, "det", "--mm", *args)
        rest.append({
            "label": label,
            "rest_at_end": r["rest_at_end"],
            "finite": r["finite"],
            "wall_s": r["wall_s"],
            "world": r["world"],
        })
        print("det mm", label, r["rest_at_end"], flush=True)
    chosen = settings[2][1]
    hashes: dict[str, str] = {}
    for arch, feats in built(res):
        for t in threads_for(feats):
            r = run(binary(arch, feats), "det", "--mm", "--threads", t, *chosen)
            hashes[f"{name(arch, feats)}|t{t}"] = text(r.get("trace_digest", r.get("error")))
        r = run(binary(arch, feats), "det", "--mm", "--snapshot-at", 1234, *chosen)
        digest = text(r.get("trace_digest", r.get("error")))
        hashes[f"{name(arch, feats)}|t1|snapshot-restore"] = digest
    res["q1_mm_scale_pile"] = {
        "rest": rest,
        "determinism_setting": settings[2][0],
        "bit_identical_groups": grouped(hashes),
    }


def stage_q2(res: JsonObject) -> None:
    res["q2_live_edits"] = determinism(res, "edits", 650, False)


# ---------------------------------------------------------------------------------------
KP_F, KD_F = "1e-6", "2e-9"  # force-based PD, N*m/rad and N*m*s/rad
PROFILES: dict[Profile, dict[Formulation, list[Arg]]] = {
    # Every Rapier parameter left at its default (length_unit = 1, 0.1 multibody joint damping).
    "naive-defaults": {
        "impulse": ["--naive", "--motor", "force", "--kp", KP_F, "--kd", KD_F],
        "multibody": [
            "--naive",
            "--motor",
            "force",
            "--kp",
            KP_F,
            "--kd",
            KD_F,
            "--mb-damping",
            "default",
            "--mb-drive",
            "motor",
        ],
    },
    # length_unit = 1 mm, time-based parameters converted, multibody damping zeroed, otherwise
    # default solver settings; PD as a force-based motor constraint.
    "baseline": {
        "impulse": ["--motor", "force", "--kp", KP_F, "--kd", KD_F],
        "multibody": ["--motor", "force", "--kp", KP_F, "--kd", KD_F, "--mb-drive", "motor"],
    },
    # The best settings found in the time available.
    "tuned": {
        "impulse": [
            "--motor",
            "accel",
            "--kp",
            "1e9",
            "--kd",
            "6e4",
            "--solver-iters",
            16,
            "--contact-hz",
            3000,
            "--static-contact-hz",
            3000,
        ],
        "multibody": [
            "--motor",
            "force",
            "--kp",
            KP_F,
            "--kd",
            KD_F,
            "--mb-drive",
            "spring",
            "--contact-hz",
            300,
            "--static-contact-hz",
            600,
        ],
    },
}
DTS: list[str] = ["0.001", "0.0002", "0.0001"]
# (number of flies in one world, simulated seconds) for the cost measurements.
COST_WORLDS: list[tuple[int, float]] = [(1, 1.0), (12, 0.5), (100, 0.2)]


def profiles_json() -> JsonObject:
    return {
        profile: {form: [*args] for form, args in by_form.items()}
        for profile, by_form in PROFILES.items()
    }


def stage_q3(res: JsonObject) -> None:
    b = binary("arm64", "")
    matrix: list[Json] = []
    extra_runs: list[Json] = []
    cost: list[Json] = []
    reproducibility: list[Json] = []
    matrix_forms: list[Formulation] = ["impulse", "multibody"]
    cost_forms: list[Formulation] = ["multibody", "impulse"]
    profiles: list[Profile] = ["naive-defaults", "baseline", "tuned"]
    for form in matrix_forms:
        for units in ["si", "mm-mg-ms", "mm-mg-s"]:
            for profile in profiles:
                if profile == "naive-defaults" and units != "si":
                    continue
                for dt in DTS:
                    r = run(
                        b,
                        "fly",
                        "--formulation",
                        form,
                        "--units",
                        units,
                        "--dt",
                        dt,
                        *PROFILES[profile][form],
                    )
                    r["profile"] = profile
                    matrix.append(r)
                    s, w = obj(at(r, "results", "stand")), obj(at(r, "results", "walk"))
                    print(
                        "fly",
                        form,
                        units,
                        profile,
                        dt,
                        "stand",
                        s["stable"],
                        s["finite"],
                        "walk",
                        w["upright_and_finite"],
                        w["moves_forward"],
                        w["dx_mm"],
                        flush=True,
                    )
    extras: list[tuple[str, list[Arg]]] = [
        (
            "multibody tuned but Rapier's default 0.1 joint damping, motor drive, mm-mg-s",
            [
                "--formulation",
                "multibody",
                "--units",
                "mm-mg-s",
                "--dt",
                "0.0002",
                "--mb-drive",
                "motor",
                "--mb-damping",
                "default",
                "--contact-hz",
                300,
                "--static-contact-hz",
                600,
            ],
        ),
        (
            "multibody tuned but Rapier's default 0.1 joint damping, motor drive, mm-mg-ms",
            [
                "--formulation",
                "multibody",
                "--units",
                "mm-mg-ms",
                "--dt",
                "0.0002",
                "--mb-drive",
                "motor",
                "--mb-damping",
                "default",
                "--contact-hz",
                300,
                "--static-contact-hz",
                600,
            ],
        ),
        (
            "multibody tuned, 1 solver iteration",
            [
                "--formulation",
                "multibody",
                "--units",
                "mm-mg-s",
                "--dt",
                "0.0002",
                *PROFILES["tuned"]["multibody"],
                "--solver-iters",
                1,
            ],
        ),
        (
            "multibody tuned, default contact softness 30/60 Hz",
            [
                "--formulation",
                "multibody",
                "--units",
                "mm-mg-s",
                "--dt",
                "0.0002",
                "--mb-drive",
                "spring",
            ],
        ),
        (
            "multibody motor-constraint drive, stiff contacts 3 kHz",
            [
                "--formulation",
                "multibody",
                "--units",
                "mm-mg-s",
                "--dt",
                "0.0002",
                "--mb-drive",
                "motor",
                "--contact-hz",
                3000,
                "--static-contact-hz",
                3000,
            ],
        ),
        (
            "multibody tuned, inertia bisect: metres + milligrams",
            [
                "--formulation",
                "multibody",
                "--units",
                "custom:1,1e6,1",
                "--dt",
                "0.0002",
                *PROFILES["tuned"]["multibody"],
            ],
        ),
        (
            "multibody tuned, inertia bisect: metres + grams",
            [
                "--formulation",
                "multibody",
                "--units",
                "custom:1,1e3,1",
                "--dt",
                "0.0002",
                *PROFILES["tuned"]["multibody"],
            ],
        ),
        (
            "multibody tuned, inertia bisect: centimetres + kilograms",
            [
                "--formulation",
                "multibody",
                "--units",
                "custom:1e2,1,1",
                "--dt",
                "0.0002",
                *PROFILES["tuned"]["multibody"],
            ],
        ),
        (
            "multibody tuned, inertia bisect: millimetres + kilograms",
            [
                "--formulation",
                "multibody",
                "--units",
                "custom:1e3,1,1",
                "--dt",
                "0.0002",
                *PROFILES["tuned"]["multibody"],
            ],
        ),
        (
            "impulse tuned, 4 solver iterations",
            [
                "--formulation",
                "impulse",
                "--units",
                "mm-mg-s",
                "--dt",
                "0.0002",
                *PROFILES["tuned"]["impulse"],
                "--solver-iters",
                4,
            ],
        ),
        (
            "impulse tuned, 64 solver iterations",
            [
                "--formulation",
                "impulse",
                "--units",
                "mm-mg-s",
                "--dt",
                "0.0002",
                *PROFILES["tuned"]["impulse"],
                "--solver-iters",
                64,
            ],
        ),
        (
            "impulse tuned, contact softness 300/600 Hz",
            [
                "--formulation",
                "impulse",
                "--units",
                "mm-mg-s",
                "--dt",
                "0.0002",
                *PROFILES["tuned"]["impulse"],
                "--contact-hz",
                300,
                "--static-contact-hz",
                600,
            ],
        ),
        (
            "impulse tuned + warmstart_joints",
            [
                "--formulation",
                "impulse",
                "--units",
                "mm-mg-s",
                "--dt",
                "0.0002",
                *PROFILES["tuned"]["impulse"],
                "--warmstart-joints",
            ],
        ),
        (
            "impulse force-based motor, thorax fixed in the air (no contact)",
            [
                "--formulation",
                "impulse",
                "--units",
                "mm-mg-s",
                "--dt",
                "0.0001",
                "--hang",
                "--motor",
                "force",
                "--kp",
                KP_F,
                "--kd",
                KD_F,
            ],
        ),
        (
            "impulse accel-based motor kp=1e7, thorax fixed in the air (no contact)",
            [
                "--formulation",
                "impulse",
                "--units",
                "mm-mg-s",
                "--dt",
                "0.0001",
                "--hang",
                "--motor",
                "accel",
                "--kp",
                "1e7",
                "--kd",
                "6e3",
            ],
        ),
    ]
    for label, args in extras:
        r = run(b, "fly", *args)
        r["label"] = label
        extra_runs.append(r)
        print("fly extra:", label, flush=True)

    # Wall-clock cost, single-threaded build, walking, tuned profiles in mm-mg-s.
    for form in cost_forms:
        for dt in DTS:
            for flies, seconds in COST_WORLDS:
                r = run(
                    b,
                    "fly",
                    "--mode",
                    "cost",
                    "--formulation",
                    form,
                    "--units",
                    "mm-mg-s",
                    "--dt",
                    dt,
                    "--flies",
                    flies,
                    "--seconds",
                    seconds,
                    *PROFILES["tuned"][form],
                )
                c = obj(at(r, "results", "cost"))
                cost.append({
                    "formulation": form,
                    "dt_s": float(dt),
                    "build": "arm64+default",
                    "threads": 1,
                    **c,
                })
                print(
                    "cost",
                    form,
                    dt,
                    flies,
                    round(num(c["wall_s_per_sim_s"]), 3),
                    "s/sim-s finite",
                    c["finite"],
                    flush=True,
                )
    # Same 100-fly world with the parallel build (each fly is its own island).
    pb = binary("arm64", "parallel")
    if os.path.exists(pb):
        for form in cost_forms:
            for t in [1, 12]:
                r = run(
                    pb,
                    "fly",
                    "--mode",
                    "cost",
                    "--formulation",
                    form,
                    "--units",
                    "mm-mg-s",
                    "--dt",
                    "0.0002",
                    "--flies",
                    100,
                    "--seconds",
                    0.2,
                    "--threads",
                    t,
                    *PROFILES["tuned"][form],
                )
                c = obj(at(r, "results", "cost"))
                cost.append({
                    "formulation": form,
                    "dt_s": 0.0002,
                    "build": "arm64+parallel",
                    "threads": t,
                    **c,
                })
                print("cost parallel", form, t, round(num(c["wall_s_per_sim_s"]), 3), flush=True)

    # Is the articulated simulation itself reproducible across builds / threads / CPUs?
    for form in cost_forms:
        hashes: dict[str, str] = {}
        for arch, feats in built(res):
            for t in threads_for(feats):
                r = run(
                    binary(arch, feats),
                    "fly",
                    "--mode",
                    "cost",
                    "--formulation",
                    form,
                    "--units",
                    "mm-mg-s",
                    "--dt",
                    "0.0002",
                    "--flies",
                    12,
                    "--seconds",
                    0.3,
                    "--threads",
                    t,
                    *PROFILES["tuned"][form],
                )
                hashes[f"{name(arch, feats)}|t{t}"] = text(
                    at(r, "results", "cost", "final_hash") if "error" not in r else r["error"]
                )
        groups = grouped(hashes)
        reproducibility.append({
            "formulation": form,
            "what": "12 flies walking 0.3 s at dt 0.2 ms, final state hash",
            "bit_identical_groups": groups,
        })
        print("fly determinism", form, len(groups), "group(s)", flush=True)
    res["q3_articulated_fly"] = {
        "profiles": profiles_json(),
        "matrix": matrix,
        "extras": extra_runs,
        "cost": cost,
        "determinism": reproducibility,
        "motorcheck": run(b, "motorcheck"),
    }


def stage_q3b(res: JsonObject) -> None:
    """Cheapest stable configuration found: multibody, implicit spring drive, ONE solver
    iteration. Stability at each step size, and its cost for 1 / 12 / 100 flies."""
    b = binary("arm64", "")
    prof: list[Arg] = [*PROFILES["tuned"]["multibody"], "--solver-iters", 1]
    matrix: list[Json] = []
    cost: list[Json] = []
    for units in ["mm-mg-s", "mm-mg-ms"]:
        for dt in DTS:
            r = run(b, "fly", "--formulation", "multibody", "--units", units, "--dt", dt, *prof)
            matrix.append(r)
            s, w = obj(at(r, "results", "stand")), obj(at(r, "results", "walk"))
            print(
                "fly 1-iter",
                units,
                dt,
                "stand",
                s["stable"],
                "walk",
                w["upright_and_finite"],
                w["moves_forward"],
                w["dx_mm"],
                flush=True,
            )
    for dt in DTS:
        for flies, seconds in COST_WORLDS:
            r = run(
                b,
                "fly",
                "--mode",
                "cost",
                "--formulation",
                "multibody",
                "--units",
                "mm-mg-s",
                "--dt",
                dt,
                "--flies",
                flies,
                "--seconds",
                seconds,
                *prof,
            )
            c = obj(at(r, "results", "cost"))
            cost.append({
                "formulation": "multibody",
                "solver_iters": 1,
                "dt_s": float(dt),
                "build": "arm64+default",
                "threads": 1,
                **c,
            })
            print(
                "cost 1-iter",
                dt,
                flies,
                round(num(c["wall_s_per_sim_s"]), 3),
                "s/sim-s finite",
                c["finite"],
                flush=True,
            )
    res["q3_multibody_one_solver_iteration"] = {"args": [*prof], "matrix": matrix, "cost": cost}
    # What does `enhanced-determinism` cost? Same work, default build vs enhanced build.
    overhead: list[Json] = []
    for feats in ["", "enhanced-determinism"]:
        bb = binary("arm64", feats)
        pile = run(bb, "det", "--steps", 600)  # first 600 steps: the pile is still awake
        fly = run(
            bb,
            "fly",
            "--mode",
            "cost",
            "--formulation",
            "multibody",
            "--units",
            "mm-mg-s",
            "--dt",
            "0.0002",
            "--flies",
            1,
            "--seconds",
            1.0,
            *prof,
        )
        imp = run(
            bb,
            "fly",
            "--mode",
            "cost",
            "--formulation",
            "impulse",
            "--units",
            "mm-mg-s",
            "--dt",
            "0.0002",
            "--flies",
            1,
            "--seconds",
            1.0,
            *PROFILES["tuned"]["impulse"],
        )
        row: JsonObject = {
            "build": name("arm64", feats),
            "pile_300_bodies_600_steps_wall_s": pile["wall_s"],
            "multibody_fly_us_per_step": at(fly, "results", "cost", "us_per_step"),
            "impulse_fly_us_per_step": at(imp, "results", "cost", "us_per_step"),
        }
        overhead.append(row)
        print("overhead", row, flush=True)
    res["enhanced_determinism_overhead"] = overhead


def stage_q4(res: JsonObject) -> None:
    out: dict[str, JsonObject] = {}
    for arch, feats in built(res):
        r = run(binary(arch, feats), "query")
        out[name(arch, feats)] = r
    # The cost block of every build whose run succeeded.
    costs: dict[str, JsonObject] = {
        k: obj(at(v, "results", "cost")) for k, v in out.items() if "error" not in v
    }
    res["q4_queries"] = {
        "arm64+default": out[name("arm64", "")],
        "query_result_hash_by_build": {k: c["query_result_hash"] for k, c in costs.items()},
        "cost_by_build": dict(costs),
    }


STAGES: dict[str, Callable[[JsonObject], None]] = {
    "build": stage_build,
    "q1": stage_q1,
    "q1mm": stage_q1mm,
    "q2": stage_q2,
    "q3": stage_q3,
    "q3b": stage_q3b,
    "q4": stage_q4,
}


def main() -> None:
    wanted = sys.argv[1:] or list(STAGES)
    results = load()
    for stage in wanted:
        t0 = time.time()
        STAGES[stage](results)
        save(results)
        print(f"== stage {stage} done in {time.time() - t0:.0f} s", flush=True)


if __name__ == "__main__":
    main()
