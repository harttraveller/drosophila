//! A fly's external input: what reaches its neurons from outside the network.
//!
//! An input event adds the model's input weight to a neuron's voltage, which is
//! enough to make a resting neuron fire. Events come from two sources that can be
//! mixed freely:
//!
//! - a **rate** per neuron, in events per second. At each step the neuron receives
//!   an event with probability `rate * dt`, decided by the fly's random numbers;
//! - a **list** of (step, neuron) pairs, for tests against other simulators and for
//!   replaying a recorded run exactly.

use std::collections::VecDeque;

use super::KernelError;
use super::model::Model;
use super::rng::{self, Stream};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rate {
    neuron: u32,
    hz: f64,
    /// The probability of an event at one step, as [`rng::chance`] holds it.
    chance: u64,
    /// The fixed part of this neuron's random draws.
    key: u64,
}

/// The rates and the pending events of one fly.
#[derive(Debug, Clone, Default)]
pub(crate) struct Input {
    /// Neurons with a rate above zero, ascending by neuron.
    rates: Vec<Rate>,
    /// Events not yet delivered, ascending by (step, neuron), without repeats.
    events: VecDeque<(u32, u32)>,
}

impl Input {
    pub(crate) fn set_rate(
        &mut self,
        model: &Model,
        seed: u64,
        neuron: u32,
        hz: f64,
    ) -> Result<(), KernelError> {
        // A rate may exceed the maximum by rounding error in `rate * dt` only.
        let probability = hz * model.dt / 1000.0;
        if !(0.0..=1.0 + 1e-9).contains(&probability) {
            return Err(KernelError::Rate {
                neuron,
                hz,
                max: model.max_rate(),
            });
        }
        let found = self.rates.binary_search_by_key(&neuron, |rate| rate.neuron);
        let rate = Rate {
            neuron,
            hz,
            chance: rng::chance(probability),
            key: rng::key(seed, Stream::Input, neuron),
        };
        match (found, hz > 0.0) {
            (Ok(index), true) => self.rates[index] = rate,
            (Ok(index), false) => {
                self.rates.remove(index);
            }
            (Err(index), true) => self.rates.insert(index, rate),
            (Err(_), false) => {}
        }
        Ok(())
    }

    pub(crate) fn rate(&self, neuron: u32) -> f64 {
        self.rates
            .binary_search_by_key(&neuron, |rate| rate.neuron)
            .map_or(0.0, |index| self.rates[index].hz)
    }

