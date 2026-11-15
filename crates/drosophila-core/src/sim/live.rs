//! A scenario played one tick at a time.
//!
//! [`Scenario::play`] runs a scenario to its end. A [`Live`] run is the same
//! run taken a tick at a time, so that it can be watched as it goes and so
//! that things can be done to it by hand between ticks: a thing put into the
//! world, an input held, a part of the body switched. Everything done is kept
//! with the tick it came before, and the recording makes the run again
//! exactly. `Scenario::play` is itself a live run that nothing is done to.
//!
//! [`Gauges`] measure a fly as it runs: the firing of the neurons each
//! actuator value is read from, left and right, and of any group named.

use std::collections::{BTreeMap, VecDeque};

use serde::{Deserialize, Serialize};

use super::SimError;
use super::body::FlyBody;
use super::creature::Mind;
use super::fly::Fly;
use super::scenario::{Event, Outcome, Scenario, WorldRecording, from_fly};
use super::simulation::{Simulation, Tether};
use super::world::Edit;
use crate::data::{GraphFile, Selector};
use crate::harness::Direction;
use crate::kernel::Real;

/// Something done to a run by hand, between two ticks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Act {
    /// A change to the world.
    Edit(Edit),
    /// An input the experimenter holds on every fly from now on
    /// ([`Simulation::set_input`]), or lets go of if no value is given.
    Input {
        name: String,
        #[serde(default)]
        value: Option<f64>,
    },
    /// One of the body's parts ([`super::Parts`]) switched on or off, on every
    /// fly. `flight_seconds` and `walk_urge` take their number.
    Part {
        name: String,
        on: bool,
        #[serde(default)]
        value: Option<f64>,
    },
    /// How the flies are held.
    Tether(Tether),
}

/// Does one thing to a simulation.
pub(super) fn apply<M: Mind + Send>(
    simulation: &mut Simulation<M, FlyBody>,
    act: &Act,
) -> Result<(), SimError> {
    match act {
        Act::Edit(edit) => simulation.edit(edit.clone()),
        Act::Input {
            name,
            value: Some(value),
        } => simulation.set_input(name, *value),
        Act::Input { name, value: None } => {
            simulation.clear_input(name);
            Ok(())
        }
        Act::Part { name, on, value } => {
            // Tried on a copy first, so that a refusal changes no fly.
            let mut parts = *simulation.creatures()[0].body().parts();
            parts.set(name, *on, *value).map_err(SimError::World)?;
            for index in 0..simulation.creatures().len() {
                let body = simulation.creature_mut(index).body_mut();
                body.parts_mut()
                    .set(name, *on, *value)
                    .map_err(SimError::World)?;
            }
            Ok(())
        }
        Act::Tether(tether) => {
            simulation.tether(*tether);
            Ok(())
        }
    }
}

/// A scenario being played. See the module's documentation.
#[derive(Debug, Clone)]
pub struct Live<M: Mind + Send> {
    /// The scenario as it is played: the one for this seed, with nothing left
    /// to flip.
    scenario: Scenario,
    seed: u64,
    simulation: Simulation<M, FlyBody>,
    /// The scenario's events, in the order of their times.
    events: Vec<Event>,
    next: usize,
    hash_every: u64,
    hashes: Vec<String>,
    acts: Vec<(u64, Act)>,
}

impl<M: Mind + Send> Live<M> {
    /// Stages a scenario with one mind for each of its flies. The hash of
    /// everything is kept after every `hash_every` ticks; 0 keeps none.
    pub fn open(
        scenario: &Scenario,
        minds: Vec<M>,
        seed: u64,
        hash_every: u64,
    ) -> Result<Self, SimError> {
        let mut played = if scenario.flip && seed % 2 == 1 {
            scenario.mirrored()
        } else {
            scenario.clone()
        };
        played.flip = false;
        let simulation = played.stage(minds, seed)?;
        let mut events = played.events.clone();
        events.sort_by(|a, b| a.at.total_cmp(&b.at));
        Ok(Self {
            scenario: played,
            seed,
            simulation,
            events,
            next: 0,
            hash_every,
            hashes: Vec::new(),
            acts: Vec::new(),
        })
    }

    /// The length of the scenario, in ticks.
    pub fn length(&self) -> u64 {
        (self.scenario.seconds * 1000.0 / self.simulation.tick_ms()).round() as u64
    }

    /// Whether the scenario has run its length. A live run can be stepped
    /// past it.
    pub fn ended(&self) -> bool {
        self.simulation.ticks() >= self.length()
    }

