//! One fly's brain: its state, what can be set on it and what can be read from it.
//!
//! Many flies share one [`Network`], which is the read-only graph together with the
//! model. Everything else is private to a fly: voltages, spikes in transit, input,
//! random seed, and the per-fly changes (silenced neurons, gains, weight overlay).
//!
//! The step itself is in [`super::dense`] and [`super::lazy`].

use std::sync::Arc;

use super::KernelError;
use super::graded::{FieldCompartment, FieldPools, Graded, GradedKind, Release, Sender};
use super::graph::Graph;
use super::hash::StateHasher;
use super::input::Input;
use super::kinetics::{Conductance, MembraneKinetics};
use super::model::{Coefficients, Model};
use super::overlay::Overlay;
use super::readout::Readout;
use super::real::Real;
use super::wire::{Reader, Writer};

/// A graph with a neuron model: everything flies share. Read-only once built.
#[derive(Debug)]
pub struct Network<R: Real> {
    pub(super) graph: Arc<Graph>,
    pub(super) model: Model,
    pub(super) k: Coefficients<R>,
}

impl<R: Real> Network<R> {
    /// Joins a graph and a model. Fails if the model's constants cannot be
    /// simulated.
    pub fn new(graph: Arc<Graph>, model: Model) -> Result<Arc<Self>, KernelError> {
        let k = Coefficients::new(&model)?;
        Ok(Arc::new(Self { graph, model, k }))
    }

    pub fn graph(&self) -> &Arc<Graph> {
        &self.graph
    }

    pub fn model(&self) -> &Model {
        &self.model
    }

    pub fn neuron_count(&self) -> usize {
        self.graph.neuron_count()
    }
}

/// Which implementation of the step a fly runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kernel {
    /// Every neuron is updated at every step. The reference.
    Dense,
    /// A neuron that cannot reach threshold is skipped until input reaches it.
    Lazy,
}

impl Kernel {
    pub fn name(self) -> &'static str {
        match self {
            Self::Dense => "dense",
            Self::Lazy => "lazy",
        }
    }
}

/// How much work a fly has done since it was made or last reset.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    /// Neuron updates: one per neuron per step in the dense kernel, one per awake
    /// neuron per step in the lazy one.
    pub updates: u64,
    /// Edges over which a spike was delivered.
    pub delivered: u64,
    /// Times a neuron received inhibition: arriving contacts that summed below zero.
    pub inhibited: u64,
    /// Inputs dropped because they reached a frozen neuron: arrivals and external
    /// input events.
    pub dropped: u64,
    /// Times the lazy kernel woke a sleeping neuron. Always 0 for the dense kernel.
    pub woken: u64,
}

/// A set of neurons, empty until one is added.
#[derive(Debug, Clone, Default)]
pub(super) struct Flags(Vec<bool>);

impl Flags {
    #[inline(always)]
    pub(super) fn get(&self, neuron: usize) -> bool {
        !self.0.is_empty() && self.0[neuron]
    }

    fn set(&mut self, neuron: usize, neurons: usize, value: bool) {
        if self.0.is_empty() {
            if !value {
                return;
            }
            self.0 = vec![false; neurons];
        }
        self.0[neuron] = value;
    }

    /// The neurons in the set, ascending.
    fn list(&self) -> Vec<u32> {
        (0u32..)
            .zip(&self.0)
            .filter_map(|(neuron, &set)| set.then_some(neuron))
            .collect()
    }
}

/// One neuron's state. Everything the step reads or writes for a neuron is here,
/// side by side, because spike delivery visits neurons in no particular order and
/// each visit should cost one trip to memory, not six.
#[derive(Debug, Clone, Copy)]
pub(super) struct Cell<R> {
    /// Voltage above rest, in millivolts.
    pub(super) u: R,
    /// Synaptic variable, in millivolts.
    pub(super) g: R,
    /// The neuron is frozen at every step below this.
    pub(super) frozen_until: u32,
    /// Lazy kernel: the number of steps `u` and `g` account for.
    pub(super) at: u32,
    /// The contacts arriving at the current step, summed. Meaningful only while
    /// [`TOUCHED`] is set.
    pub(super) contacts: i32,
    /// [`AWAKE`], [`FIRED`] and [`TOUCHED`].
    pub(super) flags: u8,
}

/// Lazy kernel: the neuron is being stepped. Without this flag it is asleep.
pub(super) const AWAKE: u8 = 1;
/// Lazy kernel: the neuron fired at the current step and has not been reset yet.
pub(super) const FIRED: u8 = 2;
/// The neuron has a sum of arriving contacts for the current step.
pub(super) const TOUCHED: u8 = 4;

impl<R: Real> Cell<R> {
    const REST: Self = Self {
        u: R::ZERO,
        g: R::ZERO,
        frozen_until: 0,
        at: 0,
        contacts: 0,
        flags: 0,
    };
}

/// Sums, per target, what the spikes of `sources` deliver at this step, over the
/// graph's edges and the fly's weight changes. Each target reached is listed once
/// in `touched`; the number of them is returned with the number of graph edges
/// delivered over.
///
/// Contacts are added as whole numbers and turned into millivolts once per target,
/// so the result does not depend on the order in which the spikes are delivered.
///
/// `touched` must have room for every neuron plus one. The loop has no branch that
/// depends on the data: a target's place in the list is written every time and
/// kept only the first time.
pub(super) fn gather<R: Real>(
    cells: &mut [Cell<R>],
    touched: &mut [u32],
    graph: &Graph,
    overlay: &Overlay,
    sources: &[u32],
) -> (usize, u64) {
    let mut count = 0;
    let mut delivered = 0;
    let mut add = |target: u32, contacts: i32| {
        let cell = &mut cells[target as usize];
        // 1 if the neuron already has a sum for this step, else 0: the old sum is
        // kept or discarded by multiplying, not by branching.
        let again = i32::from(cell.flags & TOUCHED != 0);
        cell.contacts = cell.contacts * again + contacts;
        cell.flags |= TOUCHED;
        touched[count] = target;
        count += 1 - again as usize;
    };
    for &source in sources {
        let (targets, counts) = graph.out_edges(source);
        delivered += targets.len() as u64;
        for (&target, &contacts) in targets.iter().zip(counts) {
            add(target, i32::from(contacts));
        }
        if let Some(changes) = overlay.row(source) {
            for &(target, change) in changes {
                add(target, change);
            }
        }
    }
    (count, delivered)
}

/// The last step a fly may reach. Leaves room for the longest refractory period.
const LAST_STEP: u32 = 4_290_000_000;

/// One fly's brain.
#[derive(Debug, Clone)]
pub struct Fly<R: Real> {
    pub(super) net: Arc<Network<R>>,
    pub(super) kernel: Kernel,
    pub(super) seed: u64,
    /// The number of steps completed.
    pub(super) step: u32,

    /// The state of every neuron.
    pub(super) cells: Vec<Cell<R>>,
    /// Spikes in transit: `ring[s % delay]` holds the neurons that fired at the
    /// most recent step congruent to `s`, ascending.
    pub(super) ring: Vec<Vec<u32>>,

    /// Lazy kernel: the neurons that are awake. Empty in the dense kernel.
    pub(super) awake: Vec<u32>,

    pub(super) input: Input,
    /// Neurons with no refractory period.
    pub(super) exempt: Flags,
    /// Neurons whose spikes are not delivered.
    pub(super) silenced: Flags,
    /// Per neuron, a factor on its synaptic input. Empty means 1 everywhere.
    pub(super) gain: Vec<R>,
    /// Per neuron, a held current in millivolts. Empty means none anywhere.
    pub(super) current: Vec<R>,
    /// Per neuron, leak reversal potential offset relative to `v_rest`, in
    /// millivolts (`Borst 2025#^c10`). Empty means 0 everywhere.
    pub(super) v_leak: Vec<R>,
    pub(super) overlay: Overlay,
    /// The constants graded neurons release by.
    pub(super) release: Release,
    /// The graded neurons and what they have sent. `None` until a neuron is
    /// marked graded, and the fly then runs exactly as if graded neurons did not
    /// exist.
    pub(super) graded: Option<Box<Graded<R>>>,
    /// Per-neuron membrane time constants. `None` until a neuron is given a
    /// `tau_membrane` different from the model default.
    pub(super) kinetics: Option<Box<MembraneKinetics<R>>>,
    /// Per-neuron conductance-based shunting state. `None` until a neuron is
    /// marked conductance-based.
    pub(super) conductance: Option<Box<Conductance<R>>>,

    pub(super) readout: Readout,
    pub(super) stats: Stats,

    // Working storage, with no meaning between steps.
    /// The neurons spikes arrive at in the current step. One longer than the number
    /// of neurons; see [`gather`].
    pub(super) touched: Vec<u32>,
    pub(super) fired: Vec<u32>,
    pub(super) kicked: Vec<u32>,
}

impl<R: Real> Fly<R> {
    /// A fly at rest at step 0, with no input.
    ///
    /// The seed decides every random event of this fly and nothing else does: not
    /// the number of threads, and not which other flies run beside it.
    pub fn new(net: Arc<Network<R>>, kernel: Kernel, seed: u64) -> Self {
        let neurons = net.neuron_count();
        Self {
            kernel,
            seed,
            step: 0,
            cells: vec![Cell::REST; neurons],
            ring: vec![Vec::new(); net.k.delay as usize],
            awake: Vec::new(),
            input: Input::default(),
            exempt: Flags::default(),
            silenced: Flags::default(),
            gain: Vec::new(),
            current: Vec::new(),
            v_leak: Vec::new(),
            overlay: Overlay::default(),
            release: Release::proposed(),
            graded: None,
            kinetics: None,
            conductance: None,
            readout: Readout::default(),
            stats: Stats::default(),
            touched: vec![0; neurons + 1],
            fired: Vec::new(),
            kicked: Vec::new(),
            net,
        }
    }

