//! A harness resolved against one graph and bound to one fly.
//!
//! [`Rig::tick`] is the whole exchange between a body and a brain for one tick:
//! sensor values in, the brain advanced, actuator values out. A rig holds the
//! state the exchange needs between ticks (the decoders' smoothed rates and
//! baselines, the inputs it has applied), so there is one rig per fly.

use std::sync::Arc;

use super::HarnessError;
use super::channels::{Direction, Layout};
use super::decoder::{Decoder, Difference, Event, Level, LevelTerm, Meter, Reversal, Switch};
use super::format::{DecoderSpec, Harness, InputKind, Target, Term};
use crate::data::{GraphFile, Selector};
use crate::kernel::{Fly, Graph, Groups, Real};

/// What a run is a control for. Every result should be labelled with it.
///
/// The first five are about the input and are applied by the rig. The others are
/// about the network: [`Condition::graph`] gives the graph to run on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    /// Nothing is changed.
    Intact,
    /// Every sensor reports zero.
    BlankInput,
    /// Every sensor repeats its first sample.
    FrozenInput,
    /// Sensor values are not delivered to the brain at all.
    NoInput,
    /// What the left side senses drives the right side's neurons, and the reverse.
    SidesCrossed,
    /// Spikes are counted but never delivered.
    RecurrenceOff,
    /// The same input on a graph with no connections.
    EdgesRemoved,
    /// A graph in which every neuron keeps its numbers of inputs and outputs but
    /// is connected at random.
    Rewired,
    /// The real edges with their contact counts dealt out again at random.
    WeightsShuffled,
    /// The real edges with the neurons' signs dealt out again at random.
    SignsShuffled,
}

impl Condition {
    pub const ALL: [Self; 10] = [
        Self::Intact,
        Self::BlankInput,
        Self::FrozenInput,
        Self::NoInput,
        Self::SidesCrossed,
        Self::RecurrenceOff,
        Self::EdgesRemoved,
        Self::Rewired,
        Self::WeightsShuffled,
        Self::SignsShuffled,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Intact => "intact",
            Self::BlankInput => "blank_input",
            Self::FrozenInput => "frozen_input",
            Self::NoInput => "no_input",
            Self::SidesCrossed => "sides_crossed",
            Self::RecurrenceOff => "recurrence_off",
            Self::EdgesRemoved => "edges_removed",
            Self::Rewired => "rewired",
            Self::WeightsShuffled => "weights_shuffled",
            Self::SignsShuffled => "signs_shuffled",
        }
    }

    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|condition| condition.name() == name)
    }

    /// The graph a run under this condition uses: the real one, or a control made
    /// from it with `seed`. `None` means the real graph.
    pub fn graph(self, real: &Graph, seed: u64) -> Option<Graph> {
        match self {
            Self::EdgesRemoved => Some(real.without_edges()),
            Self::Rewired => Some(real.rewired(seed)),
            Self::WeightsShuffled => Some(real.weights_shuffled(seed)),
            Self::SignsShuffled => Some(real.signs_shuffled(seed)),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
struct Sense {
    /// Which sensor value this reads, and which one under crossed sides.
    slot: usize,
    mirror: usize,
    kind: InputKind,
    gain: f64,
    offset: f64,
    limit: f64,
    /// Positions in the rig's list of driven neurons of this kind.
    neurons: Vec<usize>,
}

/// The neurons a kind of input reaches, with what each is being given now.
#[derive(Debug, Clone, Default)]
struct Driven {
    neurons: Vec<u32>,
    applied: Vec<f64>,
    wanted: Vec<f64>,
    /// What a caller adds beside the senses, per neuron.
    extra: Vec<f64>,
}

impl Driven {
    fn index(&mut self, neuron: u32) -> usize {
        match self.neurons.iter().position(|&other| other == neuron) {
            Some(index) => index,
            None => {
                self.neurons.push(neuron);
                self.applied.push(0.0);
                self.wanted.push(0.0);
                self.extra.push(0.0);
                self.neurons.len() - 1
            }
        }
    }
}

/// A harness bound to a graph, ready to run one fly.
#[derive(Debug, Clone)]
pub struct Rig {
    layout: Arc<Layout>,
    condition: Condition,
    senses: Vec<Sense>,
    rates: Driven,
    currents: Driven,
    /// Every group of neurons a decoder reads, for the fly's spike counters.
    groups: Arc<Groups>,
    /// The neurons of every group: the decoders' first, then the watched ones.
    lists: Vec<Vec<u32>>,
    /// How many of the groups are the decoders'.
    decoder_groups: usize,
    /// (actuator slot, decoder) per action entry.
    actions: Vec<(usize, Decoder)>,
    seen: Vec<u64>,
    fresh: Vec<f64>,
    frozen: Option<Vec<f64>>,
    neurons: usize,
}

/// Resolves entries' targets to neurons and collects the groups decoders read.
struct Resolver<'a> {
    file: &'a GraphFile,
    groups: Vec<Vec<u32>>,
}

impl Resolver<'_> {
    fn neurons(&self, target: &Target, what: &str) -> Result<Vec<u32>, HarnessError> {
        let selector = match (&target.unit, &target.selector) {
            (Some(unit), None) => {
                let units = self.file.units();
                let names = units.strings("name")?;
                let selectors = units.strings("selector")?;
                let row = names
                    .iter()
                    .position(|name| name == Some(unit.as_str()))
                    .ok_or_else(|| HarnessError::Target(format!("{what}: no unit '{unit}'")))?;
                Selector::from_json(selectors.value(row))?
            }
            (None, Some(selector)) => selector.clone(),
            _ => {
                return Err(HarnessError::Target(format!(
                    "{what}: a target names either a unit or a selector"
                )));
            }
        };
        let neurons = self.file.neurons().select(&selector)?;
        match target.count {
            Some(count) if count != neurons.len() => Err(HarnessError::Target(format!(
                "{what}: expected {count} neurons, found {}",
                neurons.len()
            ))),
            _ if neurons.is_empty() => {
                Err(HarnessError::Target(format!("{what}: matches no neurons")))
            }
            _ => Ok(neurons),
        }
    }

    /// A meter on a target's neurons, registering them as a group.
    fn meter(&mut self, target: &Target, tau: f64, what: &str) -> Result<Meter, HarnessError> {
        let neurons = self.neurons(target, what)?;
        let size = neurons.len();
        self.groups.push(neurons);
        Ok(Meter::new(self.groups.len() - 1, size, tau))
    }

    fn level(&mut self, terms: &[Term], tau: f64, what: &str) -> Result<Level, HarnessError> {
        let terms = terms
            .iter()
            .map(|term| {
                Ok(LevelTerm {
                    meter: self.meter(&term.target, tau, what)?,
                    weight: term.weight,
                    full_scale: term.full_scale,
                    rest: 0.0,
                })
            })
            .collect::<Result<Vec<_>, HarnessError>>()?;
        Ok(Level {
            terms,
            reverse: None,
        })
    }
}

