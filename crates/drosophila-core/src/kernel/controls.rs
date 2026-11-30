//! Control graphs: a real graph with one of its properties destroyed, to find out
//! whether a result depends on that property.
//!
//! Each keeps everything else the same, so that a difference between the real
//! graph and the control can be put down to the one thing that was changed. All
//! are decided by a seed and nothing else.

use std::collections::HashSet;

use super::graph::Graph;
use super::rng::{self, Stream};

/// A stream of reproducible numbers for one shuffle.
struct Shuffler {
    seed: u64,
    drawn: u64,
}

impl Shuffler {
    fn new(seed: u64) -> Self {
        Self { seed, drawn: 0 }
    }

    /// A whole number below `limit`, which must not be zero.
    fn below(&mut self, limit: usize) -> usize {
        self.drawn += 1;
        let draw = rng::draw(self.seed, Stream::Control, 0, self.drawn);
        ((u128::from(draw) * limit as u128) >> 64) as usize
    }

    /// Puts a list in random order (Fisher and Yates).
    fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            items.swap(last, self.below(last + 1));
        }
    }
}

impl Graph {
    /// The same neurons with no connections at all. Whatever still happens under
    /// the same input does not come from the wiring.
    pub fn without_edges(&self) -> Self {
        Self::from_parts(vec![0; self.neuron_count() + 1], Vec::new(), Vec::new())
            .expect("a graph without edges is valid")
    }

    /// The same edges with their contact counts dealt out again at random. Each
    /// neuron keeps its targets and the sign of its output; which connection is
    /// strong and which is weak is lost.
    pub fn weights_shuffled(&self, seed: u64) -> Self {
        let mut sizes: Vec<i16> = self
            .counts()
            .iter()
            .map(|count| count.saturating_abs())
            .collect();
        Shuffler::new(seed).shuffle(&mut sizes);
        let counts = self
            .counts()
            .iter()
            .zip(sizes)
            .map(|(count, size)| count.signum() * size)
            .collect();
        Self::from_parts(self.row_ptr().to_vec(), self.targets().to_vec(), counts)
            .expect("the same edges with other sizes are a valid graph")
    }

    /// The same edges and sizes, with the signs of the neurons that have outputs
    /// dealt out again among those neurons. The numbers of exciting and inhibiting
    /// neurons are kept; which neuron is which is lost.
    pub fn signs_shuffled(&self, seed: u64) -> Self {
        let neurons = self.neuron_count() as u32;
        let speaking: Vec<u32> = (0..neurons)
            .filter(|&neuron| !self.out_edges(neuron).0.is_empty())
            .collect();
        let mut signs: Vec<i16> = speaking
            .iter()
            .map(|&neuron| self.out_edges(neuron).1[0].signum())
            .collect();
        Shuffler::new(seed).shuffle(&mut signs);
        let mut counts = self.counts().to_vec();
        for (&neuron, sign) in speaking.iter().zip(signs) {
            let row = self.row_ptr()[neuron as usize] as usize
                ..self.row_ptr()[neuron as usize + 1] as usize;
            for count in &mut counts[row] {
                *count = sign * count.saturating_abs();
            }
        }
        Self::from_parts(self.row_ptr().to_vec(), self.targets().to_vec(), counts)
            .expect("the same edges with other signs are a valid graph")
    }

