//! The connectome in memory: a directed graph stored by source neuron.

use std::fmt;

/// A directed graph of neurons in compressed sparse row form.
///
/// Neuron `i` sends to `targets[row_ptr[i]..row_ptr[i + 1]]`, and `counts` holds the
/// signed number of synaptic contacts of each of those edges: positive excites,
/// negative inhibits. Within a row the targets are strictly ascending, so a pair of
/// neurons has at most one edge and the arrays are a canonical form of the graph.
///
/// A `Graph` is read-only once built, so one copy can be shared by many flies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Graph {
    row_ptr: Vec<u32>,
    targets: Vec<u32>,
    counts: Vec<i16>,
    /// The sum of the magnitudes of `counts`, which follows from them.
    contacts: u64,
}

/// Why a set of arrays is not a valid [`Graph`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    /// `row_ptr` is empty; it needs one entry more than there are neurons.
    NoRowPointer,
    /// `row_ptr` does not start at zero.
    FirstOffset { found: u32 },
    /// `row_ptr` decreases at this neuron.
    DecreasingOffset { neuron: usize },
    /// `row_ptr` ends somewhere other than the number of edges.
    LastOffset { found: u32, edges: usize },
    /// `targets` and `counts` differ in length.
    LengthMismatch { targets: usize, counts: usize },
    /// More neurons or edges than a 32-bit index can address.
    TooLarge { neurons: usize, edges: usize },
    /// An edge points at a neuron that does not exist.
    TargetOutOfRange { edge: usize, target: u32 },
    /// A row's targets are not strictly ascending (unsorted, or a repeated pair).
    UnsortedRow { neuron: usize, edge: usize },
    /// An edge has a contact count of zero.
    ZeroCount { edge: usize },
}

impl fmt::Display for GraphError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoRowPointer => write!(f, "row pointer array is empty"),
            Self::FirstOffset { found } => {
                write!(f, "row pointer array starts at {found}, not 0")
            }
            Self::DecreasingOffset { neuron } => {
                write!(f, "row pointer array decreases at neuron {neuron}")
            }
            Self::LastOffset { found, edges } => {
                write!(
                    f,
                    "row pointer array ends at {found} but there are {edges} edges"
                )
            }
            Self::LengthMismatch { targets, counts } => {
                write!(f, "{targets} targets but {counts} counts")
            }
            Self::TooLarge { neurons, edges } => {
                write!(
                    f,
                    "{neurons} neurons and {edges} edges do not fit 32-bit indices"
                )
            }
            Self::TargetOutOfRange { edge, target } => {
                write!(
                    f,
                    "edge {edge} points at neuron {target}, which does not exist"
                )
            }
            Self::UnsortedRow { neuron, edge } => write!(
                f,
                "targets of neuron {neuron} are not strictly ascending at edge {edge}"
            ),
            Self::ZeroCount { edge } => write!(f, "edge {edge} has a contact count of zero"),
        }
    }
}

impl std::error::Error for GraphError {}

impl Graph {
    /// Builds a graph from its three arrays, checking every invariant.
    ///
    /// The check is one pass over the edges, about 30 ms for the full MaleCNS graph.
    pub fn from_parts(
        row_ptr: Vec<u32>,
        targets: Vec<u32>,
        counts: Vec<i16>,
    ) -> Result<Self, GraphError> {
        let Some(&first) = row_ptr.first() else {
            return Err(GraphError::NoRowPointer);
        };
        let neurons = row_ptr.len() - 1;
        let edges = targets.len();
        if counts.len() != edges {
            return Err(GraphError::LengthMismatch {
                targets: edges,
                counts: counts.len(),
            });
        }
        if u32::try_from(neurons).is_err() || u32::try_from(edges).is_err() {
            return Err(GraphError::TooLarge { neurons, edges });
        }
        if first != 0 {
            return Err(GraphError::FirstOffset { found: first });
        }
        let last = row_ptr[neurons];
        if last as usize != edges {
            return Err(GraphError::LastOffset { found: last, edges });
        }
        // Offsets must be checked before they are used to slice the edge arrays.
        if let Some(neuron) = row_ptr.windows(2).position(|pair| pair[0] > pair[1]) {
            return Err(GraphError::DecreasingOffset { neuron });
        }
        for neuron in 0..neurons {
            let start = row_ptr[neuron] as usize;
            let end = row_ptr[neuron + 1] as usize;
            let row = &targets[start..end];
            if let Some(offset) = row.iter().position(|&target| target as usize >= neurons) {
                return Err(GraphError::TargetOutOfRange {
                    edge: start + offset,
                    target: row[offset],
                });
            }
            if let Some(offset) = row.windows(2).position(|pair| pair[0] >= pair[1]) {
                return Err(GraphError::UnsortedRow {
                    neuron,
                    edge: start + offset + 1,
                });
            }
        }
        if let Some(edge) = counts.iter().position(|&count| count == 0) {
            return Err(GraphError::ZeroCount { edge });
        }
        let contacts = counts
            .iter()
            .map(|&count| u64::from(count.unsigned_abs()))
            .sum();
        Ok(Self {
            row_ptr,
            targets,
            counts,
            contacts,
        })
    }