impl Rig {
    /// Resolves a harness against a graph file: every entry's channel must exist
    /// with the right direction, and every target must match the neurons it says.
    pub fn new(harness: &Harness, file: &GraphFile) -> Result<Self, HarnessError> {
        let layout = Arc::new(Layout::new());
        let slot = |channel: &str, element: &str, direction: Direction| {
            let (_, found) = layout
                .channel(channel)
                .ok_or_else(|| HarnessError::Channel(format!("no channel '{channel}'")))?;
            if found.direction != direction {
                return Err(HarnessError::Channel(format!(
                    "'{channel}' is not {} channel",
                    match direction {
                        Direction::Sensor => "a sensor",
                        Direction::Actuator => "an actuator",
                    }
                )));
            }
            layout.slot(channel, element).ok_or_else(|| {
                HarnessError::Channel(format!(
                    "'{channel}' has no element '{element}'; it has: {}",
                    found.elements.join(", ")
                ))
            })
        };

        let mut resolver = Resolver {
            file,
            groups: Vec::new(),
        };
        let (mut rates, mut currents) = (Driven::default(), Driven::default());
        let mut senses = Vec::with_capacity(harness.senses.len());
        for entry in &harness.senses {
            let what = format!("sense {}.{}", entry.channel, entry.element);
            if !entry.gain.is_finite() || !entry.offset.is_finite() {
                return Err(HarnessError::Format(format!(
                    "{what}: gain and offset must be finite"
                )));
            }
            let driven = match entry.kind() {
                InputKind::Rate => &mut rates,
                InputKind::Current => &mut currents,
            };
            let neurons = resolver
                .neurons(&entry.target, &what)?
                .into_iter()
                .map(|neuron| driven.index(neuron))
                .collect();
            senses.push(Sense {
                slot: slot(&entry.channel, &entry.element, Direction::Sensor)?,
                mirror: layout
                    .mirrored_slot(&entry.channel, &entry.element)
                    .expect("the slot exists, so its mirror does"),
                kind: entry.kind(),
                gain: entry.gain,
                offset: entry.offset,
                limit: entry.limit.unwrap_or(f64::INFINITY),
                neurons,
            });
        }

        let mut actions = Vec::with_capacity(harness.actions.len());
        for entry in &harness.actions {
            let what = format!("action {}.{}", entry.channel, entry.element);
            let decoder = match &entry.decoder {
                DecoderSpec::Level {
                    terms,
                    tau,
                    reverse,
                } => {
                    let mut level = resolver.level(terms, *tau, &what)?;
                    if let Some(reverse) = reverse {
                        level.reverse = Some(Reversal {
                            meter: resolver.meter(&reverse.target, 150.0, &what)?,
                            above: reverse.above,
                            after: reverse.after,
                            scale: reverse.scale,
                            held: 0.0,
                        });
                    }
                    Decoder::Level(level)
                }
                DecoderSpec::Difference {
                    terms,
                    full_scale,
                    tau,
                    recenter,
                } => {
                    let pairs = terms
                        .iter()
                        .map(|pair| {
                            Ok((
                                resolver.meter(&pair.left, *tau, &what)?,
                                resolver.meter(&pair.right, *tau, &what)?,
                                pair.weight,
                            ))
                        })
                        .collect::<Result<Vec<_>, HarnessError>>()?;
                    Decoder::Difference(Difference::new(pairs, *full_scale, *recenter))
                }
                DecoderSpec::Event {
                    target,
                    spikes,
                    window,
                    refractory,
                } => {
                    let meter = resolver.meter(target, 1.0, &what)?;
                    Decoder::Event(Event::new(meter.group, *spikes, *window, *refractory))
                }
                DecoderSpec::Switch {
                    terms,
                    tau,
                    on,
                    off,
                    dwell,
                } => Decoder::Switch(Switch::new(
                    resolver.level(terms, *tau, &what)?,
                    *on,
                    *off,
                    *dwell,
                )),
                DecoderSpec::Rate { target, tau } => {
                    Decoder::Rate(resolver.meter(target, *tau, &what)?)
                }
            };
            actions.push((
                slot(&entry.channel, &entry.element, Direction::Actuator)?,
                decoder,
            ));
        }

        let neurons = file.graph().neuron_count();
        let group_count = resolver.groups.len();
        Ok(Self {
            layout,
            condition: Condition::Intact,
            senses,
            rates,
            currents,
            groups: Arc::new(Groups::new(neurons, &resolver.groups)?),
            lists: resolver.groups,
            decoder_groups: group_count,
            actions,
            seen: vec![0; group_count],
            fresh: vec![0.0; group_count],
            frozen: None,
            neurons,
        })
    }

