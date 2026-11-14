"""Named models: the published one, and one with declared additions.

The published model of Shiu et al. was fitted to the FlyWire brain. On MaleCNS,
which adds the nerve cord and transmitter classes their data did not have, it does
not come back to rest after an input (`meta/agent/docs/fidelity.md`). A preset is
the published model plus a list of additions, each of which says what it changes,
what goes wrong without it and where that was measured, and each of which can be
left out on its own.

    from drosophila import preset

    preset.SETTLED.policy()                       # the build policy, as JSON
    preset.SETTLED.model                          # constants that differ from the paper's
    preset.SETTLED.without("weight 0.2 mV")       # the same, with one addition off
"""

import json
from collections.abc import Mapping
from dataclasses import dataclass, field, replace
from typing import Self

from drosophila import rs
from drosophila.literal import PresetName

type Effect = int | str
"""How a neuron acts on its targets, as a build policy writes it: 1, -1, 0 or "modulatory"."""


@dataclass(frozen=True, kw_only=True)
class Addition:
    """One departure from the published model."""

    name: str
    claim: str
    """What goes wrong without it."""
    evidence: str
    """Where the claim was measured, or "unverified"."""
    signs: Mapping[str, Effect] = field(default_factory=dict[str, Effect])
    """Effects by transmitter that it sets."""
    by_type: Mapping[str, Effect] = field(default_factory=dict[str, Effect])
    """Effects by cell type that it sets."""
    model: Mapping[str, float] = field(default_factory=dict[str, float])
    """Model constants that it sets."""


@dataclass(frozen=True, kw_only=True)
class Preset:
    """The published model with a list of additions."""

    name: str
    about: str
    additions: tuple[Addition, ...] = ()

    @property
    def model(self) -> dict[str, float]:
        """The model constants that differ from the published ones."""
        return {key: value for addition in self.additions for key, value in addition.model.items()}

    def policy(self, *, min_contacts: int = 1, self_connections: bool = True) -> str:
        """The MaleCNS build policy for this preset, as JSON."""
        policy = json.loads(
            rs.malecns_policy("shiu", min_contacts=min_contacts, self_connections=self_connections)
        )
        signs = policy["sign"]["transmitter"]
        signs["name"] = self.name
        for addition in self.additions:
            signs.update(addition.signs)
            signs["by_type"].update(addition.by_type)
        # Sorted by cell type, as a graph file stores them.
        signs["by_type"] = dict(sorted(signs["by_type"].items()))
        return json.dumps(policy, separators=(",", ":"))

    def without(self, *names: str) -> Self:
        """The same preset with the named additions left out.

        Raises:
            KeyError: Raised if the preset has no addition of a given name.
        """
        known = {addition.name for addition in self.additions}
        for name in names:
            if name not in known:
                raise KeyError(f"{self.name} has no addition '{name}'; it has: {sorted(known)}")
        kept = tuple(addition for addition in self.additions if addition.name not in names)
        # The name goes into graph file names, so it says which additions are off.
        off = [index for index, addition in enumerate(self.additions) if addition.name in names]
        suffix = "-off" + "".join(str(index) for index in off) if off else ""
        return replace(self, name=self.name + suffix, additions=kept)


_FIDELITY = "meta/agent/docs/fidelity.md"

SHIU = Preset(
    name="shiu",
    about="The published model, unchanged: Shiu et al. 2024.",
)

SETTLED = Preset(
    name="settled",
    about=(
        "The published model with the fewest changes found under which MaleCNS responds to "
        "sugar and to a looming object and falls silent again when the input ends."
    ),
    additions=(
        Addition(
            name="histamine inhibits",
            claim=(
                "driving the photoreceptors excites the whole brain to over a million spikes "
                "per second, and it stays there"
            ),
            evidence=f"{_FIDELITY}, sign choices. Histamine is inhibitory in the fly's eye",
            signs={"histamine": -1},
        ),
        Addition(
            name="monoamines are not fast",
            claim="dopamine, serotonin and octopamine neurons act as fast excitation",
            evidence=(
                f"{_FIDELITY}, sign choices. Their connections are kept as modulatory edges "
                "for a later mechanism (plan phase 10)"
            ),
            signs={"dopamine": "modulatory", "serotonin": "modulatory", "octopamine": "modulatory"},
        ),
        Addition(
            name="unpredicted neurons have no effect",
            claim=(
                "34 sugar neurons set the brain firing at over a million spikes per second, "
                "which then sustains itself without input"
            ),
            evidence=f"{_FIDELITY}, sign choices: the single choice with the largest effect",
            signs={"unknown": 0},
        ),
        Addition(
            name="antennal lobe local neurons inhibit",
            claim=(
                "after a smell the antennal lobe and the mushroom body keep firing at "
                "hundreds of thousands of spikes per second"
            ),
            evidence=(
                f"{_FIDELITY}, activity that outlasts its input. The two cell types are "
                "predicted to be cholinergic; one reference project (Strandbeest) made the "
                "same change. The literature gives a reason to doubt it: excitatory, "
                "cholinergic local neurons do exist in the antennal lobe (Shang et al. 2007, "
                "doi:10.1016/j.cell.2006.12.034), so the prediction may be right"
            ),
            by_type={"lLN1_bc": -1, "GLNO": -1},
        ),
        Addition(
            name="weight 0.2 mV",
            claim=(
                "at the published 0.275 mV per contact, circuits of the nerve cord keep "
                "firing after a taste has ended"
            ),
            evidence=(
                f"{_FIDELITY}, weight per contact. MaleCNS has more contacts per neuron than "
                "the graph the published value was fitted to. Not a plateau: at 0.15 mV the "
                "sugar pathway no longer reaches the motor neuron"
            ),
            model={"weight": 0.2},
        ),
    ),
)

PRESETS: dict[PresetName, Preset] = {"shiu": SHIU, "settled": SETTLED}
