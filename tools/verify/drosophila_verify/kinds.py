"""Names the format specification fixes, shared by every module of the verifier."""

from typing import Literal

type DatasetKind = Literal["malecns", "flywire"]
type NeuronRule = Literal["superclass", "traced", "typed", "listed"]
type EdgeRule = Literal["endpoint_not_kept", "self_connection", "below_min_contacts", "zero_sign"]
type Role = Literal["ascending", "descending", "motor", "sensory"]
type Side = Literal["L", "R", "M", "U"]

NEURON_RULES: tuple[NeuronRule, ...] = ("superclass", "traced", "typed", "listed")

# The order in which edge rules are applied and in which the manifest lists them.
EDGE_RULES: tuple[EdgeRule, ...] = (
    "endpoint_not_kept",
    "self_connection",
    "below_min_contacts",
    "zero_sign",
)

# Sorted, as the manifest lists them.
ROLES: tuple[Role, ...] = ("ascending", "descending", "motor", "sensory")

SIDES: tuple[Side, ...] = ("L", "R", "M")
UNKNOWN_SIDE: Side = "U"

# The transmitters a sign policy names, in the order of the specification.
TRANSMITTERS: tuple[str, ...] = (
    "acetylcholine",
    "gaba",
    "glutamate",
    "histamine",
    "dopamine",
    "serotonin",
    "octopamine",
)
UNCLEAR = "unclear"
ABSENT = "absent"
UNKNOWN = "unknown"

# A count is stored as a signed 16-bit integer.
MAX_CONTACTS = 32_767


class VerifyError(Exception):
    """The base of the errors this verifier raises about its input."""


class Refused(VerifyError):
    """The sources or the policy break a rule under which the builder must refuse to build."""

    def __init__(self, reasons: list[str]) -> None:
        super().__init__("; ".join(reasons))
        self.reasons = reasons