    /// Every neuron with a rate above zero, ascending, with its rate.
    pub(crate) fn rates(&self) -> impl Iterator<Item = (u32, f64)> + '_ {
        self.rates.iter().map(|rate| (rate.neuron, rate.hz))
    }

    pub(crate) fn clear_rates(&mut self) {
        self.rates.clear();
    }

    /// Recomputes the random keys after the fly's seed changed.
    pub(crate) fn reseed(&mut self, seed: u64) {
        for rate in &mut self.rates {
            rate.key = rng::key(seed, Stream::Input, rate.neuron);
        }
    }

    /// Adds events to the list. They must be in ascending order of (step, neuron)
    /// without repeats, and none may be earlier than `now` or than an event
    /// already listed.
    pub(crate) fn add_events(
        &mut self,
        now: u32,
        neurons: usize,
        events: &[(u64, u32)],
    ) -> Result<(), KernelError> {
        let mut last = self.events.back().copied();
        let mut checked = Vec::with_capacity(events.len());
        for &(step, neuron) in events {
            if neuron as usize >= neurons {
                return Err(KernelError::NeuronOutOfRange { neuron, neurons });
            }
            let step = u32::try_from(step).map_err(|_| KernelError::StepLimit)?;
            if step < now {
                return Err(KernelError::Event(format!(
                    "an event at step {step} is in the past; the fly is at step {now}"
                )));
            }
            if last.is_some_and(|last| (step, neuron) <= last) {
                return Err(KernelError::Event(format!(
                    "the event at step {step} for neuron {neuron} is out of order or repeated"
                )));
            }
            last = Some((step, neuron));
            checked.push((step, neuron));
        }
        self.events.extend(checked);
        Ok(())
    }

    /// The events not yet delivered, in order.
    pub(crate) fn events(&self) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.events.iter().copied()
    }

    pub(crate) fn clear_events(&mut self) {
        self.events.clear();
    }

    /// Appends to `out` every neuron that receives an event at this step. A neuron
    /// with both a listed event and a random one appears twice.
    pub(crate) fn collect(&mut self, step: u32, out: &mut Vec<u32>) {
        for rate in &self.rates {
            if rng::happens(rng::draw_keyed(rate.key, u64::from(step)), rate.chance) {
                out.push(rate.neuron);
            }
        }
        while let Some(&(at, neuron)) = self.events.front() {
            if at > step {
                break;
            }
            self.events.pop_front();
            out.push(neuron);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_are_kept_sorted_and_zero_removes() {
        let model = Model::shiu();
        let mut input = Input::default();
        for (neuron, hz) in [(5, 100.0), (2, 150.0), (9, 10_000.0)] {
            input.set_rate(&model, 1, neuron, hz).unwrap();
        }
        input.set_rate(&model, 1, 5, 200.0).unwrap();
        assert_eq!(
            input.rates().collect::<Vec<_>>(),
            [(2, 150.0), (5, 200.0), (9, 10_000.0)]
        );
        assert_eq!((input.rate(5), input.rate(6)), (200.0, 0.0));
        input.set_rate(&model, 1, 2, 0.0).unwrap();
        input.set_rate(&model, 1, 77, 0.0).unwrap();
        assert_eq!(input.rates().count(), 2);

        for bad in [-1.0, 10_001.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                input.set_rate(&model, 1, 3, bad),
                Err(KernelError::Rate { neuron: 3, .. })
            ));
        }
    }

    #[test]
    fn a_rate_of_one_event_per_step_fires_at_every_step() {
        let model = Model::shiu();
        let mut input = Input::default();
        input.set_rate(&model, 3, 4, model.max_rate()).unwrap();
        for step in 0..1000 {
            let mut out = Vec::new();
            input.collect(step, &mut out);
            assert_eq!(out, [4]);
        }
    }

    #[test]
    fn random_events_depend_on_the_seed_and_not_on_other_neurons() {
        let model = Model::shiu();
        let hits = |seed: u64, others: &[u32]| -> Vec<u32> {
            let mut input = Input::default();
            input.set_rate(&model, seed, 7, 150.0).unwrap();
            for &other in others {
                input.set_rate(&model, seed, other, 5000.0).unwrap();
            }
            let mut steps = Vec::new();
            for step in 0..20_000 {
                let mut out = Vec::new();
                input.collect(step, &mut out);
                if out.contains(&7) {
                    steps.push(step);
                }
            }
            steps
        };
        let alone = hits(1, &[]);
        assert_eq!(alone, hits(1, &[3, 8, 100]));
        assert_ne!(alone, hits(2, &[]));
        // 150 Hz for 2 s is 300 events on average, with a standard deviation of 17.
        assert!(alone.len().abs_diff(300) < 90, "{} events", alone.len());

        let mut input = Input::default();
        input.set_rate(&model, 1, 7, 150.0).unwrap();
        input.reseed(2);
        let mut reseeded = Vec::new();
        for step in 0..20_000 {
            let mut out = Vec::new();
            input.collect(step, &mut out);
            if !out.is_empty() {
                reseeded.push(step);
            }
        }
        assert_eq!(reseeded, hits(2, &[]));
    }

    #[test]
    fn listed_events_arrive_at_their_step_in_order() {
        let mut input = Input::default();
        input.add_events(0, 10, &[(2, 1), (2, 4), (5, 0)]).unwrap();
        input.add_events(0, 10, &[(5, 3), (9, 9)]).unwrap();
        let mut seen = Vec::new();
        for step in 0..10 {
            let mut out = Vec::new();
            input.collect(step, &mut out);
            seen.push(out);
        }
        assert_eq!(seen[2], [1, 4]);
        assert_eq!(seen[5], [0, 3]);
        assert_eq!(seen[9], [9]);
        assert_eq!(seen.iter().map(Vec::len).sum::<usize>(), 5);
        assert_eq!(input.events().count(), 0);
    }

    #[test]
    fn refuses_events_it_could_not_deliver_in_order() {
        let mut input = Input::default();
        input.add_events(3, 10, &[(3, 1), (4, 0)]).unwrap();
        let refused = |input: &mut Input, events: &[(u64, u32)]| {
            let before = input.events().count();
            let result = input.add_events(3, 10, events);
            assert_eq!(
                input.events().count(),
                before,
                "a refused list adds nothing"
            );
            result
        };
        assert!(matches!(
            refused(&mut input, &[(2, 1)]),
            Err(KernelError::Event(_))
        ));
        assert!(matches!(
            refused(&mut input, &[(4, 0)]),
            Err(KernelError::Event(_))
        ));
        assert!(matches!(
            refused(&mut input, &[(6, 2), (6, 1)]),
            Err(KernelError::Event(_))
        ));
        assert!(matches!(
            refused(&mut input, &[(6, 2), (6, 2)]),
            Err(KernelError::Event(_))
        ));
        assert!(matches!(
            refused(&mut input, &[(7, 10)]),
            Err(KernelError::NeuronOutOfRange { neuron: 10, .. })
        ));
        assert!(matches!(
            refused(&mut input, &[(1 << 40, 0)]),
            Err(KernelError::StepLimit)
        ));
        input.clear_events();
        assert_eq!(input.events().count(), 0);
    }
}
