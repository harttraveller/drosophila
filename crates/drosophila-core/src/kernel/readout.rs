//! What a fly reports about its spikes: counts per group of neurons, counts per
//! neuron, and the spikes themselves.
//!
//! Reading out never touches the simulation: it uses no random numbers and changes
//! no state the step reads, so a run gives the same result with any of this on or
//! off.

use std::sync::Arc;

use super::KernelError;

/// Named sets of neurons whose spikes are counted together. A neuron may belong to
/// any number of groups. Shared by every fly that counts the same groups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Groups {
    /// Neuron `i` belongs to the groups `members[starts[i]..starts[i + 1]]`.
    starts: Vec<u32>,
    members: Vec<u32>,
    count: usize,
}

impl Groups {
    /// Builds the groups from the neurons of each. `groups[k]` lists the neurons of
    /// group `k`; a neuron listed twice in one group is counted once.
    pub fn new(neurons: usize, groups: &[Vec<u32>]) -> Result<Self, KernelError> {
        if u32::try_from(groups.len()).is_err() {
            return Err(KernelError::Groups(
                "more groups than fit 32 bits".to_owned(),
            ));
        }
        let mut pairs: Vec<(u32, u32)> = Vec::new();
        for (group, list) in groups.iter().enumerate() {
            for &neuron in list {
                if neuron as usize >= neurons {
                    return Err(KernelError::NeuronOutOfRange { neuron, neurons });
                }
                pairs.push((neuron, group as u32));
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        if u32::try_from(pairs.len()).is_err() {
            return Err(KernelError::Groups(
                "more memberships than fit 32 bits".to_owned(),
            ));
        }
        let mut starts = vec![0u32; neurons + 1];
        for &(neuron, _) in &pairs {
            starts[neuron as usize + 1] += 1;
        }
        for neuron in 0..neurons {
            starts[neuron + 1] += starts[neuron];
        }
        Ok(Self {
            starts,
            members: pairs.into_iter().map(|(_, group)| group).collect(),
            count: groups.len(),
        })
    }

    /// The number of groups.
    pub fn len(&self) -> usize {
        self.count
    }

    /// Whether there are no groups.
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// The number of neurons the groups are defined over.
    pub fn neuron_count(&self) -> usize {
        self.starts.len() - 1
    }

    fn of(&self, neuron: u32) -> &[u32] {
        let start = self.starts[neuron as usize] as usize;
        let end = self.starts[neuron as usize + 1] as usize;
        &self.members[start..end]
    }
}

/// The spikes of a run, in the order they happened: ascending by step, and by
/// neuron within a step.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Events {
    pub steps: Vec<u32>,
    pub neurons: Vec<u32>,
}

impl Events {
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

/// One fly's spike counters and spike log.
#[derive(Debug, Clone, Default)]
pub struct Readout {
    total: u64,
    groups: Option<Arc<Groups>>,
    group_counts: Vec<u64>,
    neuron_counts: Option<Vec<u32>>,
    events: Option<(usize, Events)>,
}

impl Readout {
    /// The number of spikes since the fly was made or the counters last cleared.
    pub fn total(&self) -> u64 {
        self.total
    }

    /// Starts counting spikes per group, from zero. `None` stops.
    pub fn set_groups(&mut self, groups: Option<Arc<Groups>>) {
        self.group_counts = vec![0; groups.as_ref().map_or(0, |groups| groups.len())];
        self.groups = groups;
    }

    /// The groups being counted, if any.
    pub fn groups(&self) -> Option<&Arc<Groups>> {
        self.groups.as_ref()
    }

    /// Spikes per group since the counters were last cleared: one entry per group.
    /// A spike of a neuron in two groups counts in both.
    pub fn group_counts(&self) -> &[u64] {
        &self.group_counts
    }

    /// Starts or stops counting spikes per neuron. Starting clears the counts.
    pub fn count_neurons(&mut self, neurons: Option<usize>) {
        self.neuron_counts = neurons.map(|neurons| vec![0; neurons]);
    }

    /// Spikes per neuron since the counters were last cleared, if they are counted.
    pub fn neuron_counts(&self) -> Option<&[u32]> {
        self.neuron_counts.as_deref()
    }

