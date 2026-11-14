"""The only module that calls pyarrow.

pyarrow ships no type information, so everything it returns is untyped. The
protocols below describe the small part of it that is used here. A value enters
the typed world when a pyarrow call is assigned to a name annotated with one of
them; pyright cannot check those assignments against pyarrow itself. Nothing
untyped leaves this module: callers get numpy arrays, `Frame`s and plain Python
values.
"""

from collections.abc import Buffer, Iterator, Sequence
from dataclasses import replace
from pathlib import Path
from typing import Protocol, Self

import numpy as np
import pyarrow as pa
import pyarrow.compute as pc
import pyarrow.parquet as pq
from numpy.typing import NDArray
from pyarrow import ipc

from drosophila_verify.columns import Column, Frame, ListColumn, NumberColumn, TextColumn
from drosophila_verify.kinds import Refused, VerifyError

# Rows per batch when reading Parquet.
PARQUET_BATCH = 1 << 20


# The base of the errors pyarrow raises that are not also built-in errors.
ARROW_ERROR: type[Exception] = pa.ArrowException


class SourceError(VerifyError):
    """A source table does not have the columns or types the specification names."""


class _Array(Protocol):
    @property
    def type(self) -> object: ...
    @property
    def offset(self) -> int: ...
    @property
    def null_count(self) -> int: ...
    def __len__(self) -> int: ...
    def is_valid(self) -> Self: ...
    def fill_null(self, fill_value: object) -> Self: ...
    def drop_null(self) -> Self: ...
    def cast(self, target_type: object) -> Self: ...
    def flatten(self) -> Self: ...
    def dictionary_decode(self) -> Self: ...
    def unique(self) -> Self: ...
    def buffers(self) -> list[Buffer | None]: ...
    def to_numpy(self, zero_copy_only: bool = True) -> NDArray[np.generic]: ...


class _Chunked(Protocol):
    def combine_chunks(self) -> _Array: ...


class _Field(Protocol):
    @property
    def name(self) -> str: ...
    @property
    def type(self) -> object: ...


class _Schema(Protocol):
    @property
    def names(self) -> list[str]: ...
    def field(self, index: int) -> _Field: ...


class _Table(Protocol):
    @property
    def num_rows(self) -> int: ...
    @property
    def schema(self) -> _Schema: ...
    def column(self, index: int) -> _Chunked: ...
    def take(self, indices: NDArray[np.int64]) -> Self: ...


class _Batch(Protocol):
    @property
    def num_rows(self) -> int: ...
    @property
    def schema(self) -> _Schema: ...
    def column(self, index: int) -> _Array: ...


class _FileReader(Protocol):
    @property
    def num_record_batches(self) -> int: ...
    @property
    def schema(self) -> _Schema: ...
    def get_batch(self, index: int) -> _Batch: ...
    def read_all(self) -> _Table: ...


class _StreamReader(Protocol):
    def read_all(self) -> _Table: ...


class _ParquetFile(Protocol):
    @property
    def schema_arrow(self) -> _Schema: ...
    def iter_batches(
        self, batch_size: int = 65536, *, columns: list[str] | None = None
    ) -> Iterator[_Batch]: ...


class SourceTable:
    """A table read from a source file, kept in Arrow form until columns are asked for."""

    def __init__(self, table: _Table) -> None:
        self._table = table
        self.rows: int = table.num_rows
        self.names: tuple[str, ...] = tuple(table.schema.names)

    def frame(self, names: Sequence[str] | None = None) -> Frame:
        """The named columns, or all of them, as numpy arrays."""
        wanted = self.names if names is None else tuple(names)
        columns = tuple(_column(self._array(name)) for name in wanted)
        return Frame(rows=self.rows, names=wanted, columns=columns)

    def take(self, rows: NDArray[np.int64]) -> "SourceTable":
        """The given rows, in the given order."""
        return SourceTable(self._table.take(rows))

    def distinct(self, name: str) -> list[str | None]:
        """The distinct values of a text column. A missing value appears as `None`."""
        column = _column(self._array(name).unique())
        if not isinstance(column, TextColumn):
            raise SourceError(f"column {name} is {column.storage}, expected text")
        return column.strings()

    def _array(self, name: str) -> _Array:
        if self.names.count(name) != 1:
            raise SourceError(f"expected one column named {name}, found {self.names.count(name)}")
        return self._table.column(self.names.index(name)).combine_chunks()


def read_feather(path: Path) -> SourceTable:
    """A whole Feather (Arrow IPC file) table."""
    return SourceTable(_open_feather(path).read_all())


def read_stream(data: bytes) -> Frame:
    """A whole table in the Arrow IPC streaming format."""
    reader: _StreamReader = ipc.open_stream(pa.py_buffer(data))
    return SourceTable(reader.read_all()).frame()


