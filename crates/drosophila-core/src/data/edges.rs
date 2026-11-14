//! Shared by both builders: gather edges in any order, sort them into rows, then
//! apply the policy and keep a tally of what each rule removed.

use crate::kernel::Graph;

use super::manifest::{EdgeAccount, RemovedEdges, Tally};
use super::policy::{Effect, GraphPolicy};

/// Edges between kept neurons as they arrive from a source table, in any order.
pub(crate) struct EdgeCollector {
    neurons: usize,
    sources: Vec<u32>,
    targets: Vec<u32>,
    contacts: Vec<u32>,
}

/// The same edges grouped by source neuron with each row's targets ascending.
/// Contact counts are unsigned and nothing has been filtered yet.
pub(crate) struct RawEdges {
    row_ptr: Vec<u32>,
    targets: Vec<u32>,
    contacts: Vec<u32>,
}

/// A problem with the edges themselves, described by neuron index so the caller can
/// report it with the dataset's own identifiers.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum EdgeError {
    /// The source table lists this ordered pair more than once.
    Duplicate { source: u32, target: u32 },
    /// More edges than a 32-bit offset can address.
    TooMany,
    /// One edge has more contacts than a signed 16-bit count can hold.
    CountTooLarge {
        source: u32,
        target: u32,
        contacts: u32,
    },
}

impl EdgeCollector {
    pub(crate) fn new(neurons: usize) -> Self {
        Self {
            neurons,
            sources: Vec::new(),
            targets: Vec::new(),
            contacts: Vec::new(),
        }
    }

    /// Adds one edge. Both indices must be below the neuron count.
    pub(crate) fn push(&mut self, source: u32, target: u32, contacts: u32) {
        debug_assert!((source as usize) < self.neurons && (target as usize) < self.neurons);
        self.sources.push(source);
        self.targets.push(target);
        self.contacts.push(contacts);
    }

    /// Sorts the edges into rows: a counting sort by source, then each row by target.
    pub(crate) fn finish(self) -> Result<RawEdges, EdgeError> {
        if u32::try_from(self.sources.len()).is_err() {
            return Err(EdgeError::TooMany);
        }
        let mut row_ptr = vec![0u32; self.neurons + 1];
        for &source in &self.sources {
            row_ptr[source as usize + 1] += 1;
        }
        for neuron in 0..self.neurons {
            row_ptr[neuron + 1] += row_ptr[neuron];
        }

        let mut cursor = row_ptr.clone();
        let mut targets = vec![0u32; self.sources.len()];
        let mut contacts = vec![0u32; self.sources.len()];
        for ((&source, &target), &count) in
            self.sources.iter().zip(&self.targets).zip(&self.contacts)
        {
            let slot = &mut cursor[source as usize];
            targets[*slot as usize] = target;
            contacts[*slot as usize] = count;
            *slot += 1;
        }

        let mut row: Vec<(u32, u32)> = Vec::new();
        for neuron in 0..self.neurons {
            let range = row_ptr[neuron] as usize..row_ptr[neuron + 1] as usize;
            row.clear();
            row.extend(
                targets[range.clone()]
                    .iter()
                    .copied()
                    .zip(contacts[range.clone()].iter().copied()),
            );
            row.sort_unstable_by_key(|&(target, _)| target);
            if let Some(pair) = row.windows(2).find(|pair| pair[0].0 == pair[1].0) {
                return Err(EdgeError::Duplicate {
                    source: neuron as u32,
                    target: pair[0].0,
                });
            }
            for (slot, &(target, count)) in range.zip(&row) {
                targets[slot] = target;
                contacts[slot] = count;
            }
        }
        Ok(RawEdges {
            row_ptr,
            targets,
            contacts,
        })
    }
}

