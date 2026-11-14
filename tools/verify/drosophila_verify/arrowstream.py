"""The framing of an Arrow IPC stream, read without pyarrow.

The specification requires each table to be a schema message followed by one
record batch, uncompressed. pyarrow reads compressed and multi-batch streams
without saying so, so this walks the encapsulated messages and reads the two
facts needed from their flatbuffer metadata: the kind of each message, and
whether a record batch declares body compression.

Arrow's encapsulated message format: a continuation marker `0xFFFFFFFF`, the
metadata length as `int32`, the metadata (a flatbuffer `Message`, padded to 8
bytes), then the body. A metadata length of 0 marks the end of the stream.
"""

import struct
from dataclasses import dataclass

from drosophila_verify.kinds import VerifyError

CONTINUATION = 0xFFFFFFFF

# Values of the flatbuffer union `MessageHeader`.
SCHEMA = 1
DICTIONARY_BATCH = 2
RECORD_BATCH = 3
KIND_NAMES = {SCHEMA: "schema", DICTIONARY_BATCH: "dictionary batch", RECORD_BATCH: "record batch"}

# Field numbers in the flatbuffer tables `Message` and `RecordBatch`.
MESSAGE_HEADER_TYPE = 1
MESSAGE_HEADER = 2
MESSAGE_BODY_LENGTH = 3
RECORD_BATCH_COMPRESSION = 3


class StreamError(VerifyError):
    """The bytes are not a well-formed Arrow IPC stream."""


@dataclass(frozen=True)
class StreamShape:
    kinds: tuple[int, ...]
    """The kind of each message, in order."""
    compressed: bool
    """Whether any record batch declares body compression."""
    end_marker: bool
    trailing: int
    """Bytes after the last message or the end marker."""


@dataclass(frozen=True)
class _FlatTable:
    """A flatbuffer table: fields are found through its vtable."""

    data: bytes
    position: int

    def field(self, number: int) -> int | None:
        """Where a field's value starts, or `None` if it has its default value."""
        (back,) = struct.unpack_from("<i", self.data, self.position)
        vtable = self.position - back
        (size,) = struct.unpack_from("<H", self.data, vtable)
        slot = 4 + 2 * number
        if slot + 2 > size:
            return None
        (offset,) = struct.unpack_from("<H", self.data, vtable + slot)
        return self.position + offset if offset else None


def _child(table: _FlatTable, number: int) -> _FlatTable | None:
    """The table a field points to."""
    place = table.field(number)
    if place is None:
        return None
    (forward,) = struct.unpack_from("<I", table.data, place)
    return _FlatTable(table.data, place + forward)


def inspect(data: bytes) -> StreamShape:
    """Walk the messages of a stream."""
    kinds: list[int] = []
    compressed = False
    position = 0
    try:
        while position < len(data):
            marker, size = struct.unpack_from("<Ii", data, position)
            if marker != CONTINUATION:
                raise StreamError(f"no continuation marker at byte {position}")
            if size == 0:
                return StreamShape(tuple(kinds), compressed, True, len(data) - position - 8)
            if size < 0 or position + 8 + size > len(data):
                raise StreamError(f"the message at byte {position} has a bad metadata length")
            metadata = data[position + 8 : position + 8 + size]
            (root,) = struct.unpack_from("<I", metadata, 0)
            message = _FlatTable(metadata, root)
            kind_at = message.field(MESSAGE_HEADER_TYPE)
            kind = metadata[kind_at] if kind_at is not None else 0
            kinds.append(kind)
            if kind == RECORD_BATCH:
                batch = _child(message, MESSAGE_HEADER)
                if batch is None:
                    raise StreamError(f"the record batch at byte {position} has no header")
                compressed = compressed or batch.field(RECORD_BATCH_COMPRESSION) is not None
            body_at = message.field(MESSAGE_BODY_LENGTH)
            body = struct.unpack_from("<q", metadata, body_at)[0] if body_at is not None else 0
            if body < 0 or position + 8 + size + body > len(data):
                raise StreamError(f"the message at byte {position} has a bad body length")
            position += 8 + size + body
    except (struct.error, IndexError) as error:
        raise StreamError(f"malformed message at byte {position}: {error}") from error
    return StreamShape(tuple(kinds), compressed, False, 0)


def stream_problems(data: bytes, name: str) -> list[str]:
    """What keeps a table section from being a schema message and one uncompressed batch."""
    try:
        shape = inspect(data)
    except StreamError as error:
        return [f"the {name} table is not an Arrow IPC stream: {error}"]
    problems: list[str] = []
    if shape.kinds != (SCHEMA, RECORD_BATCH):
        found = [KIND_NAMES.get(kind, f"message of kind {kind}") for kind in shape.kinds]
        problems.append(f"the {name} table is {found}, expected a schema and one record batch")
    if shape.compressed:
        problems.append(f"the {name} table is compressed")
    if not shape.end_marker:
        problems.append(f"the {name} table does not end with the end-of-stream marker")
    if shape.trailing:
        problems.append(f"the {name} table has {shape.trailing} bytes after the end of the stream")
    return problems
