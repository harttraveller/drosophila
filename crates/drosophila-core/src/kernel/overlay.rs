//! Per-fly changes to connection weights, held apart from the shared graph.
//!
//! The graph is read-only and shared by every fly. A fly whose weights differ
//! carries an overlay: for some ordered pairs of neurons, a number of contacts to
//! add to what the graph says. The pair need not be an edge of the graph, so an
//! overlay can also add a connection. Spike delivery adds the graph's row and then
//! the overlay's row for the same source. Contact counts are summed as integers,
//! so that is exactly a delivery over the changed weights.

use std::collections::BTreeMap;

use super::KernelError;
use super::graph::Graph;

/// A sparse set of weight changes for one fly.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Overlay {
    /// Per source neuron: targets ascending, each with the contacts to add. No
    /// entry is zero and no row is empty.
    rows: BTreeMap<u32, Vec<(u32, i32)>>,
    /// Bitset of sources present in `rows`, so `row(source)` skips the B-tree
    /// lookup in O(1) when a neuron has no weight override. Empty when `rows`
    /// is empty.
    has_row: Vec<u64>,
    /// The sum of the magnitudes of every entry.
    magnitude: u64,
}

/// The largest sum of contacts one neuron may receive in a step, so that the
/// integer accumulator cannot overflow.
const LIMIT: u64 = i32::MAX as u64;

impl Overlay {
    /// Whether the overlay changes nothing.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The number of pairs whose weight differs from the graph's.
    pub fn len(&self) -> usize {
        self.rows.values().map(Vec::len).sum()
    }

    /// The contacts the overlay adds for a pair: 0 if it does not change it.
    pub fn change(&self, source: u32, target: u32) -> i32 {
        self.rows
            .get(&source)
            .and_then(|row| {
                row.binary_search_by_key(&target, |&(other, _)| other)
                    .ok()
                    .map(|index| row[index].1)
            })
            .unwrap_or(0)
    }

    /// The signed contact count from `source` to `target` with the overlay applied.
    pub fn weight(&self, graph: &Graph, source: u32, target: u32) -> i32 {
        i32::from(graph.count(source, target)) + self.change(source, target)
    }

    /// Sets the signed contact count from `source` to `target` for this fly.
    /// Setting it to the graph's own value removes the change.
    pub fn set_weight(
        &mut self,
        graph: &Graph,
        source: u32,
        target: u32,
        contacts: i32,
    ) -> Result<(), KernelError> {
        let neurons = graph.neuron_count();
        for neuron in [source, target] {
            if neuron as usize >= neurons {
                return Err(KernelError::NeuronOutOfRange { neuron, neurons });
            }
        }
        let change = i64::from(contacts) - i64::from(graph.count(source, target));
        let before = u64::from(self.change(source, target).unsigned_abs());
        let magnitude = self.magnitude - before + change.unsigned_abs();
        if magnitude + graph.contact_count() > LIMIT {
            return Err(KernelError::Weight(format!(
                "a weight of {contacts} from {source} to {target} would let one neuron \
                 receive more than {LIMIT} contacts in a step"
            )));
        }
        self.magnitude = magnitude;
        let change = change as i32; // within range: the magnitude check passed

        let row = self.rows.entry(source).or_default();
        match (
            row.binary_search_by_key(&target, |&(other, _)| other),
            change,
        ) {
            (Ok(index), 0) => {
                row.remove(index);
            }
            (Ok(index), _) => row[index].1 = change,
            (Err(_), 0) => {}
            (Err(index), _) => row.insert(index, (target, change)),
        }
        if row.is_empty() {
            self.rows.remove(&source);
            let word = (source as usize) >> 6;
            if word < self.has_row.len() {
                self.has_row[word] &= !(1u64 << (source & 63));
                while self.has_row.last() == Some(&0) {
                    self.has_row.pop();
                }
            }
        } else {
            let word = (source as usize) >> 6;
            if word >= self.has_row.len() {
                self.has_row.resize(word + 1, 0);
            }
            self.has_row[word] |= 1u64 << (source & 63);
        }
        Ok(())
    }

