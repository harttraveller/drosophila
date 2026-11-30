//! A fly as a user meets it: a brain, a harness and a clock.

use std::sync::Arc;

use super::SimError;
use super::lamina::Phototransduction;
use super::recording::{self, Mark, Recording, What};
use crate::data::GraphFile;
use crate::harness::{Condition, Harness, InputKind, Layout, Rig};
use crate::kernel::{self, Graph, Kernel, Model, Network, Real};

/// How a [`Fly`] is made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    pub model: Model,
    pub kernel: Kernel,
    /// The seed of the fly's random input.
    pub seed: u64,
    /// What this run is a control for.
    pub condition: Condition,
    /// The seed of the control graph, for the conditions that make one.
    pub control_seed: u64,
    /// The length of a tick in milliseconds. A whole number of model steps.
    pub tick_ms: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            model: Model::shiu(),
            kernel: Kernel::Lazy,
            seed: 0,
            condition: Condition::Intact,
            control_seed: 0,
            tick_ms: 20.0,
        }
    }
}

/// A fly's whole state at one moment: the brain's, the decoders', the clock's.
#[derive(Debug, Clone)]
pub struct Checkpoint {
    brain: Vec<u8>,
    rig: Rig,
    phototransduction: Option<Phototransduction>,
    ticks: u64,
    fresh: bool,
}

/// A replay in progress: the recording and how far through it the fly is.
#[derive(Debug, Clone)]
pub struct Replay {
    recording: Recording,
    frame: usize,
    mark: usize,
    hash: usize,
    sensors: Vec<f64>,
}

/// A brain on a graph, connected to a body's channels by a harness, with a clock.
///
/// Each [`Fly::tick`] takes one value per element of every sensor channel and
/// returns one value per element of every actuator channel, in the order of the
/// channel list ([`Fly::layout`]).
#[derive(Debug, Clone)]
pub struct Fly<R: Real> {
    brain: kernel::Fly<R>,
    rig: Rig,
    graph_id: String,
    harness_id: String,
    control_seed: u64,
    tick_ms: f64,
    steps: u64,
    ticks: u64,
    /// Nothing has happened since the fly was made or reset.
    fresh: bool,
    recording: Option<Recording>,
    /// Optional graded phototransduction stand-in converting `ommatidium`
    /// light values to photoreceptor and stand-in sender currents each tick.
    phototransduction: Option<Phototransduction>,
}

impl<R: Real> Fly<R> {
    /// A fly at rest on a graph file, under a harness.
    ///
    /// Under a condition that changes the wiring the fly runs on a control graph
    /// made from the file's with `options.control_seed`.
    pub fn new(file: &GraphFile, harness: &Harness, options: Options) -> Result<Self, SimError> {
        Self::on_graph(file, Arc::clone(file.graph()), "", harness, options)
    }

    /// A fly at rest on a graph that is not the file's own: one made from it by
    /// changing signs or connections, to test what depends on them. The file
    /// still supplies the neurons' names, which the harness is resolved against,
    /// so the graph must have the file's neurons in the file's order.
    ///
    /// `tag` names the change. It becomes part of the identity a recording
    /// carries, so that a recording made on one graph is refused on another. An
    /// empty tag means the file's own graph.
    pub fn on_graph(
        file: &GraphFile,
        graph: Arc<Graph>,
        tag: &str,
        harness: &Harness,
        options: Options,
    ) -> Result<Self, SimError> {
        if graph.neuron_count() != file.graph().neuron_count() {
            return Err(SimError::World(format!(
                "the graph has {} neurons and the file {}",
                graph.neuron_count(),
                file.graph().neuron_count()
            )));
        }
        let steps = (options.tick_ms / options.model.dt).round();
        // A tick that is not a number at all fails the first test too.
        let whole = steps.is_finite()
            && steps >= 1.0
            && (steps * options.model.dt - options.tick_ms).abs() <= 1e-9;
        if !whole {
            return Err(SimError::Tick(format!(
                "{} ms is not a whole number of steps of {} ms",
                options.tick_ms, options.model.dt
            )));
        }
        let mut rig = Rig::new(harness, file)?;
        rig.set_condition(options.condition);
        let graph = match options.condition.graph(&graph, options.control_seed) {
            Some(control) => Arc::new(control),
            None => graph,
        };
        let net = Network::new(graph, options.model)?;
        let mut brain = kernel::Fly::new(net, options.kernel, options.seed);
        rig.attach(&mut brain)?;
        Ok(Self {
            brain,
            rig,
            graph_id: if tag.is_empty() {
                file.id()
            } else {
                format!("{}+{tag}", file.id())
            },
            harness_id: harness.id(),
            control_seed: options.control_seed,
            tick_ms: options.tick_ms,
            // Checked above to be a whole number of at least 1.
            steps: steps as u64,
            ticks: 0,
            fresh: true,
            recording: None,
            phototransduction: None,
        })
    }

