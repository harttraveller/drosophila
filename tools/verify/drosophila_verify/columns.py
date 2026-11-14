"""Table columns reduced to numpy arrays, so that two columns can be compared exactly.

A column keeps which rows are present and the values of those rows, in a form
that has one representation per content: missing rows hold zero or nothing, and
text and lists are stored as a length per row plus the values end to end.
Nothing here depends on pyarrow; `arrow_io` produces these from Arrow data.
"""

from collections.abc import Sequence
from dataclasses import dataclass

import numpy as np
from numpy.typing import NDArray

TEXT = "string"

# Evaluated lazily, so it may name the classes defined below.
type Column = NumberColumn | TextColumn | ListColumn


@dataclass(frozen=True)
class NumberColumn:
    """Integers, floating point numbers or booleans."""

    type: str
    """The Arrow type of the values, as Arrow prints it: `int64`, `double`, `bool`."""
    storage: str
    """The Arrow type of the column as stored. Differs from `type` for a dictionary."""
    valid: NDArray[np.bool_]
    values: NDArray[np.generic]
    """One value per row. Missing rows hold zero."""


@dataclass(frozen=True)
class TextColumn:
    type: str
    storage: str
    valid: NDArray[np.bool_]
    lengths: NDArray[np.int64]
    """Bytes of UTF-8 per row. Missing rows have length zero."""
    data: NDArray[np.uint8]
    """The values of all rows end to end."""

    def raw(self) -> list[bytes | None]:
        """The value of each row as bytes, or `None` where it is missing."""
        whole = self.data.tobytes()
        ends = np.cumsum(self.lengths)
        starts = (ends - self.lengths).tolist()
        present = self.valid.tolist()
        return [
            whole[start:end] if here else None
            for start, end, here in zip(starts, ends.tolist(), present, strict=True)
        ]

    def strings(self) -> list[str | None]:
        """The value of each row as text, or `None` where it is missing."""
        return [None if value is None else value.decode("utf-8") for value in self.raw()]


@dataclass(frozen=True)
class ListColumn:
    type: str
    storage: str
    valid: NDArray[np.bool_]
    lengths: NDArray[np.int64]
    """Items per row. Missing rows have length zero."""
    items: Column
    """The items of all rows end to end."""


@dataclass(frozen=True)
class Frame:
    """A table: named columns of equal length."""

    rows: int
    names: tuple[str, ...]
    columns: tuple[Column, ...]

    def get(self, name: str) -> Column | None:
        """The first column with this name, or `None`."""
        for index, candidate in enumerate(self.names):
            if candidate == name:
                return self.columns[index]
        return None

    def text(self, name: str) -> list[str | None]:
        """The values of a text column. Fails if the column is absent or not text."""
        column = self.get(name)
        if not isinstance(column, TextColumn):
            found = "absent" if column is None else column.storage
            raise TypeError(f"column {name} is {found}, expected text")
        return column.strings()


def text_column(values: Sequence[str | None]) -> TextColumn:
    """A plain text column from Python values."""
    encoded = [b"" if value is None else value.encode("utf-8") for value in values]
    return TextColumn(
        type=TEXT,
        storage=TEXT,
        valid=np.array([value is not None for value in values], dtype=np.bool_),
        lengths=np.array([len(value) for value in encoded], dtype=np.int64),
        data=np.frombuffer(b"".join(encoded), dtype=np.uint8),
    )


def number_column(type_name: str, values: NDArray[np.generic]) -> NumberColumn:
    """A column of numbers with no missing rows."""
    return NumberColumn(
        type=type_name,
        storage=type_name,
        valid=np.ones(len(values), dtype=np.bool_),
        values=values,
    )


def same_kind(left: Column, right: Column) -> bool:
    """Whether two columns can be compared row by row."""
    if isinstance(left, NumberColumn) and isinstance(right, NumberColumn):
        return left.values.dtype == right.values.dtype
    if isinstance(left, TextColumn) and isinstance(right, TextColumn):
        return True
    if isinstance(left, ListColumn) and isinstance(right, ListColumn):
        return same_kind(left.items, right.items)
    return False