    /// The number of neurons.
    pub fn neuron_count(&self) -> usize {
        self.row_ptr.len() - 1
    }

    /// The number of edges (connected ordered pairs of neurons).
    pub fn edge_count(&self) -> usize {
        self.targets.len()
    }

    /// The number of synaptic contacts: the sum of the magnitudes of all counts.
    pub fn contact_count(&self) -> u64 {
        self.contacts
    }

    /// Offsets into `targets` and `counts`, one per neuron plus a final entry.
    pub fn row_ptr(&self) -> &[u32] {
        &self.row_ptr
    }

    /// The target neuron of every edge, grouped by source neuron.
    pub fn targets(&self) -> &[u32] {
        &self.targets
    }

    /// The signed contact count of every edge, in the order of `targets`.
    pub fn counts(&self) -> &[i16] {
        &self.counts
    }

    /// The targets and signed counts of the edges leaving `source`.
    ///
    /// # Panics
    ///
    /// Panics if `source` is not a neuron of this graph.
    pub fn out_edges(&self, source: u32) -> (&[u32], &[i16]) {
        let start = self.row_ptr[source as usize] as usize;
        let end = self.row_ptr[source as usize + 1] as usize;
        (&self.targets[start..end], &self.counts[start..end])
    }

    /// The signed contact count of the edge from `source` to `target`, or 0 if the
    /// graph has no such edge.
    ///
    /// # Panics
    ///
    /// Panics if `source` is not a neuron of this graph.
    pub fn count(&self, source: u32, target: u32) -> i16 {
        let (targets, counts) = self.out_edges(source);
        targets
            .binary_search(&target)
            .map_or(0, |index| counts[index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> Graph {
        // 0 -> 1 (+3), 0 -> 2 (-1), 2 -> 0 (+7), 2 -> 2 (-2)
        Graph::from_parts(vec![0, 2, 2, 4], vec![1, 2, 0, 2], vec![3, -1, 7, -2]).unwrap()
    }

    #[test]
    fn reads_back_what_was_stored() {
        let graph = small();
        assert_eq!(graph.neuron_count(), 3);
        assert_eq!(graph.edge_count(), 4);
        assert_eq!(graph.contact_count(), 13);
        assert_eq!(graph.out_edges(0), (&[1, 2][..], &[3, -1][..]));
        assert_eq!(graph.out_edges(1), (&[][..], &[][..]));
        assert_eq!(graph.out_edges(2), (&[0, 2][..], &[7, -2][..]));
    }

    #[test]
    fn accepts_a_graph_with_no_neurons() {
        let graph = Graph::from_parts(vec![0], vec![], vec![]).unwrap();
        assert_eq!(graph.neuron_count(), 0);
        assert_eq!(graph.edge_count(), 0);
    }

    /// Row pointers, targets and counts, and the error they must produce.
    type Broken = (Vec<u32>, Vec<u32>, Vec<i16>, GraphError);

    #[test]
    fn refuses_each_broken_invariant() {
        let cases: Vec<Broken> = vec![
            (vec![], vec![], vec![], GraphError::NoRowPointer),
            (
                vec![1, 1],
                vec![0],
                vec![1],
                GraphError::FirstOffset { found: 1 },
            ),
            (
                vec![0, 2, 1, 2],
                vec![1, 2],
                vec![1, 1],
                GraphError::DecreasingOffset { neuron: 1 },
            ),
            (
                vec![0, 1],
                vec![0, 0],
                vec![1, 1],
                GraphError::LastOffset { found: 1, edges: 2 },
            ),
            (
                vec![0, 1],
                vec![0],
                vec![],
                GraphError::LengthMismatch {
                    targets: 1,
                    counts: 0,
                },
            ),
            (
                vec![0, 1],
                vec![1],
                vec![1],
                GraphError::TargetOutOfRange { edge: 0, target: 1 },
            ),
            (
                vec![0, 2, 2],
                vec![1, 0],
                vec![1, 1],
                GraphError::UnsortedRow { neuron: 0, edge: 1 },
            ),
            (
                vec![0, 2, 2],
                vec![1, 1],
                vec![1, 1],
                GraphError::UnsortedRow { neuron: 0, edge: 1 },
            ),
            (
                vec![0, 1],
                vec![0],
                vec![0],
                GraphError::ZeroCount { edge: 0 },
            ),
        ];
        for (row_ptr, targets, counts, expected) in cases {
            assert_eq!(Graph::from_parts(row_ptr, targets, counts), Err(expected));
        }
    }
}
