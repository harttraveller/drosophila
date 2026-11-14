"""Writes the small Arrow tables the tests need. The only test module that calls pyarrow.

pyarrow ships no type information. As in `drosophila_verify.arrow_io`, the
protocols here describe the few calls that are used, and nothing untyped leaves
this module.
"""

from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path
from typing import Literal, Protocol, Self

import pyarrow as pa
import pyarrow.parquet as pq
from pyarrow import ipc

type ArrowKind = Literal[
    "int64",
    "int8",
    "uint32",
    "double",
    "bool",
    "string",
    "large_string",
    "dictionary",
    "list<int64>",
]
type Cell = int | float | str | bool | list[int] | None
type Compression = Literal["lz4", "zstd"]


@dataclass(frozen=True)
class Col:
    """One column of a table: a name, an Arrow type and a value per row."""

    name: str
    kind: ArrowKind
    values: Sequence[Cell]


class _Batch(Protocol):
    @property
    def num_rows(self) -> int: ...
    @property
    def schema(self) -> object: ...
    def slice(self, offset: int, length: int) -> Self: ...


class _Buffer(Protocol):
    def to_pybytes(self) -> bytes: ...


class _Sink(Protocol):
    def getvalue(self) -> _Buffer: ...


class _Writer(Protocol):
    def write_batch(self, batch: _Batch) -> None: ...
    def close(self) -> None: ...


def stream_bytes(
    columns: Sequence[Col], compression: Compression | None = None, batches: int = 1
) -> bytes:
    """A table in the Arrow IPC streaming format: a schema message, then record batches.

    One batch is written by default, also for a table without rows. `batches`
    splits the rows over that many batches instead.
    """
    batch = _batch(columns)
    sink: _Sink = pa.BufferOutputStream()
    options: object = ipc.IpcWriteOptions(compression=compression)
    writer: _Writer = ipc.new_stream(sink, batch.schema, options=options)
    step = -(-batch.num_rows // batches) if batches > 1 else batch.num_rows
    for index in range(batches):
        writer.write_batch(batch.slice(index * step, step))
    writer.close()
    return sink.getvalue().to_pybytes()


def write_feather(path: Path, columns: Sequence[Col], chunk_rows: int = 4) -> None:
    """A Feather file (Arrow IPC file format), in record batches of a few rows."""
    batch = _batch(columns)
    writer: _Writer = ipc.new_file(str(path), batch.schema)
    for start in range(0, max(batch.num_rows, 1), chunk_rows):
        writer.write_batch(batch.slice(start, chunk_rows))
    writer.close()


def write_parquet(path: Path, columns: Sequence[Col]) -> None:
    pq.write_table(pa.Table.from_batches([_batch(columns)]), str(path), row_group_size=5)


def _batch(columns: Sequence[Col]) -> _Batch:
    kinds: dict[ArrowKind, object] = {
        "int64": pa.int64(),
        "int8": pa.int8(),
        "uint32": pa.uint32(),
        "double": pa.float64(),
        "bool": pa.bool_(),
        "string": pa.string(),
        "large_string": pa.large_string(),
        "dictionary": pa.dictionary(pa.int8(), pa.string(), ordered=True),
        "list<int64>": pa.list_(pa.int64()),
    }
    arrays = [pa.array(list(column.values), type=kinds[column.kind]) for column in columns]
    batch: _Batch = pa.record_batch(arrays, names=[column.name for column in columns])
    return batch
