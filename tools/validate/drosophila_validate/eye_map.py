"""Writes the table of measured ommatidial viewing directions for MaleCNS.

The optical measurements come from Zhao et al. (2025), whose female micro-CT
dataset (`vault/source/zhao-2025/repo/eyemap_T4/data/eyemap.RData` and
`hexnb_ind_dist.RData`, read strictly as binary RDX2 data without running any
code from that repository) provides unit viewing vectors (`ucl_rot_sm`) for 778
right-eye ommatidia indexed on a lens hexagonal lattice (`ind_xy`).

Because of the first optic chiasm (Zhao 2025, claim c16; Garner 2024, claim
c07), Zhao's lens horizontal axis `h_z = p_z - q_z` runs front-to-back while
MaleCNS's medulla horizontal axis `h_m = hex1 - hex2` runs back-to-front
(verified directly on MaleCNS `T4a`/`T4b`/`T4c`/`T4d` `Mi9 -> Mi4` synaptic
centroids), while both vertical axes `v = p + q` run ventral-to-dorsal.

A thin-plate spline (`RBFInterpolator`, smoothing 1.0) is fitted on Zhao's 778
measured right-eye vectors, MaleCNS right-eye `(-h_m, v_m)` is aligned onto
Zhao's `(h_z, v_z)` by matching mean and standard deviation (capturing the
~1.07x linear lattice scale of the male's 892 columns against the female's 778),
each evaluated direction is renormalised to unit length in the head frame
(`+x` forward, `+y` left, `+z` up), and left-eye columns are evaluated with the
same right-eye alignment and mirrored across the sagittal plane (`y -> -y`).
"""

from __future__ import annotations

import csv
import gzip
import hashlib
import struct
from pathlib import Path
from typing import Any

import numpy as np
import numpy.typing as npt
from scipy.interpolate import RBFInterpolator

from .measure import repository

EYEMAP_SOURCE = "vault/source/zhao-2025/repo/eyemap_T4/data/eyemap.RData"
HEXNB_SOURCE = "vault/source/zhao-2025/repo/eyemap_T4/data/hexnb_ind_dist.RData"
COLUMNS_SOURCE = "crates/drosophila-core/annotations/eye-columns-malecns-v1.0.csv"
OUTPUT = "crates/drosophila-core/annotations/eye-directions-malecns-v1.0.csv"

TPS_SMOOTHING = 1.0

type FloatArray = npt.NDArray[np.float64]


class _RDataReader:
    """Minimal read-only binary parser for R's XDR-serialised `.RData` files."""

    def __init__(self, data: bytes) -> None:
        self._data = data
        self._pos = 0
        self._refs: list[Any] = []

    def _bytes(self, count: int) -> bytes:
        chunk = self._data[self._pos : self._pos + count]
        if len(chunk) != count:
            raise ValueError(f"truncated RData stream at offset {self._pos}")
        self._pos += count
        return chunk

    def _i32(self) -> int:
        return int(struct.unpack(">i", self._bytes(4))[0])

    def _u32(self) -> int:
        return int(struct.unpack(">I", self._bytes(4))[0])

    def read_file(self) -> dict[str, Any]:
        magic = self._bytes(5)
        if magic not in (b"RDX2\n", b"RDX3\n"):
            raise ValueError(f"unsupported RData header: {magic!r}")
        if self._bytes(2) != b"X\n":
            raise ValueError("only XDR RData files are supported")
        version = self._i32()
        self._i32()
        self._i32()
        if version >= 3:
            self._bytes(self._i32())
        root = self._item()
        if not isinstance(root, list):
            raise TypeError("expected a top-level pairlist in RData file")
        return {str(key): value for key, value in root if key is not None}

    def _item(self) -> Any:
        flags = self._u32()
        sxtype = flags & 0xFF
        has_attr = bool(flags & 0x200)
        has_tag = bool(flags & 0x400)

        if sxtype == 254:  # NILVALUE_SXP
            return None
        if sxtype == 255:  # REFSXP
            index = flags >> 8
            if index == 0:
                index = self._i32()
            return self._refs[index - 1]
        if sxtype in (253, 252, 251, 242, 241):
            return None
        if sxtype == 238:  # ALTREP_SXP
            return (self._item(), self._item(), self._item())
        if sxtype == 1:  # SYMSXP
            name = self._item()
            self._refs.append(name)
            return name
        if sxtype == 9:  # CHARSXP
            length = self._i32()
            return None if length == -1 else self._bytes(length).decode("utf-8", errors="replace")
        if sxtype == 2:  # LISTSXP
            if has_attr:
                self._item()
            tag = self._item() if has_tag else None
            car = self._item()
            cdr = self._item()
            out: list[tuple[Any, Any]] = [(tag, car)]
            if isinstance(cdr, list):
                out.extend(cdr)
            elif cdr is not None:
                out.append((None, cdr))
            return out
        if sxtype in (10, 13):  # LGLSXP / INTSXP
            count = self._i32()
            arr = np.frombuffer(self._bytes(4 * count), dtype=">i4").astype(np.int32)
            attr = self._item() if has_attr else None
            return (arr, attr) if attr else arr
        if sxtype == 14:  # REALSXP
            count = self._i32()
            arr = np.frombuffer(self._bytes(8 * count), dtype=">f8").astype(np.float64)
            attr = self._item() if has_attr else None
            return (arr, attr) if attr else arr
        if sxtype == 16:  # STRSXP
            count = self._i32()
            vals = [self._item() for _ in range(count)]
            attr = self._item() if has_attr else None
            return (vals, attr) if attr else vals
        if sxtype == 19:  # VECSXP
            count = self._i32()
            vals = [self._item() for _ in range(count)]
            attr = self._item() if has_attr else None
            return (vals, attr) if attr else vals
        raise ValueError(f"unsupported RData SEXPTYPE {sxtype} at offset {self._pos}")