    /// One tick: the scenario's events that are due, then the world and
    /// everything in it.
    pub fn step(&mut self) -> Result<(), SimError> {
        let tick = self.simulation.ticks();
        let now = tick as f64 * self.simulation.tick_ms() / 1000.0;
        while self.next < self.events.len() && self.events[self.next].at <= now + 1e-9 {
            let event = &self.events[self.next];
            let edit = if event.by_fly {
                from_fly(&event.edit, self.simulation.creatures()[0].body())
            } else {
                event.edit.clone()
            };
            self.simulation.edit(edit)?;
            self.next += 1;
        }
        self.simulation.tick()?;
        if self.hash_every > 0 && (tick + 1).is_multiple_of(self.hash_every) {
            self.hashes
                .push(format!("{:016x}", self.simulation.state_hash()));
        }
        Ok(())
    }

    /// Does something to the run by hand, before the next tick. It is kept
    /// with that tick's number. What is refused changes nothing.
    pub fn act(&mut self, act: Act) -> Result<u64, SimError> {
        let tick = self.simulation.ticks();
        apply(&mut self.simulation, &act)?;
        // The simulation keeps its own list of the changes to its world.
        if !matches!(act, Act::Edit(_)) {
            self.acts.push((tick, act));
        }
        Ok(tick)
    }

    pub fn scenario(&self) -> &Scenario {
        &self.scenario
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn simulation(&self) -> &Simulation<M, FlyBody> {
        &self.simulation
    }

    /// The simulation, for what is not part of the run: watching neurons. What
    /// changes the run goes through [`Live::act`], or the recording will not
    /// make the run again.
    pub fn simulation_mut(&mut self) -> &mut Simulation<M, FlyBody> {
        &mut self.simulation
    }

    /// Every score term for the first fly, as things stand.
    pub fn terms(&self) -> BTreeMap<String, f64> {
        self.scenario.score(&self.simulation)
    }

    /// What makes the run again up to here.
    pub fn recording(&self) -> WorldRecording {
        WorldRecording {
            scenario: self.scenario.clone(),
            seed: self.seed,
            tick_ms: self.simulation.tick_ms(),
            ticks: self.simulation.ticks(),
            edits: self.simulation.edits().to_vec(),
            acts: self.acts.clone(),
            hash_every: self.hash_every,
            hashes: self.hashes.clone(),
        }
    }

    /// The scores, what was not the fly, and the recording, as things stand.
    pub fn outcome(&self) -> Outcome {
        Outcome {
            terms: self.terms(),
            engineered: self.simulation.engineered(),
            recording: self.recording(),
        }
    }

    /// Ends the run.
    pub fn finish(self) -> (Simulation<M, FlyBody>, Outcome) {
        let outcome = self.outcome();
        (self.simulation, outcome)
    }
}

/// The neurons of one side of a gauge.
#[derive(Debug, Clone)]
struct Counted {
    /// The number [`Fly::watched`] is asked with.
    watch: usize,
    neurons: usize,
    /// The group's spikes in each of the last ticks.
    recent: VecDeque<f64>,
    sum: f64,
}

/// One group of neurons that is measured, split by the side of the animal its
/// neurons are on.
#[derive(Debug, Clone)]
pub struct Gauge {
    pub name: String,
    /// The actuator value read from these neurons, if this is the gauge of an
    /// action.
    pub slot: Option<usize>,
    /// Left, right, and neurons that are on neither side.
    sides: [Option<Counted>; 3],
}

impl Gauge {
    /// How many neurons it has on the left, on the right and on neither side.
    pub fn neurons(&self) -> [usize; 3] {
        [0, 1, 2].map(|side| self.sides[side].as_ref().map_or(0, |side| side.neurons))
    }
}

/// Measures of a fly as it runs. See the module's documentation.
#[derive(Debug, Clone)]
pub struct Gauges {
    gauges: Vec<Gauge>,
    /// The ticks a rate is taken over, and their length in seconds.
    span: usize,
    seconds: f64,
    last_total: u64,
    /// The whole network's spikes in each of the last ticks.
    recent: VecDeque<f64>,
    sum: f64,
}

impl Gauges {
    /// Gauges for every action of the fly's harness, named by its actuator
    /// value. A rate is the spikes over the last `window` seconds, per neuron.
    /// Call it between ticks: it starts every count of the fly's from zero.
    pub fn for_actions<R: Real>(
        fly: &mut Fly<R>,
        file: &GraphFile,
        window: f64,
    ) -> Result<Self, SimError> {
        let span = ((window * 1000.0 / fly.tick_ms()).round() as usize).max(1);
        let mut gauges = Self {
            gauges: Vec::new(),
            span,
            seconds: span as f64 * fly.tick_ms() / 1000.0,
            last_total: 0,
            recent: VecDeque::with_capacity(span + 1),
            sum: 0.0,
        };
        let names = fly.layout().names(Direction::Actuator);
        for (slot, neurons) in fly.rig().action_neurons() {
            gauges.push(fly, file, names[slot].clone(), Some(slot), &neurons)?;
        }
        Ok(gauges)
    }

