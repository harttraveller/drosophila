"""The build policy of section 4 of the specification, as the manifest stores it."""

from dataclasses import dataclass

from drosophila_verify import jsonshape
from drosophila_verify.jsonshape import Json, Malformed
from drosophila_verify.kinds import (
    ABSENT,
    NEURON_RULES,
    TRANSMITTERS,
    UNCLEAR,
    UNKNOWN,
    NeuronRule,
)

PUBLISHED = "published"

# What a sign policy gives a sign to: the seven transmitters, then `unknown`.
SIGN_KEYS: tuple[str, ...] = (*TRANSMITTERS, UNKNOWN)

# The two built-in sign policies, in the order of `SIGN_KEYS`.
BUILT_IN: dict[str, tuple[int, ...]] = {
    "shiu": (1, -1, -1, 1, 1, 1, 1, 1),
    "cautious": (1, -1, -1, -1, 0, 0, 0, 0),
}


@dataclass(frozen=True)
class TransmitterSigns:
    name: str
    signs: dict[str, int]
    """A sign for each of `SIGN_KEYS`."""
    by_type: dict[str, int]

    def of(self, cell_type: str | None, transmitter: str) -> int:
        """The sign of a neuron with this cell type and transmitter."""
        if cell_type is not None and cell_type in self.by_type:
            return self.by_type[cell_type]
        return self.signs[UNKNOWN if transmitter in {UNCLEAR, ABSENT} else transmitter]


@dataclass(frozen=True)
class Policy:
    neurons: NeuronRule
    min_contacts: int
    self_connections: bool
    sign: TransmitterSigns | None
    """`None` means the signs are the published ones."""

    def label(self) -> str:
        """The label section 9 of the specification gives a file built with this policy."""
        sign = PUBLISHED if self.sign is None else self.sign.name
        suffix = "" if self.self_connections else "-noself"
        return f"{self.neurons}-{sign}-min{self.min_contacts}{suffix}"


def parse_policy(value: Json) -> Policy:
    fields = jsonshape.obj(value, "policy")
    jsonshape.require_keys(
        fields, ("neurons", "min_contacts", "self_connections", "sign"), "policy"
    )
    min_contacts = jsonshape.integer(fields["min_contacts"], "policy.min_contacts")
    if min_contacts < 1:
        raise Malformed(f"policy.min_contacts is {min_contacts}, it must be 1 or more")
    return Policy(
        neurons=_neuron_rule(jsonshape.text(fields["neurons"], "policy.neurons")),
        min_contacts=min_contacts,
        self_connections=jsonshape.boolean(fields["self_connections"], "policy.self_connections"),
        sign=_sign(fields["sign"]),
    )


def built_in_problems(policy: Policy) -> list[str]:
    """A policy that carries a built-in name must have that policy's signs."""
    sign = policy.sign
    if sign is None or sign.name not in BUILT_IN:
        return []
    expected = dict(zip(SIGN_KEYS, BUILT_IN[sign.name], strict=True))
    return [
        f"the sign policy is named {sign.name} but gives {key} the sign {sign.signs[key]}, "
        f"the built-in policy gives {expected[key]}"
        for key in SIGN_KEYS
        if sign.signs[key] != expected[key]
    ]


def _neuron_rule(name: str) -> NeuronRule:
    for rule in NEURON_RULES:
        if rule == name:
            return rule
    raise Malformed(f"policy.neurons is {name!r}, expected one of {list(NEURON_RULES)}")


def _sign(value: Json) -> TransmitterSigns | None:
    if value == PUBLISHED:
        return None
    outer = jsonshape.obj(value, "policy.sign")
    jsonshape.require_keys(outer, ("transmitter",), "policy.sign")
    where = "policy.sign.transmitter"
    fields = jsonshape.obj(outer["transmitter"], where)
    jsonshape.require_keys(fields, ("name", *SIGN_KEYS, "by_type"), where)
    by_type = jsonshape.obj(fields["by_type"], f"{where}.by_type")
    return TransmitterSigns(
        name=jsonshape.text(fields["name"], f"{where}.name"),
        signs={key: _one_sign(fields[key], f"{where}.{key}") for key in SIGN_KEYS},
        by_type={
            cell_type: _one_sign(sign, f"{where}.by_type[{cell_type!r}]")
            for cell_type, sign in by_type.items()
        },
    )


def _one_sign(value: Json, where: str) -> int:
    sign = jsonshape.integer(value, where)
    if sign not in {-1, 0, 1}:
        raise Malformed(f"{where} is {sign}, a sign is -1, 0 or 1")
    return sign