def differing_rows(expected: Column, stored: Column) -> NDArray[np.int64]:
    """The rows in which two columns of the same kind and length differ.

    Floating point values are compared by their bits, so a NaN equals the same NaN
    and 0.0 does not equal -0.0: a carried-through column must be an exact copy.
    """
    if len(expected.valid) != len(stored.valid) or not same_kind(expected, stored):
        raise ValueError("columns of different kind or length cannot be compared by row")
    differs = expected.valid != stored.valid
    if isinstance(expected, NumberColumn) and isinstance(stored, NumberColumn):
        differs |= _bits(expected.values) != _bits(stored.values)
    elif isinstance(expected, TextColumn) and isinstance(stored, TextColumn):
        if np.array_equal(expected.lengths, stored.lengths):
            positions = np.flatnonzero(expected.data != stored.data)
            differs[_owners(expected.lengths, positions)] = True
        else:
            pairs = zip(expected.raw(), stored.raw(), strict=True)
            differs |= np.array([left != right for left, right in pairs], dtype=np.bool_)
    elif isinstance(expected, ListColumn) and isinstance(stored, ListColumn):
        if np.array_equal(expected.lengths, stored.lengths):
            positions = differing_rows(expected.items, stored.items)
            differs[_owners(expected.lengths, positions)] = True
        else:
            # Rows of equal length are not compared item by item here. The check
            # still fails; only its list of rows may be incomplete.
            differs |= expected.lengths != stored.lengths
    return np.flatnonzero(differs).astype(np.int64)


def render(column: Column, row: int) -> str:
    """One value, for a message."""
    if not bool(column.valid[row]):
        return "missing"
    if isinstance(column, NumberColumn):
        return repr(column.values[row].item())
    start = int(column.lengths[:row].sum())
    end = start + int(column.lengths[row])
    if isinstance(column, TextColumn):
        return repr(column.data[start:end].tobytes().decode("utf-8", errors="replace"))
    return "[" + ", ".join(render(column.items, item) for item in range(start, end)) + "]"


def _bits(values: NDArray[np.generic]) -> NDArray[np.unsignedinteger]:
    """The values as unsigned integers of the same width."""
    width = values.dtype.itemsize
    unsigned: NDArray[np.unsignedinteger] = np.ascontiguousarray(values).view(f"u{width}")
    return unsigned


def _owners(lengths: NDArray[np.int64], positions: NDArray[np.int64]) -> NDArray[np.int64]:
    """The row that owns each position of the end-to-end values."""
    return np.searchsorted(np.cumsum(lengths), positions, side="right").astype(np.int64)


def stored_type(column: Column) -> str:
    """The Arrow type a carried-through column has in a graph file.

    A column keeps its type, except that text stored with a dictionary or with
    64-bit offsets is stored as plain text.
    """
    return TEXT if isinstance(column, TextColumn) else column.storage


def frame_problems(
    expected: Frame, stored: Frame, table: str, labels: Frame, key: str
) -> list[str]:
    """Compare a stored table with the expected one: names, types, rows, every value.

    A differing row is named in messages by its value in column `key` of `labels`.
    """
    if stored.names != expected.names:
        return [f"the {table} columns are {list(stored.names)}, expected {list(expected.names)}"]
    problems: list[str] = []
    if stored.rows != expected.rows:
        problems.append(f"the {table} has {stored.rows} rows, expected {expected.rows}")
    label = labels.get(key)
    for name, want, have in zip(expected.names, expected.columns, stored.columns, strict=True):
        if have.storage != stored_type(want) or not same_kind(want, have):
            problems.append(
                f"column {name} has the type {have.storage}, expected {stored_type(want)}"
            )
        elif stored.rows == expected.rows:
            rows = differing_rows(want, have).tolist()
            shown = [
                f"row {row}"
                + (f" ({key} {render(label, row)})" if label is not None else "")
                + f" stored {render(have, row)}, expected {render(want, row)}"
                for row in rows[:3]
            ]
            if shown:
                problems.append(f"column {name} differs in {len(rows)} rows: {'; '.join(shown)}")
    return problems


def select(frame: Frame, names: Sequence[str]) -> Frame:
    """The named columns of a frame, in the given order. Absent names are left out."""
    kept = [(name, column) for name in names if (column := frame.get(name)) is not None]
    return Frame(
        rows=frame.rows,
        names=tuple(name for name, _ in kept),
        columns=tuple(column for _, column in kept),
    )
