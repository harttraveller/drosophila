"""Command line: `body-figure`. Writes the fly as it is drawn, from the flybody model's meshes.

The app draws a fly from `crates/drosophila-core/bodies/fly-figure.json`: the surface of
every part of the body as triangles, each in the frame of the part of the core's jointed
body (`fly-legs.json`) that carries it. The surfaces are those of the flybody model of
Vaxenburg et al. (2025), whose file and meshes are read here as data with MuJoCo. Nothing of
flybody's code is run. The repository must be cloned at `.local/reference/flybody`.

What is taken: the meshes the model is drawn with, with the name and colour of the material
of each, placed as the model places them in its default, standing pose.

What is changed:

- The meshes are thinned, from 272,550 triangles to about a sixth of that, by gathering the
  corners that fall in one cell of a grid into their mean. The cell is chosen for each mesh.
- A leg's meshes are given in the frame of the core's link they belong to, which is the
  frame `body-model` gives that link. Everything else is in the frame of the core's root,
  but for the parts below.
- The wings and the parts of the proboscis are given in their own frames, each with a few
  places it can be in: the wings folded (the model's joints at the angles their springs
  rest at) and spread (the default pose); the proboscis from drawn in to put out (its two
  main joints from one end of their ranges to the other). The core's bodies do not have
  these joints: the places are for drawing a wing as folded or spread and the proboscis as
  far out as the core says it is.

    uv run body-figure            # writes the file again
    uv run body-figure --check    # compares what would be written with the stored file
"""

import argparse
import importlib
import json
from pathlib import Path
from typing import Any

import numpy as np
import numpy.typing as npt

from .__main__ import find_root
from .model import MM, SOURCE, frames

# MuJoCo's Python package has no types that the project's checker can follow.
mujoco = importlib.import_module("mujoco")

type Json = dict[str, Any]
type Array = npt.NDArray[np.float64]
type Ints = npt.NDArray[np.int64]
type MjModel = Any
type MjData = Any

OUTPUT = "crates/drosophila-core/bodies/fly-figure.json"
# Lengths in the file are whole numbers of this many millimetres.
UNIT = 0.001
# A mesh keeps this share of its triangles, between these bounds.
SHARE = 0.2
FEWEST = 240
MOST = 3000
# The flybody bodies that are drawn in a place of their own, with what moves them.
WINGS = ("wing_left", "wing_right")
MOUTH = ("rostrum", "haustellum", "labrum_left", "labrum_right")
# How many places the proboscis is given in, from in to out.
REACHES = 5


def weld(vertices: Array, faces: Ints, grain: float) -> tuple[Array, Ints]:
    """Corners at the same place (to `grain`) made one, and what that leaves of the triangles."""
    keys = np.round(vertices / grain).astype(np.int64)
    _, first, inverse = np.unique(keys, axis=0, return_index=True, return_inverse=True)
    return tidy(vertices[first], inverse.reshape(-1)[faces])


def tidy(vertices: Array, faces: Ints) -> tuple[Array, Ints]:
    """Without triangles that have closed up or are there twice, and corners nothing uses."""
    open_ones = (
        (faces[:, 0] != faces[:, 1]) & (faces[:, 1] != faces[:, 2]) & (faces[:, 0] != faces[:, 2])
    )
    faces = faces[open_ones]
    _, first = np.unique(np.sort(faces, axis=1), axis=0, return_index=True)
    faces = faces[np.sort(first)]
    used = np.unique(faces)
    renumbered = np.full(len(vertices), -1, dtype=np.int64)
    renumbered[used] = np.arange(len(used), dtype=np.int64)
    return vertices[used], renumbered[faces]


def gathered(vertices: Array, faces: Ints, cell: float) -> tuple[Array, Ints]:
    """The mesh with the corners in each cell of a grid replaced by their mean."""
    keys = np.floor((vertices - vertices.min(axis=0)) / cell).astype(np.int64)
    _, inverse, counts = np.unique(keys, axis=0, return_inverse=True, return_counts=True)
    inverse = inverse.reshape(-1)
    sums = np.zeros((len(counts), 3))
    np.add.at(sums, inverse, vertices)
    return tidy(sums / counts[:, None], inverse[faces])


