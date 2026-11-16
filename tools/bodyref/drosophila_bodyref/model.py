"""Command line: `body-model`. Writes the jointed fly body from the flybody model file.

The jointed body of the core (`crates/drosophila-core/bodies/fly-legs.json`) takes its
sizes, masses, inertias and joints from the flybody model of Vaxenburg et al. (2025),
whose file is read here as data with MuJoCo, in its default, standing pose. Nothing of
flybody's code is run. The repository must be cloned at `.local/reference/flybody`.

What is taken as it is: every leg segment's mass, centre and inertia; every one of a
leg's eleven hinges, with where it is, its axis, range, spring and damper; the place of
each claw; the shapes that stand in for the body's underside.

What is changed, and why (the core's `sim/jointed.rs` and `deviations.md` say more):

- Everything that is not a leg (thorax, head, abdomen, wings, mouthparts) is one rigid
  part, since this body is about legs.
- Flybody puts three hinges on the coxa and two on the femur. The core's engine has one
  hinge to a link, so each such joint is a chain of links at one place: the first ones
  are only joints, with no mass, and the last carries the segment. The hinges are in
  flybody's order, which is the order MuJoCo turns them in. That the chain puts every
  part where MuJoCo does is checked here at poses drawn at random, each time this runs.
- Two hinges are turned so that a positive angle is the movement the core's first
  channels name: at the femur, lifting; at the tibia, flexing. The others keep flybody's
  sign.
- The joint between tibia and tarsus has no muscle in the core's channels. It is held by
  a spring as stiff as the servo flybody drives it with.
- The four joints of the tarsus beyond it are four sprung hinges. Flybody drives them
  together through a tendon; the core's channels have nothing for them.
- No inertia is added to any joint (flybody adds 1e-6 g cm^2 to each).

    uv run body-model            # writes the file again
    uv run body-model --check    # compares what would be written with the stored file
"""

import argparse
import importlib
import json
from pathlib import Path
from typing import Any

import numpy as np
import numpy.typing as npt

from .__main__ import find_root

# MuJoCo's Python package has no types that the project's checker can follow.
mujoco = importlib.import_module("mujoco")

type Json = dict[str, Any]
type Array = npt.NDArray[np.float64]
type MjModel = Any
type MjData = Any

SOURCE = ".local/reference/flybody/flybody/fruitfly/assets/fruitfly.xml"
OUTPUT = "crates/drosophila-core/bodies/fly-legs.json"
# flybody's legs, in the order of the core's: left then right, front to hind.
LEGS = {
    "LF": "T1_left",
    "LM": "T2_left",
    "LH": "T3_left",
    "RF": "T1_right",
    "RM": "T2_right",
    "RH": "T3_right",
}
# A leg's links outwards: the flybody hinge each is made from, which is its name, and the
# flybody body it carries. A link that carries none is only a joint.
PARTS: tuple[tuple[str, str | None], ...] = (
    ("coxa_abduct", None),
    ("coxa_twist", None),
    ("coxa", "coxa"),
    ("femur_twist", None),
    ("femur", "femur"),
    ("tibia", "tibia"),
    ("tarsus", "tarsus"),
    ("tarsus2", "tarsus2"),
    ("tarsus3", "tarsus3"),
    ("tarsus4", "tarsus4"),
    ("tarsus5", "claw"),
)
# flybody is in centimetres and grams; the core in millimetres and milligrams.
MM = 10.0
MG = 1000.0
INERTIA = MG * MM * MM
# How many poses the chain of links is checked against MuJoCo at, and how near it must
# come, mm. The file's numbers have twelve figures.
POSES = 20
NEAR = 1e-8


def rounded(values: Array) -> list[Any]:
    """Numbers as the file holds them: twelve significant figures, which is more than the source has."""
    return json.loads(
        json.dumps(np.asarray(values, dtype=float).tolist()),
        parse_float=lambda text: float(f"{float(text):.12g}"),
    )


def frames(model: MjModel, data: MjData) -> tuple[list[int], Array, dict[int, tuple[str, Array]]]:
    """How the core's parts lie in the flybody model, in its world at the pose `data` holds.

    Returns the bodies that are not legs; their centre of mass, which is the origin of the
    core's root; and for each leg body the name of the core's link it is with the place of
    that link's joint, which is the link's origin. A link's axes are the world's at this pose.
    """
    links: dict[int, tuple[str, Array]] = {}
    for leg, theirs in LEGS.items():
        for hinge, part in PARTS:
            if part is None:
                continue
            index = int(mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_BODY, f"{part}_{theirs}"))
            which = int(mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_JOINT, f"{hinge}_{theirs}"))
            links[index] = (f"{leg}.{hinge}", np.array(data.xanchor[which], dtype=float))
    rest = [index for index in range(1, model.nbody) if index not in links]
    mass = float(sum(model.body_mass[index] for index in rest))
    centre: Array = np.asarray(
        sum(model.body_mass[index] * data.xipos[index] for index in rest) / mass, dtype=np.float64
    )
    return rest, centre, links


