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
    Effect,
    NeuronRule,
)

PUBLISHED = "published"

# The fields of a policy, and of a transmitter sign policy, in the manifest's order.
POLICY_FIELDS = ("neurons", "min_contacts", "self_connections", "sign")

# What a sign policy gives an effect to: the seven transmitters, then `unknown`.
SIGN_KEYS: tuple[str, ...] = (*TRANSMITTERS, UNKNOWN)
SIGN_FIELDS = ("name", *SIGN_KEYS, "by_type")

# The JSON value that stands for each effect in a sign policy.
MODULATORY_VALUE = "modulatory"
EFFECT_OF_INTEGER: dict[int, Effect] = {1: "excitatory", -1: "inhibitory", 0: "none"}

# The two built-in sign policies, in the order of `SIGN_KEYS`.
BUILT_IN: dict[str, tuple[Effect, ...]] = {
    "shiu": (
        "excitatory",
        "inhibitory",
        "inhibitory",
        "excitatory",
        "excitatory",
        "excitatory",
        "excitatory",
        "excitatory",
    ),
    "cautious": (
        "excitatory",
        "inhibitory",
        "inhibitory",
        "inhibitory",
        "modulatory",
        "modulatory",
        "modulatory",
        "none",
    ),
}


@dataclass(frozen=True)
class TransmitterSigns:
    name: str
    effects: dict[str, Effect]
    """An effect for each of `SIGN_KEYS`."""
    by_type: dict[str, Effect]

    def of(self, cell_type: str | None, transmitter: str) -> Effect:
        """The effect of a neuron with this cell type and transmitter."""
        if cell_type is not None and cell_type in self.by_type:
            return self.by_type[cell_type]
        return self.effects[UNKNOWN if transmitter in {UNCLEAR, ABSENT} else transmitter]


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
    jsonshape.require_keys(fields, POLICY_FIELDS, "policy")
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
    """A policy that carries a built-in name must have that policy's effects."""
    sign = policy.sign
    if sign is None or sign.name not in BUILT_IN:
        return []
    expected = dict(zip(SIGN_KEYS, BUILT_IN[sign.name], strict=True))
    return [
        f"the sign policy is named {sign.name} but makes {key} {sign.effects[key]}, "
        f"the built-in policy makes it {expected[key]}"
        for key in SIGN_KEYS
        if sign.effects[key] != expected[key]
    ]


def order_problems(value: Json) -> list[str]:
    """The fields of a stored policy are in the manifest's order, and `by_type` is sorted.

    The identity is a hash of the policy as stored, so the order is part of it.
    """
    fields = jsonshape.obj(value, "policy")
    problems: list[str] = []
    if tuple(fields) != POLICY_FIELDS:
        problems.append(f"policy has its fields in the order {list(fields)}")
    sign = fields.get("sign")
    if not isinstance(sign, dict):
        return problems
    transmitter = jsonshape.obj(sign.get("transmitter"), "policy.sign.transmitter")
    if tuple(transmitter) != SIGN_FIELDS:
        problems.append(f"policy.sign.transmitter has its fields in the order {list(transmitter)}")
    cell_types = list(jsonshape.obj(transmitter.get("by_type"), "policy.sign.transmitter.by_type"))
    if cell_types != sorted(cell_types, key=lambda name: name.encode("utf-8")):
        problems.append("policy.sign.transmitter.by_type is not sorted by cell type")
    return problems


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
    jsonshape.require_keys(fields, SIGN_FIELDS, where)
    by_type = jsonshape.obj(fields["by_type"], f"{where}.by_type")
    return TransmitterSigns(
        name=jsonshape.text(fields["name"], f"{where}.name"),
        effects={key: _effect(fields[key], f"{where}.{key}") for key in SIGN_KEYS},
        by_type={
            cell_type: _effect(effect, f"{where}.by_type[{cell_type!r}]")
            for cell_type, effect in by_type.items()
        },
    )


def _effect(value: Json, where: str) -> Effect:
    """One of the four JSON values an effect is written as: 1, -1, 0 or `"modulatory"`."""
    if value == MODULATORY_VALUE:
        return "modulatory"
    if isinstance(value, bool) or not isinstance(value, int) or value not in EFFECT_OF_INTEGER:
        raise Malformed(
            f'{where} is {jsonshape.compact(value)}, an effect is 1, -1, 0 or "modulatory"'
        )
    return EFFECT_OF_INTEGER[value]