def thinned(vertices: Array, faces: Ints) -> tuple[Array, Ints]:
    """The mesh with about a share of its triangles: the finest grid that leaves no more."""
    most = int(min(max(len(faces) * SHARE, FEWEST), MOST))
    if len(faces) <= most:
        return vertices, faces
    span = float(np.linalg.norm(vertices.max(axis=0) - vertices.min(axis=0)))
    fine, coarse = span * 1e-4, span
    for _ in range(24):
        middle = (fine * coarse) ** 0.5
        if len(gathered(vertices, faces, middle)[1]) > most:
            fine = middle
        else:
            coarse = middle
    return gathered(vertices, faces, coarse)


def build(path: Path) -> Json:
    model: MjModel = mujoco.MjModel.from_xml_path(str(path))
    data: MjData = mujoco.MjData(model)
    mujoco.mj_forward(model, data)
    _, centre, links = frames(model, data)

    def name(kind: Any, index: int) -> str:
        return str(mujoco.mj_id2name(model, kind, index))

    def joint_at(joint: str) -> int:
        return int(model.jnt_qposadr[mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_JOINT, joint)])

    def joint_range(joint: str) -> tuple[float, float]:
        low, high = model.jnt_range[mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_JOINT, joint)]
        return float(low), float(high)

    def placed(body: int, angles: dict[str, float]) -> list[float]:
        """Where a body is in the root's frame with some joints turned: place, then turn (w, x, y, z)."""
        posed: MjData = mujoco.MjData(model)
        for joint, angle in angles.items():
            posed.qpos[joint_at(joint)] = angle
        mujoco.mj_kinematics(model, posed)
        place = (np.array(posed.xpos[body], dtype=float) - centre) * MM
        return [round(float(value), 4) for value in place] + [
            round(float(value), 6) for value in posed.xquat[body]
        ]

    # The places a body that is drawn in its own frame can be in.
    moved: dict[int, tuple[str, list[list[float]]]] = {}
    for wing in WINGS:
        side = wing.removeprefix("wing_")
        joints = [f"wing_{turn}_{side}" for turn in ("yaw", "roll", "pitch")]
        folded = {joint: float(model.qpos_spring[joint_at(joint)]) for joint in joints}
        index = int(mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_BODY, wing))
        moved[index] = ("wings", [placed(index, folded), placed(index, {})])
    for part in MOUTH:
        index = int(mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_BODY, part))
        reaches: list[list[float]] = []
        for step in range(REACHES):
            out = step / (REACHES - 1)
            # Each joint from the top of its range, which is in, to the bottom, which is out.
            angles = {
                joint: joint_range(joint)[1] + out * (joint_range(joint)[0] - joint_range(joint)[1])
                for joint in ("rostrum", "haustellum")
            }
            reaches.append(placed(index, angles))
        moved[index] = ("proboscis", reaches)

    # Each drawn mesh of the model, thinned, in the frame of what carries it.
    gathered_parts: dict[tuple[str, str], list[tuple[Array, Ints]]] = {}
    carried: dict[str, Json] = {}
    before = 0
    for geom in range(model.ngeom):
        if model.geom_type[geom] != mujoco.mjtGeom.mjGEOM_MESH:
            continue
        mesh = int(model.geom_dataid[geom])
        start, count = int(model.mesh_vertadr[mesh]), int(model.mesh_vertnum[mesh])
        first, faces_count = int(model.mesh_faceadr[mesh]), int(model.mesh_facenum[mesh])
        local = np.array(model.mesh_vert[start : start + count], dtype=float)
        faces = np.array(model.mesh_face[first : first + faces_count], dtype=np.int64)
        world = local @ data.geom_xmat[geom].reshape(3, 3).T + data.geom_xpos[geom]
        owner = int(model.geom_bodyid[geom])
        if owner in links:
            part, origin = links[owner]
            vertices = (world - origin) * MM
            carried[part] = {"name": part, "link": part}
        elif owner in moved:
            part = name(mujoco.mjtObj.mjOBJ_BODY, owner)
            axes = data.xmat[owner].reshape(3, 3)
            vertices = (world - data.xpos[owner]) @ axes * MM
            by, places = moved[owner]
            carried[part] = {"name": part, "link": "", "moved_by": by, "places": places}
        else:
            part = "body"
            vertices = (world - centre) * MM
            carried[part] = {"name": part, "link": ""}
        before += len(faces)
        material = name(mujoco.mjtObj.mjOBJ_MATERIAL, int(model.geom_matid[geom]))
        vertices, faces = weld(vertices, faces, UNIT * 1e-3)
        gathered_parts.setdefault((part, material), []).append(thinned(vertices, faces))

    parts: list[Json] = []
    materials: dict[str, list[float]] = {}
    for (part, material), meshes in gathered_parts.items():
        offset = 0
        all_vertices: list[Array] = []
        all_faces: list[Ints] = []
        for vertices, faces in meshes:
            all_vertices.append(vertices)
            all_faces.append(faces + offset)
            offset += len(vertices)
        vertices, faces = weld(np.concatenate(all_vertices), np.concatenate(all_faces), UNIT)
        which = int(mujoco.mj_name2id(model, mujoco.mjtObj.mjOBJ_MATERIAL, material))
        materials[material] = [round(float(value), 3) for value in model.mat_rgba[which]]
        parts.append({
            **carried[part],
            "material": material,
            "vertices": np.round(vertices / UNIT).astype(np.int64).reshape(-1).tolist(),
            "triangles": faces.reshape(-1).tolist(),
        })

    return {
        "name": "fly figure",
        "about": (
            "The fly as it is drawn: the surfaces of the flybody model (Vaxenburg et al. 2025; Apache-2.0), "
            "thinned, each in the frame of the part of the jointed body (fly-legs.json) that carries it. "
            "Lengths are whole numbers of `unit` millimetres; a part's vertices are x, y, z in turn and its "
            "triangles three corners in turn. A part with `places` is in its own frame and is drawn at one of "
            "them or between two: each is a place in the root's frame and a turn (w, x, y, z). "
            "Written by `uv run body-figure`; never edit by hand. See bodies/NOTICE.md."
        ),
        "unit": UNIT,
        "triangles_before": before,
        "materials": materials,
        "parts": parts,
    }