    /// Adds a gauge for the neurons a selector picks. Call it between ticks.
    pub fn add<R: Real>(
        &mut self,
        fly: &mut Fly<R>,
        file: &GraphFile,
        name: &str,
        selector: &Selector,
    ) -> Result<(), SimError> {
        let wrong = |message: String| SimError::World(format!("watch {name}: {message}"));
        if self.gauges.iter().any(|gauge| gauge.name == name) {
            return Err(wrong("there is a group of that name already".to_owned()));
        }
        let neurons = file
            .neurons()
            .select(selector)
            .map_err(|error| wrong(error.to_string()))?;
        if neurons.is_empty() {
            return Err(wrong("it picks no neuron".to_owned()));
        }
        self.push(fly, file, name.to_owned(), None, &neurons)
    }

    fn push<R: Real>(
        &mut self,
        fly: &mut Fly<R>,
        file: &GraphFile,
        name: String,
        slot: Option<usize>,
        neurons: &[u32],
    ) -> Result<(), SimError> {
        let side = file
            .neurons()
            .strings("side")
            .map_err(|error| SimError::World(error.to_string()))?;
        let side: Vec<Option<&str>> = side.iter().collect();
        let mut split: [Vec<u32>; 3] = Default::default();
        for &neuron in neurons {
            let at = match side.get(neuron as usize).copied().flatten() {
                Some("L") => 0,
                Some("R") => 1,
                _ => 2,
            };
            split[at].push(neuron);
        }
        let mut sides: [Option<Counted>; 3] = Default::default();
        for (at, neurons) in split.iter().enumerate() {
            if !neurons.is_empty() {
                sides[at] = Some(Counted {
                    watch: fly.watch(neurons)?,
                    neurons: neurons.len(),
                    recent: VecDeque::with_capacity(self.span + 1),
                    sum: 0.0,
                });
            }
        }
        self.gauges.push(Gauge { name, slot, sides });
        Ok(())
    }

    /// Takes in the tick the fly has just made.
    pub fn read<R: Real>(&mut self, fly: &Fly<R>) {
        let span = self.span;
        let keep = |recent: &mut VecDeque<f64>, sum: &mut f64, spikes: f64| {
            recent.push_back(spikes);
            *sum += spikes;
            if recent.len() > span {
                *sum -= recent.pop_front().unwrap_or(0.0);
            }
        };
        let total = fly.brain().readout().total();
        // The count runs on from tick to tick unless something cleared it.
        let fired = if total >= self.last_total {
            total - self.last_total
        } else {
            total
        };
        self.last_total = total;
        keep(&mut self.recent, &mut self.sum, fired as f64);
        for gauge in &mut self.gauges {
            for side in gauge.sides.iter_mut().flatten() {
                let spikes = fly.watched(side.watch).unwrap_or(0.0);
                keep(&mut side.recent, &mut side.sum, spikes);
            }
        }
    }

    pub fn gauges(&self) -> &[Gauge] {
        &self.gauges
    }

    /// The seconds a rate is taken over.
    pub fn window(&self) -> f64 {
        self.seconds
    }

    /// The rate of one gauge on the left, on the right and on neither side,
    /// in spikes per second per neuron. 0 where it has no neuron, and exactly
    /// 0 where none of its neurons fired in the window.
    pub fn rates(&self, index: usize) -> [f64; 3] {
        let gauge = &self.gauges[index];
        [0, 1, 2].map(|at| {
            gauge.sides[at].as_ref().map_or(0.0, |side| {
                side.sum.max(0.0) / (side.neurons as f64 * self.seconds)
            })
        })
    }

    /// The whole network's spikes per second over the window.
    pub fn spikes(&self) -> f64 {
        self.sum.max(0.0) / self.seconds
    }

    /// The whole network's spikes in the last tick.
    pub fn fired(&self) -> f64 {
        self.recent.back().copied().unwrap_or(0.0)
    }
}
