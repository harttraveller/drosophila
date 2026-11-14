"""The container of a graph file: header, section table, layout and hashes.

Written from sections 1 to 3 of the format specification.
"""

import hashlib
import struct
from dataclasses import dataclass

MAGIC = b"DROSGRPH"
VERSION = 2
HEADER_BYTES = 64
RESERVED_START = 48
ENTRY_BYTES = 64
HASH_BYTES = 32
TAG_BYTES = 16
ALIGNMENT = 64

# The sections of a version 2 file, in file order.
SECTION_TAGS = (
    "row_ptr",
    "targets",
    "counts",
    "mod_row_ptr",
    "mod_targets",
    "mod_counts",
    "body_ids",
    "neurons",
    "units",
    "manifest",
)


@dataclass(frozen=True)
class Entry:
    """One entry of the section table."""

    raw_tag: bytes
    offset: int
    length: int
    digest: bytes

    def tag(self) -> str | None:
        """The tag, or `None` if it is not 1 to 16 printable ASCII bytes padded with zeros."""
        name = self.raw_tag.rstrip(b"\0")
        padded = name + b"\0" * (TAG_BYTES - len(name))
        if not name or padded != self.raw_tag or any(not 0x21 <= byte <= 0x7E for byte in name):
            return None
        return name.decode("ascii")


@dataclass(frozen=True)
class Container:
    data: bytes
    neurons: int
    edges: int
    """`E`, the number of fast edges."""
    recorded_length: int
    modulatory: int
    """`M`, the number of modulatory edges."""
    reserved: bytes
    entries: tuple[Entry, ...]

    @property
    def table_end(self) -> int:
        """Where the section table ends and the header hash starts."""
        return HEADER_BYTES + ENTRY_BYTES * len(self.entries)

    @property
    def header_end(self) -> int:
        return self.table_end + HASH_BYTES

    def section(self, tag: str) -> bytes | None:
        """The bytes of the one section with this tag, if it lies inside the file."""
        found = [entry for entry in self.entries if entry.tag() == tag]
        if len(found) != 1 or found[0].offset + found[0].length > len(self.data):
            return None
        return self.data[found[0].offset : found[0].offset + found[0].length]


def read_container(data: bytes) -> Container | str:
    """Parse the header and the section table, or say why that is impossible."""
    if len(data) < HEADER_BYTES:
        return f"the file has {len(data)} bytes, fewer than a header"
    if data[:8] != MAGIC:
        return f"the magic is {data[:8]!r}, expected {MAGIC!r}"
    version, count, neurons, edges, recorded, modulatory = struct.unpack_from("<IIQQQQ", data, 8)
    if version != VERSION:
        return f"unsupported format version {version}; this verifier knows version {VERSION}"
    table_end = HEADER_BYTES + ENTRY_BYTES * count
    if table_end + HASH_BYTES > len(data):
        return f"a table of {count} sections and the header hash do not fit in {len(data)} bytes"
    entries: list[Entry] = []
    for index in range(count):
        start = HEADER_BYTES + ENTRY_BYTES * index
        offset, length = struct.unpack_from("<QQ", data, start + TAG_BYTES)
        entries.append(
            Entry(
                raw_tag=data[start : start + TAG_BYTES],
                offset=offset,
                length=length,
                digest=data[start + 32 : start + ENTRY_BYTES],
            )
        )
    return Container(
        data=data,
        neurons=neurons,
        edges=edges,
        recorded_length=recorded,
        modulatory=modulatory,
        reserved=data[RESERVED_START:HEADER_BYTES],
        entries=tuple(entries),
    )


def header_problems(box: Container) -> list[str]:
    problems: list[str] = []
    if any(box.reserved):
        problems.append(
            f"the reserved header bytes {RESERVED_START} to {HEADER_BYTES} are not all zero"
        )
    if box.recorded_length != len(box.data):
        problems.append(
            f"the header records a length of {box.recorded_length} bytes, "
            f"the file has {len(box.data)}"
        )
    stored = box.data[box.table_end : box.header_end]
    if hashlib.sha256(box.data[: box.table_end]).digest() != stored:
        problems.append("the header hash does not match bytes 0 to the end of the section table")
    return problems


def layout_problems(box: Container) -> list[str]:
    """Tags, canonical offsets, zero padding, and nothing after the last section."""
    problems: list[str] = []
    size = len(box.data)
    seen: set[str] = set()
    end = box.header_end
    for index, entry in enumerate(box.entries):
        tag = entry.tag()
        label = f"section {index}" if tag is None else f"section {tag}"
        if tag is None:
            problems.append(f"{label} has the invalid tag {entry.raw_tag!r}")
        elif tag in seen:
            problems.append(f"the tag {tag} occurs more than once")
        else:
            seen.add(tag)
        expected = aligned(end)
        if entry.offset != expected:
            problems.append(
                f"{label} starts at {entry.offset}, the layout rules put it at {expected}"
            )
        if entry.offset + entry.length > size:
            problems.append(
                f"{label} ends at {entry.offset + entry.length}, past the end of the file"
            )
        gap_end = min(entry.offset, size)
        if gap_end > end and box.data.count(b"\0", end, gap_end) != gap_end - end:
            problems.append(
                f"the padding before {label}, bytes {end} to {gap_end}, is not all zero"
            )
        end = entry.offset + entry.length
    if end != size:
        problems.append(f"the last section ends at {end}, the file at {size}")
    return problems


def hash_problems(box: Container) -> list[str]:
    problems: list[str] = []
    for index, entry in enumerate(box.entries):
        label = entry.tag() or f"number {index}"
        if entry.offset + entry.length > len(box.data):
            problems.append(f"section {label} lies outside the file, so it has no hash")
            continue
        content = memoryview(box.data)[entry.offset : entry.offset + entry.length]
        if hashlib.sha256(content).digest() != entry.digest:
            problems.append(f"section {label} does not match its SHA-256")
    return problems


def section_problems(box: Container) -> list[str]:
    """The ten sections in order, and array sections of the lengths N, E and M imply."""
    problems: list[str] = []
    tags = tuple(entry.tag() for entry in box.entries)
    if tags != SECTION_TAGS:
        problems.append(f"the sections are {list(tags)}, expected {list(SECTION_TAGS)}")
    expected = {
        "row_ptr": 4 * (box.neurons + 1),
        "targets": 4 * box.edges,
        "counts": 2 * box.edges,
        "mod_row_ptr": 4 * (box.neurons + 1),
        "mod_targets": 4 * box.modulatory,
        "mod_counts": 2 * box.modulatory,
        "body_ids": 8 * box.neurons,
    }
    for entry in box.entries:
        tag = entry.tag()
        if tag in expected and entry.length != expected[tag]:
            problems.append(
                f"section {tag} has {entry.length} bytes, "
                f"N = {box.neurons}, E = {box.edges} and M = {box.modulatory} "
                f"imply {expected[tag]}"
            )
    return problems


def aligned(position: int) -> int:
    """The first multiple of the alignment at or after a position."""
    return -(-position // ALIGNMENT) * ALIGNMENT
