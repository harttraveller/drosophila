"""The edge rules of section 4 of the specification, applied to batches of source rows."""

from collections.abc import Callable, Iterable, Sequence
from dataclasses import dataclass, field

import numpy as np
from numpy.typing import NDArray

from drosophila_verify.kinds import EDGE_RULES, MAX_CONTACTS, EdgeRule

# Identifiers below this fit two to a 64-bit key.
PACKABLE = 1 << 32

# About how many source rows are searched for repeated pairs at a time. The rows
# are divided by the remainder of their first identifier, into a power of two of
# parts that is at most `RESIDUES`.
PART_ROWS = 40_000_000
RESIDUES = 64


@dataclass
class Tally:
    edges: int = 0
    contacts: int = 0

    def add(self, contacts: NDArray[np.int64]) -> None:
        self.edges += len(contacts)
        self.contacts += int(contacts.sum())


@dataclass(frozen=True)
class EdgeSet[Count: (np.int16, np.uint16)]:
    """One edge set in the form the file stores it: edges grouped by source neuron."""

    row_ptr: NDArray[np.uint32]
    targets: NDArray[np.uint32]
    counts: NDArray[Count]


@dataclass(frozen=True)
class Edges:
    """The two edge sets the sources and the policy give, and what the rules removed."""

    fast: EdgeSet[np.int16]
    modulatory: EdgeSet[np.uint16]
    source: Tally
    removed: dict[EdgeRule, Tally]
    out_edges: NDArray[np.int64]
    """Per neuron, the edges leaving it that pass rules 1 to 3, whatever set they go to."""
    out_contacts: NDArray[np.int64]
    violations: list[str]
    """Reasons for which the builder must have refused these sources."""


@dataclass
class _Collected:
    """The edges of one set, as they come out of the rules: in source order, not sorted."""

    sources: list[NDArray[np.uint32]] = field(default_factory=list[NDArray[np.uint32]])
    targets: list[NDArray[np.uint32]] = field(default_factory=list[NDArray[np.uint32]])
    counts: list[NDArray[np.int64]] = field(default_factory=list[NDArray[np.int64]])

    def add(
        self, source: NDArray[np.int64], target: NDArray[np.int64], counts: NDArray[np.int64]
    ) -> None:
        self.sources.append(source.astype(np.uint32))
        self.targets.append(target.astype(np.uint32))
        self.counts.append(counts)


@dataclass(frozen=True)
class _Sorted:
    """One edge set sorted by source and target, with what each neuron sends through it."""

    row_ptr: NDArray[np.uint32]
    targets: NDArray[np.uint32]
    counts: NDArray[np.int64]
    out_edges: NDArray[np.int64]
    out_contacts: NDArray[np.int64]


