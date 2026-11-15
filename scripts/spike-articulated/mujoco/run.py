"""The MuJoCo arm of the physics comparison (plan phase 8, step 1).

Builds the test fly of ../spec.json as MJCF, runs the tests of ../PROTOCOL.md at
every step length and writes ../results/mujoco.json.

Reproduce everything with (from this folder):

    uv run --no-project --with mujoco --with numpy python -I run.py

Options: ``--quick`` skips the timing of 10 and 100 flies and the variants (for a
fast look); ``--hash DT`` runs the step test once and prints the hash of the final
state (used by the repeat test for the run in another process).

Units are the spec's: millimetres, milligrams, seconds, radians.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import json
import math
import platform
import subprocess
import sys
import time
from collections.abc import Sequence
from dataclasses import asdict, dataclass, replace
from pathlib import Path
from typing import Any, Literal

import numpy as np
import numpy.typing as npt

# MuJoCo is not one of the project's packages: it is brought in for this run
# only (see the command at the top), so it is loaded by name.
mujoco = importlib.import_module("mujoco")
rollout = importlib.import_module("mujoco.rollout")

type Array = npt.NDArray[np.float64]
# MuJoCo's own types cannot be named: the package is not installed where the
# project's checks run, so its model and data are not checked here.
type MjModel = Any
type MjData = Any
type Servo = Literal["actuator", "explicit"]
type Json = dict[str, object]

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
SPEC: dict = json.loads((ROOT / "spec.json").read_text())
RESULT = ROOT / "results" / "mujoco.json"
FLYBODY_DIR = ROOT.parent.parent / ".local/reference/flybody/flybody/fruitfly/assets"

LEGS: list[dict] = SPEC["legs"]
JOINTS = ("protract", "lift", "flex")
STAND: Array = np.array([SPEC["joints"][j]["stand"] for j in JOINTS] * len(LEGS))
FOOT_R: float = SPEC["foot"]["radius"]
HIP_DROP: float = -LEGS[0]["hip"][2]
NQ_FLY = 7 + 3 * len(LEGS)
NV_FLY = 6 + 3 * len(LEGS)
NU_FLY = 3 * len(LEGS)
Z_LOW, Z_HIGH = 0.45, 5.0
GRID = 6.0  # mm between flies when several share one model


@dataclass(frozen=True)
class Settings:
    """Everything of MuJoCo's that this measurement sets. Nothing here is the fly."""

    integrator: str = "discrete"
    solver: str = "Newton"
    iterations: int = 100
    tolerance: float = 1e-8
    cone: str = "pyramidal"
    impratio: float = 1.0
    noslip_iterations: int = 0
    # Contact and joint-limit softness. MuJoCo's defaults are (0.02, 1) and
    # (0.9, 0.95, 0.001, 0.5, 2): the 0.02 is seconds, the 0.001 is a length.
    # A negative time constant here means "2 * dt" (the least the integrators other
    # than discrete accept). 0.0002 s is what flybody uses.
    solref: tuple[float, float] = (0.0002, 1.0)
    solimp: tuple[float, float, float, float, float] = (0.9, 0.95, 0.001, 0.5, 2.0)
    servo: Servo = "actuator"


MAIN = Settings()

# The configuration one would have used before the discrete integrator existed (MuJoCo 3.13).
OLD = replace(MAIN, integrator="implicitfast", solref=(-1.0, 1.0))
OLD_NAME = "implicitfast integrator, contact time constant 2*dt"

VARIANTS: dict[str, Settings] = {
    OLD_NAME: OLD,
    "implicitfast integrator, contact time constant fixed at 0.002 s": replace(
        OLD, solref=(0.002, 1.0)
    ),
    "implicitfast integrator, MuJoCo's default contact (solref 0.02 s)": replace(
        OLD, solref=(0.02, 1.0)
    ),
    "implicit integrator, contact time constant 2*dt": replace(OLD, integrator="implicit"),
    "Euler integrator, contact time constant 2*dt": replace(OLD, integrator="Euler"),
    "RK4 integrator, contact time constant 2*dt": replace(OLD, integrator="RK4"),
    "implicitfast integrator, servo as explicit torque in qfrc_applied": replace(
        OLD, servo="explicit"
    ),
    "servo as explicit torque in qfrc_applied": replace(MAIN, servo="explicit"),
    "contact time constant 2*dt": replace(MAIN, solref=(-1.0, 1.0)),
    "contact time constant fixed at 0.002 s": replace(MAIN, solref=(0.002, 1.0)),
    "MuJoCo's default contact (solref 0.02 s)": replace(MAIN, solref=(0.02, 1.0)),
    "stiffer impedance (solimp 0.99 0.999)": replace(MAIN, solimp=(0.99, 0.999, 0.001, 0.5, 2.0)),
    "elliptic cone": replace(MAIN, cone="elliptic"),
    "elliptic cone, impratio 10": replace(MAIN, cone="elliptic", impratio=10.0),
    "noslip_iterations 3": replace(MAIN, noslip_iterations=3),
    "CG solver": replace(MAIN, solver="CG"),
}


def resolve(s: Settings, dt: float) -> Settings:
    """Fill a per-step-length setting (a negative solref time constant means 2*dt)."""
    if s.solref[0] < 0:
        return replace(s, solref=(2.0 * dt, s.solref[1]))
    return s


# --------------------------------------------------------------------------- model


def fmt(values: float | Sequence[float] | Array) -> str:
    if isinstance(values, (int, float)):
        return repr(float(values))
    return " ".join(repr(float(v)) for v in values)


def fly_xml(index: int, x: float, y: float) -> str:
    """One fly as an MJCF body, every number from the spec."""
    body = SPEC["body"]
    seg = SPEC["segments"]
    r = seg["radius"]
    lines: list[str] = []
    add = lines.append
    add(f'<body name="fly{index}" pos="{fmt((x, y, 0.0))}">')
    add(f'<freejoint name="free{index}"/>')
    add(
        f'<inertial pos="0 0 0" mass="{fmt(body["mass"])}" diaginertia="{fmt(body["inertia_diagonal"])}"/>'
    )
    add(f'<geom class="look" type="ellipsoid" size="{fmt(body["semi_axes"])}"/>')
    for k, sphere in enumerate(body["belly_spheres"]):
        add(
            f'<geom name="belly{index}_{k}" class="touch" type="sphere" '
            f'pos="{fmt(sphere["at"])}" size="{fmt(sphere["radius"])}"/>'
        )
    for leg in LEGS:
        name = f"{leg['name']}{index}"
        side = leg["side"]
        half = leg["azimuth"] / 2.0
        quat = (math.cos(half), 0.0, 0.0, math.sin(half))  # rotation about z by the azimuth
        rod = {}
        for part in ("coxa", "femur", "tibia"):
            length, mass = seg[part]["length"], seg[part]["mass"]
            along = mass * r * r / 2.0
            across = mass * length * length / 12.0
            rod[part] = (
                f'<inertial pos="{fmt((length / 2.0, 0.0, 0.0))}" mass="{fmt(mass)}" '
                f'diaginertia="{fmt((along, across, across))}"/>'
                f'<geom class="look" type="capsule" fromto="0 0 0 {fmt(length)} 0 0" size="{fmt(r)}"/>'
            )
        rng = {j: fmt((SPEC["joints"][j]["low"], SPEC["joints"][j]["high"])) for j in JOINTS}
        # Coxa frame: x along the leg's outward direction at q1 = 0, z up. The
        # outward direction is at azimuth a - s*q1, so the axis is (0, 0, -s).
        add(f'<body name="{name}_coxa" pos="{fmt(leg["hip"])}" quat="{fmt(quat)}">')
        add(
            f'<joint name="{name}_protract" axis="{fmt((0.0, 0.0, -side))}" range="{rng["protract"]}"/>'
        )
        add(rod["coxa"])
        # Femur along x*cos(q2) + z*sin(q2): a rotation by q2 about -y.
        add(f'<body name="{name}_femur" pos="{fmt((seg["coxa"]["length"], 0.0, 0.0))}">')
        add(f'<joint name="{name}_lift" axis="0 -1 0" range="{rng["lift"]}"/>')
        add(rod["femur"])
        # Tibia along x*cos(q2 - q3) + z*sin(q2 - q3): a rotation by q3 about +y.
        add(f'<body name="{name}_tibia" pos="{fmt((seg["femur"]["length"], 0.0, 0.0))}">')
        add(f'<joint name="{name}_flex" axis="0 1 0" range="{rng["flex"]}"/>')
        add(rod["tibia"])
        add(
            f'<geom name="{name}_foot" class="touch" type="sphere" '
            f'pos="{fmt((seg["tibia"]["length"], 0.0, 0.0))}" size="{fmt(FOOT_R)}"/>'
        )
        add("</body></body></body>")
    add("</body>")
    return "\n".join(lines)