/// What applying the policy produced.
pub(crate) struct Signed {
    /// The fast edges, signed.
    pub(crate) graph: Graph,
    /// The edges of modulatory neurons. Every count is positive.
    pub(crate) modulatory: Graph,
    pub(crate) account: EdgeAccount,
    /// Per source neuron: its edges that passed every rule before the effect is
    /// looked at.
    pub(crate) outgoing: Vec<Tally>,
}

impl RawEdges {
    #[cfg(test)]
    fn tally(&self) -> Tally {
        Tally {
            edges: self.targets.len() as u64,
            contacts: self.contacts.iter().map(|&count| u64::from(count)).sum(),
        }
    }

    /// Applies the policy's edge rules in a fixed order (self-connections, minimum
    /// contacts, no effect), then signs the edges of fast neurons and sets the edges
    /// of modulatory neurons aside as the second edge set.
    ///
    /// `effect` holds one value per neuron and decides every edge leaving it.
    /// `source` and `removed_before` describe the source table and what the caller
    /// already left out, so the account covers every row of that table.
    pub(crate) fn apply(
        &self,
        policy: &GraphPolicy,
        effect: &[Effect],
        source: Tally,
        removed_before: Vec<RemovedEdges>,
    ) -> Result<Signed, EdgeError> {
        let neurons = self.row_ptr.len() - 1;
        debug_assert_eq!(effect.len(), neurons);

        let mut self_connections = Tally::default();
        let mut below_minimum = Tally::default();
        let mut zero_sign = Tally::default();
        let mut excitatory = Tally::default();
        let mut inhibitory = Tally::default();
        let mut modulatory = Tally::default();
        let mut max_contacts = 0u32;
        let mut outgoing = vec![Tally::default(); neurons];

        let mut row_ptr = Vec::with_capacity(neurons + 1);
        let mut targets = Vec::new();
        let mut counts: Vec<i16> = Vec::new();
        row_ptr.push(0u32);
        let mut slow_row_ptr = Vec::with_capacity(neurons + 1);
        let mut slow_targets = Vec::new();
        let mut slow_counts: Vec<i16> = Vec::new();
        slow_row_ptr.push(0u32);
        for neuron in 0..neurons {
            let range = self.row_ptr[neuron] as usize..self.row_ptr[neuron + 1] as usize;
            for edge in range {
                let target = self.targets[edge];
                let contacts = self.contacts[edge];
                if !policy.self_connections && target as usize == neuron {
                    self_connections.add(contacts);
                    continue;
                }
                if contacts < policy.min_contacts {
                    below_minimum.add(contacts);
                    continue;
                }
                outgoing[neuron].add(contacts);
                let magnitude = i16::try_from(contacts).map_err(|_| EdgeError::CountTooLarge {
                    source: neuron as u32,
                    target,
                    contacts,
                })?;
                match effect[neuron] {
                    Effect::None => {
                        zero_sign.add(contacts);
                        continue;
                    }
                    Effect::Modulatory => {
                        modulatory.add(contacts);
                        slow_targets.push(target);
                        slow_counts.push(magnitude);
                        continue;
                    }
                    Effect::Excitatory => {
                        excitatory.add(contacts);
                        counts.push(magnitude);
                    }
                    Effect::Inhibitory => {
                        inhibitory.add(contacts);
                        counts.push(-magnitude);
                    }
                }
                max_contacts = max_contacts.max(contacts);
                targets.push(target);
            }
            // `finish` already refused more edges than fit 32 bits.
            row_ptr.push(targets.len() as u32);
            slow_row_ptr.push(slow_targets.len() as u32);
        }

        let kept = Tally {
            edges: excitatory.edges + inhibitory.edges,
            contacts: excitatory.contacts + inhibitory.contacts,
        };
        let mut removed = removed_before;
        for (rule, tally) in [
            ("self_connection", self_connections),
            ("below_min_contacts", below_minimum),
            ("zero_sign", zero_sign),
        ] {
            removed.push(RemovedEdges {
                rule: rule.to_owned(),
                tally,
            });
        }
        let account = EdgeAccount {
            source,
            removed,
            kept,
            excitatory,
            inhibitory,
            max_contacts,
            modulatory,
        };
        const VALID: &str =
            "rows built from sorted, deduplicated, non-zero edges are a valid graph";
        Ok(Signed {
            graph: Graph::from_parts(row_ptr, targets, counts).expect(VALID),
            modulatory: Graph::from_parts(slow_row_ptr, slow_targets, slow_counts).expect(VALID),
            account,
            outgoing,
        })
    }
}