    /// The same neurons with the same numbers of outgoing and incoming edges each,
    /// connected at random. Every neuron keeps the sizes and the sign of its
    /// outgoing edges; who it reaches is lost.
    ///
    /// The targets of all edges are dealt out again, which keeps every neuron's
    /// number of inputs, and pairs that came out connected twice are then repaired
    /// by exchanging targets with other edges. A neuron may end up connected to
    /// itself, as some are in the real graph.
    pub fn rewired(&self, seed: u64) -> Self {
        let neurons = self.neuron_count();
        let row_ptr = self.row_ptr();
        let mut shuffler = Shuffler::new(seed);
        let mut targets = self.targets().to_vec();
        let edges = targets.len();
        let row_of = |neuron: usize| row_ptr[neuron] as usize..row_ptr[neuron + 1] as usize;
        // The source of each edge, to find the row an exchange partner is in.
        let mut source_of = vec![0u32; edges];
        for neuron in 0..neurons {
            source_of[row_of(neuron)].fill(neuron as u32);
        }

        // A single shuffle can land in a configuration where no two-edge swap
        // removes a repeat (for example a dense three-neuron graph). Bound the
        // retries per repeat and restart with a fresh shuffle when stuck.
        let retry_limit = edges.saturating_mul(16).max(64);
        let mut seen: HashSet<u32> = HashSet::new();
        let mut repaired = false;
        for _attempt in 0..64 {
            shuffler.shuffle(&mut targets);
            let mut stuck = false;
            'rows: for neuron in 0..neurons {
                seen.clear();
                for edge in row_of(neuron) {
                    let mut retries = 0usize;
                    while !seen.insert(targets[edge]) {
                        if retries >= retry_limit {
                            stuck = true;
                            break 'rows;
                        }
                        retries += 1;
                        // This target is already in the row. Exchange it with the target
                        // of a random edge elsewhere, if that leaves both rows without
                        // a repeat; otherwise try another.
                        let other = shuffler.below(edges);
                        let other_row = row_of(source_of[other] as usize);
                        let (mine, theirs) = (targets[edge], targets[other]);
                        let fits_here = !targets[row_of(neuron)].contains(&theirs);
                        let fits_there = other_row.start != row_of(neuron).start
                            && !targets[other_row].contains(&mine);
                        if fits_here && fits_there {
                            targets.swap(edge, other);
                        }
                    }
                }
            }
            if !stuck {
                repaired = true;
                break;
            }
        }
        if !repaired {
            // Only reachable when the degree sequence has almost no simple
            // realisations (such as a complete graph); keep the valid input.
            targets.copy_from_slice(self.targets());
        }

        // Put each row in ascending order of target, each count staying with its edge.
        let mut counts = self.counts().to_vec();
        let mut row: Vec<(u32, i16)> = Vec::new();
        for neuron in 0..neurons {
            row.clear();
            row.extend(row_of(neuron).map(|edge| (targets[edge], counts[edge])));
            row.sort_unstable_by_key(|&(target, _)| target);
            for (edge, &(target, count)) in row_of(neuron).zip(&row) {
                targets[edge] = target;
                counts[edge] = count;
            }
        }
        Self::from_parts(row_ptr.to_vec(), targets, counts)
            .expect("rows without repeats in ascending order are a valid graph")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 60 neurons; neuron `n` sends to the next `n % 7 + 3` neurons, with sizes that
    /// differ, and every third neuron inhibits. Neuron 59 sends nothing.
    fn sample() -> Graph {
        let mut row_ptr = vec![0u32];
        let (mut targets, mut counts) = (Vec::new(), Vec::new());
        for neuron in 0..60u32 {
            let degree = if neuron == 59 { 0 } else { neuron % 7 + 3 };
            let mut row: Vec<u32> = (1..=degree).map(|step| (neuron + step * 3) % 60).collect();
            row.sort_unstable();
            for (index, &target) in row.iter().enumerate() {
                let size = (neuron as i16 + 1) * 3 + index as i16;
                targets.push(target);
                counts.push(if neuron % 3 == 0 { -size } else { size });
            }
            row_ptr.push(targets.len() as u32);
        }
        Graph::from_parts(row_ptr, targets, counts).unwrap()
    }

    fn in_degrees(graph: &Graph) -> Vec<u32> {
        let mut degrees = vec![0; graph.neuron_count()];
        for &target in graph.targets() {
            degrees[target as usize] += 1;
        }
        degrees
    }

    fn sorted(mut values: Vec<i16>) -> Vec<i16> {
        values.sort_unstable();
        values
    }

    #[test]
    fn removing_edges_keeps_the_neurons() {
        let bare = sample().without_edges();
        assert_eq!((bare.neuron_count(), bare.edge_count()), (60, 0));
    }

    #[test]
    fn shuffled_weights_keep_edges_signs_and_the_sizes_overall() {
        let real = sample();
        let shuffled = real.weights_shuffled(1);
        assert_eq!(shuffled.row_ptr(), real.row_ptr());
        assert_eq!(shuffled.targets(), real.targets());
        assert_ne!(shuffled.counts(), real.counts());
        assert_eq!(shuffled.contact_count(), real.contact_count());
        let sizes = |graph: &Graph| sorted(graph.counts().iter().map(|c| c.abs()).collect());
        assert_eq!(sizes(&shuffled), sizes(&real));
        let signs = |graph: &Graph| {
            graph
                .counts()
                .iter()
                .map(|c| c.signum())
                .collect::<Vec<_>>()
        };
        assert_eq!(signs(&shuffled), signs(&real));
        assert_eq!(real.weights_shuffled(1), shuffled, "the seed decides it");
        assert_ne!(real.weights_shuffled(2), shuffled);
    }

