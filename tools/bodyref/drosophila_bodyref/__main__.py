"""Command line: `body-golden`. See the package docstring."""

import argparse
import importlib
import json
import math
from pathlib import Path
from typing import Any

import numpy as np

# MuJoCo's Python package has no types that the project's checker can follow, so it is
# loaded by name and its model and data are not checked here.
mujoco = importlib.import_module("mujoco")

type Json = dict[str, Any]
type MjModel = Any
type MjData = Any

# The settings MuJoCo is run with. Its defaults do not suit a body of a milligram: the
# contact's time constant is a hundredth of the default, as the published fly bodies and
# the project's own measurement (`meta/agent/docs/body-physics.md`) both found necessary.
CONTACT_TIME_CONSTANT = 0.0002
# The integrator, by case. `implicitfast` is the one MuJoCo's documentation recommends.
# The fly with tarsal segments of 0.00005 mg is another matter: its body is 18,000 times
# its lightest part, where MuJoCo's guide says that over 1,000 its solver degrades. On
# that case MuJoCo's own answer moves from 6.4 to 13.2 mm/s with its settings and, with
# `implicitfast`, does not settle as the step shrinks (measured 2026-11-15; the table is
# in `meta/agent/docs/body-physics.md`). `discrete`, its newest integrator, gives 12.9 to
# 13.2 at every step and contact setting tried, so it is the one used there. That golden
# file is a weak reference and the core's test allows it more room.
INTEGRATORS = {"test-fly-tarsi": "discrete"}
USUAL_INTEGRATOR = "implicitfast"


def find_root(start: Path) -> Path:
    """The repository root: the nearest parent holding the Cargo workspace and `meta/`."""
    for path in (start, *start.parents):
        if (path / "Cargo.toml").is_file() and (path / "meta").is_dir():
            return path
    raise SystemExit("body-golden: run this from inside the drosophila repository")


def fnv(text: str) -> str:
    """FNV-1a over the text's bytes, as the core's test computes it."""
    value = 0xCBF29CE484222325
    for byte in text.encode():
        value ^= byte
        value = (value * 0x100000001B3) & 0xFFFFFFFFFFFFFFFF
    return f"{value:016x}"


def numbers(values: list[float]) -> str:
    return " ".join(repr(float(value)) for value in values)


def integrator(case: Json) -> str:
    return INTEGRATORS.get(case["name"], USUAL_INTEGRATOR)


def mjcf(case: Json) -> str:
    """The case's body as a MuJoCo model: the same frames, masses, joints and pads."""
    body = case["body"]
    links = body["links"]
    servo = case["servo"]
    children: dict[int, list[int]] = {}
    for index, link in enumerate(links):
        children.setdefault(link["parent"], []).append(index)
    pads: dict[int, list[Json]] = {}
    for pad in body["pads"]:
        pads.setdefault(pad["body"], []).append(pad)

    def geoms(number: int) -> str:
        return "".join(
            f'<geom name="pad_{pad["name"]}" type="sphere" size="{pad["radius"]!r}" pos="{numbers(pad["at"])}"'
            f' contype="1" conaffinity="0" friction="{case["friction"]!r} 0.005 0.0001"/>'
            for pad in pads.get(number, [])
        )

    def tree(index: int) -> str:
        link = links[index]
        joint = link["joint"]
        inertia = link["inertia"]
        full = [
            inertia[0][0],
            inertia[1][1],
            inertia[2][2],
            inertia[0][1],
            inertia[0][2],
            inertia[1][2],
        ]
        limits = (
            f' limited="true" range="{numbers(joint["range"])}"'
            if joint["range"]
            else ' limited="false"'
        )
        inner = "".join(tree(child) for child in children.get(index + 1, []))
        return (
            f'<body name="{link["name"]}" pos="{numbers(joint["at"])}">'
            f'<joint name="{link["name"]}" type="hinge" pos="0 0 0" axis="{numbers(joint["axis"])}"{limits}'
            f' stiffness="{joint["spring"]!r}" springref="{joint["rest"]!r}" damping="{joint["damper"]!r}"'
            f' armature="{joint["armature"]!r}"/>'
            f'<inertial pos="{numbers(link["centre"])}" mass="{link["mass"]!r}" fullinertia="{numbers(full)}"/>'
            f"{geoms(index + 1)}{inner}</body>"
        )

    root = body["root"]
    diagonal = [root["inertia"][axis][axis] for axis in range(3)]
    actuators = "".join(
        f'<position name="{link["name"]}" joint="{link["name"]}" kp="{servo["stiffness"]!r}" kv="{servo["damping"]!r}"'
        f' forcelimited="true" forcerange="{-servo["limit"]!r} {servo["limit"]!r}"/>'
        for link, role in zip(links, case["roles"], strict=True)
        if role is not None
    )
    return (
        "<mujoco>"
        f'<option timestep="{case["dt"]!r}" gravity="0 0 {case["gravity"]!r}" integrator="{integrator(case)}"/>'
        f'<default><geom solref="{CONTACT_TIME_CONSTANT!r} 1"/></default>'
        "<worldbody>"
        f'<geom name="floor" type="plane" size="0 0 1" contype="0" conaffinity="1"'
        f' friction="{case["friction"]!r} 0.005 0.0001"/>'
        f'<body name="root" pos="{numbers(case["start"]["position"])}"><freejoint/>'
        f'<inertial pos="0 0 0" mass="{root["mass"]!r}" diaginertia="{numbers(diagonal)}"/>'
        f"{geoms(0)}{''.join(tree(child) for child in children.get(0, []))}</body>"
        "</worldbody>"
        f"<actuator>{actuators}</actuator>"
        "</mujoco>"
    )