/// Whether an account explains every source edge and contact exactly once.
pub(crate) fn balanced(account: &EdgeAccount) -> bool {
    let removed_edges: u64 = account.removed.iter().map(|r| r.tally.edges).sum();
    let removed_contacts: u64 = account.removed.iter().map(|r| r.tally.contacts).sum();
    let fast = account.kept;
    let slow = account.modulatory;
    account.source.edges == fast.edges + slow.edges + removed_edges
        && account.source.contacts == fast.contacts + slow.contacts + removed_contacts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::policy::Effect::{Excitatory as E, Inhibitory as I, Modulatory as M};
    use crate::data::policy::{SignPolicy, SignRule};

    const NONE: Effect = Effect::None;

    fn collect(edges: &[(u32, u32, u32)]) -> Result<RawEdges, EdgeError> {
        let mut collector = EdgeCollector::new(4);
        for &(source, target, contacts) in edges {
            collector.push(source, target, contacts);
        }
        collector.finish()
    }

    const EDGES: [(u32, u32, u32); 7] = [
        (2, 3, 1),
        (0, 2, 5),
        (3, 3, 9),
        (0, 1, 2),
        (2, 0, 4),
        (1, 0, 7),
        (0, 0, 1),
    ];

    fn policy(min_contacts: u32, self_connections: bool) -> GraphPolicy {
        GraphPolicy {
            min_contacts,
            self_connections,
            ..GraphPolicy::malecns(SignPolicy::shiu())
        }
    }

    #[test]
    fn sorts_edges_into_rows() {
        let raw = collect(&EDGES).unwrap();
        assert_eq!(raw.row_ptr, [0, 3, 4, 6, 7]);
        assert_eq!(raw.targets, [0, 1, 2, 0, 0, 3, 3]);
        assert_eq!(raw.contacts, [1, 2, 5, 7, 4, 1, 9]);
        assert_eq!(
            raw.tally(),
            Tally {
                edges: 7,
                contacts: 29
            }
        );
    }

    #[test]
    fn refuses_a_repeated_pair() {
        let result = collect(&[(1, 2, 3), (0, 1, 1), (1, 2, 4)]);
        assert_eq!(
            result.err(),
            Some(EdgeError::Duplicate {
                source: 1,
                target: 2
            })
        );
    }

    #[test]
    fn keeps_everything_under_the_default_policy() {
        let raw = collect(&EDGES).unwrap();
        let signed = raw
            .apply(&policy(1, true), &[E, I, E, I], raw.tally(), Vec::new())
            .unwrap();
        assert_eq!(signed.graph.row_ptr(), [0, 3, 4, 6, 7]);
        assert_eq!(signed.graph.targets(), [0, 1, 2, 0, 0, 3, 3]);
        assert_eq!(signed.graph.counts(), [1, 2, 5, -7, 4, 1, -9]);
        assert_eq!(signed.account.kept, raw.tally());
        assert_eq!(signed.account.max_contacts, 9);
        assert_eq!(signed.account.excitatory.contacts, 13);
        assert_eq!(signed.account.inhibitory.contacts, 16);
        assert!(balanced(&signed.account));
        assert!(signed.account.removed.iter().all(|r| r.tally.edges == 0));
        assert_eq!(signed.modulatory.row_ptr(), [0, 0, 0, 0, 0]);
        assert_eq!(signed.account.modulatory, Tally::default());
    }

    #[test]
    fn sets_the_edges_of_modulatory_neurons_aside() {
        let raw = collect(&EDGES).unwrap();
        // Neurons 0 and 3 are modulatory. Neuron 3's only edge is a self-connection,
        // and neuron 0 has one edge under 2 contacts: both rules come first.
        let signed = raw
            .apply(&policy(2, false), &[M, I, E, M], raw.tally(), Vec::new())
            .unwrap();
        assert_eq!(signed.graph.row_ptr(), [0, 0, 1, 2, 2]);
        assert_eq!(signed.graph.targets(), [0, 0]);
        assert_eq!(signed.graph.counts(), [-7, 4]);
        assert_eq!(signed.modulatory.row_ptr(), [0, 2, 2, 2, 2]);
        assert_eq!(signed.modulatory.targets(), [1, 2]);
        assert_eq!(signed.modulatory.counts(), [2, 5]);
        let tally = |edges, contacts| Tally { edges, contacts };
        assert_eq!(signed.account.kept, tally(2, 11));
        assert_eq!(signed.account.modulatory, tally(2, 7));
        assert_eq!(signed.account.max_contacts, 7);
        let removed: Vec<(&str, u64, u64)> = signed
            .account
            .removed
            .iter()
            .map(|r| (r.rule.as_str(), r.tally.edges, r.tally.contacts))
            .collect();
        assert_eq!(
            removed,
            [
                ("self_connection", 2, 10),
                ("below_min_contacts", 1, 1),
                ("zero_sign", 0, 0)
            ]
        );
        assert!(balanced(&signed.account));
        assert_eq!(signed.outgoing[0], tally(2, 7));
    }

    #[test]
    fn counts_each_removed_edge_under_the_first_rule_that_removes_it() {
        let raw = collect(&EDGES).unwrap();
        // Neuron 2 has sign 0. Self-connections go first, then edges under 2 contacts.
        let signed = raw
            .apply(&policy(2, false), &[E, I, NONE, E], raw.tally(), Vec::new())
            .unwrap();
        let removed: Vec<(&str, u64, u64)> = signed
            .account
            .removed
            .iter()
            .map(|r| (r.rule.as_str(), r.tally.edges, r.tally.contacts))
            .collect();
        assert_eq!(
            removed,
            [
                ("self_connection", 2, 10),
                ("below_min_contacts", 1, 1),
                ("zero_sign", 1, 4)
            ]
        );
        assert_eq!(signed.graph.row_ptr(), [0, 2, 3, 3, 3]);
        assert_eq!(signed.graph.targets(), [1, 2, 0]);
        assert_eq!(signed.graph.counts(), [2, 5, -7]);
        assert!(balanced(&signed.account));
        // Outgoing tallies ignore the sign rule, so the zero-sign neuron shows its loss.
        assert_eq!(
            signed.outgoing[2],
            Tally {
                edges: 1,
                contacts: 4
            }
        );
        assert_eq!(signed.outgoing[3], Tally::default());
    }

    #[test]
    fn refuses_a_count_that_does_not_fit_16_bits() {
        let raw = collect(&[(0, 1, 32_767), (1, 0, 32_768)]).unwrap();
        let result = raw.apply(&policy(1, true), &[E, M, E, E], raw.tally(), Vec::new());
        assert_eq!(
            result.err(),
            Some(EdgeError::CountTooLarge {
                source: 1,
                target: 0,
                contacts: 32_768
            })
        );
    }

    #[test]
    fn published_sign_rule_uses_the_same_path() {
        let raw = collect(&[(0, 1, 3)]).unwrap();
        let policy = GraphPolicy {
            sign: SignRule::Published,
            ..GraphPolicy::flywire()
        };
        let signed = raw
            .apply(&policy, &[I, NONE, NONE, NONE], raw.tally(), Vec::new())
            .unwrap();
        assert_eq!(signed.graph.counts(), [-3]);
    }
}
