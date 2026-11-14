//! The choices that turn source tables into a graph. They are part of the model, so
//! every one is named, stored in the graph file's manifest and counted there.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::error::DataError;

/// Which rows of the neuron table become neurons of the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NeuronRule {
    /// Rows with a `superclass`. Glia and fragments never have one. MaleCNS only.
    Superclass,
    /// Rows whose `status` is `Traced`. MaleCNS only.
    Traced,
    /// Rows with a cell `type`. MaleCNS only.
    Typed,
    /// Every row of the dataset's neuron list. FlyWire only.
    Listed,
}

/// A neurotransmitter, as named in the `consensus_nt` column of the MaleCNS
/// transmitter table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Transmitter {
    Acetylcholine,
    Gaba,
    Glutamate,
    Histamine,
    Dopamine,
    Serotonin,
    Octopamine,
    /// The table says `unclear`: predictions exist but do not agree.
    Unclear,
    /// The neuron has no row in the table, or the row has no value.
    Absent,
}

impl Transmitter {
    /// Every transmitter, in the order used for reports.
    pub const ALL: [Self; 9] = [
        Self::Acetylcholine,
        Self::Gaba,
        Self::Glutamate,
        Self::Histamine,
        Self::Dopamine,
        Self::Serotonin,
        Self::Octopamine,
        Self::Unclear,
        Self::Absent,
    ];

    /// The transmitter the table's text stands for, or `None` for text it never uses.
    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .filter(|transmitter| *transmitter != Self::Absent)
            .find(|transmitter| transmitter.name() == text)
    }

    /// The table's own spelling; `absent` for a neuron the table does not cover.
    pub fn name(self) -> &'static str {
        match self {
            Self::Acetylcholine => "acetylcholine",
            Self::Gaba => "gaba",
            Self::Glutamate => "glutamate",
            Self::Histamine => "histamine",
            Self::Dopamine => "dopamine",
            Self::Serotonin => "serotonin",
            Self::Octopamine => "octopamine",
            Self::Unclear => "unclear",
            Self::Absent => "absent",
        }
    }
}

/// The effect each transmitter has on the neurons it reaches: `1` excites, `-1`
/// inhibits, `0` has no fast effect, which removes the neuron's outgoing edges.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignPolicy {
    /// A label for people. Two policies with the same values are the same policy
    /// whatever they are called; the graph's identity hash includes the name anyway.
    pub name: String,
    pub acetylcholine: i8,
    pub gaba: i8,
    pub glutamate: i8,
    pub histamine: i8,
    pub dopamine: i8,
    pub serotonin: i8,
    pub octopamine: i8,
    /// Neurons whose transmitter is `unclear` or absent from the table.
    pub unknown: i8,
    /// Signs for whole cell types, which take precedence over the transmitter.
    pub by_type: BTreeMap<String, i8>,
}

impl SignPolicy {
    /// The rule of Shiu et al. applied as published: GABA and glutamate inhibit and
    /// every other neuron excites. That includes histamine, which their FlyWire
    /// predictions did not have and which is inhibitory in the fly.
    pub fn shiu() -> Self {
        Self {
            name: "shiu".to_owned(),
            acetylcholine: 1,
            gaba: -1,
            glutamate: -1,
            histamine: 1,
            dopamine: 1,
            serotonin: 1,
            octopamine: 1,
            unknown: 1,
            by_type: BTreeMap::new(),
        }
    }

    /// Claims only what is known about fast transmission: histamine inhibits, and
    /// the modulators (dopamine, serotonin, octopamine) and neurons without a
    /// prediction have no fast effect.
    pub fn cautious() -> Self {
        Self {
            name: "cautious".to_owned(),
            histamine: -1,
            dopamine: 0,
            serotonin: 0,
            octopamine: 0,
            unknown: 0,
            ..Self::shiu()
        }
    }

    /// The names accepted by [`SignPolicy::named`].
    pub const NAMES: [&'static str; 2] = ["shiu", "cautious"];

    /// A built-in policy by name.
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "shiu" => Some(Self::shiu()),
            "cautious" => Some(Self::cautious()),
            _ => None,
        }
    }

    /// The sign for a transmitter, before any per-type override.
    pub fn sign(&self, transmitter: Transmitter) -> i8 {
        match transmitter {
            Transmitter::Acetylcholine => self.acetylcholine,
            Transmitter::Gaba => self.gaba,
            Transmitter::Glutamate => self.glutamate,
            Transmitter::Histamine => self.histamine,
            Transmitter::Dopamine => self.dopamine,
            Transmitter::Serotonin => self.serotonin,
            Transmitter::Octopamine => self.octopamine,
            Transmitter::Unclear | Transmitter::Absent => self.unknown,
        }
    }

    fn validate(&self) -> Result<(), DataError> {
        let transmitters = Transmitter::ALL
            .into_iter()
            .map(|transmitter| (transmitter.name().to_owned(), self.sign(transmitter)));
        let types = self
            .by_type
            .iter()
            .map(|(name, &sign)| (format!("type '{name}'"), sign));
        for (what, sign) in transmitters.chain(types) {
            if !(-1..=1).contains(&sign) {
                return Err(DataError::Policy(format!(
                    "sign for {what} is {sign}; it must be -1, 0 or 1"
                )));
            }
        }
        Ok(())
    }
}