def _load_rdata(path: Path) -> dict[str, Any]:
    with gzip.open(path, "rb") as handle:
        return _RDataReader(handle.read()).read_file()


def _unpack_matrix(obj: Any) -> FloatArray:
    if isinstance(obj, tuple):
        arr, attr = obj
        attrs = dict(attr) if isinstance(attr, list) else {}
        if "dim" in attrs:
            dim = attrs["dim"]
            if isinstance(dim, tuple):
                dim = dim[0]
            shape = tuple(int(v) for v in dim)
            return np.asarray(arr, dtype=np.float64).reshape(shape, order="F")
        return np.asarray(arr, dtype=np.float64)
    return np.asarray(obj, dtype=np.float64)


def _normalise(vectors: FloatArray) -> FloatArray:
    norms = np.linalg.norm(vectors, axis=1, keepdims=True)
    return vectors / norms


def run() -> None:
    root = repository()
    eyemap_path = root / EYEMAP_SOURCE
    hexnb_path = root / HEXNB_SOURCE
    columns_path = root / COLUMNS_SOURCE
    for path in (eyemap_path, hexnb_path, columns_path):
        if not path.exists():
            raise SystemExit(f"missing required input: {path.relative_to(root)}")

    eyemap_digest = hashlib.sha256(eyemap_path.read_bytes()).hexdigest()
    hexnb_digest = hashlib.sha256(hexnb_path.read_bytes()).hexdigest()
    columns_digest = hashlib.sha256(columns_path.read_bytes()).hexdigest()

    eyemap = _load_rdata(eyemap_path)
    hexnb = _load_rdata(hexnb_path)
    ucl = _normalise(_unpack_matrix(eyemap["ucl_rot_sm"]))
    ind_xy = _unpack_matrix(hexnb["ind_xy"])
    if ucl.shape != (778, 3) or ind_xy.shape != (778, 3):
        raise SystemExit(f"unexpected Zhao 2025 shapes: ucl={ucl.shape}, ind_xy={ind_xy.shape}")
    if not np.array_equal(ind_xy[:, 0], np.arange(1, len(ucl) + 1)):
        raise SystemExit("Zhao 2025 ind_xy row ordering does not match ucl_rot_sm")

    zh = ind_xy[:, 1] - ind_xy[:, 2]
    zv = ind_xy[:, 1] + ind_xy[:, 2]
    zhao_pts = np.column_stack([zh, zv])

    # Cross-check the thin-plate spline fit with deterministic 5-fold CV.
    perm = np.random.default_rng(0).permutation(len(zhao_pts))
    cv_errors: list[float] = []
    for fold in range(5):
        test_idx = perm[fold::5]
        train_idx = np.setdiff1d(perm, test_idx)
        cv_model = RBFInterpolator(
            zhao_pts[train_idx], ucl[train_idx], kernel="thin_plate_spline", smoothing=TPS_SMOOTHING
        )
        pred = _normalise(np.asarray(cv_model(zhao_pts[test_idx]), dtype=np.float64))
        dots = np.clip(np.sum(pred * ucl[test_idx], axis=1), -1.0, 1.0)
        cv_errors.extend(np.degrees(np.arccos(dots)).tolist())
    cv_mean = float(np.mean(cv_errors))
    cv_p95 = float(np.percentile(cv_errors, 95))

    spline = RBFInterpolator(zhao_pts, ucl, kernel="thin_plate_spline", smoothing=TPS_SMOOTHING)

    with columns_path.open() as handle:
        data_lines = [line for line in handle if not line.startswith("#")]
    col_rows = list(csv.DictReader(data_lines))

    # Align MaleCNS right-eye (-h_m, v_m) onto Zhao's (h_z, v_z) using mean and std.
    right_rows = [row for row in col_rows if row["side"] == "R"]
    left_rows = [row for row in col_rows if row["side"] == "L"]
    rp = np.array([int(row["hex1"]) for row in right_rows], dtype=np.float64)
    rq = np.array([int(row["hex2"]) for row in right_rows], dtype=np.float64)
    r_hm = rp - rq
    r_vm = rp + rq
    hm_mean, hm_std = float(r_hm.mean()), float(r_hm.std())
    vm_mean, vm_std = float(r_vm.mean()), float(r_vm.std())
    zh_mean, zh_std = float(zh.mean()), float(zh.std())
    zv_mean, zv_std = float(zv.mean()), float(zv.std())

    lines = [
        "# Measured ommatidial viewing unit vectors in the head frame (+x forward,",
        "# +y left, +z up) for the 1,772 columns of MaleCNS v1.0, fitted from",
        "# Zhao et al. (2025) female micro-CT optics (778 right-eye ommatidia;",
        f"# 5-fold CV mean {cv_mean:.3f} deg, p95 {cv_p95:.3f} deg) with the chiasm",
        "# horizontal reflection verified against MaleCNS T4a/T4b Mi9->Mi4 axes.",
        f"# Sources: {EYEMAP_SOURCE} (sha256 {eyemap_digest}),",
        f"# {HEXNB_SOURCE} (sha256 {hexnb_digest}),",
        f"# {COLUMNS_SOURCE} (sha256 {columns_digest}).",
        "# Written by `uv run validate eye-map`; do not edit by hand.",
        "side,hex1,hex2,x,y,z",
    ]

    for side, subset in (("R", right_rows), ("L", left_rows)):
        p = np.array([int(row["hex1"]) for row in subset], dtype=np.float64)
        q = np.array([int(row["hex2"]) for row in subset], dtype=np.float64)
        hm = p - q
        vm = p + q
        hq = zh_mean + (-hm + hm_mean) * (zh_std / hm_std)
        vq = zv_mean + (vm - vm_mean) * (zv_std / vm_std)
        vecs = _normalise(np.asarray(spline(np.column_stack([hq, vq])), dtype=np.float64))
        if side == "L":
            vecs[:, 1] = -vecs[:, 1]
        for row, vec in zip(subset, vecs, strict=True):
            lines.append(
                f"{side},{int(row['hex1'])},{int(row['hex2'])},"
                f"{vec[0]:.7f},{vec[1]:.7f},{vec[2]:.7f}"
            )
        az = np.degrees(np.arctan2(vecs[:, 1], vecs[:, 0]))
        el = np.degrees(np.arcsin(np.clip(vecs[:, 2], -1.0, 1.0)))
        print(
            f"{side}: {len(subset)} columns, az [{az.min():+.1f}, {az.max():+.1f}] deg, "
            f"el [{el.min():+.1f}, {el.max():+.1f}] deg"
        )

    output = root / OUTPUT
    output.write_text("\n".join(lines) + "\n")
    print(f"{OUTPUT}: written (5-fold CV mean {cv_mean:.3f} deg, p95 {cv_p95:.3f} deg)")