    /// Removes every change.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// The changes on edges leaving a neuron: targets ascending.
    #[inline(always)]
    pub(crate) fn row(&self, source: u32) -> Option<&[(u32, i32)]> {
        let word = (source as usize) >> 6;
        if word >= self.has_row.len() || (self.has_row[word] & (1u64 << (source & 63))) == 0 {
            return None;
        }
        self.rows.get(&source).map(Vec::as_slice)
    }

    /// Every change as (source, target, contacts to add), in ascending order.
    pub fn entries(&self) -> impl Iterator<Item = (u32, u32, i32)> + '_ {
        self.rows.iter().flat_map(|(&source, row)| {
            row.iter()
                .map(move |&(target, change)| (source, target, change))
        })
    }

    /// Rebuilds an overlay from [`Overlay::entries`].
    pub(crate) fn from_entries(
        graph: &Graph,
        entries: impl Iterator<Item = (u32, u32, i32)>,
    ) -> Result<Self, KernelError> {
        let mut overlay = Self::default();
        for (source, target, change) in entries {
            let neurons = graph.neuron_count();
            for neuron in [source, target] {
                if neuron as usize >= neurons {
                    return Err(KernelError::NeuronOutOfRange { neuron, neurons });
                }
            }
            let contacts = i64::from(graph.count(source, target)) + i64::from(change);
            let contacts = i32::try_from(contacts).map_err(|_| {
                KernelError::Weight("a stored weight change is out of range".into())
            })?;
            overlay.set_weight(graph, source, target, contacts)?;
        }
        Ok(overlay)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph() -> Graph {
        // 0 -> 1 (5), 0 -> 2 (-3), 2 -> 0 (7)
        Graph::from_parts(vec![0, 2, 2, 3], vec![1, 2, 0], vec![5, -3, 7]).unwrap()
    }

    #[test]
    fn records_only_what_differs_from_the_graph() {
        let graph = graph();
        let mut overlay = Overlay::default();
        assert!(overlay.is_empty());
        assert_eq!(overlay.weight(&graph, 0, 1), 5);
        assert_eq!(overlay.weight(&graph, 1, 0), 0);

        overlay.set_weight(&graph, 0, 2, 4).unwrap(); // change an edge
        overlay.set_weight(&graph, 1, 0, -2).unwrap(); // add one
        overlay.set_weight(&graph, 0, 1, 0).unwrap(); // remove one
        overlay.set_weight(&graph, 2, 0, 7).unwrap(); // the graph's own value
        assert_eq!(overlay.len(), 3);
        assert_eq!(overlay.weight(&graph, 0, 2), 4);
        assert_eq!(overlay.weight(&graph, 1, 0), -2);
        assert_eq!(overlay.weight(&graph, 0, 1), 0);
        assert_eq!(overlay.row(0), Some(&[(1, -5), (2, 7)][..]));
        assert_eq!(overlay.row(2), None);
        assert_eq!(
            overlay.entries().collect::<Vec<_>>(),
            [(0, 1, -5), (0, 2, 7), (1, 0, -2)]
        );
        let rebuilt = Overlay::from_entries(&graph, overlay.entries()).unwrap();
        assert_eq!(rebuilt, overlay);

        // Putting every weight back leaves nothing behind.
        overlay.set_weight(&graph, 0, 2, -3).unwrap();
        overlay.set_weight(&graph, 1, 0, 0).unwrap();
        overlay.set_weight(&graph, 0, 1, 5).unwrap();
        assert!(overlay.is_empty());
        assert_eq!(overlay, Overlay::default());
    }

    #[test]
    fn refuses_what_it_cannot_hold() {
        let graph = graph();
        let mut overlay = Overlay::default();
        assert!(matches!(
            overlay.set_weight(&graph, 3, 0, 1),
            Err(KernelError::NeuronOutOfRange { neuron: 3, .. })
        ));
        assert!(matches!(
            overlay.set_weight(&graph, 0, 1, i32::MAX),
            Err(KernelError::Weight(_))
        ));
        assert!(overlay.is_empty());
        overlay.set_weight(&graph, 0, 1, 1_000_000_000).unwrap();
        assert!(overlay.set_weight(&graph, 0, 2, -1_200_000_000).is_err());
        overlay.set_weight(&graph, 0, 1, 5).unwrap();
        overlay.set_weight(&graph, 0, 2, -1_200_000_000).unwrap();
    }
}
