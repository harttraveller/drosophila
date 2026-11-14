//! The manifest: where a graph came from, which choices built it, and what every
//! choice removed. It is stored in the graph file as JSON.

use serde::{Deserialize, Serialize};

use super::container::{self, FORMAT_VERSION};
use super::policy::GraphPolicy;

/// A source table the graph was built from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceFile {
    /// What the file is to the build: `weights`, `annotations`, `transmitters`,
    /// `neurons` or `connectivity`.
    pub role: String,
    /// The file name, without its directory.
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
}

/// Neurons removed by one rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemovedNeurons {
    pub rule: String,
    pub neurons: u64,
}

/// What happened to the rows of the source neuron table. `source_rows` equals
/// `kept` plus the sum of `removed`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NeuronAccount {
    pub source_rows: u64,
    pub removed: Vec<RemovedNeurons>,
    pub kept: u64,
}

/// A number of edges and the synaptic contacts they carry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub edges: u64,
    pub contacts: u64,
}

impl Tally {
    pub(crate) fn add(&mut self, contacts: u32) {
        self.edges += 1;
        self.contacts += u64::from(contacts);
    }
}

/// Edges removed by one rule. Rules are applied in the order listed, and an edge is
/// counted under the first rule that removes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemovedEdges {
    pub rule: String,
    #[serde(flatten)]
    pub tally: Tally,
}

/// What happened to the rows of the source edge table. `source` equals `kept` plus
/// `modulatory` plus the sum of `removed`, in edges and in contacts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeAccount {
    pub source: Tally,
    pub removed: Vec<RemovedEdges>,
    /// The fast edges: the graph the spiking model runs on.
    pub kept: Tally,
    /// The part of `kept` with a positive count.
    pub excitatory: Tally,
    /// The part of `kept` with a negative count.
    pub inhibitory: Tally,
    /// The largest number of contacts on one kept edge.
    pub max_contacts: u32,
    /// The edges of modulatory neurons, kept as the file's second edge set.
    pub modulatory: Tally,
}

/// The neurons that share a transmitter (or, for a published sign, a sign) and the
/// effect they were given, with the edges leaving them.
///
/// The edges counted are those that pass every rule before the effect is looked
/// at. A group with the effect `none` therefore shows exactly what that choice
/// removed, and a `modulatory` group shows what went to the second edge set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignGroup {
    pub label: String,
    pub sign: i8,
    /// `excitatory`, `inhibitory`, `modulatory` or `none`.
    pub effect: String,
    pub neurons: u64,
    #[serde(flatten)]
    pub outgoing: Tally,
}

/// The neurons of one role and how many of them the unit table covers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoleAccount {
    pub role: String,
    pub neurons: u64,
    pub units: u64,
    /// Neurons of this role that have no cell type and so belong to no unit.
    pub neurons_without_unit: u64,
}

/// Everything recorded about one build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format_version: u32,
    /// The dataset's name and version, for example `malecns-v1.0`.
    pub dataset: String,
    /// The crate and version that wrote the file.
    pub builder: String,
    /// SHA-256 over the format version, the dataset name, the hashes of the source
    /// files and the policy. Two files with the same identity hold the same graph.
    pub identity: String,
    pub sources: Vec<SourceFile>,
    pub policy: GraphPolicy,
    pub neurons: NeuronAccount,
    pub edges: EdgeAccount,
    pub sign_groups: Vec<SignGroup>,
    pub roles: Vec<RoleAccount>,
}

#[derive(Serialize)]
struct Identity<'a> {
    format_version: u32,
    dataset: &'a str,
    sources: Vec<(&'a str, &'a str)>,
    policy: &'a GraphPolicy,
}

/// The identity hash of a build: what it was made from and how, not what came out.
pub(crate) fn identity(dataset: &str, sources: &[SourceFile], policy: &GraphPolicy) -> String {
    let input = Identity {
        format_version: FORMAT_VERSION,
        dataset,
        sources: sources
            .iter()
            .map(|source| (source.role.as_str(), source.sha256.as_str()))
            .collect(),
        policy,
    };
    let json = serde_json::to_vec(&input).expect("identity input serialises");
    container::hex(&container::sha256(&json))
}

/// The name written into the `builder` field.
pub(crate) fn builder() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

impl Manifest {
    /// The manifest as indented JSON, exactly as stored in the graph file.
    pub fn to_json(&self) -> String {
        let mut json = serde_json::to_string_pretty(self).expect("manifest serialises");
        json.push('\n');
        json
    }