    #[test]
    fn shuffled_signs_keep_everything_but_which_neuron_inhibits() {
        let real = sample();
        let shuffled = real.signs_shuffled(1);
        assert_eq!(shuffled.targets(), real.targets());
        let sizes = |graph: &Graph| graph.counts().iter().map(|c| c.abs()).collect::<Vec<_>>();
        assert_eq!(sizes(&shuffled), sizes(&real));
        // Every neuron still has one sign, and as many neurons inhibit as before.
        let sign_of = |graph: &Graph| -> Vec<i16> {
            (0..59u32)
                .map(|neuron| {
                    let (_, counts) = graph.out_edges(neuron);
                    assert!(counts.iter().all(|c| c.signum() == counts[0].signum()));
                    counts[0].signum()
                })
                .collect()
        };
        assert_ne!(sign_of(&shuffled), sign_of(&real));
        assert_eq!(sorted(sign_of(&shuffled)), sorted(sign_of(&real)));
        assert_eq!(real.signs_shuffled(1), shuffled);
        assert_ne!(real.signs_shuffled(2), shuffled);
    }

    #[test]
    fn rewiring_keeps_every_degree_and_every_neurons_own_weights() {
        let real = sample();
        for seed in 0..20 {
            let rewired = real.rewired(seed);
            // `from_parts` has already refused a pair connected twice.
            assert_eq!(rewired.row_ptr(), real.row_ptr(), "out-degrees");
            assert_eq!(in_degrees(&rewired), in_degrees(&real), "in-degrees");
            for neuron in 0..60u32 {
                assert_eq!(
                    sorted(rewired.out_edges(neuron).1.to_vec()),
                    sorted(real.out_edges(neuron).1.to_vec()),
                    "neuron {neuron} keeps its sizes and sign"
                );
            }
            assert_ne!(rewired.targets(), real.targets());
            assert_eq!(real.rewired(seed), rewired, "the seed decides it");
        }
        assert_ne!(real.rewired(0), real.rewired(1));
        // Most connections are new ones.
        let rewired = real.rewired(3);
        let kept = (0..60u32)
            .flat_map(|n| rewired.out_edges(n).0.iter().map(move |&t| (n, t)))
            .filter(|&(source, target)| real.count(source, target) != 0)
            .count();
        assert!(
            kept < real.edge_count() / 2,
            "{kept} of {} edges kept",
            real.edge_count()
        );
    }

    #[test]
    fn rewiring_copes_with_a_neuron_that_reaches_almost_everyone() {
        // 12 neurons; neuron 0 sends to all others, so its row has no room to spare.
        let mut row_ptr = vec![0u32, 11];
        let mut targets: Vec<u32> = (1..12).collect();
        for neuron in 1..12u32 {
            targets.push((neuron + 1) % 12);
            targets.push((neuron + 5) % 12);
            let last = targets.len();
            targets[last - 2..].sort_unstable();
            row_ptr.push(targets.len() as u32);
        }
        let counts = vec![2i16; targets.len()];
        let real = Graph::from_parts(row_ptr, targets, counts).unwrap();
        for seed in 0..30 {
            let rewired = real.rewired(seed);
            assert_eq!(in_degrees(&rewired), in_degrees(&real));
            assert_eq!(rewired.out_edges(0).0.len(), 11);
        }
    }

    #[test]
    fn rewiring_terminates_on_dense_and_complete_graphs() {
        // 3-neuron dense graph where a bad initial shuffle has no valid 2-edge swap.
        let dense = Graph::from_parts(
            vec![0, 3, 5, 6],
            vec![0, 1, 2, 0, 1, 0],
            vec![1, 2, 3, 4, 5, 6],
        )
        .unwrap();
        for seed in 0..50 {
            let rewired = dense.rewired(seed);
            assert_eq!(rewired.row_ptr(), dense.row_ptr());
            assert_eq!(in_degrees(&rewired), in_degrees(&dense));
        }
        // Complete 3-neuron graph (only one simple realization exists).
        let complete = Graph::from_parts(
            vec![0, 3, 6, 9],
            vec![0, 1, 2, 0, 1, 2, 0, 1, 2],
            vec![1; 9],
        )
        .unwrap();
        let rewired = complete.rewired(0);
        assert_eq!(in_degrees(&rewired), in_degrees(&complete));
    }
}