def feather_integers(path: Path, names: Sequence[str]) -> Iterator[list[NDArray[np.int64]]]:
    """The named integer columns of a Feather file, one record batch at a time."""
    reader = _open_feather(path)
    places = _places(reader.schema, names, path)
    for index in range(reader.num_record_batches):
        batch = reader.get_batch(index)
        yield [_integers(batch.column(place), name) for place, name in zip(places, names)]


def parquet_integers(path: Path, names: Sequence[str]) -> Iterator[list[NDArray[np.int64]]]:
    """The named integer columns of a Parquet file, in batches."""
    reader = _open_parquet(path)
    _places(reader.schema_arrow, names, path)
    for batch in reader.iter_batches(batch_size=PARQUET_BATCH, columns=list(names)):
        places = _places(batch.schema, names, path)
        yield [_integers(batch.column(place), name) for place, name in zip(places, names)]


def _open_feather(path: Path) -> _FileReader:
    # Not memory-mapped: the pages of a mapped file stay resident once they are
    # read, which for the MaleCNS weights adds a gigabyte to the peak memory.
    reader: _FileReader = ipc.open_file(pa.OSFile(str(path), "rb"))
    return reader


def _open_parquet(path: Path) -> _ParquetFile:
    reader: _ParquetFile = pq.ParquetFile(str(path))
    return reader


def _places(schema: _Schema, names: Sequence[str], path: Path) -> list[int]:
    """The position of each named column. Each must occur exactly once."""
    present = list(schema.names)
    for name in names:
        if present.count(name) != 1:
            raise SourceError(f"{path.name}: expected one column named {name}")
    return [present.index(name) for name in names]


def _integers(array: _Array, name: str) -> NDArray[np.int64]:
    if not pa.types.is_integer(array.type):
        raise SourceError(f"column {name} is {array.type}, expected an integer type")
    if array.null_count:
        # The build fails on a missing value in a column it reads (section 4).
        raise Refused([f"column {name} has {array.null_count} missing values"])
    return array.to_numpy(zero_copy_only=False).astype(np.int64, copy=False)


def _call(function: str, array: _Array) -> _Array:
    """Run one of pyarrow's compute functions on one array."""
    result: _Array = pc.call_function(function, [array])
    return result


def _valid(array: _Array) -> NDArray[np.bool_]:
    return array.is_valid().to_numpy(zero_copy_only=False).astype(np.bool_, copy=False)


def _lengths(function: str, array: _Array) -> NDArray[np.int64]:
    """The length of each row of a text or list array. Missing rows count as zero."""
    lengths = _call(function, array).fill_null(0)
    return lengths.to_numpy(zero_copy_only=False).astype(np.int64, copy=False)


def _text_bytes(array: _Array) -> NDArray[np.uint8]:
    """The bytes of all present values, end to end."""
    dense = array.drop_null().cast(pa.large_binary())
    if len(dense) == 0:
        return np.zeros(0, dtype=np.uint8)
    buffers = dense.buffers()
    offsets_buffer, data_buffer = buffers[1], buffers[2]
    if offsets_buffer is None:
        raise SourceError("a text array has no offsets")
    offsets = np.frombuffer(offsets_buffer, dtype=np.int64)
    offsets = offsets[dense.offset : dense.offset + len(dense) + 1]
    start, end = int(offsets[0]), int(offsets[-1])
    if data_buffer is None or start == end:
        return np.zeros(0, dtype=np.uint8)
    return np.frombuffer(data_buffer, dtype=np.uint8)[start:end].copy()


def _column(array: _Array) -> Column:
    """Reduce an Arrow array to numpy arrays. Fails for types this verifier does not know."""
    kind = array.type
    name = str(kind)
    if pa.types.is_dictionary(kind):
        return replace(_column(array.dictionary_decode()), storage=name)
    valid = _valid(array)
    if pa.types.is_boolean(kind):
        values = array.fill_null(False).to_numpy(zero_copy_only=False)
        return NumberColumn(type=name, storage=name, valid=valid, values=values)
    if pa.types.is_integer(kind) or pa.types.is_floating(kind):
        values = array.fill_null(0).to_numpy(zero_copy_only=False)
        return NumberColumn(type=name, storage=name, valid=valid, values=values)
    if pa.types.is_string(kind) or pa.types.is_large_string(kind):
        return TextColumn(
            type=name,
            storage=name,
            valid=valid,
            lengths=_lengths("binary_length", array),
            data=_text_bytes(array),
        )
    if pa.types.is_list(kind) or pa.types.is_large_list(kind):
        return ListColumn(
            type=name,
            storage=name,
            valid=valid,
            lengths=_lengths("list_value_length", array),
            items=_column(array.drop_null().flatten()),
        )
    raise SourceError(f"columns of type {name} are not supported")