def targets(case: Json, since: float) -> list[float]:
    """Each driven joint's target, `since` seconds after the walk began (standing before it)."""
    gait = case["gait"]
    out: list[float] = []
    for role in case["roles"]:
        if role is None:
            continue
        leg, joint = role
        target = list(case["stand"])
        if since >= 0.0:
            ramp = min(since / gait["ramp"], 1.0)
            phase = math.modf(gait["frequency"] * since + gait["offsets"][leg])[0]
            if phase < gait["stance"]:
                target[0] = gait["protract"] * ramp * (1.0 - 2.0 * phase / gait["stance"])
            else:
                swing = (phase - gait["stance"]) / (1.0 - gait["stance"])
                target[0] = gait["protract"] * ramp * (2.0 * swing - 1.0)
                target[1] += gait["lift"] * ramp * math.sin(math.pi * swing)
        out.append(target[joint])
    return out


def run(case: Json) -> Json:
    """The case in MuJoCo, summed up as the core's test sums up its own run."""
    model: MjModel = mujoco.MjModel.from_xml_string(mjcf(case))
    data: MjData = mujoco.MjData(model)
    data.qpos[7:] = case["start"]["angles"]
    mujoco.mj_forward(model, data)
    dt = case["dt"]
    gait = case["gait"]
    full = gait["starts_at"] + gait["ramp"]
    heights: list[float] = []
    start = np.zeros(3)
    samples: list[list[float]] = []
    steps = round(case["seconds"] / dt)
    for step in range(steps):
        data.ctrl[:] = targets(case, step * dt - gait["starts_at"])
        mujoco.mj_step(model, data)
        now = (step + 1) * dt
        if not np.all(np.isfinite(data.qpos)):
            raise SystemExit(
                f"body-golden: {case['name']}: MuJoCo's state stopped being finite at {now} s"
            )
        if 0.3 <= now < 0.5:
            heights.append(float(data.qpos[2]))
        if now < full:
            start = data.qpos[:3].copy()
        if (step + 1) % round(0.01 / dt) == 0:
            samples.append([round(now, 6), *(float(value) for value in data.qpos[:7])])
    end = data.qpos[:3]
    w, x, y, z = (float(value) for value in data.qpos[3:7])
    return {
        "summary": {
            "standing_height": float(np.mean(heights)),
            "speed": float(
                math.hypot(end[0] - start[0], end[1] - start[1]) / (case["seconds"] - full)
            ),
            "forward": float(end[0]),
            "sideways": float(end[1]),
            "heading": math.atan2(2.0 * (w * z + x * y), 1.0 - 2.0 * (y * y + z * z)),
        },
        "samples": samples,
    }


def document(case_text: str) -> Json:
    case: Json = json.loads(case_text)
    result = run(case)
    return {
        "case": fnv(case_text),
        "name": case["name"],
        "engine": f"MuJoCo {mujoco.__version__}",
        "settings": {
            "integrator": integrator(case),
            "contact_time_constant": CONTACT_TIME_CONSTANT,
            "timestep": case["dt"],
            "everything_else": "MuJoCo's defaults",
        },
        "about": "MuJoCo's account of the case beside this file. Written by `uv run body-golden`; never edit by hand.",
        "samples_are": "seconds, then the root's x, y, z and its quaternion (scalar first), every 10 ms",
        **result,
    }


def main() -> None:
    parser = argparse.ArgumentParser(prog="body-golden", description=__doc__)
    parser.add_argument(
        "--check", action="store_true", help="run again and compare with the stored files"
    )
    args = parser.parse_args()
    folder = find_root(Path.cwd()) / "crates" / "drosophila-core" / "tests" / "golden" / "body"
    cases = sorted(folder.glob("*.case.json"))
    if not cases:
        raise SystemExit(f"body-golden: no case in {folder}")
    different = 0
    for path in cases:
        text = json.dumps(document(path.read_text()), indent=1) + "\n"
        golden = path.with_name(path.name.replace(".case.json", ".golden.json"))
        if args.check:
            same = golden.is_file() and golden.read_text() == text
            different += not same
            print(f"{'same     ' if same else 'DIFFERENT'} {golden.name}")
        else:
            golden.write_text(text)
            summary = json.loads(text)["summary"]
            print(
                f"wrote {golden.name}: "
                + ", ".join(f"{key} {value:.4f}" for key, value in summary.items())
            )
    if different:
        raise SystemExit(
            f"body-golden: {different} golden file(s) differ from what MuJoCo gives now"
        )


if __name__ == "__main__":
    main()