    /// Reads a manifest from its JSON form.
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// A report of the build for people: what was kept, what each rule removed and
    /// how the signs fell. Several lines, without a final newline.
    pub fn summary(&self) -> String {
        let mut lines = vec![format!("{} ({})", self.dataset, self.policy.label())];
        let removed: Vec<String> = self
            .neurons
            .removed
            .iter()
            .map(|entry| format!("{} {}", grouped(entry.neurons), entry.rule))
            .collect();
        lines.push(format!(
            "  neurons   {} kept of {}{}",
            grouped(self.neurons.kept),
            grouped(self.neurons.source_rows),
            if removed.is_empty() {
                String::new()
            } else {
                format!(" (removed: {})", removed.join(", "))
            }
        ));
        lines.push(format!(
            "  edges     {} kept of {}, carrying {} of {} contacts",
            grouped(self.edges.kept.edges),
            grouped(self.edges.source.edges),
            grouped(self.edges.kept.contacts),
            grouped(self.edges.source.contacts),
        ));
        for entry in self
            .edges
            .removed
            .iter()
            .filter(|entry| entry.tally.edges > 0)
        {
            lines.push(format!(
                "            removed {} edges ({} contacts): {}",
                grouped(entry.tally.edges),
                grouped(entry.tally.contacts),
                entry.rule
            ));
        }
        lines.push(format!(
            "            {} excitatory, {} inhibitory, at most {} contacts on one edge",
            grouped(self.edges.excitatory.edges),
            grouped(self.edges.inhibitory.edges),
            grouped(u64::from(self.edges.max_contacts)),
        ));
        if self.edges.modulatory.edges > 0 {
            lines.push(format!(
                "            {} more edges ({} contacts) kept apart as modulatory",
                grouped(self.edges.modulatory.edges),
                grouped(self.edges.modulatory.contacts),
            ));
        }
        lines.push("  signs     group, sign, neurons, outgoing edges".to_owned());
        for group in &self.sign_groups {
            let sign = match (group.sign, group.effect.as_str()) {
                (_, "modulatory") => "mod",
                (0, _) => "0",
                (1.., _) => "+1",
                _ => "-1",
            };
            lines.push(format!(
                "            {:<14} {sign:>3} {:>9} {:>12}",
                group.label,
                grouped(group.neurons),
                grouped(group.outgoing.edges)
            ));
        }
        for (index, role) in self.roles.iter().enumerate() {
            lines.push(format!(
                "  {:<9} {:<11} {} units over {} neurons; {} more have no type",
                if index == 0 { "units" } else { "" },
                role.role,
                grouped(role.units),
                grouped(role.neurons - role.neurons_without_unit),
                grouped(role.neurons_without_unit),
            ));
        }
        lines.push(format!("  identity  {}", self.identity));
        lines.join("\n")
    }
}

/// A count with a comma between each group of three digits.
fn grouped(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::policy::SignPolicy;

    fn source(role: &str, sha256: &str) -> SourceFile {
        SourceFile {
            role: role.to_owned(),
            name: format!("{role}.feather"),
            bytes: 10,
            sha256: sha256.to_owned(),
        }
    }

    #[test]
    fn identity_follows_sources_and_policy_only() {
        let policy = GraphPolicy::malecns(SignPolicy::shiu());
        let sources = [source("weights", "aa"), source("annotations", "bb")];
        let base = identity("malecns-v1.0", &sources, &policy);
        assert_eq!(base.len(), 64);

        let mut renamed = sources.clone();
        renamed[0].name = "moved.feather".to_owned();
        assert_eq!(identity("malecns-v1.0", &renamed, &policy), base);

        let changed = [source("weights", "ab"), source("annotations", "bb")];
        assert_ne!(identity("malecns-v1.0", &changed, &policy), base);
        assert_ne!(identity("malecns-v1.1", &sources, &policy), base);
        let other = GraphPolicy::malecns(SignPolicy::cautious());
        assert_ne!(identity("malecns-v1.0", &sources, &other), base);
    }

    #[test]
    fn groups_digits_in_threes() {
        let cases = [
            (0, "0"),
            (999, "999"),
            (1_000, "1,000"),
            (25_582_938, "25,582,938"),
        ];
        for (value, expected) in cases {
            assert_eq!(grouped(value), expected);
        }
    }

    #[test]
    fn removed_edges_serialise_flat() {
        let removed = RemovedEdges {
            rule: "below_min_contacts".to_owned(),
            tally: Tally {
                edges: 2,
                contacts: 3,
            },
        };
        assert_eq!(
            serde_json::to_string(&removed).unwrap(),
            r#"{"rule":"below_min_contacts","edges":2,"contacts":3}"#
        );
    }
}