def written(made: Json) -> str:
    """The file's text: one part to a line, so that a change shows where it is."""
    parts = made["parts"]
    head = {key: value for key, value in made.items() if key != "parts"}
    lines = [json.dumps(part, separators=(",", ":")) for part in parts]
    return (
        json.dumps(head, indent=1)[:-2] + ',\n "parts": [\n  ' + ",\n  ".join(lines) + "\n ]\n}\n"
    )


def main() -> None:
    parser = argparse.ArgumentParser(prog="body-figure", description=__doc__)
    parser.add_argument(
        "--check", action="store_true", help="compare with the stored file and write nothing"
    )
    args = parser.parse_args()
    root = find_root(Path.cwd())
    source = root / SOURCE
    if not source.is_file():
        raise SystemExit(
            f"body-figure: {SOURCE} is not there: clone flybody into .local/reference/"
        )
    made = build(source)
    text = written(made)
    path = root / OUTPUT
    if args.check:
        same = path.is_file() and path.read_text() == text
        print(f"{'same' if same else 'DIFFERENT'} {OUTPUT}")
        if not same:
            raise SystemExit(
                "body-figure: the stored figure is not what the flybody files give now"
            )
        return
    path.write_text(text)
    triangles = sum(len(part["triangles"]) // 3 for part in made["parts"])
    print(
        f"wrote {OUTPUT}: {len(made['parts'])} parts, {triangles} triangles "
        f"of {made['triangles_before']}, {len(text) / 1e6:.2f} MB"
    )


if __name__ == "__main__":
    main()