@dataclass
class EdgeBuilder:
    """Applies the edge rules in order and collects the edges that survive, set by set."""

    neurons: int
    min_contacts: int
    self_connections: bool
    source: Tally = field(default_factory=Tally)
    removed: dict[EdgeRule, Tally] = field(
        default_factory=lambda: {rule: Tally() for rule in EDGE_RULES}
    )
    _fast: _Collected = field(default_factory=_Collected)
    _modulatory: _Collected = field(default_factory=_Collected)
    _zero_sources: list[NDArray[np.int64]] = field(default_factory=list[NDArray[np.int64]])
    _zero_contacts: list[NDArray[np.int64]] = field(default_factory=list[NDArray[np.int64]])
    _without_contact: int = 0
    """Source rows with fewer than 1 contact."""
    _too_many: int = 0
    """Rows that pass rules 1 to 3 with more contacts than a count can hold."""

    def add(
        self,
        source: NDArray[np.int64],
        target: NDArray[np.int64],
        contacts: NDArray[np.int64],
        sign: NDArray[np.int64],
        slow: NDArray[np.bool_] | None = None,
    ) -> None:
        """Add source rows.

        `source` and `target` are graph rows, or -1 for a neuron that is not kept.
        `sign` is the sign of each row's source neuron and `slow` says whether that
        neuron is modulatory; without `slow` none is. Both are read only for rows
        whose endpoints are both kept. A row whose source neuron is neither slow
        nor has a sign is one of a neuron with the effect `none`.
        """
        if slow is None:
            slow = np.zeros(len(contacts), dtype=np.bool_)
        self.source.add(contacts)
        self._without_contact += int((contacts < 1).sum())
        left = np.ones(len(contacts), dtype=np.bool_)

        not_kept = (source < 0) | (target < 0)
        self.removed["endpoint_not_kept"].add(contacts[not_kept])
        left &= ~not_kept

        if not self.self_connections:
            loops = left & (source == target)
            self.removed["self_connection"].add(contacts[loops])
            left &= ~loops

        weak = left & (contacts < self.min_contacts)
        self.removed["below_min_contacts"].add(contacts[weak])
        left &= ~weak
        self._too_many += int((left & (contacts > MAX_CONTACTS)).sum())

        silent = left & ~slow & (sign == 0)
        self.removed["zero_sign"].add(contacts[silent])
        self._zero_sources.append(source[silent])
        self._zero_contacts.append(contacts[silent])
        left &= ~silent

        fast = left & ~slow
        self._fast.add(source[fast], target[fast], contacts[fast] * sign[fast])
        modulatory = left & slow
        self._modulatory.add(source[modulatory], target[modulatory], contacts[modulatory])

    def finish(self) -> Edges:
        """Sort the kept edges of each set by source and target and build its arrays."""
        violations: list[str] = []
        if self._without_contact:
            violations.append(f"{self._without_contact} rows have fewer than 1 contact")
        if self._too_many:
            violations.append(
                f"{self._too_many} edges pass rules 1 to 3 with more than {MAX_CONTACTS} contacts"
            )
        fast = self._sorted(self._fast, "fast", violations)
        modulatory = self._sorted(self._modulatory, "modulatory", violations)
        out_edges = fast.out_edges + modulatory.out_edges
        out_contacts = fast.out_contacts + modulatory.out_contacts

        zero_sources = np.concatenate([np.zeros(0, dtype=np.int64), *self._zero_sources])
        zero_contacts = np.concatenate([np.zeros(0, dtype=np.int64), *self._zero_contacts])
        if len(zero_sources):
            out_edges = out_edges + np.bincount(zero_sources, minlength=self.neurons)
            # Exact: float64 holds every integer below 2**53.
            summed = np.bincount(zero_sources, weights=zero_contacts, minlength=self.neurons)
            out_contacts = out_contacts + summed.astype(np.int64)

        return Edges(
            fast=EdgeSet(fast.row_ptr, fast.targets, fast.counts.astype(np.int16)),
            modulatory=EdgeSet(
                modulatory.row_ptr, modulatory.targets, modulatory.counts.astype(np.uint16)
            ),
            source=self.source,
            removed=self.removed,
            out_edges=out_edges,
            out_contacts=out_contacts,
            violations=violations,
        )

    def _sorted(self, collected: _Collected, name: str, violations: list[str]) -> _Sorted:
        # Each list is emptied as soon as it is joined, to hold the edges once.
        sources = np.concatenate([np.zeros(0, dtype=np.uint32), *collected.sources])
        collected.sources.clear()
        targets = np.concatenate([np.zeros(0, dtype=np.uint32), *collected.targets])
        collected.targets.clear()
        counts = np.concatenate([np.zeros(0, dtype=np.int64), *collected.counts])
        collected.counts.clear()

        degree = np.bincount(sources, minlength=self.neurons).astype(np.int64)
        keys = sources.astype(np.int64) * self.neurons + targets
        del sources
        order = np.argsort(keys, kind="stable")
        keys = keys[order]
        targets = targets[order]
        counts = counts[order]
        repeated = np.flatnonzero(keys[1:] == keys[:-1])
        if len(repeated):
            violations.append(
                f"{len(repeated)} kept ordered pairs are listed more than once ({name} edges)"
            )
        if len(keys) >= PACKABLE:
            violations.append(f"{len(keys)} {name} edges do not fit a 32-bit row pointer")

        row_ptr = np.concatenate([np.zeros(1, dtype=np.int64), np.cumsum(degree)])
        running = np.concatenate([np.zeros(1, dtype=np.int64), np.cumsum(np.abs(counts))])
        return _Sorted(
            row_ptr=row_ptr.astype(np.uint32),
            targets=targets,
            counts=counts,
            out_edges=degree,
            out_contacts=running[row_ptr[1:]] - running[row_ptr[:-1]],
        )


def repeated_pairs(batches: Callable[[], Iterable[Sequence[NDArray[np.int64]]]]) -> list[str]:
    """Every extra listing of an ordered pair in an edge source, as `first->second`.

    `batches` reads the two columns of the source's pairs from the start each time
    it is called. The source is read once to count rows and then once per part of
    the pairs, so that only one part is held and sorted in memory at a time.
    """
    sizes = np.zeros(RESIDUES, dtype=np.int64)
    for first, _ in batches():
        sizes += np.bincount(first % RESIDUES, minlength=RESIDUES)
    parts = 1
    while parts < RESIDUES and int(sizes.sum()) > parts * PART_ROWS:
        parts *= 2
    largest = max(int(sizes[part::parts].sum()) for part in range(parts))
    keys = np.zeros(largest, dtype=np.uint64)
    found: list[str] = []
    for part in range(parts):
        used = 0
        wide_first: list[NDArray[np.int64]] = []
        wide_second: list[NDArray[np.int64]] = []
        for first, second in batches():
            if parts > 1:
                mine = first % parts == part
                first, second = first[mine], second[mine]
            packable = (first >= 0) & (first < PACKABLE) & (second >= 0) & (second < PACKABLE)
            if not packable.all():
                wide_first.append(first[~packable])
                wide_second.append(second[~packable])
                first, second = first[packable], second[packable]
            packed = (first.astype(np.uint64) << np.uint64(32)) | second.astype(np.uint64)
            keys[used : used + len(packed)] = packed
            used += len(packed)
        mine = keys[:used]
        mine.sort()
        again = mine[1:][mine[1:] == mine[:-1]]
        found += [f"{int(key) >> 32}->{int(key) & (PACKABLE - 1)}" for key in again.tolist()]
        if wide_first:
            first = np.concatenate(wide_first)
            second = np.concatenate(wide_second)
            order = np.lexsort((second, first))
            first, second = first[order], second[order]
            same = np.flatnonzero((first[1:] == first[:-1]) & (second[1:] == second[:-1])) + 1
            found += [f"{int(first[index])}->{int(second[index])}" for index in same.tolist()]
    return found


def lookup(sorted_ids: NDArray[np.int64], wanted: NDArray[np.int64]) -> NDArray[np.int64]:
    """The position of each wanted identifier in a strictly ascending array, or -1."""
    if len(sorted_ids) == 0:
        return np.full(len(wanted), -1, dtype=np.int64)
    place = np.searchsorted(sorted_ids, wanted).astype(np.int64)
    place[place == len(sorted_ids)] = 0
    place[sorted_ids[place] != wanted] = -1
    return place