    /// The channel list the rig's values are laid out by.
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn condition(&self) -> Condition {
        self.condition
    }

    /// Sets what this run is a control for. The conditions about the network need
    /// the fly to be on the graph [`Condition::graph`] gives; the rig cannot
    /// change a fly's graph.
    pub fn set_condition(&mut self, condition: Condition) {
        self.condition = condition;
        self.frozen = None;
    }

    /// Prepares a fly for this rig: its spike counters count the groups the
    /// decoders read, and under [`Condition::RecurrenceOff`] none of its neurons
    /// delivers its spikes.
    pub fn attach<R: Real>(&mut self, fly: &mut Fly<R>) -> Result<(), HarnessError> {
        if fly.neuron_count() != self.neurons {
            return Err(HarnessError::Target(format!(
                "the fly has {} neurons and the harness was resolved for {}",
                fly.neuron_count(),
                self.neurons
            )));
        }
        fly.readout_mut().set_groups(Some(Arc::clone(&self.groups)));
        self.seen.fill(0);
        if self.condition == Condition::RecurrenceOff {
            for neuron in 0..self.neurons as u32 {
                fly.set_silenced(neuron, true)?;
            }
        }
        Ok(())
    }

    /// One tick: applies the sensor values, advances the fly by `steps`, and
    /// returns the actuator values, one per element of every actuator channel.
    /// Channels the harness does not read stay at zero.
    pub fn tick<R: Real>(
        &mut self,
        fly: &mut Fly<R>,
        sensors: &[f64],
        steps: u64,
    ) -> Result<Vec<f64>, HarnessError> {
        self.apply(fly, sensors)?;
        fly.advance(steps)?;
        let dt = steps as f64 * fly.network().model().dt;
        Ok(self.read(fly, dt))
    }