    /// Installs or removes the graded phototransduction stand-in that converts
    /// `ommatidium` sensor values into depolarising photoreceptor and stand-in
    /// sender currents each tick.
    pub fn set_phototransduction(
        &mut self,
        phototransduction: Option<Phototransduction>,
    ) -> Result<(), SimError> {
        if let Some(previous) = &mut self.phototransduction {
            previous.reset(&mut self.brain)?;
        }
        self.phototransduction = phototransduction;
        Ok(())
    }

    /// Whether the graded phototransduction stand-in is installed.
    pub fn has_phototransduction(&self) -> bool {
        self.phototransduction.is_some()
    }

    // ---- the loop ------------------------------------------------------------

    /// One tick: the sensor values become input on neurons, the brain advances by
    /// the tick, and the actuator values are read from its spikes.
    pub fn tick(&mut self, sensors: &[f64]) -> Result<Vec<f64>, SimError> {
        if sensors.len() != self.layout().sensor_count() {
            // Refused before anything is recorded.
            return Err(SimError::Harness(crate::harness::HarnessError::Sensors {
                expected: self.layout().sensor_count(),
                found: sensors.len(),
            }));
        }
        if let Some(recording) = &mut self.recording {
            recording.push(self.ticks, sensors);
        }
        let actuators = if let Some(photo) = &mut self.phototransduction {
            photo.apply(&mut self.brain, sensors, self.rig.condition())?;
            // Zero the ommatidium sensor channel before the harness sees it so
            // any spiking R7/R8 rate encoder does not double-drive photoreceptors.
            let (start, end) = photo.ommatidium_range();
            let mut filtered = sensors.to_vec();
            filtered[start..end].fill(0.0);
            self.rig.tick(&mut self.brain, &filtered, self.steps)?
        } else {
            self.rig.tick(&mut self.brain, sensors, self.steps)?
        };
        self.ticks += 1;
        self.fresh = false;
        if let Some(recording) = &mut self.recording {
            recording.ticks = self.ticks;
            if self.ticks.is_multiple_of(recording.hash_every) {
                recording
                    .hashes
                    .push((self.ticks, recording::hex(self.brain.state_hash())));
            }
        }
        Ok(actuators)
    }

    /// Runs for `seconds` with these sensor values and discards what the fly
    /// does, then, if asked, takes the present activity as rest.
    ///
    /// A brain needs time to settle after a reset, and a rest level taken while a
    /// body moves is a wrong one: warm up with the body still.
    pub fn warm_up(
        &mut self,
        seconds: f64,
        sensors: &[f64],
        calibrate: bool,
    ) -> Result<(), SimError> {
        let ticks = (seconds * 1000.0 / self.tick_ms).round().max(0.0) as u64;
        for _ in 0..ticks {
            self.tick(sensors)?;
        }
        if calibrate {
            self.calibrate();
        }
        Ok(())
    }

    /// Takes the decoders' present smoothed rates as rest.
    pub fn calibrate(&mut self) {
        self.mark(What::Calibrate);
        self.rig.calibrate();
        self.fresh = false;
    }

    /// Suppresses an event actuator for `ms`: for when the body has just caused
    /// the sensation that would trigger it.
    pub fn veto(&mut self, channel: &str, element: &str, ms: f64) -> Result<(), SimError> {
        self.rig.veto(channel, element, ms)?;
        self.mark(What::Veto {
            channel: channel.to_owned(),
            element: element.to_owned(),
            ms,
        });
        self.fresh = false;
        Ok(())
    }

    /// Sets input on neurons directly, beside what the harness gives them: a
    /// held current in millivolts, or random input events per second. This is
    /// how a sense written as a function reaches the brain.
    ///
    /// The value replaces any set this way before for these neurons and this
    /// kind, adds to the harness's input, and stays until changed or until a
    /// reset. It takes effect at the next tick, and is part of a recording.
    pub fn drive(&mut self, kind: InputKind, neurons: &[u32], value: f64) -> Result<(), SimError> {
        let count = self.brain.neuron_count();
        if let Some(&neuron) = neurons.iter().find(|&&neuron| neuron as usize >= count) {
            return Err(SimError::Kernel(kernel::KernelError::NeuronOutOfRange {
                neuron,
                neurons: count,
            }));
        }
        for &neuron in neurons {
            self.rig.set_extra(kind, neuron, value)?;
        }
        self.mark(What::Drive {
            kind,
            neurons: neurons.to_vec(),
            value,
        });
        self.fresh = false;
        Ok(())
    }