    pub fn network(&self) -> &Arc<Network<R>> {
        &self.net
    }

    pub fn kernel(&self) -> Kernel {
        self.kernel
    }

    pub fn neuron_count(&self) -> usize {
        self.cells.len()
    }

    /// The number of steps completed.
    pub fn step(&self) -> u64 {
        u64::from(self.step)
    }

    /// Simulated time in milliseconds.
    pub fn time(&self) -> f64 {
        f64::from(self.step) * self.net.model.dt
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Changes the seed. Random input from the next step on follows the new seed;
    /// the state is untouched. This is how copies of one warmed-up fly diverge.
    pub fn set_seed(&mut self, seed: u64) {
        self.seed = seed;
        self.input.reseed(seed);
    }

    fn check(&self, neuron: u32) -> Result<usize, KernelError> {
        let neurons = self.neuron_count();
        if (neuron as usize) < neurons {
            Ok(neuron as usize)
        } else {
            Err(KernelError::NeuronOutOfRange { neuron, neurons })
        }
    }

    // ---- input ----------------------------------------------------------------

    /// Sets the rate of random input events to a neuron, in events per second. At
    /// each step the neuron receives an event with probability `rate * dt`. Zero
    /// stops them.
    ///
    /// The neuron keeps its refractory period unless [`Fly::set_exempt`] says
    /// otherwise; [`Fly::drive`] does both, as the published model does.
    pub fn set_rate(&mut self, neuron: u32, hz: f64) -> Result<(), KernelError> {
        self.check(neuron)?;
        self.input.set_rate(&self.net.model, self.seed, neuron, hz)
    }

    /// The rate of random input events to a neuron.
    pub fn rate(&self, neuron: u32) -> f64 {
        self.input.rate(neuron)
    }

    /// Stops all random input.
    pub fn clear_rates(&mut self) {
        self.input.clear_rates();
    }

    /// Gives a neuron no refractory period, or gives it back. The published model
    /// does this for every neuron it drives, so that the neuron follows its input
    /// rate.
    pub fn set_exempt(&mut self, neuron: u32, exempt: bool) -> Result<(), KernelError> {
        let index = self.check(neuron)?;
        self.exempt.set(index, self.neuron_count(), exempt);
        Ok(())
    }

    /// Whether a neuron has no refractory period.
    pub fn is_exempt(&self, neuron: u32) -> bool {
        self.exempt.get(neuron as usize)
    }

    /// Drives a neuron as the published model does: random input at `hz`, and no
    /// refractory period. A rate of zero stops the input; the neuron stays exempt
    /// until [`Fly::set_exempt`] says otherwise.
    pub fn drive(&mut self, neuron: u32, hz: f64) -> Result<(), KernelError> {
        self.set_rate(neuron, hz)?;
        self.set_exempt(neuron, true)
    }

    /// Holds a current on a neuron, given as the depolarisation in millivolts the
    /// neuron would settle at with no other input. Zero removes it.
    ///
    /// A neuron at rest needs more than the threshold's distance from rest (7 mV in
    /// the published model) to fire from a current alone. Unlike an input event, a
    /// current leaves the neuron free to respond to the network as well. A frozen
    /// neuron ignores it, as it ignores everything.
    pub fn set_current(&mut self, neuron: u32, millivolts: f64) -> Result<(), KernelError> {
        let index = self.check(neuron)?;
        let value = R::from_f64(millivolts);
        if !millivolts.is_finite() || !value.to_f64().is_finite() {
            return Err(KernelError::Current { neuron, millivolts });
        }
        if self.current.is_empty() {
            if millivolts == 0.0 {
                return Ok(());
            }
            self.current = vec![R::ZERO; self.neuron_count()];
        }
        self.current[index] = value;
        if self.kernel == Kernel::Lazy && millivolts != 0.0 {
            self.keep_awake(index);
        }
        Ok(())
    }

    /// The current held on a neuron, in millivolts.
    pub fn current(&self, neuron: u32) -> f64 {
        self.current
            .get(neuron as usize)
            .map_or(0.0, |current| current.to_f64())
    }

    /// Removes every held current, the senders' too.
    pub fn clear_currents(&mut self) {
        self.current.clear();
        if let Some(graded) = self.graded.as_deref_mut() {
            for sender in &mut graded.senders {
                sender.current = R::ZERO;
            }
        }
    }

    /// Lazy kernel: a neuron with a held current is stepped at every step, because
    /// the current can carry it to threshold with no input arriving. This brings
    /// its stored state up to date and puts it on the list of awake neurons.
    fn keep_awake(&mut self, neuron: usize) {
        self.catch_up_stored(neuron);
        let cell = &mut self.cells[neuron];
        if cell.flags & AWAKE == 0 {
            cell.flags |= AWAKE;
            self.awake.push(neuron as u32);
        }
    }

    /// Lazy kernel: wakes every neuron that holds a current, every graded
    /// neuron, and every neuron tracked by an extracellular field pool, after
    /// the cells were put to rest. A graded neuron at rest has still to send
    /// its release at rest.
    fn wake_driven(&mut self) {
        if self.kernel == Kernel::Lazy {
            for neuron in 0..self.current.len() {
                if self.current[neuron] != R::ZERO {
                    self.keep_awake(neuron);
                }
            }
            for neuron in 0..self.v_leak.len() {
                if self.v_leak[neuron] != R::ZERO {
                    self.keep_awake(neuron);
                }
            }
            let graded = self.graded_neurons();
            for neuron in graded {
                self.keep_awake(neuron as usize);
            }
            let tracked: Vec<u32> = self
                .graded
                .as_deref()
                .and_then(|g| g.fields.as_ref())
                .map(|fields| {
                    (0u32..)
                        .zip(&fields.tracked)
                        .filter_map(|(neuron, &on)| on.then_some(neuron))
                        .collect()
                })
                .unwrap_or_default();
            for neuron in tracked {
                self.keep_awake(neuron as usize);
            }
        }
    }

    /// Lazy kernel: brings a neuron's stored state up to date and has it stepped,
    /// before something about it is changed that the step will have to look at
    /// again. Does nothing in the dense kernel, which steps every neuron.
    fn touch(&mut self, neuron: usize) {
        if self.kernel == Kernel::Lazy {
            self.keep_awake(neuron);
        }
    }

    /// Schedules input events at given steps: `(step, neuron)` pairs in ascending
    /// order without repeats, none before the current step or before an event
    /// already scheduled.
    pub fn add_events(&mut self, events: &[(u64, u32)]) -> Result<(), KernelError> {
        self.input
            .add_events(self.step, self.neuron_count(), events)
    }

    /// The number of scheduled input events not yet delivered.
    pub fn pending_events(&self) -> usize {
        self.input.events().count()
    }

    // ---- per-fly changes -------------------------------------------------------

    /// Silences a neuron or lets it speak again. A silenced neuron receives input
    /// and fires as before; its spikes are counted and delivered to no one.
    /// Spikes already in transit when it is silenced still arrive.
    pub fn set_silenced(&mut self, neuron: u32, silenced: bool) -> Result<(), KernelError> {
        let index = self.check(neuron)?;
        self.silenced.set(index, self.neuron_count(), silenced);
        if self.is_graded(neuron) {
            // Its release goes to zero, or comes back, at the next step.
            self.touch(index);
        }
        Ok(())
    }

    pub fn is_silenced(&self, neuron: u32) -> bool {
        self.silenced.get(neuron as usize)
    }

    /// Sets a neuron's gain: a factor on the synaptic input it receives. 1 is
    /// neutral, 0 makes it deaf to other neurons, 2 doubles their effect. External
    /// input events are not scaled.
    ///
    /// Nothing in the kernel changes a gain by itself. It is the place where a slow
    /// influence from outside the fast network (hunger, a modulator) acts on how
    /// strongly a neuron responds. A fly whose gains are all 1 runs exactly as if
    /// gains did not exist.
    pub fn set_gain(&mut self, neuron: u32, gain: f64) -> Result<(), KernelError> {
        let index = self.check(neuron)?;
        let value = R::from_f64(gain);
        if !gain.is_finite() || !value.to_f64().is_finite() || gain < 0.0 {
            return Err(KernelError::Gain { neuron, gain });
        }
        if self.gain.is_empty() {
            if gain == 1.0 {
                return Ok(());
            }
            self.gain = vec![R::ONE; self.neuron_count()];
        }
        if self.graded.is_some() {
            // The gain scales the level its graded inputs hold it at.
            self.touch(index);
        }
        self.gain[index] = value;
        Ok(())
    }

    /// A neuron's gain.
    pub fn gain(&self, neuron: u32) -> f64 {
        self.gain
            .get(neuron as usize)
            .map_or(1.0, |gain| gain.to_f64())
    }

    /// Sets the signed contact count from one neuron to another for this fly only.
    /// The pair need not be connected in the graph. Spikes already in transit are
    /// delivered with the weight in force when they arrive.
    pub fn set_weight(
        &mut self,
        source: u32,
        target: u32,
        contacts: i32,
    ) -> Result<(), KernelError> {
        self.check(source)?;
        self.check(target)?;
        let before = self.overlay.weight(&self.net.graph, source, target);
        self.overlay
            .set_weight(&self.net.graph, source, target, contacts)?;
        if self.is_graded(source) {
            // What the sender's release holds on the target follows the contacts.
            self.touch(target as usize);
            let graded = self.graded.as_deref_mut().expect("a graded neuron");
            let arrived = i64::from(graded.arrived(source));
            graded.pull[target as usize] += (i64::from(contacts) - i64::from(before)) * arrived;
            if let Some(cond) = self.conductance.as_deref_mut() {
                cond.recompute_pulls(&self.net.graph, &self.overlay, graded);
            }
        }
        Ok(())
    }

    /// The signed contact count from one neuron to another as this fly sees it.
    pub fn weight(&self, source: u32, target: u32) -> Result<i32, KernelError> {
        self.check(source)?;
        self.check(target)?;
        Ok(self.overlay.weight(&self.net.graph, source, target))
    }

    /// This fly's weight changes.
    pub fn overlay(&self) -> &Overlay {
        &self.overlay
    }

    /// Removes this fly's weight changes.
    pub fn clear_overlay(&mut self) {
        let changes: Vec<(u32, u32, i32)> = self
            .overlay
            .entries()
            .filter(|&(source, _, _)| self.is_graded(source))
            .collect();
        for (source, target, change) in changes {
            self.touch(target as usize);
            let graded = self.graded.as_deref_mut().expect("a graded neuron");
            let arrived = i64::from(graded.arrived(source));
            graded.pull[target as usize] -= i64::from(change) * arrived;
        }
        self.overlay.clear();
        if let (Some(cond), Some(graded)) =
            (self.conductance.as_deref_mut(), self.graded.as_deref())
        {
            cond.recompute_pulls(&self.net.graph, &self.overlay, graded);
        }
    }

    // ---- per-neuron kinetics and conductance-based shunting --------------------

    /// Sets one neuron's membrane time constant, in milliseconds.
    ///
    /// Setting it back to the model's `tau_membrane` restores the default. A fly
    /// whose neurons all use the model default pays no overhead and produces
    /// bit-for-bit identical results and checkpoints.
    pub fn set_tau_membrane(&mut self, neuron: u32, tau_ms: f64) -> Result<(), KernelError> {
        let index = self.check(neuron)?;
        if !tau_ms.is_finite() || tau_ms <= 0.0 {
            return Err(KernelError::Model(format!(
                "tau_membrane for neuron {neuron} is {tau_ms}; it must be positive and finite"
            )));
        }
        if self.kinetics.is_none() && tau_ms.to_bits() == self.net.model.tau_membrane.to_bits() {
            return Ok(());
        }
        // Bring any sleeping state up to `self.step` under the old tau_m first.
        self.touch(index);
        let neurons = self.neuron_count();
        let model = self.net.model;
        let tau_adapt = self.release.adapt;
        let kinetics = self
            .kinetics
            .get_or_insert_with(|| Box::new(MembraneKinetics::new(neurons, &model, tau_adapt)));
        kinetics.set(index, tau_ms, &model, tau_adapt)?;
        if kinetics.is_neutral() {
            self.kinetics = None;
        }
        if let Some(graded) = self.graded.as_deref_mut() {
            graded.refresh_neuron_adapt_tau_m(index, &model, tau_ms)?;
        }
        Ok(())
    }

    /// One neuron's membrane time constant, in milliseconds.
    pub fn tau_membrane(&self, neuron: u32) -> f64 {
        let index = neuron as usize;
        if index >= self.neuron_count() {
            return self.net.model.tau_membrane;
        }
        self.kinetics
            .as_deref()
            .map_or(self.net.model.tau_membrane, |k| k.tau_ms(index))
    }

    /// Sets one neuron's leak reversal potential offset relative to `v_rest`,
    /// in millivolts (`0.0` restores the published default).
    ///
    /// Unlike [`Fly::set_current`] (an experimenter's stimulus), this is an
    /// intrinsic membrane property (for instance, `L1`–`L3`'s `+30 mV`
    /// depolarised leak reversal relative to medulla cells in `Borst 2025`).
    pub fn set_v_leak(&mut self, neuron: u32, offset_mv: f64) -> Result<(), KernelError> {
        let index = self.check(neuron)?;
        let value = R::from_f64(offset_mv);
        if !offset_mv.is_finite() || !value.to_f64().is_finite() {
            return Err(KernelError::Model(format!(
                "v_leak for neuron {neuron} is {offset_mv}; it must be finite"
            )));
        }
        if self.v_leak.is_empty() && value == R::ZERO {
            return Ok(());
        }
        if self.kernel == Kernel::Lazy {
            if value != R::ZERO {
                self.keep_awake(index);
            } else {
                self.catch_up_stored(index);
            }
        }
        if self.v_leak.is_empty() {
            self.v_leak = vec![R::ZERO; self.neuron_count()];
        }
        self.v_leak[index] = value;
        if value == R::ZERO && self.v_leak.iter().all(|&v| v == R::ZERO) {
            self.v_leak.clear();
        }
        Ok(())
    }

    /// One neuron's leak reversal potential offset relative to `v_rest`, in
    /// millivolts (`0.0` by default).
    pub fn v_leak(&self, neuron: u32) -> f64 {
        let index = neuron as usize;
        self.v_leak.get(index).map_or(0.0, |v| v.to_f64())
    }

    /// Marks one neuron as conductance-based with reversal potentials `e_exc`
    /// (`> 0`) and `e_inh` (`< 0`), both in millivolts relative to `v_rest`.
    ///
    /// At `u = 0` (rest), synaptic driving force matches the published
    /// current-based model; away from rest, excitatory and inhibitory
    /// conductances add in the total conductance denominator, creating divisive
    /// shunting inhibition and bounding voltage within `[e_inh, e_exc]` when no
    /// external current is held (`vault/design/shunting and cell kinetics.md`).
    pub fn set_conductance(
        &mut self,
        neuron: u32,
        e_exc: f64,
        e_inh: f64,
    ) -> Result<(), KernelError> {
        let index = self.check(neuron)?;
        if !e_exc.is_finite() || e_exc <= 0.0 {
            return Err(KernelError::Model(format!(
                "e_exc for neuron {neuron} is {e_exc}; it must be positive and finite"
            )));
        }
        if !e_inh.is_finite() || e_inh >= 0.0 {
            return Err(KernelError::Model(format!(
                "e_inh for neuron {neuron} is {e_inh}; it must be negative and finite"
            )));
        }
        self.touch(index);
        let neurons = self.neuron_count();
        let cond = self
            .conductance
            .get_or_insert_with(|| Box::new(Conductance::new(neurons)));
        let was_cond = cond.is_conductance(index);
        cond.set(index, e_exc, e_inh)?;
        if !was_cond {
            if let Some(graded) = self.graded.as_deref()
                && (graded.pull[index] != 0 || self.step > 0)
            {
                cond.recompute_pulls(&self.net.graph, &self.overlay, graded);
            }
            let g = self.cells[index].g;
            if g > R::ZERO {
                cond.g_e[index] = g;
                cond.g_i[index] = R::ZERO;
            } else {
                cond.g_e[index] = R::ZERO;
                cond.g_i[index] = R::ZERO - g;
            }
        }
        Ok(())
    }

    /// Returns one neuron to the published additive current-based synapse model.
    pub fn clear_conductance(&mut self, neuron: u32) -> Result<(), KernelError> {
        let index = self.check(neuron)?;
        if let Some(cond) = self.conductance.as_deref_mut()
            && cond.is_conductance(index)
        {
            self.touch(index);
            let cond = self
                .conductance
                .as_deref_mut()
                .expect("conductance present");
            cond.clear(index);
            if cond.is_neutral() {
                self.conductance = None;
            }
        }
        Ok(())
    }

    /// One neuron's conductance reversal potentials `(e_exc, e_inh)` relative to
    /// `v_rest` in millivolts, or `None` if it uses additive current synapses.
    pub fn conductance(&self, neuron: u32) -> Option<(f64, f64)> {
        let index = neuron as usize;
        if index >= self.neuron_count() {
            return None;
        }
        self.conductance
            .as_deref()
            .and_then(|c| c.params(index))
            .map(|p| (p.e_exc, p.e_inh))
    }

    /// One neuron's current excitatory and inhibitory conductances `(g_e, g_i)`
    /// in millivolts of resting driving force. `(0.0, 0.0)` for additive neurons.
    pub fn conductances(&self, neuron: u32) -> (f64, f64) {
        let index = neuron as usize;
        if index >= self.neuron_count() {
            return (0.0, 0.0);
        }
        self.conductance
            .as_deref()
            .filter(|c| c.is_conductance(index))
            .map_or((0.0, 0.0), |c| {
                (c.g_e[index].to_f64(), c.g_i[index].to_f64())
            })
    }

    // ---- graded neurons --------------------------------------------------------

    /// The constants graded neurons release by.
    pub fn release(&self) -> Release {
        self.release
    }

    /// Sets the constants graded neurons release by. Refused once a neuron is
    /// graded or anything is in transit: release is counted in steps, and a step
    /// of another size would change the meaning of what has been sent.
    pub fn set_release(&mut self, release: Release) -> Result<(), KernelError> {
        release.validate()?;
        if self
            .graded
            .as_deref()
            .is_some_and(|graded| !graded.is_neutral())
        {
            return Err(KernelError::Release(
                "it cannot be changed while a neuron is graded; set it first".to_owned(),
            ));
        }
        self.release = release;
        self.graded = None;
        if let Some(kinetics) = self.kinetics.as_deref_mut() {
            kinetics.refresh_adapt(&self.net.model, release.adapt);
        }
        Ok(())
    }

    /// Sets one neuron's graded release adaptation time constant, in
    /// milliseconds (`0.0` = sustained / non-adapting).
    ///
    /// Setting it back to [`Release::adapt`] restores the default. A fly whose
    /// neurons all share [`Release::adapt`] pays no overhead and produces
    /// bit-for-bit identical results and checkpoints.
    pub fn set_release_adapt(&mut self, neuron: u32, tau_ms: f64) -> Result<(), KernelError> {
        let index = self.check(neuron)?;
        if !tau_ms.is_finite() || tau_ms < 0.0 {
            return Err(KernelError::Release(format!(
                "release_adapt for neuron {neuron} is {tau_ms}; it cannot be negative or non-finite"
            )));
        }
        if self
            .graded
            .as_deref()
            .is_none_or(|g| g.per_neuron_adapt.is_none())
            && tau_ms.to_bits() == self.release.adapt.to_bits()
        {
            return Ok(());
        }
        // Bring any sleeping state up to `self.step` under the old adaptation
        // setting first, and wake the neuron so Dense and Lazy agree.
        self.touch(index);
        let neurons = self.neuron_count();
        let model = self.net.model;
        let release = self.release;
        let tau_m = self.tau_membrane(neuron);
        let kinetics = self.kinetics.as_deref();
        let graded = self
            .graded
            .get_or_insert_with(|| Box::new(Graded::new(neurons, &model, release)));
        graded.set_neuron_adapt(index, tau_ms, &model, tau_m, kinetics)?;
        if graded.is_neutral() {
            self.graded = None;
        }
        Ok(())
    }

    /// One neuron's graded release adaptation time constant, in milliseconds
    /// (`0.0` = sustained / non-adapting).
    pub fn release_adapt(&self, neuron: u32) -> f64 {
        let index = neuron as usize;
        if index >= self.neuron_count() {
            return self.release.adapt;
        }
        self.graded
            .as_deref()
            .map_or(self.release.adapt, |g| g.neuron_adapt_tau(index))
    }

    /// Marks a neuron graded (tonic), or makes it a spiking neuron again.
    ///
    /// A graded neuron never fires. It releases by its voltage
    /// ([`Release::of`]), and each change of its release reaches its targets a
    /// delay later ([`super::graded`]). A neuron just marked has sent nothing: it
    /// sends its release at the next step. One unmarked takes back at once what
    /// it was releasing, and what it had in transit is dropped.
    pub fn set_graded(&mut self, neuron: u32, graded: bool) -> Result<(), KernelError> {
        self.set_graded_kind(
            neuron,
            if graded {
                GradedKind::Tonic
            } else {
                GradedKind::Spiking
            },
        )
    }

    /// Sets how a neuron signals: spiking, tonic graded, or half-wave rectified
    /// graded ([`GradedKind`]).
    pub fn set_graded_kind(&mut self, neuron: u32, kind: GradedKind) -> Result<(), KernelError> {
        let index = self.check(neuron)?;
        let current = self.graded_kind(neuron);
        if current == kind {
            return Ok(());
        }
        self.touch(index);
        if kind.is_graded() {
            if !current.is_graded() {
                // A graded neuron has no refractory period; clear any left over
                // from spiking so Dense and Lazy send its release on the same step.
                self.cells[index].frozen_until = 0;
            }
            let neurons = self.neuron_count();
            let (model, release) = (self.net.model, self.release);
            let state = self
                .graded
                .get_or_insert_with(|| Box::new(Graded::new(neurons, &model, release)));
            state.kind[index] = kind;
            if !current.is_graded() && !state.adapt.is_empty() {
                state.adapt[index] = R::ZERO;
            }
            return Ok(());
        }
        let net = Arc::clone(&self.net);
        let arrived = i64::from(self.graded.as_deref().map_or(0, |g| g.arrived(neuron)));
        let (targets, counts) = net.graph.out_edges(neuron);
        let stored = targets.iter().zip(counts).map(|(&t, &c)| (t, i32::from(c)));
        let changed: Vec<(u32, i32)> = self.overlay.row(neuron).unwrap_or(&[]).to_vec();
        for (target, contacts) in stored.chain(changed) {
            self.touch(target as usize);
            let state = self.graded.as_deref_mut().expect("a graded neuron");
            state.pull[target as usize] -= i64::from(contacts) * arrived;
        }
        let state = self.graded.as_deref_mut().expect("a graded neuron");
        for list in &mut state.ring {
            list.retain(|&(sender, _)| sender != neuron);
        }
        state.sent[index] = 0;
        if !state.adapt.is_empty() {
            state.adapt[index] = R::ZERO;
        }
        state.kind[index] = GradedKind::Spiking;
        if state.is_neutral() {
            self.graded = None;
            if let Some(cond) = self.conductance.as_deref_mut() {
                cond.pull_exc.fill(0);
                cond.pull_inh.fill(0);
            }
        } else if let (Some(cond), Some(graded)) =
            (self.conductance.as_deref_mut(), self.graded.as_deref())
        {
            cond.recompute_pulls(&self.net.graph, &self.overlay, graded);
        }
        Ok(())
    }

    // ---- senders that are not neurons -----------------------------------------

    /// Adds a sender: a graded cell that is not a neuron of the graph
    /// ([`super::graded`]). It releases by its voltage onto `targets`, given as
    /// neurons with signed contacts, and its voltage follows the current held on
    /// it ([`Fly::set_sender_current`]) and nothing else. Returns its number;
    /// senders are numbered from 0 in the order they are added.
    ///
    /// It is for what stands in for cells a dataset lacks. A sender just added
    /// is at rest and has sent nothing: it sends its release at rest at the next
    /// step, as a neuron just marked graded does.
    pub fn add_sender(&mut self, targets: &[(u32, i32)]) -> Result<u32, KernelError> {
        let mut edges = Vec::with_capacity(targets.len());
        for &(target, contacts) in targets {
            self.check(target)?;
            if contacts != 0 {
                edges.push((target, contacts));
            }
        }
        edges.sort_unstable();
        if let Some(pair) = edges.windows(2).find(|pair| pair[0].0 == pair[1].0) {
            return Err(KernelError::Release(format!(
                "a sender names neuron {} twice among its targets",
                pair[0].0
            )));
        }
        let neurons = self.neuron_count();
        let (model, release) = (self.net.model, self.release);
        let state = self
            .graded
            .get_or_insert_with(|| Box::new(Graded::new(neurons, &model, release)));
        state.senders.push(Sender {
            current: R::ZERO,
            u: R::ZERO,
            adapt: R::ZERO,
            edges,
        });
        state.sent.push(0);
        if let Some(fields) = &mut state.fields {
            fields.membership.push(u32::MAX);
        }
        Ok(state.senders.len() as u32 - 1)
    }

    /// The number of senders that are not neurons.
    pub fn senders(&self) -> usize {
        self.graded
            .as_deref()
            .map_or(0, |graded| graded.senders.len())
    }

    fn sender(&self, sender: u32) -> Result<&Sender<R>, KernelError> {
        self.graded
            .as_deref()
            .and_then(|graded| graded.senders.get(sender as usize))
            .ok_or_else(|| KernelError::Release(format!("there is no sender {sender}")))
    }

    /// Holds a current on a sender, in the millivolts it would settle at.
    pub fn set_sender_current(&mut self, sender: u32, millivolts: f64) -> Result<(), KernelError> {
        self.sender(sender)?;
        let value = R::from_f64(millivolts);
        if !millivolts.is_finite() || !value.to_f64().is_finite() {
            return Err(KernelError::Release(format!(
                "a current of {millivolts} mV on sender {sender}"
            )));
        }
        let state = self.graded.as_deref_mut().expect("a fly with a sender");
        state.senders[sender as usize].current = value;
        Ok(())
    }

    /// The current held on a sender, in millivolts.
    pub fn sender_current(&self, sender: u32) -> Result<f64, KernelError> {
        Ok(self.sender(sender)?.current.to_f64())
    }

    /// A sender's voltage above rest, in millivolts.
    pub fn sender_voltage(&self, sender: u32) -> Result<f64, KernelError> {
        Ok(self.sender(sender)?.u.to_f64())
    }

    /// A sender's targets with their signed contacts, ascending by target.
    pub fn sender_targets(&self, sender: u32) -> Result<&[(u32, i32)], KernelError> {
        Ok(&self.sender(sender)?.edges)
    }

    /// The release a sender last sent, in steps of [`Release::step`].
    pub fn sender_sent(&self, sender: u32) -> Result<i32, KernelError> {
        self.sender(sender)?;
        let graded = self.graded.as_deref().expect("a fly with a sender");
        Ok(graded.sent[graded.kind.len() + sender as usize])
    }

    /// A sender's adapted baseline voltage above rest, in millivolts.
    pub fn sender_adapt(&self, sender: u32) -> Result<f64, KernelError> {
        Ok(self.sender(sender)?.adapt.to_f64())
    }

    /// Removes every sender. Each takes back at once what it was releasing, and
    /// what it had in transit is dropped, as for a neuron no longer graded.
    pub fn clear_senders(&mut self) {
        let neurons = self.neuron_count();
        let Some(senders) = self
            .graded
            .as_deref_mut()
            .map(|graded| std::mem::take(&mut graded.senders))
        else {
            return;
        };
        for (number, sender) in (neurons as u32..).zip(&senders) {
            let arrived = i64::from(self.graded.as_deref().map_or(0, |g| g.arrived(number)));
            for &(target, contacts) in &sender.edges {
                self.touch(target as usize);
                let state = self.graded.as_deref_mut().expect("a fly with a sender");
                state.pull[target as usize] -= i64::from(contacts) * arrived;
            }
        }
        let state = self.graded.as_deref_mut().expect("a fly with a sender");
        for list in &mut state.ring {
            list.retain(|&(sender, _)| (sender as usize) < neurons);
        }
        state.sent.truncate(neurons);
        if let Some(fields) = &mut state.fields {
            let references_sender = fields.compartments.iter().any(|c| {
                c.sources.iter().any(|&(id, _)| id as usize >= neurons)
                    || c.members.iter().any(|&id| id as usize >= neurons)
            });
            if references_sender {
                state.fields = None;
            } else {
                fields.membership.truncate(neurons);
            }
        }
        if state.is_neutral() {
            self.graded = None;
            if let Some(cond) = self.conductance.as_deref_mut() {
                cond.pull_exc.fill(0);
                cond.pull_inh.fill(0);
            }
        } else if let (Some(cond), Some(graded)) =
            (self.conductance.as_deref_mut(), self.graded.as_deref())
        {
            cond.recompute_pulls(&self.net.graph, &self.overlay, graded);
        }
    }

    // ---- extracellular field pools --------------------------------------------

    /// Installs extracellular field compartments whose slow pooled potentials
    /// are subtracted from their member graded cells' voltages before release.
    pub fn set_field_pools(
        &mut self,
        tau_ms: f64,
        compartments: &[FieldCompartment],
    ) -> Result<(), KernelError> {
        let neurons = self.neuron_count();
        let senders = self.senders();
        let model = self.net.model;
        let pools = FieldPools::new(&model, neurons, senders, tau_ms, compartments)?;
        let tracked: Vec<u32> = (0u32..)
            .zip(&pools.tracked)
            .filter_map(|(neuron, &on)| on.then_some(neuron))
            .collect();
        let release = self.release;
        let state = self
            .graded
            .get_or_insert_with(|| Box::new(Graded::new(neurons, &model, release)));
        state.fields = Some(pools);
        for neuron in tracked {
            self.touch(neuron as usize);
        }
        Ok(())
    }

    /// Removes any installed extracellular field pools.
    pub fn clear_field_pools(&mut self) {
        if let Some(state) = self.graded.as_deref_mut() {
            state.fields = None;
            if state.is_neutral() {
                self.graded = None;
            }
        }
    }

    /// The current extracellular potential of one compartment, in millivolts.
    pub fn field_potential(&self, compartment: usize) -> Option<f64> {
        self.graded
            .as_deref()
            .and_then(|g| g.fields.as_ref())
            .and_then(|fields| fields.compartments.get(compartment))
            .map(|c| c.potential.to_f64())
    }

    /// A graded neuron's adapted baseline voltage above rest, in millivolts.
    /// Zero when adaptation is off or the neuron is not graded.
    pub fn adapt(&self, neuron: u32) -> f64 {
        let index = neuron as usize;
        if index >= self.neuron_count() {
            return 0.0;
        }
        self.state_adapt(index).to_f64()
    }

    /// How a neuron signals: spiking, tonic graded, or rectified graded.
    pub fn graded_kind(&self, neuron: u32) -> GradedKind {
        self.graded.as_deref().map_or(GradedKind::Spiking, |g| {
            g.kind
                .get(neuron as usize)
                .copied()
                .unwrap_or(GradedKind::Spiking)
        })
    }

    /// Whether a neuron is graded (either tonic or rectified).
    pub fn is_graded(&self, neuron: u32) -> bool {
        self.graded_kind(neuron).is_graded()
    }

    /// Whether a neuron is a half-wave rectified graded neuron.
    pub fn is_rectified(&self, neuron: u32) -> bool {
        self.graded_kind(neuron).is_rectified()
    }

    /// The graded neurons (both tonic and rectified), ascending.
    pub fn graded_neurons(&self) -> Vec<u32> {
        self.graded.as_deref().map_or_else(Vec::new, |graded| {
            (0u32..)
                .zip(&graded.kind)
                .filter_map(|(neuron, &kind)| kind.is_graded().then_some(neuron))
                .collect()
        })
    }

    /// The half-wave rectified graded neurons, ascending.
    pub fn rectified_neurons(&self) -> Vec<u32> {
        self.graded.as_deref().map_or_else(Vec::new, |graded| {
            (0u32..)
                .zip(&graded.kind)
                .filter_map(|(neuron, &kind)| kind.is_rectified().then_some(neuron))
                .collect()
        })
    }

    /// The release a graded neuron last sent, in steps of [`Release::step`].
    /// Zero for a neuron that is not graded.
    pub fn sent(&self, neuron: u32) -> i32 {
        let index = neuron as usize;
        if index >= self.neuron_count() {
            return 0;
        }
        self.graded
            .as_deref()
            .map_or(0, |graded| graded.sent[index])
    }

    /// The level a neuron's graded inputs hold its synaptic variable at, in
    /// millivolts. Zero for a neuron with no graded input.
    pub fn level(&self, neuron: u32) -> f64 {
        self.graded.as_deref().map_or(0.0, |graded| {
            graded.level(neuron as usize, &self.gain).to_f64()
        })
    }

    // ---- running ---------------------------------------------------------------

    /// Advances the fly by a number of steps.
    ///
    /// The result does not depend on how a run is split into calls. If the spike
    /// log is full the fly stops at a step boundary and says so; nothing is lost,
    /// and the same call can be repeated for the steps that remain.
    pub fn advance(&mut self, steps: u64) -> Result<(), KernelError> {
        for _ in 0..steps {
            if self.step >= LAST_STEP {
                return Err(KernelError::StepLimit);
            }
            if let Some(limit) = self.readout.full() {
                return Err(KernelError::EventLogFull {
                    step: self.step(),
                    limit,
                });
            }
            match self.kernel {
                Kernel::Dense => self.step_dense(),
                Kernel::Lazy => self.step_lazy(),
            }
        }
        Ok(())
    }

    /// Returns the fly to rest at step 0 and forgets scheduled input events. Rates,
    /// held currents, the seed, silencing, gains, weight changes, which neurons are
    /// graded and the readout are kept. A graded neuron has then sent nothing, as
    /// one just marked.
    pub fn reset(&mut self) {
        self.step = 0;
        self.cells.fill(Cell::REST);
        self.ring.iter_mut().for_each(Vec::clear);
        self.awake.clear();
        self.input.clear_events();
        self.stats = Stats::default();
        if let Some(graded) = self.graded.as_deref_mut() {
            graded.rest();
        }
        if let Some(cond) = self.conductance.as_deref_mut() {
            cond.rest();
        }
        self.wake_driven();
    }

    /// Puts every neuron at rest and discards the spikes in transit, without
    /// turning the clock back: the step count, scheduled input events, rates, held
    /// currents, the seed and every per-fly change are kept.
    ///
    /// From here the fly behaves as a new fly would, except that its random input
    /// is the realisation for the steps it is now at.
    pub fn rest(&mut self) {
        self.cells.fill(Cell::REST);
        self.ring.iter_mut().for_each(Vec::clear);
        self.awake.clear();
        if let Some(graded) = self.graded.as_deref_mut() {
            graded.rest();
        }
        if let Some(cond) = self.conductance.as_deref_mut() {
            cond.rest();
        }
        self.wake_driven();
    }

    // ---- reading ---------------------------------------------------------------

    /// A neuron's voltage in millivolts. Reading never changes the fly.
    pub fn voltage(&self, neuron: u32) -> f64 {
        self.net.model.v_rest + self.state(neuron as usize).0.to_f64()
    }

    /// A neuron's synaptic variable in millivolts. Reading never changes the fly.
    pub fn synaptic(&self, neuron: u32) -> f64 {
        self.state(neuron as usize).1.to_f64()
    }

    /// Every neuron's voltage above rest and synaptic variable, as the kernel holds
    /// them.
    pub fn states(&self) -> (Vec<R>, Vec<R>) {
        (0..self.neuron_count())
            .map(|neuron| self.state(neuron))
            .unzip()
    }

    /// Whether a neuron is frozen at the next step.
    pub fn is_frozen(&self, neuron: u32) -> bool {
        self.step < self.cells[neuron as usize].frozen_until
    }

    /// The spike counters and the spike log.
    pub fn readout(&self) -> &Readout {
        &self.readout
    }

    pub fn readout_mut(&mut self) -> &mut Readout {
        &mut self.readout
    }

    /// The work done so far.
    pub fn stats(&self) -> Stats {
        self.stats
    }

    /// How many neurons the lazy kernel is stepping right now. For the dense
    /// kernel, every neuron.
    pub fn awake_count(&self) -> usize {
        match self.kernel {
            Kernel::Dense => self.neuron_count(),
            Kernel::Lazy => self.awake.len(),
        }
    }

    /// The memory this fly holds, in bytes, not counting the shared network.
    pub fn memory(&self) -> usize {
        use std::mem::size_of;
        let ring: usize = self.ring.iter().map(|list| list.capacity() * 4).sum();
        self.cells.capacity() * size_of::<Cell<R>>()
            + (self.gain.capacity() + self.current.capacity() + self.v_leak.capacity())
                * size_of::<R>()
            + (self.awake.capacity()
                + self.touched.capacity()
                + self.fired.capacity()
                + self.kicked.capacity())
                * 4
            + ring
            + self.exempt.0.capacity()
            + self.silenced.0.capacity()
            + self.graded.as_deref().map_or(0, |graded| {
                let ring: usize = graded.ring.iter().map(|list| list.capacity() * 8).sum();
                let fields = graded.fields.as_ref().map_or(0, |fields| {
                    fields.membership.capacity() * 4
                        + fields.tracked.capacity()
                        + fields.values.capacity() * size_of::<R>()
                        + fields
                            .compartments
                            .iter()
                            .map(|c| {
                                c.sources.capacity() * 8
                                    + c.neighbours.capacity() * 4
                                    + c.members.capacity() * 4
                            })
                            .sum::<usize>()
                });
                graded.kind.capacity()
                    + graded.sent.capacity() * 4
                    + graded.pull.capacity() * 8
                    + graded.adapt.capacity() * size_of::<R>()
                    + graded
                        .per_neuron_adapt
                        .as_ref()
                        .map_or(0, super::graded::PerNeuronAdapt::memory)
                    + ring
                    + fields
                    + graded
                        .senders
                        .iter()
                        .map(|sender| size_of::<Sender<R>>() + sender.edges.capacity() * 8)
                        .sum::<usize>()
            })
            + self.kinetics.as_deref().map_or(0, MembraneKinetics::memory)
            + self.conductance.as_deref().map_or(0, Conductance::memory)
            + self
                .readout
                .neuron_counts()
                .map_or(0, |counts| counts.len() * 4)
    }

    // ---- checkpoints -----------------------------------------------------------

    /// Everything that decides what this fly does next, as bytes: its state, its
    /// seed and step, its input, and its silenced neurons, gains and weight
    /// changes. The readout is not part of it.
    ///
    /// Two flies with equal checkpoints behave identically from here on. A setting
    /// at its neutral value takes no space, so a fly that never used gains or the
    /// overlay has the same checkpoint as one that set them and set them back. The
    /// same holds for graded neurons: the constants of release are part of a
    /// checkpoint once a neuron is graded, and not before.
    pub fn checkpoint(&self) -> Vec<u8> {
        let mut out = Writer::default();
        out.bytes(MAGIC);
        out.u32(self.kernel as u32);
        out.u32(R::BYTES as u32);
        out.u64(self.neuron_count() as u64);
        out.u64(self.net.graph.edge_count() as u64);
        for value in model_values(&self.net.model) {
            out.f64(value);
        }
        out.u64(self.seed);
        out.u32(self.step);

        let column = |pick: fn(&Cell<R>) -> u32| self.cells.iter().map(pick).collect::<Vec<u32>>();
        out.reals(&self.cells.iter().map(|cell| cell.u).collect::<Vec<R>>());
        out.reals(&self.cells.iter().map(|cell| cell.g).collect::<Vec<R>>());
        out.u32s(&column(|cell| cell.frozen_until));
        for list in &self.ring {
            out.u32s(list);
        }
        // Between steps a neuron is awake or asleep and nothing else, so the list
        // of awake neurons says all there is to say about the flags.
        out.u32s(&column(|cell| cell.at));
        out.u32s(&self.awake);

        let rates: Vec<(u32, f64)> = self.input.rates().collect();
        out.u64(rates.len() as u64);
        for (neuron, hz) in rates {
            out.u32(neuron);
            out.f64(hz);
        }
        let events: Vec<u32> = self
            .input
            .events()
            .flat_map(|(step, neuron)| [step, neuron])
            .collect();
        out.u32s(&events);
        out.u32s(&self.exempt.list());
        out.u32s(&self.silenced.list());
        let changed: Vec<u32> = (0u32..)
            .zip(&self.gain)
            .filter_map(|(neuron, gain)| (gain.bits() != R::ONE.bits()).then_some(neuron))
            .collect();
        let gains: Vec<R> = changed
            .iter()
            .map(|&neuron| self.gain[neuron as usize])
            .collect();
        out.u32s(&changed);
        out.reals(&gains);
        let held: Vec<u32> = (0u32..)
            .zip(&self.current)
            .filter_map(|(neuron, current)| (*current != R::ZERO).then_some(neuron))
            .collect();
        let currents: Vec<R> = held
            .iter()
            .map(|&neuron| self.current[neuron as usize])
            .collect();
        out.u32s(&held);
        out.reals(&currents);
        let overlay: Vec<u32> = self
            .overlay
            .entries()
            .flat_map(|(source, target, change)| [source, target, change as u32])
            .collect();
        out.u32s(&overlay);
        // Graded neurons come last and only if there are any, so that a fly
        // without them has the checkpoint it had before they existed.
        if let Some(graded) = self.graded.as_deref().filter(|graded| !graded.is_neutral()) {
            let has_rectified = graded.has_rectified();
            let extended = graded.needs_extended_checkpoint();
            out.bytes(if has_rectified {
                GRADED_WITH_KINDS
            } else if extended {
                GRADED_EXTENDED
            } else if graded.senders.is_empty() {
                GRADED
            } else {
                GRADED_WITH_SENDERS
            });
            let names: &[&str] = if extended {
                &Release::NAMES
            } else {
                &Release::NAMES[..4]
            };
            for &name in names {
                out.f64(graded.release.get(name).expect("a name of its own"));
            }
            let marked = self.graded_neurons();
            let sent: Vec<u32> = marked
                .iter()
                .map(|&neuron| graded.sent[neuron as usize] as u32)
                .collect();
            out.u32s(&marked);
            out.u32s(&sent);
            if has_rectified {
                out.u32s(&self.rectified_neurons());
            }
            if extended && graded.release.is_adapting() {
                let adapted: Vec<R> = marked
                    .iter()
                    .map(|&neuron| graded.adapt[neuron as usize])
                    .collect();
                out.reals(&adapted);
            }
            let pulled: Vec<u32> = (0u32..)
                .zip(&graded.pull)
                .filter_map(|(neuron, &pull)| (pull != 0).then_some(neuron))
                .collect();
            let pulls: Vec<u32> = pulled
                .iter()
                .flat_map(|&neuron| {
                    let pull = graded.pull[neuron as usize] as u64;
                    [pull as u32, (pull >> 32) as u32]
                })
                .collect();
            out.u32s(&pulled);
            out.u32s(&pulls);
            if extended || !graded.senders.is_empty() {
                // What each has sent, then each one's current, voltage, (adapt if
                // extended) and targets.
                let sent: Vec<u32> = graded.sent[graded.kind.len()..]
                    .iter()
                    .map(|&sent| sent as u32)
                    .collect();
                out.u32s(&sent);
                for sender in &graded.senders {
                    out.f64(sender.current.to_f64());
                    out.f64(sender.u.to_f64());
                    if extended {
                        out.f64(sender.adapt.to_f64());
                    }
                    let flat: Vec<u32> = sender
                        .edges
                        .iter()
                        .flat_map(|&(target, contacts)| [target, contacts as u32])
                        .collect();
                    out.u32s(&flat);
                }
            }
            if extended {
                if let Some(fields) = &graded.fields {
                    out.u64(1);
                    out.f64(fields.tau_ms);
                    out.u64(fields.compartments.len() as u64);
                    for c in &fields.compartments {
                        out.f64(c.potential.to_f64());
                        let sources: Vec<u32> = c
                            .sources
                            .iter()
                            .flat_map(|&(id, weight)| [id, weight])
                            .collect();
                        out.u32s(&sources);
                        out.u32s(&c.neighbours);
                        out.u32s(&c.members);
                    }
                } else {
                    out.u64(0);
                }
            }
            for list in &graded.ring {
                let flat: Vec<u32> = list
                    .iter()
                    .flat_map(|&(neuron, change)| [neuron, change as u32])
                    .collect();
                out.u32s(&flat);
            }
        }
        if let Some(kinetics) = self.kinetics.as_deref().filter(|k| !k.is_neutral()) {
            out.bytes(KINETICS);
            let changed: Vec<u32> = (0u32..)
                .zip(&kinetics.index)
                .filter_map(|(neuron, &slot)| (slot != 0).then_some(neuron))
                .collect();
            out.u32s(&changed);
            for &neuron in &changed {
                out.f64(kinetics.tau_ms(neuron as usize));
            }
        }
        if let Some(cond) = self.conductance.as_deref().filter(|c| !c.is_neutral()) {
            out.bytes(CONDUCTANCE);
            let marked: Vec<u32> = (0u32..)
                .zip(&cond.index)
                .filter_map(|(neuron, &slot)| (slot != 0).then_some(neuron))
                .collect();
            out.u32s(&marked);
            for &neuron in &marked {
                let p = cond.params(neuron as usize).expect("marked neuron");
                out.f64(p.e_exc);
                out.f64(p.e_inh);
            }
            let ge_idx: Vec<u32> = (0u32..)
                .zip(&cond.g_e)
                .filter_map(|(neuron, &g)| (g != R::ZERO).then_some(neuron))
                .collect();
            let ge_vals: Vec<R> = ge_idx.iter().map(|&n| cond.g_e[n as usize]).collect();
            out.u32s(&ge_idx);
            out.reals(&ge_vals);
            let gi_idx: Vec<u32> = (0u32..)
                .zip(&cond.g_i)
                .filter_map(|(neuron, &g)| (g != R::ZERO).then_some(neuron))
                .collect();
            let gi_vals: Vec<R> = gi_idx.iter().map(|&n| cond.g_i[n as usize]).collect();
            out.u32s(&gi_idx);
            out.reals(&gi_vals);
            let pe_idx: Vec<u32> = (0u32..)
                .zip(&cond.pull_exc)
                .filter_map(|(neuron, &p)| (p != 0).then_some(neuron))
                .collect();
            let pe_vals: Vec<u32> = pe_idx
                .iter()
                .flat_map(|&n| {
                    let p = cond.pull_exc[n as usize] as u64;
                    [p as u32, (p >> 32) as u32]
                })
                .collect();
            out.u32s(&pe_idx);
            out.u32s(&pe_vals);
            let pi_idx: Vec<u32> = (0u32..)
                .zip(&cond.pull_inh)
                .filter_map(|(neuron, &p)| (p != 0).then_some(neuron))
                .collect();
            let pi_vals: Vec<u32> = pi_idx
                .iter()
                .flat_map(|&n| {
                    let p = cond.pull_inh[n as usize] as u64;
                    [p as u32, (p >> 32) as u32]
                })
                .collect();
            out.u32s(&pi_idx);
            out.u32s(&pi_vals);
        }
        if let Some(graded) = self.graded.as_deref()
            && let Some(per) = &graded.per_neuron_adapt
            && !per.is_neutral()
        {
            out.bytes(PER_ADAPT);
            let changed: Vec<u32> = (0u32..)
                .zip(&per.tau_idx)
                .filter_map(|(neuron, &idx)| (idx != 0).then_some(neuron))
                .collect();
            out.u32s(&changed);
            for &neuron in &changed {
                out.f64(graded.neuron_adapt_tau(neuron as usize));
            }
            if !graded.release.is_adapting() && !graded.adapt.is_empty() {
                out.u64(1);
                let active: Vec<u32> = (0u32..)
                    .zip(&per.pair_slot)
                    .filter_map(|(neuron, &slot)| {
                        (slot != 0 && graded.adapt[neuron as usize] != R::ZERO).then_some(neuron)
                    })
                    .collect();
                let vals: Vec<R> = active.iter().map(|&n| graded.adapt[n as usize]).collect();
                out.u32s(&active);
                out.reals(&vals);
            } else {
                out.u64(0);
            }
        }
        if !self.v_leak.is_empty() {
            out.bytes(VLEAK);
            let changed: Vec<u32> = (0u32..)
                .zip(&self.v_leak)
                .filter_map(|(neuron, &val)| (val != R::ZERO).then_some(neuron))
                .collect();
            let vals: Vec<R> = changed.iter().map(|&n| self.v_leak[n as usize]).collect();
            out.u32s(&changed);
            out.reals(&vals);
        }
        out.0
    }

    /// Puts the fly in the state a checkpoint describes.
    ///
    /// The checkpoint must come from a fly on the same graph and model, with the
    /// same kernel and number type. On failure the fly is unchanged. The readout
    /// is not touched.
    pub fn restore(&mut self, checkpoint: &[u8]) -> Result<(), KernelError> {
        let fail = |message: &str| Err(KernelError::Checkpoint(message.to_owned()));
        let neurons = self.neuron_count();
        let mut read = Reader::new(checkpoint);
        if read.take(MAGIC.len())? != MAGIC {
            return fail("it does not start with the checkpoint magic");
        }
        if read.u32()? != self.kernel as u32 {
            return fail("it was taken from the other kernel");
        }
        if read.u32()? != R::BYTES as u32 {
            return fail("it was taken at another floating-point width");
        }
        if read.u64()? != neurons as u64 || read.u64()? != self.net.graph.edge_count() as u64 {
            return fail("it was taken on another graph");
        }
        for value in model_values(&self.net.model) {
            if read.f64()?.to_bits() != value.to_bits() {
                return fail("it was taken with other model constants");
            }
        }
        let seed = read.u64()?;
        let step = read.u32()?;

        let u: Vec<R> = read.reals()?;
        let g: Vec<R> = read.reals()?;
        let frozen_until = read.u32s()?;
        let ring = (0..self.ring.len())
            .map(|_| read.u32s())
            .collect::<Result<Vec<_>, _>>()?;
        let at = read.u32s()?;
        let awake = read.u32s()?;
        let in_range = |list: &[u32]| list.iter().all(|&neuron| (neuron as usize) < neurons);
        if [u.len(), g.len(), frozen_until.len(), at.len()] != [neurons; 4]
            || !ring.iter().all(|list| in_range(list))
            || !in_range(&awake)
            || (self.kernel == Kernel::Dense && !awake.is_empty())
        {
            return fail("its arrays do not fit the network");
        }
        let mut cells: Vec<Cell<R>> = (0..neurons)
            .map(|neuron| Cell {
                u: u[neuron],
                g: g[neuron],
                frozen_until: frozen_until[neuron],
                at: at[neuron],
                contacts: 0,
                flags: 0,
            })
            .collect();
        for &neuron in &awake {
            if std::mem::replace(&mut cells[neuron as usize].flags, AWAKE) == AWAKE {
                return fail("it lists a neuron as awake twice");
            }
        }

        let mut input = Input::default();
        for _ in 0..read.u64()? {
            let neuron = read.u32()?;
            let hz = read.f64()?;
            self.check(neuron)?;
            input.set_rate(&self.net.model, seed, neuron, hz)?;
        }
        let events = read.u32s()?;
        if events.len() % 2 != 0 {
            return fail("its event list is cut short");
        }
        let events: Vec<(u64, u32)> = events
            .chunks_exact(2)
            .map(|pair| (u64::from(pair[0]), pair[1]))
            .collect();
        input.add_events(step, neurons, &events)?;

        let mut exempt = Flags::default();
        let mut silenced = Flags::default();
        for (flags, list) in [(&mut exempt, read.u32s()?), (&mut silenced, read.u32s()?)] {
            if !in_range(&list) {
                return fail("it names a neuron the network does not have");
            }
            for neuron in list {
                flags.set(neuron as usize, neurons, true);
            }
        }
        let changed = read.u32s()?;
        let gains: Vec<R> = read.reals()?;
        if changed.len() != gains.len() || !in_range(&changed) {
            return fail("its gains do not fit the network");
        }
        let mut gain = Vec::new();
        if !changed.is_empty() {
            gain = vec![R::ONE; neurons];
            for (&neuron, &value) in changed.iter().zip(&gains) {
                gain[neuron as usize] = value;
            }
        }
        let held = read.u32s()?;
        let currents: Vec<R> = read.reals()?;
        if held.len() != currents.len() || !in_range(&held) {
            return fail("its currents do not fit the network");
        }
        let mut current = Vec::new();
        if !held.is_empty() {
            current = vec![R::ZERO; neurons];
            for (&neuron, &value) in held.iter().zip(&currents) {
                current[neuron as usize] = value;
            }
        }
        let overlay = read.u32s()?;
        if overlay.len() % 3 != 0 {
            return fail("its weight changes are cut short");
        }
        let overlay = Overlay::from_entries(
            &self.net.graph,
            overlay
                .chunks_exact(3)
                .map(|entry| (entry[0], entry[1], entry[2] as i32)),
        )?;
        let is_graded_tag = |tag: &[u8]| {
            tag == GRADED
                || tag == GRADED_WITH_SENDERS
                || tag == GRADED_EXTENDED
                || tag == GRADED_WITH_KINDS
        };
        let mut graded = if read.peek(GRADED.len()).is_some_and(is_graded_tag) {
            let heading = read.take(GRADED.len())?;
            let has_kinds = heading == GRADED_WITH_KINDS;
            let extended = heading == GRADED_EXTENDED || has_kinds;
            let with_senders = heading == GRADED_WITH_SENDERS || extended;
            let mut release = Release::proposed();
            let names: &[&str] = if extended {
                &Release::NAMES
            } else {
                &Release::NAMES[..4]
            };
            for &name in names {
                release.set(name, read.f64()?).expect("a name of its own");
            }
            release.validate()?;
            let mut graded = Graded::new(neurons, &self.net.model, release);
            let marked = read.u32s()?;
            let sent = read.u32s()?;
            let rectified = if has_kinds { read.u32s()? } else { Vec::new() };
            let adapted = if extended && release.is_adapting() {
                read.reals::<R>()?
            } else {
                Vec::new()
            };
            let pulled = read.u32s()?;
            let pulls = read.u32s()?;
            if !in_range(&marked)
                || !in_range(&rectified)
                || !in_range(&pulled)
                || sent.len() != marked.len()
                || (extended && release.is_adapting() && adapted.len() != marked.len())
                || pulls.len() != pulled.len() * 2
            {
                return fail("its graded neurons do not fit the network");
            }
            for (idx, (&neuron, &sent)) in marked.iter().zip(&sent).enumerate() {
                if !(0..=release.ceiling()).contains(&(sent as i32)) {
                    return fail("it holds a release beyond the ceiling");
                }
                graded.kind[neuron as usize] = GradedKind::Tonic;
                graded.sent[neuron as usize] = sent as i32;
                if extended && release.is_adapting() {
                    graded.adapt[neuron as usize] = adapted[idx];
                }
            }
            for &neuron in &rectified {
                if graded.kind[neuron as usize] != GradedKind::Tonic {
                    return fail("it lists a rectified neuron that is not marked graded");
                }
                graded.kind[neuron as usize] = GradedKind::Rectified;
            }
            for (&neuron, pull) in pulled.iter().zip(pulls.chunks_exact(2)) {
                let pull = u64::from(pull[0]) | (u64::from(pull[1]) << 32);
                graded.pull[neuron as usize] = pull as i64;
            }
            if with_senders {
                for sent in read.u32s()? {
                    if !(0..=release.ceiling()).contains(&(sent as i32)) {
                        return fail("it holds a release beyond the ceiling");
                    }
                    graded.sent.push(sent as i32);
                }
                for _ in neurons..graded.sent.len() {
                    let (current, u) = (read.f64()?, read.f64()?);
                    let adapt = if extended { read.f64()? } else { 0.0 };
                    let flat = read.u32s()?;
                    if !current.is_finite()
                        || !u.is_finite()
                        || !adapt.is_finite()
                        || flat.len() % 2 != 0
                        || !flat.iter().step_by(2).all(|&n| (n as usize) < neurons)
                    {
                        return fail("a sender of its does not fit the network");
                    }
                    graded.senders.push(Sender {
                        current: R::from_f64(current),
                        u: R::from_f64(u),
                        adapt: R::from_f64(adapt),
                        edges: flat
                            .chunks_exact(2)
                            .map(|pair| (pair[0], pair[1] as i32))
                            .collect(),
                    });
                }
            }
            if extended {
                match read.u64()? {
                    0 => {}
                    1 => {
                        let tau_ms = read.f64()?;
                        let count = usize::try_from(read.u64()?).map_err(|_| {
                            KernelError::Checkpoint("too many field pools".to_owned())
                        })?;
                        let mut specs = Vec::with_capacity(count);
                        let mut potentials = Vec::with_capacity(count);
                        for _ in 0..count {
                            let potential = read.f64()?;
                            if !potential.is_finite() {
                                return fail("a field pool potential is not finite");
                            }
                            let sources_flat = read.u32s()?;
                            if sources_flat.len() % 2 != 0 {
                                return fail("a field pool source list is cut short");
                            }
                            let sources = sources_flat
                                .chunks_exact(2)
                                .map(|pair| (pair[0], pair[1]))
                                .collect();
                            let neighbours = read.u32s()?;
                            let members = read.u32s()?;
                            specs.push(FieldCompartment {
                                sources,
                                neighbours,
                                members,
                            });
                            potentials.push(R::from_f64(potential));
                        }
                        let mut pools = FieldPools::new(
                            &self.net.model,
                            neurons,
                            graded.senders.len(),
                            tau_ms,
                            &specs,
                        )?;
                        for (c, potential) in pools.compartments.iter_mut().zip(potentials) {
                            c.potential = potential;
                        }
                        graded.fields = Some(pools);
                    }
                    _ => return fail("unknown field pool flag in checkpoint"),
                }
            }
            let known = graded.sent.len();
            for list in &mut graded.ring {
                let flat = read.u32s()?;
                if flat.len() % 2 != 0 || !flat.iter().step_by(2).all(|&n| (n as usize) < known) {
                    return fail("its changes of release in transit do not fit the network");
                }
                *list = flat
                    .chunks_exact(2)
                    .map(|pair| (pair[0], pair[1] as i32))
                    .collect();
            }
            Some(Box::new(graded))
        } else {
            None
        };
        let tau_adapt = graded.as_deref().map_or(0.0, |g| g.release.adapt);
        let kinetics = if read.peek(KINETICS.len()) == Some(KINETICS) {
            let _ = read.take(KINETICS.len())?;
            let changed = read.u32s()?;
            if !in_range(&changed) {
                return fail("its per-neuron tau_membrane list does not fit the network");
            }
            let mut k = MembraneKinetics::new(neurons, &self.net.model, tau_adapt);
            for &neuron in &changed {
                let tau_ms = read.f64()?;
                k.set(neuron as usize, tau_ms, &self.net.model, tau_adapt)?;
            }
            Some(Box::new(k))
        } else {
            None
        };
        let conductance = if read.peek(CONDUCTANCE.len()) == Some(CONDUCTANCE) {
            let _ = read.take(CONDUCTANCE.len())?;
            let marked = read.u32s()?;
            if !in_range(&marked) {
                return fail("its conductance neurons do not fit the network");
            }
            let mut cond = Conductance::new(neurons);
            for &neuron in &marked {
                let e_exc = read.f64()?;
                let e_inh = read.f64()?;
                cond.set(neuron as usize, e_exc, e_inh)?;
            }
            let ge_idx = read.u32s()?;
            let ge_vals: Vec<R> = read.reals()?;
            let gi_idx = read.u32s()?;
            let gi_vals: Vec<R> = read.reals()?;
            let pe_idx = read.u32s()?;
            let pe_vals = read.u32s()?;
            let pi_idx = read.u32s()?;
            let pi_vals = read.u32s()?;
            if ge_idx.len() != ge_vals.len()
                || gi_idx.len() != gi_vals.len()
                || pe_vals.len() != pe_idx.len() * 2
                || pi_vals.len() != pi_idx.len() * 2
                || !in_range(&ge_idx)
                || !in_range(&gi_idx)
                || !in_range(&pe_idx)
                || !in_range(&pi_idx)
            {
                return fail("its conductance state does not fit the network");
            }
            for (&n, &v) in ge_idx.iter().zip(&ge_vals) {
                cond.g_e[n as usize] = v;
            }
            for (&n, &v) in gi_idx.iter().zip(&gi_vals) {
                cond.g_i[n as usize] = v;
            }
            for (&n, pair) in pe_idx.iter().zip(pe_vals.chunks_exact(2)) {
                let v = u64::from(pair[0]) | (u64::from(pair[1]) << 32);
                cond.pull_exc[n as usize] = v as i64;
            }
            for (&n, pair) in pi_idx.iter().zip(pi_vals.chunks_exact(2)) {
                let v = u64::from(pair[0]) | (u64::from(pair[1]) << 32);
                cond.pull_inh[n as usize] = v as i64;
            }
            Some(Box::new(cond))
        } else {
            None
        };
        if read.peek(PER_ADAPT.len()) == Some(PER_ADAPT) {
            let _ = read.take(PER_ADAPT.len())?;
            let changed = read.u32s()?;
            if !in_range(&changed) {
                return fail("its per-neuron release_adapt list does not fit the network");
            }
            let model = self.net.model;
            let release = graded.as_deref().map_or(self.release, |g| g.release);
            let g = graded.get_or_insert_with(|| Box::new(Graded::new(neurons, &model, release)));
            for &neuron in &changed {
                let tau_ms = read.f64()?;
                let tau_m = kinetics
                    .as_deref()
                    .map_or(model.tau_membrane, |k| k.tau_ms(neuron as usize));
                g.set_neuron_adapt(neuron as usize, tau_ms, &model, tau_m, kinetics.as_deref())?;
            }
            match read.u64()? {
                0 => {}
                1 => {
                    let active = read.u32s()?;
                    let vals: Vec<R> = read.reals()?;
                    if active.len() != vals.len() || !in_range(&active) {
                        return fail("its per-neuron adapt state does not fit the network");
                    }
                    if g.adapt.is_empty() && !active.is_empty() {
                        g.adapt = vec![R::ZERO; neurons];
                    }
                    for (&n, &v) in active.iter().zip(&vals) {
                        g.adapt[n as usize] = v;
                    }
                }
                _ => return fail("unknown per-neuron adapt flag in checkpoint"),
            }
        }
        let mut v_leak = Vec::new();
        if read.peek(VLEAK.len()) == Some(VLEAK) {
            let _ = read.take(VLEAK.len())?;
            let changed = read.u32s()?;
            let vals: Vec<R> = read.reals()?;
            if changed.len() != vals.len() || !in_range(&changed) {
                return fail("its v_leak values do not fit the network");
            }
            if !changed.is_empty() {
                v_leak = vec![R::ZERO; neurons];
                for (&n, &v) in changed.iter().zip(&vals) {
                    v_leak[n as usize] = v;
                }
            }
        }
        read.finish()?;

        self.seed = seed;
        self.step = step;
        self.cells = cells;
        self.ring = ring;
        self.awake = awake;
        self.input = input;
        self.exempt = exempt;
        self.silenced = silenced;
        self.gain = gain;
        self.current = current;
        self.v_leak = v_leak;
        self.overlay = overlay;
        if let Some(graded) = &graded {
            self.release = graded.release;
        }
        self.graded = graded;
        self.kinetics = kinetics;
        self.conductance = conductance;
        Ok(())
    }

    /// A 64-bit fingerprint of [`Fly::checkpoint`]: equal for two flies exactly
    /// when everything that decides their future is equal, bit for bit.
    pub fn state_hash(&self) -> u64 {
        let bytes = self.checkpoint();
        let mut hasher = StateHasher::new();
        hasher.word(bytes.len() as u64);
        for chunk in bytes.chunks(8) {
            let mut word = [0u8; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            hasher.word(u64::from_le_bytes(word));
        }
        hasher.finish()
    }
}

const MAGIC: &[u8] = b"DROSFLY\x01";
/// What a checkpoint's list of graded neurons starts with.
const GRADED: &[u8] = b"GRADED\x00\x01";
/// The same for a fly that also has senders that are not neurons: their state
/// follows the pulls. A fly without senders writes the first form, so that its
/// checkpoint is what it was before there were senders.
const GRADED_WITH_SENDERS: &[u8] = b"GRADED\x00\x02";
/// The same for a fly with adaptive graded release or extracellular field pools.
const GRADED_EXTENDED: &[u8] = b"GRADED\x00\x03";
/// The same for a fly that also has half-wave rectified graded neurons.
const GRADED_WITH_KINDS: &[u8] = b"GRADED\x00\x04";
/// Per-neuron membrane time constants.
const KINETICS: &[u8] = b"KINETIC1";
/// Per-neuron conductance-based shunting state.
const CONDUCTANCE: &[u8] = b"COND\x00\x00\x01\x00";
/// Per-neuron graded release adaptation overrides.
const PER_ADAPT: &[u8] = b"ADAPT\x00\x01\x00";
/// Per-neuron leak reversal potential offsets relative to `v_rest`.
const VLEAK: &[u8] = b"VLEAK\x00\x01\x00";

fn model_values(model: &Model) -> [f64; 10] {
    [
        model.dt,
        model.v_rest,
        model.v_reset,
        model.v_threshold,
        model.tau_membrane,
        model.tau_synapse,
        model.refractory,
        model.delay,
        model.weight,
        model.input_weight,
    ]
}