    /// The first half of a tick: turns sensor values into input on the fly's
    /// neurons. The input stays as it is until the next call.
    pub fn apply<R: Real>(
        &mut self,
        fly: &mut Fly<R>,
        sensors: &[f64],
    ) -> Result<(), HarnessError> {
        if sensors.len() != self.layout.sensor_count() {
            return Err(HarnessError::Sensors {
                expected: self.layout.sensor_count(),
                found: sensors.len(),
            });
        }
        if self.condition == Condition::FrozenInput && self.frozen.is_none() {
            self.frozen = Some(sensors.to_vec());
        }
        let values = match (&self.frozen, self.condition) {
            (Some(first), Condition::FrozenInput) => first.as_slice(),
            _ => sensors,
        };
        self.rates.wanted.fill(0.0);
        self.currents.wanted.fill(0.0);
        let delivered = !matches!(self.condition, Condition::BlankInput | Condition::NoInput);
        for sense in self.senses.iter().filter(|_| delivered) {
            let slot = match self.condition {
                Condition::SidesCrossed => sense.mirror,
                _ => sense.slot,
            };
            let scaled = sense.gain * values[slot];
            if scaled.is_nan() || scaled <= 0.0 {
                continue;
            }
            let input = (scaled + sense.offset).min(sense.limit);
            let wanted = match sense.kind {
                InputKind::Rate => &mut self.rates.wanted,
                InputKind::Current => &mut self.currents.wanted,
            };
            // Several senses may reach one neuron: what they ask for adds.
            for &index in &sense.neurons {
                wanted[index] += input;
            }
        }
        if delivered {
            for driven in [&mut self.rates, &mut self.currents] {
                for (wanted, extra) in driven.wanted.iter_mut().zip(&driven.extra) {
                    *wanted += extra;
                }
            }
        }

        let top = fly.network().model().max_rate();
        for index in 0..self.rates.neurons.len() {
            let hz = self.rates.wanted[index].clamp(0.0, top);
            if hz != self.rates.applied[index] {
                let neuron = self.rates.neurons[index];
                fly.set_rate(neuron, hz)?;
                // As in the published model, a neuron has no refractory period
                // while it is driven, and has it back when the drive ends.
                fly.set_exempt(neuron, hz > 0.0)?;
                self.rates.applied[index] = hz;
            }
        }
        for index in 0..self.currents.neurons.len() {
            let millivolts = self.currents.wanted[index];
            if millivolts != self.currents.applied[index] {
                fly.set_current(self.currents.neurons[index], millivolts)?;
                self.currents.applied[index] = millivolts;
            }
        }
        Ok(())
    }

    /// The second half of a tick: reads the actuator values from the spikes the
    /// fly has fired since the last read, which took `dt` milliseconds.
    pub fn read<R: Real>(&mut self, fly: &Fly<R>, dt: f64) -> Vec<f64> {
        let counts = fly.readout().group_counts();
        for ((fresh, seen), &count) in self.fresh.iter_mut().zip(&mut self.seen).zip(counts) {
            *fresh = count.saturating_sub(*seen) as f64;
            *seen = count;
        }
        let mut out = vec![0.0; self.layout.actuator_count()];
        for (slot, decoder) in &mut self.actions {
            out[*slot] = decoder.step(&self.fresh, dt);
        }
        out
    }

    /// Takes the decoders' present smoothed rates as rest. Call after warming up.
    pub fn calibrate(&mut self) {
        for (_, decoder) in &mut self.actions {
            decoder.calibrate();
        }
    }

    /// Suppresses an event actuator for `ms`: for when the body has just caused
    /// the sensation that would trigger it.
    pub fn veto(&mut self, channel: &str, element: &str, ms: f64) -> Result<(), HarnessError> {
        let slot = self
            .layout
            .slot(channel, element)
            .ok_or_else(|| HarnessError::Channel(format!("no channel '{channel}.{element}'")))?;
        for (at, decoder) in &mut self.actions {
            if let (true, Decoder::Event(event)) = (*at == slot, decoder) {
                event.veto(ms);
                return Ok(());
            }
        }
        Err(HarnessError::Channel(format!(
            "'{channel}' is not read as an event by this harness"
        )))
    }