def build_xml(dt: float, s: Settings, n_flies: int = 1) -> str:
    """The MJCF of n flies standing on one ground plane. Flies never touch each other."""
    s = resolve(s, dt)
    servo = SPEC["servo"]
    friction = fmt((SPEC["foot"]["friction"], 0.005, 0.0001))
    side = math.ceil(math.sqrt(n_flies))
    flies = "\n".join(fly_xml(i, GRID * (i % side), GRID * (i // side)) for i in range(n_flies))
    actuators = ""
    if s.servo == "actuator":
        actuators = "\n".join(
            f'<position name="{leg["name"]}{i}_{j}_servo" joint="{leg["name"]}{i}_{j}"/>'
            for i in range(n_flies)
            for leg in LEGS
            for j in JOINTS
        )
    return f"""<mujoco model="spike-articulated">
<compiler angle="radian" autolimits="true" inertiafromgeom="false"/>
<option timestep="{fmt(dt)}" gravity="{fmt(SPEC["gravity"])}" integrator="{s.integrator}"
        solver="{s.solver}" iterations="{s.iterations}" tolerance="{fmt(s.tolerance)}"
        cone="{s.cone}" impratio="{fmt(s.impratio)}" noslip_iterations="{s.noslip_iterations}"/>
<default>
  <geom contype="0" conaffinity="0" condim="3" friction="{friction}"
        solref="{fmt(s.solref)}" solimp="{fmt(s.solimp)}"/>
  <joint type="hinge" armature="0" damping="0" solreflimit="{fmt(s.solref)}" solimplimit="{fmt(s.solimp)}"/>
  <position kp="{fmt(servo["kp"])}" kv="{fmt(servo["kd"])}"
            forcerange="{fmt((-servo["torque_limit"], servo["torque_limit"]))}"/>
  <default class="touch"><geom contype="1" conaffinity="0"/></default>
  <default class="look"><geom contype="0" conaffinity="0" group="1" rgba="0.6 0.5 0.4 1"/></default>
</default>
<worldbody>
  <geom name="ground" type="plane" size="0 0 1" contype="0" conaffinity="1"/>
{flies}
</worldbody>
<actuator>
{actuators}
</actuator>
</mujoco>"""


def build(dt: float, s: Settings, n_flies: int = 1) -> MjModel:
    return mujoco.MjModel.from_xml_string(build_xml(dt, s, n_flies))


def start_state(m: MjModel, d: MjData) -> None:
    """Body upright at stand height plus the drop, joints at stand, at rest."""
    mujoco.mj_resetData(m, d)
    n = m.nq // NQ_FLY
    stand_height = stand_geometry()[1] + HIP_DROP + FOOT_R
    for i in range(n):
        base = i * NQ_FLY
        d.qpos[base + 2] = stand_height + SPEC["start"]["drop"]
        d.qpos[base + 3 : base + 7] = (1.0, 0.0, 0.0, 0.0)
        d.qpos[base + 7 : base + NQ_FLY] = STAND


# ---------------------------------------------------------------- kinematics (spec)


def stand_geometry() -> tuple[float, float]:
    """(how far out, how far down) the foot is from the hip at stand, from the spec's formula."""
    seg = SPEC["segments"]
    q2 = SPEC["joints"]["lift"]["stand"]
    q3 = SPEC["joints"]["flex"]["stand"]
    out = (
        seg["coxa"]["length"]
        + seg["femur"]["length"] * math.cos(q2)
        + seg["tibia"]["length"] * math.cos(q2 - q3)
    )
    down = -(seg["femur"]["length"] * math.sin(q2) + seg["tibia"]["length"] * math.sin(q2 - q3))
    return out, down


def rotation(quat: Array) -> Array:
    """Rotation matrices (n, 3, 3) of unit quaternions (n, 4), w first."""
    w, x, y, z = quat[:, 0], quat[:, 1], quat[:, 2], quat[:, 3]
    r = np.empty((len(quat), 3, 3))
    r[:, 0, 0] = 1 - 2 * (y * y + z * z)
    r[:, 0, 1] = 2 * (x * y - w * z)
    r[:, 0, 2] = 2 * (x * z + w * y)
    r[:, 1, 0] = 2 * (x * y + w * z)
    r[:, 1, 1] = 1 - 2 * (x * x + z * z)
    r[:, 1, 2] = 2 * (y * z - w * x)
    r[:, 2, 0] = 2 * (x * z - w * y)
    r[:, 2, 1] = 2 * (y * z + w * x)
    r[:, 2, 2] = 1 - 2 * (x * x + y * y)
    return r


def feet(qpos: Array) -> Array:
    """World positions (n, 6, 3) of the foot centres by the protocol's formulas.

    Written from PROTOCOL.md and independent of the MJCF, so that comparing it with
    MuJoCo's own foot positions checks the model's kinematics.
    """
    seg = SPEC["segments"]
    lc, lf, lt = seg["coxa"]["length"], seg["femur"]["length"], seg["tibia"]["length"]
    pos = qpos[:, 0:3]
    rot = rotation(qpos[:, 3:7])
    out = np.empty((len(qpos), len(LEGS), 3))
    for i, leg in enumerate(LEGS):
        q1, q2, q3 = (qpos[:, 7 + 3 * i + j] for j in range(3))
        az = leg["azimuth"] - leg["side"] * q1
        reach = lc + lf * np.cos(q2) + lt * np.cos(q2 - q3)
        local = np.stack(
            [
                leg["hip"][0] + np.cos(az) * reach,
                leg["hip"][1] + np.sin(az) * reach,
                leg["hip"][2] + lf * np.sin(q2) + lt * np.sin(q2 - q3),
            ],
            axis=1,
        )
        out[:, i, :] = pos + np.einsum("nij,nj->ni", rot, local)
    return out


def targets(t: Array, walk: bool) -> Array:
    """Joint targets (n, 18) at times t: stand, or the protocol's tripod gait."""
    g = SPEC["gait"]
    out = np.tile(STAND, (len(t), 1))
    if not walk:
        return out
    walking = t >= g["starts_at"]
    since = t - g["starts_at"]
    ramp = np.minimum(1.0, since / g["ramp"])
    amp = g["protract_amplitude"] * ramp
    high = g["lift_amplitude"] * ramp
    sf = g["stance_fraction"]
    lift_stand = SPEC["joints"]["lift"]["stand"]
    for i, leg in enumerate(LEGS):
        x = g["frequency"] * since + g["offsets"][leg["name"]]
        p = x - np.floor(x)
        stance = p < sf
        u = (p - sf) / (1.0 - sf)
        q1 = np.where(stance, amp * (1.0 - 2.0 * p / sf), amp * (2.0 * u - 1.0))
        q2 = np.where(stance, lift_stand, lift_stand + high * np.sin(np.pi * u))
        out[:, 3 * i] = np.where(walking, q1, out[:, 3 * i])
        out[:, 3 * i + 1] = np.where(walking, q2, out[:, 3 * i + 1])
    return out


def table(dt: float, seconds: float, walk: bool) -> Array:
    n = round(seconds / dt)
    return targets(np.asarray(np.arange(n) * dt, dtype=np.float64), walk)


def check_model() -> Json:
    """Check the built model against the protocol before any test runs."""
    m = build(SPEC["steps"][0], MAIN)
    d = mujoco.MjData(m)
    start_state(m, d)
    mujoco.mj_forward(m, d)
    out, down = stand_geometry()
    body_id = m.body("fly0").id
    foot_ids = [m.geom(f"{leg['name']}0_foot").id for leg in LEGS]
    rot = d.xmat[body_id].reshape(3, 3)
    hips = np.array([leg["hip"] for leg in LEGS])
    rel = (d.geom_xpos[foot_ids] - d.xpos[body_id]) @ rot - hips  # foot from hip, body frame
    foot_out = np.hypot(rel[:, 0], rel[:, 1])
    foot_down = -rel[:, 2]
    # Height of the body's centre when the lowest point of the feet is on the ground.
    stand_height = float(d.xpos[body_id][2] - (d.geom_xpos[foot_ids][:, 2].min() - FOOT_R))

    def foot_and_knee(qpos: Array) -> tuple[Array, Array]:
        d.qpos[:] = qpos
        mujoco.mj_forward(m, d)
        knee_ids = [m.body(f"{leg['name']}0_tibia").id for leg in LEGS]
        return d.geom_xpos[foot_ids].copy(), d.xpos[knee_ids].copy()

    base = d.qpos.copy()
    foot0, knee0 = foot_and_knee(base)
    signs: dict[str, bool] = {}
    for j, name in enumerate(JOINTS):
        q = base.copy()
        q[7 + j :: 3] += 0.1
        foot1, knee1 = foot_and_knee(q)
        if name == "protract":  # every foot moves towards +x
            signs[name] = bool(np.all(foot1[:, 0] > foot0[:, 0] + 1e-3))
        elif name == "lift":  # the far end of every femur rises
            signs[name] = bool(np.all(knee1[:, 2] > knee0[:, 2] + 1e-3))
        else:  # the tibia swings down: every foot drops and comes in under the knee
            signs[name] = bool(np.all(foot1[:, 2] < foot0[:, 2] - 1e-3))

    # The MJCF against the protocol's formulas at random poses of body and legs.
    rng = np.random.default_rng(0)
    lows = np.array([SPEC["joints"][j]["low"] for j in JOINTS] * len(LEGS))
    highs = np.array([SPEC["joints"][j]["high"] for j in JOINTS] * len(LEGS))
    worst = 0.0
    for _ in range(200):
        q = base.copy()
        q[0:3] = rng.normal(size=3)
        quat = rng.normal(size=4)
        q[3:7] = quat / np.linalg.norm(quat)
        q[7:] = rng.uniform(lows, highs)
        got, _ = foot_and_knee(q)
        worst = max(worst, float(np.abs(got - feet(q[None, :])[0]).max()))

    seg = SPEC["segments"]
    expected_mass = SPEC["body"]["mass"] + len(LEGS) * sum(
        seg[p]["mass"] for p in ("coxa", "femur", "tibia")
    )
    result: Json = {
        "total_mass": float(m.body_mass.sum()),
        "total_mass_expected": expected_mass,
        "foot_out_from_hip": [float(v) for v in foot_out],
        "foot_below_hip": [float(v) for v in foot_down],
        "formula_out_down": [out, down],
        "body_height_when_feet_touch": stand_height,
        "body_inertia": [float(v) for v in m.body_inertia[body_id]],
        "tibia_inertia": [float(v) for v in m.body_inertia[m.body("LF0_tibia").id]],
        "positive_joint_does_the_right_thing": signs,
        "mjcf_against_formula_max_abs_mm": worst,
        "degrees_of_freedom": int(m.nv),
        "hinge_joints": int(m.njnt - 1),
        "actuators": int(m.nu),
    }
    ok = (
        abs(float(m.body_mass.sum()) - 0.984) < 1e-12
        and bool(np.all(np.abs(foot_out - 1.313) < 5e-4))
        and bool(np.all(np.abs(foot_down - 0.690) < 5e-4))
        and abs(stand_height - 0.870) < 5e-4
        and all(signs.values())
        and worst < 1e-12
        and m.nv == 24
    )
    result["ok"] = ok
    if not ok:
        raise SystemExit(f"model check failed: {json.dumps(result, indent=1)}")
    return result


# ----------------------------------------------------------------------- simulation


@dataclass
class Trace:
    dt: float
    qpos: Array  # (steps done + 1, nq)
    qvel: Array
    failed: bool
    why: str
    saturated_steps: int
    contact_ok: bool
    model: MjModel
    data: MjData


def simulate(dt: float, s: Settings, ctrl_table: Array, record: bool = True) -> Trace:
    """Step one fly through a table of joint targets, one row per step."""
    m = build(dt, s)
    d = mujoco.MjData(m)
    start_state(m, d)
    n = len(ctrl_table)
    servo = SPEC["servo"]
    kp, kd, limit = servo["kp"], servo["kd"], servo["torque_limit"]
    qs = np.empty((n + 1 if record else 1, m.nq))
    vs = np.empty((n + 1 if record else 1, m.nv))
    qs[0], vs[0] = d.qpos, d.qvel
    qpos, qvel, ctrl, applied, force = d.qpos, d.qvel, d.ctrl, d.qfrc_applied, d.actuator_force
    bad = (
        mujoco.mjtWarning.mjWARN_BADQPOS,
        mujoco.mjtWarning.mjWARN_BADQVEL,
        mujoco.mjtWarning.mjWARN_BADQACC,
    )
    ground = m.geom("ground").id
    touch = {m.geom(f"{leg['name']}0_foot").id for leg in LEGS} | {
        m.geom(f"belly0_{k}").id for k in range(3)
    }
    failed, why, saturated, contact_ok, done = False, "", 0, True, n
    for k in range(n):
        if s.servo == "actuator":
            ctrl[:] = ctrl_table[k]
        else:
            applied[6:] = np.clip(kp * (ctrl_table[k] - qpos[7:]) - kd * qvel[6:], -limit, limit)
        mujoco.mj_step(m, d)
        if not record:
            continue
        qs[k + 1], vs[k + 1] = qpos, qvel
        t = (k + 1) * dt
        if any(d.warning[w].number for w in bad):
            failed, why = (
                True,
                f"MuJoCo reported a bad (NaN or huge) qpos, qvel or qacc and reset the state at t = {t:.4f} s",
            )
        elif not (np.isfinite(qpos).all() and np.isfinite(qvel).all()):
            failed, why = True, f"a number became NaN or infinite at t = {t:.4f} s"
        elif qpos[2] < Z_LOW:
            failed, why = (
                True,
                f"the body's centre went below {Z_LOW} mm (on its belly) at t = {t:.4f} s",
            )
        elif qpos[2] > Z_HIGH:
            failed, why = True, f"the body's centre went above {Z_HIGH} mm at t = {t:.4f} s"
        if failed:
            done = k + 1
            break
        if s.servo == "actuator":
            saturated += bool(np.abs(force).max() >= limit)
        else:
            saturated += bool(np.abs(applied[6:]).max() >= limit)
        if k % 50 == 0:  # only feet and belly spheres against the ground, ever
            for c in d.contact[: d.ncon]:
                pair = {int(c.geom1), int(c.geom2)}
                contact_ok = contact_ok and ground in pair and len(pair & touch) == 1
    if record:
        qs, vs = qs[: done + 1], vs[: done + 1]
    else:
        qs[0], vs[0] = qpos, qvel
    return Trace(dt, qs, vs, failed, why, saturated, contact_ok, m, d)


def state_hash(qpos: Array, qvel: Array) -> str:
    return hashlib.sha256(
        np.ascontiguousarray(qpos).tobytes() + np.ascontiguousarray(qvel).tobytes()
    ).hexdigest()


def tilt(qpos: Array) -> Array:
    """Angle between the body's z axis and the world's."""
    x, y = qpos[:, 4], qpos[:, 5]
    return np.arccos(np.clip(1 - 2 * (x * x + y * y), -1.0, 1.0))


def heading(qpos: Array) -> Array:
    """Unwrapped yaw of the body's x axis."""
    w, x, y, z = qpos[:, 3], qpos[:, 4], qpos[:, 5], qpos[:, 6]
    return np.unwrap(np.arctan2(2 * (x * y + w * z), 1 - 2 * (y * y + z * z)))


def kinetic(m: MjModel, qpos: Array, qvel: Array) -> float:
    d = mujoco.MjData(m)
    d.qpos[:], d.qvel[:] = qpos, qvel
    mujoco.mj_forward(m, d)
    mv = np.zeros(m.nv)
    mujoco.mj_mulM(m, d, mv, qvel)
    return float(0.5 * qvel @ mv)


def run_stand(dt: float, s: Settings) -> Json:
    seconds = SPEC["tests"]["stand_seconds"]
    tr = simulate(dt, s, table(dt, seconds, walk=False))
    if tr.failed:
        return {"failed": True, "why": tr.why}
    q = tr.qpos
    last = q[round((seconds - 1.0) / dt) :]
    foot_z = feet(last)[:, :, 2]
    worst = int(np.argmax(np.abs(last[:, 7:] - STAND).max(axis=0)))
    return {
        "failed": False,
        "height_mean": float(last[:, 2].mean()),
        "height_sd": float(last[:, 2].std()),
        "tilt_max": float(tilt(last).max()),
        "joint_error_max": float(np.abs(last[:, 7:] - STAND).max()),
        "drift": float(np.hypot(q[-1, 0] - q[0, 0], q[-1, 1] - q[0, 1])),
        "kinetic_end": kinetic(tr.model, q[-1], tr.qvel[-1]),
        # Not in the protocol's format, kept because they explain the numbers above.
        "extra": {
            "foot_sink_mean": float(FOOT_R - foot_z.mean()),
            "joint_error_max_at": f"{LEGS[worst // 3]['name']} {JOINTS[worst % 3]}",
            "height_first_touch_to_end_min": float(q[:, 2].min()),
            "servo_saturated_fraction": tr.saturated_steps / (len(q) - 1),
            "only_feet_and_belly_touch_ground": tr.contact_ok,
            "contacts_at_end": int(tr.data.ncon),
        },
    }


def run_step(dt: float, s: Settings) -> tuple[Json, str]:
    g = SPEC["gait"]
    seconds = SPEC["tests"]["step_seconds"]
    ctrl_table = table(dt, seconds, walk=True)
    tr = simulate(dt, s, ctrl_table)
    if tr.failed:
        return {"failed": True, "why": tr.why}, ""
    q = tr.qpos
    k0 = round((g["starts_at"] + g["ramp"]) / dt)
    walk = q[k0:]
    f = feet(walk)
    down = f[:, :, 2] < FOOT_R + 0.01
    both = down[1:] & down[:-1]
    slide = np.hypot(np.diff(f[:, :, 0], axis=0), np.diff(f[:, :, 1], axis=0)) * both
    stances = int(down[0].sum() + (down[1:] & ~down[:-1]).sum())
    cycles = g["frequency"] * (seconds - g["starts_at"] - g["ramp"])
    duration = seconds - g["starts_at"] - g["ramp"]
    yaw = heading(q)
    lows = np.array([SPEC["joints"][j]["low"] for j in JOINTS] * len(LEGS))
    highs = np.array([SPEC["joints"][j]["high"] for j in JOINTS] * len(LEGS))
    result: Json = {
        "failed": False,
        "forward": float(q[-1, 0] - q[0, 0]),
        "sideways": float(q[-1, 1] - q[0, 1]),
        "speed": float((q[-1, 0] - q[k0, 0]) / duration),
        "height_sd": float(walk[:, 2].std()),
        "tilt_max": float(tilt(walk).max()),
        "slip_per_stance": float(slide.sum() / stances) if stances else float("nan"),
        "heading_change": float(yaw[-1] - yaw[0]),
        "extra": {
            "stances_detected": stances,
            "stances_commanded": float(cycles * len(LEGS)),
            "slide_total_all_feet": float(slide.sum()),
            "feet_down_mean": float(down.sum(axis=1).mean()),
            "height_mean": float(walk[:, 2].mean()),
            "height_min": float(walk[:, 2].min()),
            "joint_error_max": float(np.abs(walk[1:, 7:] - ctrl_table[k0:]).max()),
            "joint_limit_reached": bool(np.any(q[:, 7:] <= lows) or np.any(q[:, 7:] >= highs)),
            "servo_saturated_fraction": tr.saturated_steps / (len(q) - 1),
            "only_feet_and_belly_touch_ground": tr.contact_ok,
        },
    }
    return result, state_hash(q[-1], tr.qvel[-1])


# --------------------------------------------------------------------------- timing


def best(times_ns: list[int], steps: int, flies: int) -> float:
    return min(times_ns) / 1e3 / steps / flies


def time_python(dt: float, ctrl_table: Array, n_flies: int, reps: int) -> float:
    """Separate MjData sharing one MjModel, stepped in turn in a Python loop: controls set, then mj_step."""
    m = build(dt, MAIN)
    n = len(ctrl_table)
    times: list[int] = []
    for _ in range(reps):
        datas = [mujoco.MjData(m) for _ in range(n_flies)]
        for d in datas:
            start_state(m, d)
        ctrls = [d.ctrl for d in datas]
        step = mujoco.mj_step
        t0 = time.perf_counter_ns()
        if n_flies == 1:
            d, ctrl = datas[0], ctrls[0]
            for k in range(n):
                ctrl[:] = ctrl_table[k]
                step(m, d)
        else:
            for k in range(n):
                row = ctrl_table[k]
                for d, ctrl in zip(datas, ctrls, strict=True):
                    ctrl[:] = row
                    step(m, d)
        times.append(time.perf_counter_ns() - t0)
    return best(times, n, n_flies)


def time_rollout(dt: float, ctrl_table: Array, n_flies: int, reps: int) -> tuple[float, str]:
    """mujoco.rollout: the same steps and controls with the loop in C++, one thread. Engine only."""
    m = build(dt, MAIN)
    d = mujoco.MjData(m)
    n = len(ctrl_table)
    spec = mujoco.mjtState.mjSTATE_FULLPHYSICS
    nstate = mujoco.mj_stateSize(m, spec)
    start_state(m, d)
    state0 = np.empty(nstate)
    mujoco.mj_getState(m, d, state0, spec)
    chunk = min(n, max(1, 400_000 // n_flies))
    final = state0
    times: list[int] = []
    for _ in range(reps):
        state = np.tile(state0, (n_flies, 1))
        out = np.empty((n_flies, chunk, nstate))
        total = 0
        for a in range(0, n, chunk):
            part = ctrl_table[None, a : a + chunk, :]
            dest = out[:, : part.shape[1], :]
            t0 = time.perf_counter_ns()
            rollout.rollout(m, d, state, part, state=dest)
            total += time.perf_counter_ns() - t0
            state = dest[:, -1, :].copy()
        times.append(total)
        final = state[0]
    qpos, qvel = final[1 : 1 + m.nq], final[1 + m.nq : 1 + m.nq + m.nv]
    return best(times, n, n_flies), state_hash(qpos, qvel)


def time_one_model(dt: float, ctrl_table: Array, n_flies: int, reps: int) -> tuple[float, float]:
    """n flies in one MjModel. Returns (controls set + mj_step, mj_step alone with held controls)."""
    m = build(dt, MAIN, n_flies)
    d = mujoco.MjData(m)
    n = len(ctrl_table)
    tiled = np.tile(ctrl_table, (1, n_flies))
    step = mujoco.mj_step
    with_ctrl: list[int] = []
    for _ in range(reps):
        start_state(m, d)
        ctrl = d.ctrl
        t0 = time.perf_counter_ns()
        for k in range(n):
            ctrl[:] = tiled[k]
            step(m, d)
        with_ctrl.append(time.perf_counter_ns() - t0)
        if not np.isfinite(d.qpos).all():
            raise SystemExit("one-model run went non-finite")
    return best(with_ctrl, n, n_flies), float(d.qpos[2::NQ_FLY].min())


def run_speed(dt: float, reps: int, counts: tuple[int, ...]) -> Json:
    ctrl_table = table(dt, SPEC["tests"]["step_seconds"], walk=True)
    out: Json = {}
    extra: Json = {}
    for n in counts:
        python = time_python(dt, ctrl_table, n, reps)
        engine, _ = time_rollout(dt, ctrl_table, n, reps)
        key = "us_per_step_1" if n == 1 else f"us_per_step_per_fly_{n}"
        out[key] = python
        extra[f"engine_only_rollout_{n}"] = engine
        if n > 1:
            together, lowest = time_one_model(dt, ctrl_table, n, reps)
            extra[f"one_model_{n}"] = together
            extra[f"one_model_{n}_lowest_body_at_end"] = lowest
        print(
            f"  speed dt={dt} n={n}: python {python:.2f} engine {engine:.2f} us/step/fly",
            flush=True,
        )
    out["extra"] = extra
    return out


def final_hash(dt: float) -> str:
    """The step test with nothing recorded, stepped to its end whatever happens: hash of qpos and qvel."""
    tr = simulate(dt, MAIN, table(dt, SPEC["tests"]["step_seconds"], walk=True), record=False)
    return state_hash(tr.qpos[0], tr.qvel[0])


def run_repeat(dt: float, measured_hash: str) -> Json:
    first = final_hash(dt)
    second = final_hash(dt)
    other = subprocess.run(
        [sys.executable, "-I", str(Path(__file__).resolve()), "--hash", repr(dt)],
        capture_output=True,
        text=True,
        check=True,
    ).stdout.strip()
    _, rolled = time_rollout(dt, table(dt, SPEC["tests"]["step_seconds"], walk=True), 1, 1)
    extra: Json = {
        "sha256_of_qpos_and_qvel_bytes": first,
        "other_process_sha256": other,
        "rollout_gives_the_same_bits": first == rolled,
    }
    if measured_hash:
        extra["the_measured_step_test_gives_the_same_bits"] = first == measured_hash
    else:
        extra["note"] = (
            "the step test failed at this step length; the hashes are of the state after stepping on to "
            "the end of the test regardless (MuJoCo resets the state by itself if it sees a NaN)"
        )
    return {"same_process": first == second, "other_process": first == other, "extra": extra}


# ------------------------------------------------------------------------ stability

BODY_MOTIONS = ("x", "y", "z (heave)", "roll", "pitch", "yaw")


def standing_stability(dt: float, s: Settings, kd_scale: float = 1.0) -> Json:
    """Largest |eigenvalue| of one step of length dt, linearised at the standing equilibrium.

    The equilibrium is found by stepping finely (0.1 ms) with the contact settings that dt
    gets. Above 1 the standing pose is unstable at that step length whatever the start.
    kd_scale other than 1 changes the fly and is for diagnosis only.
    """
    s = resolve(s, dt)
    fine = build(0.0001, s)
    d = mujoco.MjData(fine)
    start_state(fine, d)
    for _ in range(20000):
        d.ctrl[:] = STAND
        mujoco.mj_step(fine, d)
    m = build(dt, s)
    m.actuator_biasprm[:, 2] *= kd_scale
    e = mujoco.MjData(m)
    e.qpos[:] = d.qpos
    e.ctrl[:] = STAND
    mujoco.mj_forward(m, e)
    a = np.zeros((2 * m.nv, 2 * m.nv))
    mujoco.mjd_transitionFD(m, e, 1e-7, True, a, None, None, None)
    values, vectors = np.linalg.eig(a)
    i = int(np.argmax(np.abs(values)))
    radius = float(np.abs(values[i]))
    out: Json = {
        "integrator": s.integrator,
        "dt": dt,
        "kd_scale": kd_scale,
        "spectral_radius": radius,
        "unstable": radius > 1.0 + 1e-6,
    }
    if radius > 1.0 + 1e-6:
        shape = np.abs(vectors[: m.nv, i])
        out["growth_per_second"] = float(math.log(radius) / dt)
        out["angular_frequency_rad_per_s"] = float(abs(np.angle(values[i])) / dt)
        out["largest_body_motion"] = BODY_MOTIONS[int(np.argmax(shape[:6]))]
    return out


def check_minimum_inertia() -> Json:
    """Would the tibia be accepted in SI units? MuJoCo refuses moving bodies below mjMINVAL."""
    seg = SPEC["segments"]
    mass = seg["tibia"]["mass"] * 1e-6
    length = seg["tibia"]["length"] * 1e-3
    r = seg["radius"] * 1e-3
    inertia = (mass * r * r / 2, mass * length * length / 12, mass * length * length / 12)
    xml = (
        f'<mujoco><worldbody><body><freejoint/><inertial pos="0 0 0" mass="{fmt(mass)}" '
        f'diaginertia="{fmt(inertia)}"/></body></worldbody></mujoco>'
    )
    try:
        mujoco.MjModel.from_xml_string(xml)
    except ValueError as error:
        return {
            "tibia_in_kg_m_units": list(inertia),
            "compiles": False,
            "error": str(error).splitlines()[0],
        }
    return {"tibia_in_kg_m_units": list(inertia), "compiles": True}


def check_saturated_servo() -> Json:
    """One tibia-like link on the spec's servo, one step of 1 ms: how is the servo integrated at its torque limit?

    Not part of the protocol (the servos never saturate in it); it is here because a fly driven by a brain will.
    """
    servo = SPEC["servo"]
    kp, kd, limit = servo["kp"], servo["kd"], servo["torque_limit"]
    seg = SPEC["segments"]["tibia"]
    inertia = seg["mass"] * seg["length"] ** 2 / 3.0
    h = 0.001
    out: Json = {"link_inertia": inertia, "dt": h}
    for integrator in ("discrete", "implicitfast"):
        for label, target in (("within_limit", 0.1), ("saturated", 1.0)):
            xml = (
                f'<mujoco><compiler angle="radian"/><option timestep="{fmt(h)}" gravity="0 0 0" integrator="{integrator}"/>'
                f'<worldbody><body><joint name="j" type="hinge" axis="0 1 0"/><inertial pos="0 0 0" mass="{fmt(seg["mass"])}" '
                f'diaginertia="{fmt((inertia, inertia, inertia))}"/></body></worldbody><actuator><position joint="j" '
                f'kp="{fmt(kp)}" kv="{fmt(kd)}" forcerange="{fmt((-limit, limit))}"/></actuator></mujoco>'
            )
            m = mujoco.MjModel.from_xml_string(xml)
            d = mujoco.MjData(m)
            d.ctrl[0] = target
            mujoco.mj_step(m, d)
            torque = min(kp * target, limit)
            out[f"{integrator}_{label}"] = {
                "target_rad": target,
                "actuator_force": float(d.actuator_force[0]),
                "qvel_after_one_step": float(d.qvel[0]),
                "expected_if_explicit": h * torque / inertia,
                "expected_if_kd_implicit": h * torque / (inertia + h * kd),
                "expected_if_kd_and_kp_implicit": h * torque / (inertia + h * kd + h * h * kp),
            }
    return out


# -------------------------------------------------------------------------- flybody


def measure_flybody(reps: int = 3, steps: int = 3000) -> Json:
    """Load the flybody MJCF as data and time mj_step with zero controls from its default pose."""
    out: Json = {
        "source": "flybody (Vaxenburg et al.), Apache-2.0; MJCF loaded as data, none of its Python run",
        "units": "centimetres, grams, seconds (its gravity is -981)",
    }
    for label, name in (("fly_alone", "fruitfly.xml"), ("fly_on_floor", "floor.xml")):
        path = FLYBODY_DIR / name
        try:
            m = mujoco.MjModel.from_xml_path(str(path))
        except Exception as error:  # noqa: BLE001 - whatever the loader says is the result
            out[label] = {"loaded": False, "why": f"{type(error).__name__}: {error}"}
            continue
        d = mujoco.MjData(m)
        times: list[int] = []
        ncon: list[int] = []
        for _ in range(reps):
            mujoco.mj_resetData(m, d)
            d.ctrl[:] = 0.0
            t0 = time.perf_counter_ns()
            for _ in range(steps):
                mujoco.mj_step(m, d)
            times.append(time.perf_counter_ns() - t0)
            ncon.append(int(d.ncon))
        state0 = np.empty(mujoco.mj_stateSize(m, mujoco.mjtState.mjSTATE_FULLPHYSICS))
        mujoco.mj_resetData(m, d)
        mujoco.mj_getState(m, d, state0, mujoco.mjtState.mjSTATE_FULLPHYSICS)
        rolled: list[int] = []
        for _ in range(reps):
            t0 = time.perf_counter_ns()
            rollout.rollout(m, d, state0, np.zeros((1, steps, m.nu)))
            rolled.append(time.perf_counter_ns() - t0)
        integrators = {0: "Euler", 1: "RK4", 2: "implicit", 3: "implicitfast"}
        out[label] = {
            "loaded": True,
            "file": f".local/reference/flybody/flybody/fruitfly/assets/{name}",
            "bodies": int(m.nbody),
            "bodies_without_world": int(m.nbody - 1),
            "joints": int(m.njnt),
            "degrees_of_freedom": int(m.nv),
            "nq": int(m.nq),
            "actuators": int(m.nu),
            "geoms": int(m.ngeom),
            "meshes": int(m.nmesh),
            "tendons": int(m.ntendon),
            "sensors": int(m.nsensor),
            "timestep": float(m.opt.timestep),
            "integrator": integrators.get(int(m.opt.integrator), str(int(m.opt.integrator))),
            "noslip_iterations": int(m.opt.noslip_iterations),
            "steps_timed": steps,
            "us_per_mj_step_python_loop": best(times, steps, 1),
            "us_per_mj_step_rollout": best(rolled, steps, 1),
            "contacts_at_end": ncon[-1],
            "finite_at_end": bool(np.isfinite(d.qpos).all()),
            "bad_state_warnings": int(
                sum(
                    d.warning[w].number
                    for w in (
                        mujoco.mjtWarning.mjWARN_BADQPOS,
                        mujoco.mjtWarning.mjWARN_BADQVEL,
                        mujoco.mjtWarning.mjWARN_BADQACC,
                    )
                )
            ),
        }
    return out


# ------------------------------------------------------------- add and remove a body


def try_add_remove() -> Json:
    """Add a free sphere to a running simulation and take it away again, with MjSpec.recompile."""
    dt = 0.0002
    spec = mujoco.MjSpec.from_string(build_xml(dt, MAIN))
    m = spec.compile()
    d = mujoco.MjData(m)
    start_state(m, d)
    ctrl_table = table(dt, 1.2, walk=True)
    reference = mujoco.MjData(m)
    start_state(m, reference)
    for k in range(4000):  # 0.8 s: the fly is walking
        d.ctrl[:] = ctrl_table[k]
        mujoco.mj_step(m, d)
        reference.ctrl[:] = ctrl_table[k]
        mujoco.mj_step(m, reference)
    before = (d.qpos.copy(), d.qvel.copy(), float(d.time))

    ball = spec.worldbody.add_body(name="ball", pos=[20.0, 0.0, 1.0])
    ball.add_freejoint()
    ball.mass = 0.5
    ball.inertia = [0.018, 0.018, 0.018]  # a solid sphere of 0.3 mm
    ball.explicitinertial = True
    ball.ipos = [
        0.0,
        0.0,
        0.0,
    ]  # unset, it compiles to the body's pos: a centre of mass 20 mm off the ball
    ball.add_geom(type=mujoco.mjtGeom.mjGEOM_SPHERE, size=[0.3, 0.0, 0.0], contype=1, conaffinity=0)
    t0 = time.perf_counter_ns()
    m2, d2 = spec.recompile(m, d)
    add_ms = (time.perf_counter_ns() - t0) / 1e6
    added_ok = (
        m2.nq == m.nq + 7
        and np.array_equal(d2.qpos[: m.nq], before[0])
        and np.array_equal(d2.qvel[: m.nv], before[1])
        and math.isclose(float(d2.time), before[2], rel_tol=0.0, abs_tol=0.0)
    )
    for k in range(4000, 5000):  # the ball falls 20 mm away while the fly walks on
        d2.ctrl[:] = ctrl_table[k]
        mujoco.mj_step(m2, d2)
        reference.ctrl[:] = ctrl_table[k]
        mujoco.mj_step(m, reference)
    with_ball_diff = float(np.abs(d2.qpos[: m.nq] - reference.qpos).max())
    ball_at = [float(v) for v in d2.qpos[m.nq : m.nq + 3]]
    mid = (d2.qpos[: m.nq].copy(), d2.qvel[: m.nv].copy(), float(d2.time))

    spec.delete(ball)
    t0 = time.perf_counter_ns()
    m3, d3 = spec.recompile(m2, d2)
    remove_ms = (time.perf_counter_ns() - t0) / 1e6
    removed_ok = (
        m3.nq == m.nq
        and np.array_equal(d3.qpos, mid[0])
        and np.array_equal(d3.qvel, mid[1])
        and math.isclose(float(d3.time), mid[2], rel_tol=0.0, abs_tol=0.0)
    )
    for k in range(5000, 6000):
        d3.ctrl[:] = ctrl_table[k]
        mujoco.mj_step(m3, d3)
        reference.ctrl[:] = ctrl_table[k]
        mujoco.mj_step(m, reference)
    return {
        "method": "MjSpec.from_string -> compile; spec.worldbody.add_body(...) / spec.delete(body); "
        "new_model, new_data = spec.recompile(model, data)",
        "tried": True,
        "state_of_fly_kept_bit_for_bit_on_add": bool(added_ok),
        "state_of_fly_kept_bit_for_bit_on_remove": bool(removed_ok),
        "recompile_ms_add": add_ms,
        "recompile_ms_remove": remove_ms,
        "fly_qpos_max_abs_difference_from_untouched_run_after_1000_steps_with_ball": with_ball_diff,
        "fly_qpos_max_abs_difference_from_untouched_run_at_end": float(
            np.abs(d3.qpos - reference.qpos).max()
        ),
        "ball_position_0p2_s_after_adding_at_20_0_1": ball_at,
        "caveat": "a body added through MjSpec with explicitinertial=True must have ipos set: left unset (it reads "
        "[nan, 0, 0]) the compiled centre of mass was at the body's pos again, 20 mm off the ball, and the ball flew "
        "about (seen in MuJoCo 4.0.1 while writing this test)",
        "fly_still_standing_at_end": bool(Z_LOW < d3.qpos[2] < Z_HIGH),
    }


# ----------------------------------------------------------------------------- main


def describe(s: Settings) -> str:
    return ", ".join(f"{k}={v}" for k, v in asdict(s).items())


def strip(result: dict) -> dict:
    """A test result for the variants table: the protocol's numbers and two of the extras."""
    out = {k: v for k, v in result.items() if k != "extra"}
    for key in ("foot_sink_mean", "stances_detected"):
        if key in result.get("extra", {}):
            out[key] = result["extra"][key]
    return out


def machine() -> str:
    try:
        cpu = subprocess.run(
            ["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True, check=True
        ).stdout.strip()
    except (OSError, subprocess.CalledProcessError):
        cpu = platform.processor()
    return f"{cpu}, {platform.machine()} {platform.system()} {platform.release()}"


def verdict(test: dict) -> str:
    return "fails" if test["failed"] else "passes"


HOW = (
    "MuJoCo through its Python package, one MjModel compiled from MJCF that run.py generates from spec.json, in the "
    "spec's units (mm, mg, s; gravity -9810). Joint model: reduced (generalized) coordinates, a free joint and 18 hinges, "
    "24 DoF, each body with an explicit <inertial> (inertiafromgeom=false), armature 0, joint damping 0, joint ranges from "
    "the spec. Integrator: discrete (new in MuJoCo 3.13.0; the default is Euler): the contact solve and the implicit "
    "update are one operation in the metric M + h*D + h^2*K, so both the kp and the kd term of the servo are implicit and "
    "the contact solver sees them. Servo: one <position> actuator per joint, kp and kv = kd from the spec, forcerange "
    "+-torque_limit; the target of time k*dt is written to ctrl before step k. Contacts: MuJoCo's soft convex contact, "
    "Newton solver (100 iterations at most, tolerance 1e-8), pyramidal friction cone, condim 3 (sliding friction only), "
    "impratio 1, no noslip pass, friction 1.0 on feet, belly and ground. Only the six foot spheres and three belly spheres "
    "collide (contype 1, conaffinity 0) and only with the ground plane (contype 0, conaffinity 1); the leg capsules and "
    "the body ellipsoid are for looking at and collide with nothing. Overridden from MuJoCo's defaults: integrator "
    "discrete; contact (and joint-limit) solref time constant 0.0002 s instead of 0.02 s. Everything else is the default; "
    "see settings and notes."
)


def variant_rows(variants: list[dict], name: str) -> list[dict]:
    return [v for v in variants if v["variant"] == name]


def brief(v: dict) -> str:
    stand, step = v["stand"], v["step"]
    a = (
        "fails"
        if stand["failed"]
        else f"height {stand['height_mean']:.3f}, kinetic {stand['kinetic_end']:.1e}"
    )
    b = (
        "fails"
        if step["failed"]
        else f"{step['speed']:.2f} mm/s, slip {step['slip_per_stance']:.2f}"
    )
    return f"dt {v['dt']}: stand {a}; step {b}"


def make_notes(
    runs: list[dict],
    stability: list[dict],
    variants: list[dict],
    checks: dict,
    minimum: dict,
    speeds: dict,
    saturated_check: dict,
) -> list[str]:
    g = SPEC["gait"]
    notes: list[str] = []
    notes.append(
        "By the protocol's criteria: "
        + "; ".join(
            f"dt {r['dt']}: stand {verdict(r['stand'])}, step {verdict(r['step'])}" for r in runs
        )
        + ". A failure's reason is in its 'why'."
    )
    for r in runs:
        stand = r["stand"]
        if not stand["failed"] and stand["kinetic_end"] > 1.0:
            notes.append(
                f"dt {r['dt']}: not a failure by the protocol's criteria, but the fly is not standing still: tilt up to "
                f"{stand['tilt_max']:.3f} rad, height sd {stand['height_sd']:.4f} mm, drift {stand['drift']:.2f} mm, kinetic "
                f"energy at the end {stand['kinetic_end']:.0f} mg mm^2/s^2."
            )
    old = variant_rows(variants, OLD_NAME)
    if old:
        shaking = [
            f"dt {v['dt']} (tilt up to {v['stand']['tilt_max']:.3f} rad, drift {v['stand']['drift']:.2f} mm, kinetic energy at the "
            f"end {v['stand']['kinetic_end']:.0f} mg mm^2/s^2, heading change in the walk {v['step'].get('heading_change', float('nan')):.2f} rad)"
            for v in old
            if not v["stand"]["failed"] and v["stand"]["kinetic_end"] > 1.0
        ]
        notes.append(
            "The integrator decides everything here. The main runs use 'discrete', which MuJoCo added in 3.13.0 (8 September "
            "2026, two months before this measurement). With implicitfast, the integrator MuJoCo's documentation recommends in "
            "general, and the contact time constant at the 2*dt it requires: "
            + "; ".join(
                f"dt {v['dt']}: stand {verdict(v['stand'])}, step {verdict(v['step'])}" for v in old
            )
            + "."
            + (
                " Not failing by the criteria but shaking, not standing: "
                + "; ".join(shaking)
                + "."
                if shaking
                else ""
            )
            + " Euler, RK4 and the servo applied as an explicit torque fail at more step lengths still (variants)."
        )
    base = [
        e
        for e in stability
        if math.isclose(e["kd_scale"], 1.0, abs_tol=1e-12) and e["integrator"] == "implicitfast"
    ]
    unstable = [e for e in base if e["unstable"]]
    stable = [e for e in base if not e["unstable"]]
    new = [e for e in stability if e["integrator"] == "discrete"]
    if unstable:
        notes.append(
            "Why implicitfast fails at the long steps (run, in standing_linear_stability): one step linearised at the "
            "standing equilibrium (mjd_transitionFD) has spectral radius "
            + ", ".join(f"{e['spectral_radius']:.3f} at dt {e['dt']}" for e in unstable)
            + "; it is 1.000 (only the neutral modes of sliding and turning on the plane) at dt "
            + ", ".join(str(e["dt"]) for e in stable)
            + ". So under implicitfast standing is unstable above about 0.25 to 0.3 ms whatever the start; the 0.05 mm drop "
            "is not the cause. The growing mode is a slow one that the step resolves well: "
            + "; ".join(
                f"dt {e['dt']}: {e['largest_body_motion']} at {e['angular_frequency_rad_per_s']:.0f} rad/s"
                for e in unstable
            )
            + " (the body bouncing or rocking on the leg servos). Under discrete the radius is "
            + ", ".join(f"{e['spectral_radius']:.3f} at dt {e['dt']}" for e in new)
            + "."
        )
        zero = [e for e in stability if math.isclose(e["kd_scale"], 0.0, abs_tol=1e-12)]
        triple = [e for e in stability if math.isclose(e["kd_scale"], 3.0, abs_tol=1e-12)]
        notes.append(
            "The cause, partly inferred. MuJoCo's documentation gives the update of Euler, implicit and implicitfast as "
            "v+ = v + h*(M + h*D)^-1 * M * a(v), where a(v) already holds the contact forces that the solver found with the "
            "plain inertia M; of discrete it says that the constraint forces are computed against the same effective "
            "inertia that performs the update, and its changelog says the discrete integrator's treatment of actuator gains "
            "resolves 'the stiff-servo timestep limitation'. Here kd = 100 acts on leg segments whose inertia about their "
            "joints is of the order 1e-3 mg mm^2, so h*kd is 10 to 100 times that inertia and under implicitfast the legs "
            "answer the contact force far more slowly than the contact solver assumed. That this is what destabilises the "
            "fly is my inference; the evidence is the linearisation with kd scaled (diagnosis only, it changes the fly): "
            "with kd times 3 the radius under implicitfast is "
            + ", ".join(f"{e['spectral_radius']:.3f} at dt {e['dt']}" for e in triple)
            + "; with kd = 0 it is "
            + ", ".join(f"{e['spectral_radius']:.3f} at dt {e['dt']}" for e in zero)
            + "."
        )
    default_rows = variant_rows(variants, "MuJoCo's default contact (solref 0.02 s)")
    notes.append(
        "Scale. MuJoCo's defaults that carry units are for metres, kilograms, seconds. (1) solref's time constant, default "
        "0.02 s, is far too soft for a fly: with it, "
        + ("; ".join(brief(v) for v in default_rows) if default_rows else "see the variants")
        + ". It is set to 0.0002 s at every step length, the value flybody uses. Under discrete a contact too stiff for the "
        "step (time constant below dt) is replaced by MuJoCo (its refsafe flag, on by default) with the stiffest contact "
        "without rebound that the step can resolve, so at dt 0.001 and 0.0005 the contact is that one and at 0.0002 and "
        "0.0001 it is as written. (The other integrators raise the time constant to 2*dt instead.) (2) solimp's width, "
        "default 0.001, is a length (here 1 micrometre); left at the default, so the impedance is at its upper value 0.95 "
        "for any penetration beyond that. (3) The torsional and rolling friction defaults (0.005, 0.0001) are lengths; "
        "unused with condim 3. (4) armature, margin and gap are 0 by default. (5) The solver tolerance is relative, no "
        "units. (6) MuJoCo refuses a moving body whose mass or inertia is below mjMINVAL = 1e-15: in mm, mg the smallest "
        f"inertia here is {checks['tibia_inertia'][0]:.1e} and is accepted; the same tibia in kg, m units "
        f"({minimum['tibia_in_kg_m_units'][0]:.1e}, {minimum['tibia_in_kg_m_units'][1]:.1e} kg m^2) "
        + (
            "is accepted too."
            if minimum["compiles"]
            else f"is refused ('{minimum['error']}'). So SI units cannot be used for a fly in MuJoCo; mm, mg, s (or flybody's cm, g, s) must be."
        )
    )
    quiet = [r for r in runs if not r["stand"]["failed"] and r["stand"]["kinetic_end"] <= 1.0]
    if quiet:
        soft = variant_rows(
            variants, "implicitfast integrator, contact time constant fixed at 0.002 s"
        )
        notes.extend((
            "MuJoCo's contact is soft and its softness is relative to the inertia seen at the contact, so the light feet "
            "(a 0.004 mg tibia under a 0.9 mg body) sink more than the time constant suggests. Standing, the feet are "
            + ", ".join(
                f"{r['stand']['extra']['foot_sink_mean'] * 1000:.2f} micrometres at dt {r['dt']}"
                for r in quiet
            )
            + " into the ground. With implicitfast and a time constant of 0.002 s (variant) they are "
            + ", ".join(
                f"{v['stand']['foot_sink_mean'] * 1000:.0f} micrometres at dt {v['dt']}"
                for v in soft
                if not v["stand"]["failed"]
            )
            + f" in; the foot's radius is {FOOT_R * 1000:.0f} micrometres.",
            "Standing height is "
            + ", ".join(f"{r['stand']['height_mean']:.4f} mm at dt {r['dt']}" for r in quiet)
            + f", not 0.870: the servo has no integral term and holds the body's weight with a steady error of "
            f"{quiet[-1]['stand']['joint_error_max']:.4f} rad at the worst joint ({quiet[-1]['stand']['extra']['joint_error_max_at']}), "
            f"which is a torque of {quiet[-1]['stand']['joint_error_max'] * SPEC['servo']['kp']:.0f} mg mm^2/s^2 over kp. That is "
            "the fly's servo, not the engine; every engine should show it.",
            "Standing is not perfectly still in one respect: the centre creeps "
            + ", ".join(
                f"{r['stand']['drift'] * 1000:.1f} micrometres at dt {r['dt']}" for r in quiet
            )
            + " over the 2 s and the body tilts "
            + ", ".join(f"{r['stand']['tilt_max']:.1e} rad" for r in quiet)
            + ". With the elliptic friction cone (variant) the creep is "
            + ", ".join(
                f"{v['stand']['drift'] * 1000:.1e}"
                for v in variant_rows(variants, "elliptic cone")
                if not v["stand"]["failed"]
            )
            + " micrometres and the tilt "
            + ", ".join(
                f"{v['stand']['tilt_max']:.1e}"
                for v in variant_rows(variants, "elliptic cone")
                if not v["stand"]["failed"]
            )
            + " rad, so this comes with the pyramidal cone's approximation of friction; I did not look further.",
        ))
    walked = [r for r in runs if not r["step"]["failed"]]
    if walked:
        compare = []
        for name in ("elliptic cone", "elliptic cone, impratio 10", "noslip_iterations 3"):
            rows = [v for v in variant_rows(variants, name) if not v["step"]["failed"]]
            if rows:
                compare.append(
                    f"{name}: " + ", ".join(f"{v['step']['slip_per_stance']:.2f}" for v in rows)
                )
        notes.append(
            "Walking speed: "
            + ", ".join(f"{r['step']['speed']:.2f} mm/s at dt {r['dt']}" for r in walked)
            + f". The stance stroke is {speeds['stroke_middle_leg_mm']:.3f} mm for a middle leg and "
            f"{speeds['stroke_front_hind_leg_along_x_mm']:.3f} mm along x for a front or hind leg. Stroke times frequency gives "
            f"{speeds['stroke_times_frequency_mm_per_s'][0]:.1f} to {speeds['stroke_times_frequency_mm_per_s'][1]:.1f} mm/s, but a foot "
            f"sweeps its stroke in the stance time ({g['stance_fraction'] / g['frequency'] * 1000:.0f} ms) and, with a stance fraction "
            f"of {g['stance_fraction']}, some tripod is always in stance, so a fly whose feet do not slip moves at stroke over stance "
            f"time: {speeds['stroke_over_stance_time_mm_per_s'][0]:.1f} to {speeds['stroke_over_stance_time_mm_per_s'][1]:.1f} mm/s. "
            "The legs disagree with each other (the feet move on arcs about their hips, and front and hind legs ask for a slower "
            "body than the middle legs), so some slip is forced by the gait whatever the engine. Slip per stance in the main runs: "
            + ", ".join(f"{r['step']['slip_per_stance']:.2f} mm at dt {r['dt']}" for r in walked)
            + (
                ". With other friction settings, in the order of the step lengths that walk: "
                + "; ".join(compare)
                if compare
                else ""
            )
            + ". Separate down intervals found per run: "
            + ", ".join(str(r["step"]["extra"]["stances_detected"]) for r in walked)
            + f" against {walked[0]['step']['extra']['stances_commanded']:.0f} commanded in the window (more means a foot "
            "bounced or chattered; stances cut by the two ends of the window can add one per leg)."
        )
    notes.extend((
        (
            "Definitions used where the protocol leaves room. forward and sideways: displacement of the body's centre along world x "
            "and y from t = 0 (the starting body axes are the world's). speed: x displacement from starts_at + ramp to the end, over "
            "that time. slip_per_stance: over the same window, the horizontal path length of each foot centre while it is down "
            "(centre below foot.radius + 0.01, at both ends of a step), summed over the six feet and divided by the number of "
            "separate down intervals found (extra.stances_detected; the gait commands extra.stances_commanded). A foot that "
            "chatters makes many short 'stances' and a small slip per stance, so read the two together. Foot positions are computed "
            "from qpos by the protocol's formulas, which the model check compares with MuJoCo's own to 2e-15 mm. tilt: angle between "
            "the body's z axis and the world's. heading_change: unwrapped yaw of the body's x axis, end minus start. drift: horizontal "
            "distance between the centre at the start and at the end. kinetic_end: 0.5 * qvel . M qvel with MuJoCo's inertia matrix."
        ),
        (
            "Speed. us_per_step_1 and us_per_step_per_fly_N time the whole step test in a Python loop, best of three: writing 18 "
            "targets from a table made beforehand into ctrl, then mj_step; one thread; model compilation not timed. For N flies they "
            "are N separate MjData sharing one MjModel, stepped one after another inside each step. extra.engine_only_rollout_N is "
            "the same steps and targets through mujoco.rollout (the loop in C++, one thread, N separate rollouts one after another), "
            "so the difference is Python's cost. extra.one_model_N has the N flies in one MjModel on one plane, 6 mm apart (Python "
            "loop; its Python cost is one call per step for all flies). Flies in one process are identical and start identically."
        ),
    ))
    many = [r["speed"] for r in runs if "us_per_step_per_fly_100" in r["speed"]]
    if many:

        def span(values: list[float]) -> str:
            return f"{min(values):.1f} to {max(values):.1f}"

        notes.append(
            "Many flies, microseconds per step per fly, ranges over the four step lengths. Separate MjData, engine only: "
            f"{span([m['extra']['engine_only_rollout_1'] for m in many])} for 1, {span([m['extra']['engine_only_rollout_10'] for m in many])} "
            f"for 10, {span([m['extra']['engine_only_rollout_100'] for m in many])} for 100: the cost per fly does not change. In one "
            f"MjModel: {span([m['extra']['one_model_10'] for m in many])} for 10 and {span([m['extra']['one_model_100'] for m in many])} "
            "for 100, so with the discrete integrator and the Newton solver one big model costs several times more per fly "
            "than separate ones. (With implicitfast a probe of 1000 steps at dt 0.0002 gave about 12 per fly for 1, 10 and 100 "
            "flies in one model; seen while choosing settings and not in this file.)"
        )
    notes.append(
        "Repeat: the hash is sha256 of the raw bytes of qpos then qvel at the end of the step test. same_process compares two "
        "runs with a fresh MjModel and MjData each; other_process is a new Python process running the same test. extra also says "
        "whether mujoco.rollout and the instrumented run that produced the step numbers end on the same bits."
    )
    saturated = max(
        [
            r[t]["extra"]["servo_saturated_fraction"]
            for r in runs
            for t in ("stand", "step")
            if not r[t]["failed"]
        ],
        default=0.0,
    )
    limit = any(r["step"]["extra"]["joint_limit_reached"] for r in runs if not r["step"]["failed"])
    notes.extend((
        (
            "Not changed: the fly. Masses, lengths, inertias, gains, torque limit, gait, friction and joint ranges are the spec's. "
            f"In the main runs a joint range is {'reached' if limit else 'never reached'} and the largest fraction of steps in which "
            f"any servo is at its torque limit is {saturated:.4f}."
        ),
        (
            "Things to know about the discrete integrator: mjData.qacc is the step (v+ - v)/h and not the continuous acceleration, "
            "so anything read from qacc or from accelerometer-type sensors is a finite difference; and it is two months old."
        ),
    ))
    sat = saturated_check["discrete_saturated"]
    free = saturated_check["discrete_within_limit"]
    notes.append(
        "A servo at its torque limit is integrated explicitly (saturated_servo_check; not part of the protocol, where no "
        "servo saturates). One link with the tibia's inertia about its end on the spec's servo, one step of 1 ms: with the "
        f"target {free['target_rad']} rad away the speed after the step is {free['qvel_after_one_step']:.1f} rad/s, which is "
        f"torque over (I + h*kd + h^2*kp); with the target {sat['target_rad']} rad away the torque is the limit and the speed is "
        f"{sat['qvel_after_one_step']:.0f} rad/s, which is the limit over the bare inertia. So the limit is respected, but a "
        f"saturated servo on a light leg loses the implicit damping: any target more than torque_limit/kp = "
        f"{SPEC['servo']['torque_limit'] / SPEC['servo']['kp']:.2f} rad from the joint does this. The protocol's gait is "
        "continuous and stays well inside that; a brain driving the targets may not."
    )
    by_name: dict[str, list[dict]] = {}
    for v in variants:
        by_name.setdefault(v["variant"], []).append(v)
    for name, rows in by_name.items():
        notes.append(
            f"Variant, everything else as the main runs. {name}: "
            + " | ".join(brief(v) for v in rows)
            + "."
        )
    return notes


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--hash", type=float, default=None, help="run the step test at this dt and print the hash"
    )
    parser.add_argument(
        "--quick", action="store_true", help="skip the 10- and 100-fly timings (nothing is written)"
    )
    args = parser.parse_args()
    if args.hash is not None:
        print(final_hash(args.hash))
        return

    started = time.time()
    checks = check_model()
    print("model check:", json.dumps(checks, indent=1), flush=True)
    minimum = check_minimum_inertia()
    print("minimum inertia:", json.dumps(minimum), flush=True)
    counts = (1,) if args.quick else (1, 10, 100)
    runs: list[dict] = []
    for dt in SPEC["steps"]:
        stand = run_stand(dt, MAIN)
        step, digest = run_step(dt, MAIN)
        print(f"dt={dt}\n stand {json.dumps(stand)}\n step {json.dumps(step)}", flush=True)
        repeat = run_repeat(dt, digest)
        print(f" repeat {json.dumps(repeat)}", flush=True)
        speed = run_speed(dt, 3, counts)
        if step["failed"]:
            extra = speed["extra"]
            if isinstance(extra, dict):
                extra["note"] = (
                    "the step test failed at this step length: these are timings of a fallen fly"
                )
        runs.append({"dt": dt, "stand": stand, "step": step, "speed": speed, "repeat": repeat})

    stability: list[dict] = []
    for dt in sorted({*SPEC["steps"], 0.0004, 0.0003, 0.00025}, reverse=True):
        stability.append(standing_stability(dt, MAIN))
        for scale in (1.0, 0.0, 3.0):
            stability.append(standing_stability(dt, OLD, scale))
    for entry in stability:
        print("stability:", json.dumps(entry), flush=True)

    variants: list[dict] = []
    for name, s in VARIANTS.items():
        for dt in SPEC["steps"]:
            stand = run_stand(dt, s)
            step, _ = run_step(dt, s)
            variants.append({
                "variant": name,
                "settings": describe(resolve(s, dt)),
                "dt": dt,
                "stand": strip(stand),
                "step": strip(step),
            })
            print(
                f"variant {name} dt={dt}\n stand {json.dumps(strip(stand))}\n step {json.dumps(strip(step))}",
                flush=True,
            )

    saturated_check = check_saturated_servo()
    print("saturated servo:", json.dumps(saturated_check, indent=1), flush=True)
    flybody = measure_flybody()
    print("flybody:", json.dumps(flybody, indent=1), flush=True)
    try:
        add_remove = try_add_remove()
    except Exception as error:  # noqa: BLE001 - a failure here is itself the answer
        add_remove = {"tried": True, "worked": False, "why": f"{type(error).__name__}: {error}"}
    print("add/remove:", json.dumps(add_remove, indent=1), flush=True)

    g = SPEC["gait"]
    out_stand, _ = stand_geometry()
    stroke_mid = 2 * out_stand * math.sin(g["protract_amplitude"])
    stroke_end = stroke_mid * math.sin(LEGS[0]["azimuth"])
    speeds = {
        "stroke_middle_leg_mm": stroke_mid,
        "stroke_front_hind_leg_along_x_mm": stroke_end,
        "stroke_times_frequency_mm_per_s": [
            stroke_end * g["frequency"],
            stroke_mid * g["frequency"],
        ],
        "stroke_over_stance_time_mm_per_s": [
            stroke_end * g["frequency"] / g["stance_fraction"],
            stroke_mid * g["frequency"] / g["stance_fraction"],
        ],
    }
    notes = make_notes(runs, stability, variants, checks, minimum, speeds, saturated_check)
    result: Json = {
        "engine": f"MuJoCo {mujoco.__version__} (Python package mujoco {mujoco.__version__} from PyPI, numpy {np.__version__}, "
        f"Python {platform.python_version()}; {machine()})",
        "how": HOW,
        "settings": asdict(MAIN),
        "runs": runs,
        "notes": notes,
        "model_check": checks,
        "minimum_inertia_check": minimum,
        "saturated_servo_check": saturated_check,
        "no_slip_speed": speeds,
        "standing_linear_stability": stability,
        "variants": variants,
        "flybody": flybody,
        "add_remove_body": add_remove,
        "wall_seconds_for_everything": time.time() - started,
    }
    print("\n".join(notes))
    if not args.quick:
        RESULT.write_text(json.dumps(result, indent=1) + "\n")
        print(f"wrote {RESULT}")
    else:
        print("quick run: result file not written")


if __name__ == "__main__":
    main()