/// Where the sign of an edge comes from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignRule {
    /// The source edge table carries a sign for every edge. FlyWire only.
    Published,
    /// The sign follows the source neuron's transmitter. MaleCNS only.
    Transmitter(SignPolicy),
}

/// Everything that decides which graph is built from a dataset's source tables.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GraphPolicy {
    pub neurons: NeuronRule,
    /// Edges with fewer synaptic contacts than this are left out. `1` keeps all.
    pub min_contacts: u32,
    /// Whether an edge from a neuron to itself is kept.
    pub self_connections: bool,
    pub sign: SignRule,
}

impl GraphPolicy {
    /// The MaleCNS graph every later phase assumes: neurons with a superclass, every
    /// edge kept, signs by transmitter.
    pub fn malecns(sign: SignPolicy) -> Self {
        Self {
            neurons: NeuronRule::Superclass,
            min_contacts: 1,
            self_connections: true,
            sign: SignRule::Transmitter(sign),
        }
    }

    /// The FlyWire graph exactly as Shiu et al. published it.
    pub fn flywire() -> Self {
        Self {
            neurons: NeuronRule::Listed,
            min_contacts: 1,
            self_connections: true,
            sign: SignRule::Published,
        }
    }

    /// A short name for the policy, used in file names. Two policies with the same
    /// label and different contents are still told apart by the manifest's identity.
    pub fn label(&self) -> String {
        let neurons = match self.neurons {
            NeuronRule::Superclass => "superclass",
            NeuronRule::Traced => "traced",
            NeuronRule::Typed => "typed",
            NeuronRule::Listed => "listed",
        };
        let sign = match &self.sign {
            SignRule::Published => "published",
            SignRule::Transmitter(policy) => policy.name.as_str(),
        };
        let loops = if self.self_connections { "" } else { "-noself" };
        format!("{neurons}-{sign}-min{}{loops}", self.min_contacts)
    }

    pub(crate) fn validate(&self) -> Result<(), DataError> {
        if self.min_contacts == 0 {
            return Err(DataError::Policy(
                "min_contacts is 0; use 1 to keep every edge".to_owned(),
            ));
        }
        if let SignRule::Transmitter(policy) = &self.sign {
            policy.validate()?;
            let safe = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
            if policy.name.is_empty() || !policy.name.chars().all(safe) {
                return Err(DataError::Policy(format!(
                    "sign policy name '{}' must be letters, digits, '-' or '_'",
                    policy.name
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transmitter_names_round_trip() {
        for transmitter in Transmitter::ALL {
            let parsed = Transmitter::parse(transmitter.name());
            if transmitter == Transmitter::Absent {
                assert_eq!(parsed, None, "'absent' is never read from the table");
            } else {
                assert_eq!(parsed, Some(transmitter));
            }
        }
        assert_eq!(Transmitter::parse("GABA"), None);
    }

    #[test]
    fn built_in_policies_differ_where_documented() {
        let shiu = SignPolicy::shiu();
        let cautious = SignPolicy::cautious();
        for transmitter in Transmitter::ALL {
            let expected = match transmitter {
                Transmitter::Acetylcholine => (1, 1),
                Transmitter::Gaba | Transmitter::Glutamate => (-1, -1),
                Transmitter::Histamine => (1, -1),
                _ => (1, 0),
            };
            assert_eq!(
                (shiu.sign(transmitter), cautious.sign(transmitter)),
                expected
            );
        }
        for name in SignPolicy::NAMES {
            assert_eq!(SignPolicy::named(name).unwrap().name, name);
        }
        assert_eq!(SignPolicy::named("other"), None);
    }

    #[test]
    fn labels_name_every_choice() {
        assert_eq!(
            GraphPolicy::malecns(SignPolicy::shiu()).label(),
            "superclass-shiu-min1"
        );
        let mut policy = GraphPolicy::flywire();
        policy.min_contacts = 5;
        policy.self_connections = false;
        assert_eq!(policy.label(), "listed-published-min5-noself");
    }

    #[test]
    fn refuses_invalid_values() {
        let mut policy = GraphPolicy::malecns(SignPolicy::shiu());
        policy.min_contacts = 0;
        assert!(matches!(policy.validate(), Err(DataError::Policy(_))));

        let mut sign = SignPolicy::shiu();
        sign.gaba = -2;
        assert!(GraphPolicy::malecns(sign).validate().is_err());

        let mut sign = SignPolicy::shiu();
        sign.by_type.insert("LC4".to_owned(), 3);
        assert!(GraphPolicy::malecns(sign).validate().is_err());

        let mut sign = SignPolicy::shiu();
        sign.name = "a/b".to_owned();
        assert!(GraphPolicy::malecns(sign).validate().is_err());
    }

    #[test]
    fn serialises_to_stable_json() {
        let json = serde_json::to_string(&GraphPolicy::flywire()).unwrap();
        assert_eq!(
            json,
            r#"{"neurons":"listed","min_contacts":1,"self_connections":true,"sign":"published"}"#
        );
        let policy = GraphPolicy::malecns(SignPolicy::cautious());
        let json = serde_json::to_string(&policy).unwrap();
        assert_eq!(serde_json::from_str::<GraphPolicy>(&json).unwrap(), policy);
    }
}