    /// Forgets the decoders' state and calibration and what input was applied, and
    /// removes that input from the fly. For use with the fly's own reset.
    pub fn reset<R: Real>(&mut self, fly: &mut Fly<R>) -> Result<(), HarnessError> {
        for (_, decoder) in &mut self.actions {
            decoder.reset();
        }
        for (index, &neuron) in self.rates.neurons.iter().enumerate() {
            if self.rates.applied[index] != 0.0 {
                fly.set_rate(neuron, 0.0)?;
                fly.set_exempt(neuron, false)?;
            }
        }
        for (index, &neuron) in self.currents.neurons.iter().enumerate() {
            if self.currents.applied[index] != 0.0 {
                fly.set_current(neuron, 0.0)?;
            }
        }
        self.rates.applied.fill(0.0);
        self.currents.applied.fill(0.0);
        self.rates.extra.fill(0.0);
        self.currents.extra.fill(0.0);
        self.frozen = None;
        fly.readout_mut().clear_counts();
        self.seen.fill(0);
        Ok(())
    }

    /// Adds input to one neuron beside what the senses ask for: for a sense
    /// written as a function instead of as harness data. The value replaces any
    /// set before for this neuron and kind, stays until changed, and takes
    /// effect at the next [`Rig::apply`]. It adds to the senses' input, is not
    /// delivered under blank input or no input, and is removed by a reset. A
    /// current may be negative; the sum of the rates on a neuron is not.
    pub fn set_extra(
        &mut self,
        kind: InputKind,
        neuron: u32,
        value: f64,
    ) -> Result<(), HarnessError> {
        if neuron as usize >= self.neurons {
            return Err(HarnessError::Kernel(
                crate::kernel::KernelError::NeuronOutOfRange {
                    neuron,
                    neurons: self.neurons,
                },
            ));
        }
        // A current may be negative, which holds a neuron down. A rate may not.
        if !value.is_finite() || (kind == InputKind::Rate && value < 0.0) {
            return Err(HarnessError::Target(format!(
                "extra input to neuron {neuron} is {value}"
            )));
        }
        let driven = match kind {
            InputKind::Rate => &mut self.rates,
            InputKind::Current => &mut self.currents,
        };
        let index = driven.index(neuron);
        driven.extra[index] = value;
        Ok(())
    }

    /// Counts the spikes of one more group of neurons, for a readout written as
    /// a function. Returns the number to ask [`Rig::watched`] with. The fly must
    /// be attached again afterwards, which starts every count from zero.
    pub fn watch(&mut self, neurons: &[u32]) -> Result<usize, HarnessError> {
        self.lists.push(neurons.to_vec());
        match Groups::new(self.neurons, &self.lists) {
            Ok(groups) => {
                self.groups = Arc::new(groups);
                self.seen.push(0);
                self.fresh.push(0.0);
                Ok(self.lists.len() - 1 - self.decoder_groups)
            }
            Err(error) => {
                self.lists.pop();
                Err(error.into())
            }
        }
    }

    /// The spikes a watched group fired in the tick last read, all its neurons
    /// together.
    pub fn watched(&self, index: usize) -> Option<f64> {
        self.fresh.get(self.decoder_groups + index).copied()
    }

    /// Starts the count of the fly's spikes again from zero. A fly's spike
    /// counters are not part of its checkpoint, so after the fly's state has been
    /// restored, or this rig has been moved to another fly, the counts this rig
    /// last saw no longer match the fly's. Call it then, between ticks.
    pub fn resync<R: Real>(&mut self, fly: &mut Fly<R>) {
        fly.readout_mut().clear_counts();
        self.seen.fill(0);
    }

    /// For each action of the harness: the slot of its actuator value and the
    /// neurons its decoder reads, in ascending order. For showing the rates a
    /// decoded value was read from beside it.
    pub fn action_neurons(&self) -> Vec<(usize, Vec<u32>)> {
        self.actions
            .iter()
            .map(|(slot, decoder)| {
                let mut neurons: Vec<u32> = decoder
                    .groups()
                    .into_iter()
                    .flat_map(|group| self.lists[group].iter().copied())
                    .collect();
                neurons.sort_unstable();
                neurons.dedup();
                (*slot, neurons)
            })
            .collect()
    }

    /// The neurons the harness drives, by any sense: for reports.
    pub fn driven_neurons(&self) -> Vec<u32> {
        let mut neurons: Vec<u32> = self
            .rates
            .neurons
            .iter()
            .chain(&self.currents.neurons)
            .copied()
            .collect();
        neurons.sort_unstable();
        neurons.dedup();
        neurons
    }
}

impl super::format::SenseEntry {
    fn kind(&self) -> InputKind {
        self.input
    }
}
