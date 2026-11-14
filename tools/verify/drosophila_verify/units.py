"""The unit table and its selectors (specification section 7)."""

import json
from dataclasses import dataclass

import numpy as np
from numpy.typing import NDArray

from drosophila_verify import jsonshape
from drosophila_verify.columns import (
    TEXT,
    Column,
    Frame,
    NumberColumn,
    TextColumn,
    number_column,
    text_column,
)
from drosophila_verify.jsonshape import Malformed
from drosophila_verify.report import SHOWN, some

KEY_COLUMNS = ("role", "type", "side")
BASE_COLUMNS = ("name", "role", "type", "side", "count", "selector")

# Neuron columns whose distinct values each unit lists, joined with `|`.
ANNOTATION_COLUMNS = (
    "superclass",
    "class",
    "subclass",
    "entryNerve",
    "exitNerve",
    "flywireType",
    "mancType",
    "dimorphism",
    "fruDsx",
    "transmitter",
)
JOINER = "|"
COUNT_TYPE = "uint32"


def expected_units(neurons: Frame) -> Frame:
    """The unit table the neuron table implies."""
    if neurons.get("role") is None:
        empty: list[Column] = [text_column([]) for _ in BASE_COLUMNS]
        empty[BASE_COLUMNS.index("count")] = number_column(COUNT_TYPE, np.zeros(0, np.uint32))
        return Frame(rows=0, names=BASE_COLUMNS, columns=tuple(empty))

    roles, types, sides = (neurons.text(name) for name in KEY_COLUMNS)
    members: dict[tuple[bytes, bytes, bytes], list[int]] = {}
    for row, (role, cell_type, side) in enumerate(zip(roles, types, sides, strict=True)):
        if role is None or cell_type is None:
            continue
        if side is None:
            raise Malformed(f"neuron row {row} has a role and a type but no side")
        key = (role.encode("utf-8"), cell_type.encode("utf-8"), side.encode("utf-8"))
        members.setdefault(key, []).append(row)

    # Tuples of bytes sort by byte value, field by field.
    keys = sorted(members)
    unit_role = [key[0].decode("utf-8") for key in keys]
    unit_type = [key[1].decode("utf-8") for key in keys]
    unit_side = [key[2].decode("utf-8") for key in keys]
    columns: list[Column] = [
        text_column([f"{name}@{side}" for name, side in zip(unit_type, unit_side, strict=True)]),
        text_column(unit_role),
        text_column(unit_type),
        text_column(unit_side),
        number_column(COUNT_TYPE, np.array([len(members[key]) for key in keys], dtype=np.uint32)),
        text_column([
            selector_text({"role": [role], "side": [side], "type": [name]})
            for role, name, side in zip(unit_role, unit_type, unit_side, strict=True)
        ]),
    ]
    # A summarised column is present only if the neuron table has it as text.
    summarised = [name for name in ANNOTATION_COLUMNS if isinstance(neurons.get(name), TextColumn)]
    for name in summarised:
        values = neurons.text(name)
        columns.append(text_column([_joined(values, members[key]) for key in keys]))
    return Frame(rows=len(keys), names=(*BASE_COLUMNS, *summarised), columns=tuple(columns))


def selector_text(selector: dict[str, list[str]]) -> str:
    """A selector as JSON: column names in alphabetical order, no whitespace."""
    ordered = {name: selector[name] for name in sorted(selector)}
    return json.dumps(ordered, separators=(",", ":"), ensure_ascii=False)