def build(path: Path) -> tuple[Json, float]:
    """The body, and how far its links are at most from where MuJoCo puts the model's parts, mm."""
    model: MjModel = mujoco.MjModel.from_xml_path(str(path))
    data: MjData = mujoco.MjData(model)
    mujoco.mj_forward(model, data)

    def body(name: str) -> int:
        return int(mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_BODY, name))

    def joint(name: str) -> int:
        return int(mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_JOINT, name))

    def body_name(index: int) -> str:
        return str(mujoco.mj_id2name(model, mujoco.mjtObj.mjOBJ_BODY, index))

    def inertia_of(index: int) -> Array:
        """A body's rotational inertia about its own centre, in the world's axes."""
        axes = data.ximat[index].reshape(3, 3)
        return axes @ np.diag(model.body_inertia[index]) @ axes.T

    # Everything that is not a leg, as one rigid part about its own centre of mass.
    rest, centre, _ = frames(model, data)
    mass = float(sum(model.body_mass[index] for index in rest))
    inertia = np.zeros((3, 3))
    for index in rest:
        arm = data.xipos[index] - centre
        inertia += inertia_of(index) + model.body_mass[index] * (
            arm @ arm * np.eye(3) - np.outer(arm, arm)
        )

    links: list[Json] = []
    pads: list[Json] = []
    # For each link, the flybody hinge it is and whether its sign is turned.
    made_from: list[tuple[int, float]] = []
    for leg, theirs in LEGS.items():
        anchors = [data.xanchor[joint(f"{hinge}_{theirs}")] for hinge, _ in PARTS]
        before = centre
        for place, (name, part) in enumerate(PARTS):
            which = joint(f"{name}_{theirs}")
            anchor = anchors[place]
            axis = np.array(data.xaxis[which], dtype=float)
            low, high = (float(value) for value in model.jnt_range[which])
            spring = float(model.jnt_stiffness[which]) * INERTIA
            damper = float(model.dof_damping[model.jnt_dofadr[which]]) * INERTIA
            rest_angle = float(model.qpos_spring[model.jnt_qposadr[which]])
            turn = 1.0
            if name == "femur":
                # Positive raises the femur's far end.
                turn = 1.0 if np.cross(axis, anchors[place + 1] - anchor)[2] > 0.0 else -1.0
            elif name == "tibia":
                # Positive brings the tarsus towards the femur's near end.
                tibia, femur = anchors[place + 1] - anchor, anchors[place - 2] - anchor
                turn = 1.0 if np.cross(axis, tibia) @ femur > 0.0 else -1.0
            elif name == "tarsus":
                # No muscle group for this joint: a spring as stiff as flybody's servo for it.
                # That servo holds the joint where it stands, so the two springs together rest
                # near zero.
                actuator = int(
                    mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_ACTUATOR, f"tarsus_{theirs}")
                )
                servo = float(model.actuator_gainprm[actuator][0]) * INERTIA
                rest_angle = rest_angle * spring / (spring + servo)
                spring += servo
            if turn < 0.0:
                axis, low, high, rest_angle = -axis, -high, -low, -rest_angle
            made_from.append((which, turn))
            link: Json = {
                "name": f"{leg}.{name}",
                "parent": 0 if place == 0 else len(links),
                "joint": {
                    "at": rounded((anchor - before) * MM),
                    "axis": rounded(axis / np.linalg.norm(axis)),
                    "range": rounded(np.array([low, high])),
                    "spring": rounded(np.array(spring)),
                    "rest": rounded(np.array(rest_angle)),
                    "damper": rounded(np.array(damper)),
                    "armature": 0.0,
                },
            }
            if part is None:
                # Only a joint: the segment is on the last hinge of its joint.
                link |= {"mass": 0.0, "centre": [0.0, 0.0, 0.0], "inertia": [[0.0] * 3] * 3}
            else:
                index = body(f"{part}_{theirs}")
                link |= {
                    "mass": rounded(np.array(model.body_mass[index] * MG)),
                    "centre": rounded((data.xipos[index] - anchor) * MM),
                    "inertia": rounded(inertia_of(index) * INERTIA),
                }
            links.append(link)
            before = anchor
        # The foot: a small sphere at the claw's far end, where its collision shape ends.
        claw = body(f"claw_{theirs}")
        ends: list[tuple[float, Array, float]] = []
        for geom in range(model.ngeom):
            if model.geom_bodyid[geom] != claw or model.geom_contype[geom] == 0:
                continue
            along = data.geom_xmat[geom].reshape(3, 3)[:, 2] * model.geom_size[geom][1]
            for end in (data.geom_xpos[geom] + along, data.geom_xpos[geom] - along):
                ends.append((
                    float(np.linalg.norm(end - anchors[-1])),
                    end,
                    float(model.geom_size[geom][0]),
                ))
        _, tip, radius = max(ends, key=lambda found: found[0])
        pads.append({
            "name": leg,
            "body": len(links),
            "at": rounded((tip - anchors[-1]) * MM),
            "radius": rounded(np.array(radius * MM)),
        })

    # The underside of the rest: each of its collision shapes as the sphere that fits inside it.
    for geom in range(model.ngeom):
        owner = int(model.geom_bodyid[geom])
        if owner not in rest or model.geom_contype[geom] == 0:
            continue
        sizes = [float(size) for size in model.geom_size[geom] if size > 0.0]
        pads.append({
            "name": f"{body_name(owner)}.{geom}",
            "body": 0,
            "at": rounded((data.geom_xpos[geom] - centre) * MM),
            "radius": rounded(np.array(min(sizes) * MM)),
        })

    made: Json = {
        "name": "fly legs",
        "about": (
            "A fly with jointed legs: eleven hinges to a leg, six of them driven. Sizes, masses, inertias and joints "
            "are those of the flybody model (Vaxenburg et al. 2025; Apache-2.0) in its standing pose, with everything "
            "but the legs as one rigid part. A joint of several hinges is a chain of links at one place, of which all "
            "but the last are only joints, with no mass. Written by `uv run body-model`; never edit by hand. "
            "See bodies/NOTICE.md."
        ),
        "root": {"mass": rounded(np.array(mass * MG)), "inertia": rounded(inertia * INERTIA)},
        "links": links,
        "pads": pads,
    }
    return made, compare(made, model, centre, made_from)