    /// Counts the spikes of a group of neurons from now on, for a readout
    /// written as a function. Returns the number to ask [`Fly::watched`] with.
    /// Call it between ticks.
    pub fn watch(&mut self, neurons: &[u32]) -> Result<usize, SimError> {
        let index = self.rig.watch(neurons)?;
        self.rig.attach(&mut self.brain)?;
        Ok(index)
    }

    /// The spikes a watched group fired in the last tick, all its neurons
    /// together. `None` if there is no such group.
    pub fn watched(&self, index: usize) -> Option<f64> {
        self.rig.watched(index)
    }

    fn mark(&mut self, what: What) {
        if let Some(recording) = &mut self.recording {
            recording.marks.push(Mark {
                tick: self.ticks,
                what,
            });
        }
    }

    // ---- lifecycle -----------------------------------------------------------

    /// Back to time zero and rest, with a new seed if one is given. The harness,
    /// the condition and anything set on the brain directly (silenced neurons,
    /// changed weights) are kept; calibration and a recording in progress are not.
    pub fn reset(&mut self, seed: Option<u64>) -> Result<(), SimError> {
        self.rig.reset(&mut self.brain)?;
        if let Some(photo) = &mut self.phototransduction {
            photo.reset(&mut self.brain)?;
        }
        self.brain.reset();
        if let Some(seed) = seed {
            self.brain.set_seed(seed);
        }
        self.ticks = 0;
        self.fresh = true;
        self.recording = None;
        Ok(())
    }