    /// Sets every counter to zero. The spike log is left alone.
    pub fn clear_counts(&mut self) {
        self.total = 0;
        self.group_counts.fill(0);
        if let Some(counts) = &mut self.neuron_counts {
            counts.fill(0);
        }
    }

    /// Starts logging every spike, or stops with `None`. Starting empties the log.
    ///
    /// `limit` is how many spikes the log holds before the fly refuses to go on:
    /// `advance` then stops at a step boundary with [`KernelError::EventLogFull`],
    /// and continues once the log has been taken. A step is never logged in part,
    /// so the log can end up to one step's spikes above the limit. Nothing is ever
    /// dropped.
    pub fn log_events(&mut self, limit: Option<usize>) {
        self.events = limit.map(|limit| (limit, Events::default()));
    }

    /// The spikes logged so far, if logging is on.
    pub fn events(&self) -> Option<&Events> {
        self.events.as_ref().map(|(_, events)| events)
    }

    /// Hands over the spikes logged so far and empties the log.
    pub fn take_events(&mut self) -> Events {
        self.events
            .as_mut()
            .map(|(_, events)| std::mem::take(events))
            .unwrap_or_default()
    }

    /// The log's limit if the log has reached it.
    pub(crate) fn full(&self) -> Option<usize> {
        self.events
            .as_ref()
            .filter(|(limit, events)| events.len() >= *limit)
            .map(|(limit, _)| *limit)
    }

    pub(crate) fn record(&mut self, step: u32, neuron: u32) {
        self.total += 1;
        if let Some(groups) = &self.groups {
            for &group in groups.of(neuron) {
                self.group_counts[group as usize] += 1;
            }
        }
        if let Some(counts) = &mut self.neuron_counts {
            counts[neuron as usize] = counts[neuron as usize].saturating_add(1);
        }
        if let Some((_, events)) = &mut self.events {
            events.steps.push(step);
            events.neurons.push(neuron);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_neuron_counts_in_every_group_it_belongs_to() {
        let groups = Groups::new(5, &[vec![0, 1], vec![], vec![1, 4, 4]]).unwrap();
        assert_eq!((groups.len(), groups.neuron_count()), (3, 5));
        assert_eq!(groups.of(1), [0, 2]);
        assert_eq!(groups.of(3), [] as [u32; 0]);
        assert_eq!(groups.of(4), [2]);

        let mut readout = Readout::default();
        readout.set_groups(Some(Arc::new(groups)));
        readout.count_neurons(Some(5));
        for neuron in [1, 1, 4, 3] {
            readout.record(9, neuron);
        }
        assert_eq!(readout.total(), 4);
        assert_eq!(readout.group_counts(), [2, 0, 3]);
        assert_eq!(readout.neuron_counts(), Some(&[0, 2, 0, 1, 1][..]));
        readout.clear_counts();
        assert_eq!(readout.total(), 0);
        assert_eq!(readout.group_counts(), [0, 0, 0]);
    }

    #[test]
    fn refuses_a_group_with_a_neuron_that_does_not_exist() {
        assert!(matches!(
            Groups::new(3, &[vec![0], vec![3]]),
            Err(KernelError::NeuronOutOfRange {
                neuron: 3,
                neurons: 3
            })
        ));
    }

    #[test]
    fn the_log_reports_when_it_is_full_and_loses_nothing() {
        let mut readout = Readout::default();
        assert_eq!(readout.full(), None);
        readout.record(0, 1); // not logged: logging is off
        readout.log_events(Some(2));
        readout.record(1, 5);
        assert_eq!(readout.full(), None);
        readout.record(1, 6);
        readout.record(1, 7); // the same step may run over
        assert_eq!(readout.full(), Some(2));
        let events = readout.take_events();
        assert_eq!(
            (events.steps, events.neurons),
            (vec![1, 1, 1], vec![5, 6, 7])
        );
        assert_eq!(readout.full(), None);
        assert!(readout.events().unwrap().is_empty());
        assert_eq!(readout.total(), 4);
    }
}