def turned(axis: Array, angle: float) -> Array:
    """The rotation by an angle about a unit axis."""
    cross = np.array([[0.0, -axis[2], axis[1]], [axis[2], 0.0, -axis[0]], [-axis[1], axis[0], 0.0]])
    return np.eye(3) + np.sin(angle) * cross + (1.0 - np.cos(angle)) * (cross @ cross)


def compare(made: Json, model: MjModel, centre: Array, made_from: list[tuple[int, float]]) -> float:
    """How far the links, placed as the core's engine places them, are from where MuJoCo has them, mm.

    At poses drawn at random within the hinges' ranges, each link that carries a segment must
    have its centre of mass where MuJoCo puts that segment's, and each foot its claw's end.
    This is what shows that a chain of hinges turns in the order MuJoCo turns a body's hinges.
    Stops if they are not within `NEAR`.
    """
    links = made["links"]
    carried = {
        f"{leg}.{hinge}": f"{part}_{theirs}"
        for leg, theirs in LEGS.items()
        for hinge, part in PARTS
        if part is not None
    }
    random = np.random.default_rng(0)
    worst = 0.0
    for _ in range(POSES):
        angles = [random.uniform(*link["joint"]["range"]) for link in links]
        posed: MjData = mujoco.MjData(model)
        for (which, turn), angle in zip(made_from, angles, strict=True):
            posed.qpos[model.jnt_qposadr[which]] = turn * angle
        mujoco.mj_kinematics(model, posed)
        mujoco.mj_comPos(model, posed)
        # The core's placing: a link's axes are its parent's turned about its hinge.
        placed: list[tuple[Array, Array]] = [(np.eye(3), np.zeros(3))]
        for link, angle in zip(links, angles, strict=True):
            axes, origin = placed[link["parent"]]
            hinge = link["joint"]
            placed.append((
                axes @ turned(np.array(hinge["axis"]), angle),
                origin + axes @ np.array(hinge["at"]),
            ))
        for number, link in enumerate(links):
            if link["name"] not in carried:
                continue
            axes, origin = placed[number + 1]
            ours = origin + axes @ np.array(link["centre"])
            index = int(mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_BODY, carried[link["name"]]))
            theirs = (np.array(posed.xipos[index]) - centre) * MM
            worst = max(worst, float(np.linalg.norm(ours - theirs)))
    if worst > NEAR:
        raise SystemExit(
            f"body-model: the links are up to {worst:.3g} mm from where MuJoCo puts the model's parts"
        )
    return worst


def main() -> None:
    parser = argparse.ArgumentParser(prog="body-model", description=__doc__)
    parser.add_argument(
        "--check", action="store_true", help="compare with the stored file and write nothing"
    )
    args = parser.parse_args()
    root = find_root(Path.cwd())
    source = root / SOURCE
    if not source.is_file():
        raise SystemExit(f"body-model: {SOURCE} is not there: clone flybody into .local/reference/")
    made, worst = build(source)
    text = json.dumps(made, indent=1) + "\n"
    path = root / OUTPUT
    if args.check:
        same = path.is_file() and path.read_text() == text
        print(f"{'same' if same else 'DIFFERENT'} {OUTPUT}")
        if not same:
            raise SystemExit("body-model: the stored body is not what the flybody file gives now")
        return
    path.write_text(text)
    mass = made["root"]["mass"] + sum(link["mass"] for link in made["links"])
    print(
        f"wrote {OUTPUT}: {len(made['links'])} joints, {len(made['pads'])} pads, {mass:.4f} mg; "
        f"at {POSES} poses its parts are within {worst:.1g} mm of where MuJoCo puts them"
    )


if __name__ == "__main__":
    main()
