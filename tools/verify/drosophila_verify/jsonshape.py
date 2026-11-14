"""Typed access to parsed JSON, and a field-by-field comparison of two JSON values."""

import json

from drosophila_verify.kinds import VerifyError

type Json = bool | int | float | str | list[Json] | dict[str, Json] | None


class Malformed(VerifyError):
    """A JSON value does not have the shape the specification gives it."""


def parse(text: str) -> Json:
    value: Json = json.loads(text)
    return value


def compact(value: Json) -> str:
    """JSON without any whitespace, keeping the order of object fields."""
    return json.dumps(value, separators=(",", ":"), ensure_ascii=False)


def indented(value: Json) -> str:
    """JSON indented by two spaces with a final newline."""
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def obj(value: Json, where: str) -> dict[str, Json]:
    if not isinstance(value, dict):
        raise Malformed(f"{where} is not an object")
    return value


def items(value: Json, where: str) -> list[Json]:
    if not isinstance(value, list):
        raise Malformed(f"{where} is not a list")
    return value


def integer(value: Json, where: str) -> int:
    if isinstance(value, bool) or not isinstance(value, int):
        raise Malformed(f"{where} is not an integer")
    return value


def text(value: Json, where: str) -> str:
    if not isinstance(value, str):
        raise Malformed(f"{where} is not text")
    return value


def boolean(value: Json, where: str) -> bool:
    if not isinstance(value, bool):
        raise Malformed(f"{where} is not true or false")
    return value


def member(value: dict[str, Json], key: str, where: str) -> Json:
    if key not in value:
        raise Malformed(f"{where} has no field {key}")
    return value[key]


def require_keys(value: dict[str, Json], keys: tuple[str, ...], where: str) -> None:
    """Fail unless the object has exactly these fields, in any order."""
    missing = [key for key in keys if key not in value]
    extra = [key for key in value if key not in keys]
    if missing or extra:
        parts = [f"missing {missing}"] if missing else []
        parts += [f"unexpected {extra}"] if extra else []
        raise Malformed(f"{where}: {', '.join(parts)}")


def differences(expected: Json, stored: Json, where: str) -> list[str]:
    """Every place where `stored` differs from `expected`, with its path.

    The fields of an object are compared in order too: the manifest is written
    with its fields in the order the specification gives them.
    """
    if isinstance(expected, dict) and isinstance(stored, dict):
        found: list[str] = []
        for key, value in expected.items():
            if key in stored:
                found += differences(value, stored[key], f"{where}.{key}")
            else:
                found.append(f"{where}.{key} is absent, expected {compact(value)}")
        found += [f"{where}.{key} is not expected" for key in stored if key not in expected]
        if set(stored) == set(expected) and list(stored) != list(expected):
            found.append(
                f"{where} has its fields in the order {list(stored)}, expected {list(expected)}"
            )
        return found
    if isinstance(expected, list) and isinstance(stored, list):
        found = []
        if len(expected) != len(stored):
            found.append(f"{where} has {len(stored)} entries, expected {len(expected)}")
        for index, (left, right) in enumerate(zip(expected, stored, strict=False)):
            found += differences(left, right, f"{where}[{index}]")
        return found
    # `True == 1` in Python, but not in JSON.
    if type(expected) is not type(stored) or expected != stored:
        return [f"{where} is {compact(stored)}, expected {compact(expected)}"]
    return []