    /// The fly's whole state, to return to with [`Fly::restore`] or to copy into
    /// another fly of the same graph, harness and model.
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            brain: self.brain.checkpoint(),
            rig: self.rig.clone(),
            phototransduction: self.phototransduction.clone(),
            ticks: self.ticks,
            fresh: self.fresh,
        }
    }

    /// Returns to a checkpoint. A recording in progress ends: it would no longer
    /// describe one run.
    pub fn restore(&mut self, checkpoint: &Checkpoint) -> Result<(), SimError> {
        self.brain.restore(&checkpoint.brain)?;
        self.rig = checkpoint.rig.clone();
        self.phototransduction = checkpoint.phototransduction.clone();
        // The checkpoint's rig may watch other groups than this fly's did.
        self.rig.attach(&mut self.brain)?;
        self.rig.resync(&mut self.brain);
        self.ticks = checkpoint.ticks;
        self.fresh = checkpoint.fresh;
        self.recording = None;
        Ok(())
    }

    // ---- recording and replay --------------------------------------------------

    /// Starts recording everything that enters the fly, with a state hash every
    /// `hash_every` ticks. The fly must be new or just reset, so that the
    /// recording describes a whole run.
    ///
    /// What is done to the brain directly, through [`Fly::brain_mut`], is not
    /// recorded; a replay of such a run reports that it diverged.
    pub fn record(&mut self, hash_every: u64) -> Result<(), SimError> {
        if !self.fresh {
            return Err(SimError::NotFresh);
        }
        self.recording = Some(Recording {
            format: recording::FORMAT,
            made_by: crate::version().to_owned(),
            seed: self.brain.seed(),
            graph: self.graph_id.clone(),
            harness: self.harness_id.clone(),
            condition: self.rig.condition().name().to_owned(),
            control_seed: self.control_seed,
            model: recording::constants(self.brain.network().model()),
            kernel: self.brain.kernel().name().to_owned(),
            precision: Self::precision(),
            tick_ms: self.tick_ms,
            ticks: 0,
            frames: Vec::new(),
            marks: Vec::new(),
            hash_every: hash_every.max(1),
            hashes: Vec::new(),
        });
        Ok(())
    }

    /// The recording in progress, if there is one.
    pub fn recording(&self) -> Option<&Recording> {
        self.recording.as_ref()
    }

    /// Ends the recording and returns it, with the state hash at its last tick.
    pub fn finish_recording(&mut self) -> Option<Recording> {
        let mut recording = self.recording.take()?;
        if recording.hashes.last().map(|(tick, _)| *tick) != Some(self.ticks) {
            recording
                .hashes
                .push((self.ticks, recording::hex(self.brain.state_hash())));
        }
        Some(recording)
    }

    /// Resets the fly and runs a recording again, returning the actuator values
    /// of every tick. Fails if the recording was made on another graph, harness,
    /// model or condition, or if the brain does not pass through the states the
    /// recording did.
    pub fn replay(&mut self, recording: &Recording) -> Result<Vec<Vec<f64>>, SimError> {
        let mut replay = self.start_replay(recording)?;
        let mut out = Vec::with_capacity(recording.ticks as usize);
        while let Some(actuators) = self.step_replay(&mut replay)? {
            out.push(actuators);
        }
        Ok(out)
    }

    /// Resets the fly and prepares to run a recording again one tick at a time,
    /// with [`Fly::step_replay`]: for a caller that reads something between
    /// ticks. The checks are those of [`Fly::replay`].
    pub fn start_replay(&mut self, recording: &Recording) -> Result<Replay, SimError> {
        let differs = |what: &str, theirs: &dyn std::fmt::Display, ours: &dyn std::fmt::Display| {
            Err(SimError::Recording(format!(
                "made with {what} {theirs}; this fly has {ours}"
            )))
        };
        if recording.graph != self.graph_id {
            return differs("graph", &recording.graph, &self.graph_id);
        }
        if recording.harness != self.harness_id {
            return differs("harness", &recording.harness, &self.harness_id);
        }
        let condition = self.rig.condition().name();
        if recording.condition != condition {
            return differs("condition", &recording.condition, &condition);
        }
        if recording.control_seed != self.control_seed {
            return differs(
                "control graph seed",
                &recording.control_seed,
                &self.control_seed,
            );
        }
        if recording.model != recording::constants(self.brain.network().model()) {
            return differs("model", &"other constants", &"its own");
        }
        if recording.kernel != self.brain.kernel().name() {
            return differs("kernel", &recording.kernel, &self.brain.kernel().name());
        }
        if recording.precision != Self::precision() {
            return differs("precision", &recording.precision, &Self::precision());
        }
        if recording.tick_ms != self.tick_ms {
            return differs("a tick of", &recording.tick_ms, &self.tick_ms);
        }
        self.reset(Some(recording.seed))?;
        Ok(Replay {
            recording: recording.clone(),
            frame: 0,
            mark: 0,
            hash: 0,
            sensors: vec![0.0; self.layout().sensor_count()],
        })
    }

    /// The next tick of a replay: its actuator values, or `None` when the
    /// recording has been run to its end.
    pub fn step_replay(&mut self, replay: &mut Replay) -> Result<Option<Vec<f64>>, SimError> {
        let recording = &replay.recording;
        while let Some(mark) = recording
            .marks
            .get(replay.mark)
            .filter(|mark| mark.tick == self.ticks)
        {
            replay.mark += 1;
            match &mark.what {
                What::Calibrate => self.calibrate(),
                What::Veto {
                    channel,
                    element,
                    ms,
                } => self.veto(channel, element, *ms)?,
                What::Drive {
                    kind,
                    neurons,
                    value,
                } => self.drive(*kind, neurons, *value)?,
            }
        }
        if self.ticks >= recording.ticks {
            return Ok(None);
        }
        if let Some(frame) = recording
            .frames
            .get(replay.frame)
            .filter(|frame| frame.tick == self.ticks)
        {
            replay.frame += 1;
            replay.sensors.clone_from(&frame.sensors);
        }
        let actuators = self.tick(&replay.sensors)?;
        if let Some((_, expected)) = recording
            .hashes
            .get(replay.hash)
            .filter(|(at, _)| *at == self.ticks)
        {
            replay.hash += 1;
            let found = recording::hex(self.brain.state_hash());
            if *expected != found {
                return Err(SimError::Diverged {
                    tick: self.ticks,
                    expected: expected.clone(),
                    found,
                });
            }
        }
        Ok(Some(actuators))
    }

    // ---- reading -------------------------------------------------------------

    /// The channel list the sensor and actuator values are laid out by.
    pub fn layout(&self) -> &Layout {
        self.rig.layout()
    }

    /// The number of ticks run since the fly was made or reset.
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// The length of a tick in milliseconds.
    pub fn tick_ms(&self) -> f64 {
        self.tick_ms
    }

    /// Fly time in milliseconds since the fly was made or reset.
    pub fn time_ms(&self) -> f64 {
        self.brain.time()
    }

    /// What this run is a control for.
    pub fn condition(&self) -> Condition {
        self.rig.condition()
    }

    /// The seed of the fly's random input.
    pub fn seed(&self) -> u64 {
        self.brain.seed()
    }

    /// A hash of the brain's state. Two flies with the same hash will do the same
    /// from here, given the same input and the same decoder state.
    pub fn state_hash(&self) -> u64 {
        self.brain.state_hash()
    }

    /// The neurons, for reading.
    pub fn brain(&self) -> &kernel::Fly<R> {
        &self.brain
    }

    /// The neurons, for silencing, changing weights and other things a harness
    /// does not do. Changes made here are kept through a reset and are not
    /// recorded.
    pub fn brain_mut(&mut self) -> &mut kernel::Fly<R> {
        &mut self.brain
    }

    /// The harness as resolved against the graph.
    pub fn rig(&self) -> &Rig {
        &self.rig
    }

    fn precision() -> u32 {
        (std::mem::size_of::<R>() * 8) as u32
    }
}
