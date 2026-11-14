"""The outcome of each check, one line per check."""

import struct
from collections.abc import Callable, Sequence
from dataclasses import dataclass, field

from drosophila_verify.arrow_io import ARROW_ERROR
from drosophila_verify.kinds import VerifyError

# How many reasons a failing check prints before it only counts the rest.
SHOWN = 4

# What damaged input can make a check raise. Such an error fails the check it
# occurs in; any other exception is a defect of the verifier and ends the run.
RECOVERABLE: tuple[type[Exception], ...] = (
    VerifyError,
    ARROW_ERROR,
    ArithmeticError,
    LookupError,
    MemoryError,
    OSError,
    RuntimeError,
    TypeError,
    ValueError,
    struct.error,
)


@dataclass(frozen=True)
class Outcome:
    name: str
    problems: tuple[str, ...]

    @property
    def ok(self) -> bool:
        return not self.problems

    def line(self) -> str:
        if self.ok:
            return f"ok    {self.name}"
        text = "; ".join(self.problems[:SHOWN])
        hidden = len(self.problems) - SHOWN
        if hidden > 0:
            text += f"; and {hidden} more"
        return f"FAIL  {self.name}: {text}"


@dataclass
class Report:
    outcomes: list[Outcome] = field(default_factory=list[Outcome])
    notes: list[str] = field(default_factory=list[str])
    """Remarks that are printed but do not fail the run."""

    def add(self, name: str, problems: Sequence[str]) -> None:
        self.outcomes.append(Outcome(name, tuple(problems)))

    def run(self, name: str, check: Callable[[], Sequence[str]]) -> None:
        """Run one check. An error inside it fails that check and no other.

        A verifier that is handed a damaged file has to report the damage and go
        on to the remaining checks.
        """
        try:
            problems = check()
        except RECOVERABLE as error:
            problems = [f"could not be checked: {describe(error)}"]
        self.add(name, problems)

    def skip(self, names: Sequence[str], reason: str) -> None:
        """Fail checks that cannot run, so that every check still prints one line."""
        for name in names:
            self.add(name, [f"not run: {reason}"])

    @property
    def ok(self) -> bool:
        return all(outcome.ok for outcome in self.outcomes)

    def failed(self) -> list[str]:
        return [outcome.name for outcome in self.outcomes if not outcome.ok]

    def lines(self) -> list[str]:
        return [outcome.line() for outcome in self.outcomes] + [
            f"note  {note}" for note in self.notes
        ]


def describe(error: Exception) -> str:
    text = str(error)
    return f"{type(error).__name__}: {text}" if text else type(error).__name__


def some(items: Sequence[str], total: int | None = None, shown: int = 3) -> str:
    """The first few items of a longer list, for a one-line message."""
    count = len(items) if total is None else total
    text = ", ".join(items[:shown])
    return f"{text}, ... ({count} in all)" if count > shown else text