def selector_problems(units: Frame, neurons: Frame) -> list[str]:
    """Resolve every unit's selector against the neuron table and compare with its count."""
    selectors = units.text("selector")
    names = units.text("name")
    counts = units.get("count")
    if not isinstance(counts, NumberColumn) or counts.type != COUNT_TYPE:
        return [f"the unit column count is not {COUNT_TYPE}"]
    indexes: dict[str, _Index] = {}
    problems: list[str] = []
    for row, (name, selector) in enumerate(zip(names, selectors, strict=True)):
        label = f"unit {name!r}" if name is not None else f"unit row {row}"
        if selector is None or not bool(counts.valid[row]):
            problems.append(f"{label} has no selector or no count")
            continue
        try:
            matched = _resolve(selector, neurons, indexes)
        except Malformed as error:
            problems.append(f"{label}: {error}")
            continue
        stated = int(counts.values[row])
        if matched != stated:
            problems.append(
                f"{label}: its selector matches {matched} neurons, its count is {stated}"
            )
    if len(problems) > SHOWN:
        return [*problems[: SHOWN - 1], f"{len(problems)} units fail in all"]
    return problems


def _joined(values: list[str | None], rows: list[int]) -> str | None:
    """The distinct values of some rows, sorted by byte value and joined."""
    distinct = {value.encode("utf-8") for row in rows if (value := values[row]) is not None}
    if not distinct:
        return None
    return JOINER.join(value.decode("utf-8") for value in sorted(distinct))


@dataclass(frozen=True)
class _Index:
    """A text column with its distinct values numbered, and the rows that hold each."""

    code_of: dict[str, int]
    codes: NDArray[np.int64]
    """The number of each row's value. A missing value has the highest number."""
    order: NDArray[np.int64]
    """Row numbers sorted by code."""
    starts: NDArray[np.int64]
    """Where each code's rows start in `order`."""

    def rows(self, code: int) -> NDArray[np.int64]:
        return self.order[self.starts[code] : self.starts[code + 1]]


def _index(column: TextColumn) -> _Index:
    values = column.strings()
    code_of: dict[str, int] = {}
    for value in values:
        if value is not None and value not in code_of:
            code_of[value] = len(code_of)
    missing = len(code_of)
    codes = np.array(
        [missing if value is None else code_of[value] for value in values], dtype=np.int64
    )
    sizes = np.bincount(codes, minlength=missing + 1)
    starts = np.concatenate([np.zeros(1, dtype=np.int64), np.cumsum(sizes)]).astype(np.int64)
    return _Index(code_of, codes, np.argsort(codes, kind="stable").astype(np.int64), starts)


def _resolve(selector: str, neurons: Frame, indexes: dict[str, _Index]) -> int:
    """The number of neuron rows a selector matches.

    A row matches when, for every column the selector names, the row's value is
    one of those listed. A missing value never matches.
    """
    try:
        parsed = jsonshape.parse(selector)
    except json.JSONDecodeError as error:
        raise Malformed(f"its selector is not JSON: {error}") from error
    wanted = jsonshape.obj(parsed, "its selector")
    if list(wanted) != sorted(wanted, key=lambda name: name.encode("utf-8")):
        raise Malformed(f"its selector names columns out of order: {some(list(wanted))}")
    candidates: NDArray[np.int64] | None = None
    filters: list[tuple[NDArray[np.bool_], NDArray[np.int64]]] = []
    for name, listed in wanted.items():
        if name not in indexes:
            column = neurons.get(name)
            if not isinstance(column, TextColumn) or column.storage != TEXT:
                raise Malformed(f"its selector names {name}, which is not a text column")
            indexes[name] = _index(column)
        index = indexes[name]
        allowed = np.zeros(len(index.code_of) + 1, dtype=np.bool_)
        for value in jsonshape.items(listed, f"its selector's {name}"):
            code = index.code_of.get(jsonshape.text(value, f"a value of its selector's {name}"))
            if code is not None:
                allowed[code] = True
        filters.append((allowed, index.codes))
        rows = np.concatenate([
            np.zeros(0, dtype=np.int64),
            *(index.rows(code) for code in np.flatnonzero(allowed).tolist()),
        ])
        if candidates is None or len(rows) < len(candidates):
            candidates = rows
    if candidates is None:
        return neurons.rows
    matches = np.ones(len(candidates), dtype=np.bool_)
    for allowed, codes in filters:
        matches &= allowed[codes[candidates]]
    return int(matches.sum())
