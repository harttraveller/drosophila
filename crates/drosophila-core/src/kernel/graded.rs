//! Neurons that do not spike.
//!
//! The published model has one kind of neuron: it is silent until its voltage
//! crosses a threshold, and then tells its targets so. The first cells of the
//! fly's eye do not work that way. They hold a voltage about a resting level and
//! release transmitter all the time, more of it or less as the voltage moves. This
//! module is what a fly needs to have such neurons; `vault/design/graded neurons.md`
//! and `vault/design/adaptive graded release.md` say why each choice was made and
//! what no source measures.
//!
//! **A graded neuron** has the same two equations as any other and never fires:
//! no threshold, no reset, no refractory period. A neuron is graded if a fly
//! marks it so ([`super::Fly::set_graded`]); none is unless marked.
//!
//! **Its release** is a whole number of steps, from its voltage `u` above rest
//! (or above its adapted baseline `a` when [`Release::adapt`] is positive, or
//! above its extracellular compartment potential when field pools are installed):
//!
//! ```text
//! release = clamp( floor( (u - baseline + rest) / step + 1/2 ), 0, ceiling )
//! ```
//!
//! It is above zero at rest when [`Release::rest`] is.
//!
//! **Adaptive release** (opt-in, [`Release::adapt`] > 0): each graded cell holds
//! a slow baseline voltage `a` that tracks `u` with time constant `release_adapt`:
//!
//! ```text
//! da/dt = (u - a) / release_adapt
//! ```
//!
//! Together with `du/dt` and `dg/dt`, this is a linear lower-triangular system
//! with an exact closed-form solution over any number of steps.
//!
//! **A receiving neuron** holds its *pull*: the sum, over its graded senders, of
//! signed contacts times the sender's release as it last arrived. Its synaptic
//! variable is drawn to a level set by the pull, where the published model draws
//! it to zero:
//!
//! ```text
//! dg/dt = (level - g) / tau_synapse
//! level = pull × step × rate × tau_synapse × weight
//! ```
//!
//! That is what a spike train of `rate` spikes a second for each millivolt of
//! release would hold `g` at on average, without the ripple. While the pull does
//! not change, `u - level` and `g - level` decay exactly as `u` and `g` do in the
//! published model, so the same exact step is used on the shifted pair.
//!
//! **Only changes travel.** When a graded neuron's release differs from the
//! release it last sent, the difference is put in transit and reaches its targets'
//! pulls `delay` steps later, as a spike would. A network in which no voltage
//! moves sends nothing.
//!
//! **A sender** is a graded cell that is not a neuron of the graph
//! ([`super::Fly::add_sender`]). It holds a current, has the voltage of a neuron
//! that receives nothing else, and releases by the same rule onto targets it is
//! given with their signed contacts; its changes of release travel with the
//! others. It is how a fly is given cells the dataset lacks without the graph
//! or any table of its neurons changing (`vault/design/outer photoreceptors.md`).
//! A fly with senders gives, on its neurons, what a fly would whose graph had
//! each sender as a graded neuron with those contacts.
//!
//! A fly with no graded neuron and no sender has none of this: its step, its
//! checkpoint and its results are bit for bit what they are without this module.

use super::KernelError;
use super::exact::exp;
use super::fly::Cell;
use super::model::{Coefficients, Model, SHORT};
use super::real::Real;

/// How a neuron signals: by spiking, by tonic graded release (`release_rest`
/// above zero at rest), or by half-wave rectified graded release (zero at rest,
/// releasing only when depolarised above its baseline).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GradedKind {
    /// Ordinary spiking neuron of the published model.
    Spiking = 0,
    /// Graded neuron releasing tonically at rest ([`Release::of`]).
    Tonic = 1,
    /// Half-wave rectified graded neuron releasing nothing at rest and growing
    /// above its baseline ([`Release::of_rectified`]).
    Rectified = 2,
}

impl GradedKind {
    /// Whether this neuron does not spike and releases gradedly.
    #[inline]
    pub const fn is_graded(self) -> bool {
        !matches!(self, Self::Spiking)
    }

    /// Whether this neuron is a half-wave rectified graded neuron.
    #[inline]
    pub const fn is_rectified(self) -> bool {
        matches!(self, Self::Rectified)
    }
}

/// The constants of graded release, the same for every graded neuron. None of
/// them is a measurement; see the module's documentation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Release {
    /// How far above the voltage where its release stops a graded neuron is at
    /// rest, in millivolts. Zero means it releases nothing at rest.
    pub rest: f64,
    /// The range of voltage over which release grows, in millivolts. Above it
    /// the release is at its ceiling.
    pub span: f64,
    /// What one millivolt of release is worth to a receiving neuron, as the rate
    /// in spikes per second of a spiking neuron with the same contacts.
    pub rate: f64,
    /// The grain of release, in millivolts. A number for the arithmetic.
    pub step: f64,
    /// The time constant over which a graded cell's release baseline follows
    /// its voltage, in milliseconds. Zero means no adaptation (fixed release).
    pub adapt: f64,
}

impl Release {
    /// The constants proposed in the design. Adaptation is off by default.
    pub fn proposed() -> Self {
        Self {
            rest: 20.0,
            span: 40.0,
            rate: 10.0,
            step: 0.25,
            adapt: 0.0,
        }
    }

    /// The names of the constants, as [`Release::set`] takes them.
    pub const NAMES: [&'static str; 5] = [
        "release_rest",
        "release_span",
        "release_rate",
        "release_step",
        "release_adapt",
    ];

    /// The unit of each constant, in the order of [`Release::NAMES`].
    pub const UNITS: [&'static str; 5] = ["mV", "mV", "Hz/mV", "mV", "ms"];

    /// What each constant is, in the order of [`Release::NAMES`].
    pub const ABOUT: [&'static str; 5] = [
        "how far above the voltage where its release stops a graded neuron rests",
        "the range of voltage over which a graded neuron's release grows",
        "what a millivolt of release is worth, as the rate of a spiking neuron",
        "the grain of a graded neuron's release",
        "time constant over which a graded cell's release baseline adapts to its voltage; zero is off",
    ];

    /// Whether adaptive graded release is switched on.
    #[inline]
    pub fn is_adapting(&self) -> bool {
        self.adapt > 0.0
    }

    /// One constant by its name. `None` if there is no constant of that name.
    pub fn get(&self, name: &str) -> Option<f64> {
        Some(match name {
            "release_rest" => self.rest,
            "release_span" => self.span,
            "release_rate" => self.rate,
            "release_step" => self.step,
            "release_adapt" => self.adapt,
            _ => return None,
        })
    }

    /// Sets one constant by its name. `None` if there is no constant of that name.
    pub fn set(&mut self, name: &str, value: f64) -> Option<()> {
        let field = match name {
            "release_rest" => &mut self.rest,
            "release_span" => &mut self.span,
            "release_rate" => &mut self.rate,
            "release_step" => &mut self.step,
            "release_adapt" => &mut self.adapt,
            _ => return None,
        };
        *field = value;
        Some(())
    }

    /// The highest release, in steps.
    pub fn ceiling(&self) -> i32 {
        (self.span / self.step + 0.5).floor() as i32
    }

    /// The release, in steps, of a graded neuron `u` millivolts above its
    /// baseline. The nearest whole step, so that a neuron exactly at rest is in
    /// the middle of a step and not on the edge of one.
    #[inline]
    pub fn of(&self, u: f64) -> i32 {
        let steps = ((u + self.rest) / self.step + 0.5).floor();
        // A comparison with a number that is not one is false, so such a voltage
        // releases nothing.
        if steps > 0.0 {
            steps.min(f64::from(self.ceiling())) as i32
        } else {
            0
        }
    }

    /// The release, in steps, of a half-wave rectified graded neuron `u`
    /// millivolts above its baseline: zero at rest and below, growing above
    /// zero with the same `step` and `ceiling` as [`Release::of`].
    #[inline]
    pub fn of_rectified(&self, u: f64) -> i32 {
        let steps = (u / self.step + 0.5).floor();
        if steps > 0.0 {
            steps.min(f64::from(self.ceiling())) as i32
        } else {
            0
        }
    }

    /// The release, in steps, of a graded neuron of `kind` at `u` millivolts
    /// above its baseline.
    #[inline]
    pub fn of_kind(&self, kind: GradedKind, u: f64) -> i32 {
        match kind {
            GradedKind::Spiking => 0,
            GradedKind::Tonic => self.of(u),
            GradedKind::Rectified => self.of_rectified(u),
        }
    }

    /// What one unit of pull adds to a neuron's level, in millivolts: one
    /// contact from a sender whose release is one step.
    pub fn millivolts(&self, model: &Model) -> f64 {
        self.step * (self.rate / 1000.0) * model.tau_synapse * model.weight
    }

    pub(crate) fn validate(&self) -> Result<(), KernelError> {
        let fail = |message: String| Err(KernelError::Release(message));
        let named = Self::NAMES.map(|name| (name, self.get(name).expect("a name of its own")));
        if let Some((name, value)) = named.iter().find(|(_, value)| !value.is_finite()) {
            return fail(format!("{name} is {value}"));
        }
        if self.step <= 0.0 {
            return fail(format!(
                "release_step is {}; it must be positive",
                self.step
            ));
        }
        if self.rest < 0.0 || self.rate < 0.0 {
            return fail("release_rest and release_rate cannot be negative".to_owned());
        }
        if self.adapt < 0.0 {
            return fail(format!(
                "release_adapt is {}; it cannot be negative",
                self.adapt
            ));
        }
        if self.span < self.step {
            return fail(format!(
                "release_span is {} and release_step {}; the span must hold at least one step",
                self.span, self.step
            ));
        }
        if self.span / self.step > 1e6 {
            return fail(format!(
                "release_span is {} and release_step {}: more than a million steps",
                self.span, self.step
            ));
        }
        Ok(())
    }
}

/// Evaluates `K(tau_x, tau_a; t) = (1/tau_a) * integral_0^t exp(-(t-s)/tau_a) exp(-s/tau_x) ds`
/// using only [`exp`] and IEEE arithmetic, staying accurate even when `tau_x == tau_a`.
fn adapt_kernel(tau_x: f64, tau_a: f64, t: f64) -> f64 {
    if t == 0.0 {
        return 0.0;
    }
    let ea = exp(-t / tau_a);
    let z = t * (1.0 / tau_a - 1.0 / tau_x);
    if z.abs() < 1e-2 {
        // (exp(z) - 1) / z = 1 + z/2! + z^2/3! + ... ; 8 terms is exact to f64 precision for |z| < 1e-2.
        let series = 1.0
            + z * (1.0 / 2.0
                + z * (1.0 / 6.0
                    + z * (1.0 / 24.0
                        + z * (1.0 / 120.0
                            + z * (1.0 / 720.0 + z * (1.0 / 5040.0 + z / 40320.0))))));
        (t / tau_a) * ea * series
    } else {
        let ex = exp(-t / tau_x);
        (tau_x / (tau_x - tau_a)) * (ex - ea)
    }
}

/// The factors that carry a graded cell's adapted baseline `a` over a number of
/// steps without input: `a~' = a~ p + u~ d + g~ e`.
#[derive(Debug, Clone, Copy)]
pub(super) struct AdaptDecay<R> {
    pub(super) p: R,
    pub(super) d: R,
    pub(super) e: R,
}

impl<R: Real> AdaptDecay<R> {
    pub(super) fn over_tau(
        dt: f64,
        tau_membrane: f64,
        tau_synapse: f64,
        tau_adapt: f64,
        steps: u64,
    ) -> Self {
        let t = (steps as f64) * dt;
        let p = exp(-t / tau_adapt);
        let d = adapt_kernel(tau_membrane, tau_adapt, t);
        let k_s = adapt_kernel(tau_synapse, tau_adapt, t);
        let e = if steps == 0 {
            0.0
        } else if (tau_membrane - tau_synapse).abs() < 1e-6 * tau_synapse {
            // Limit of tau_s/(tau_m - tau_s) * (K(tau_m, tau_a; t) - K(tau_s, tau_a; t))
            // as tau_m -> tau_s: numerical central difference with tiny h is exact to ~1e-12.
            let h = 1e-4 * tau_synapse;
            let hi = adapt_kernel(tau_synapse + h, tau_adapt, t);
            let lo = adapt_kernel(tau_synapse - h, tau_adapt, t);
            tau_synapse * (hi - lo) / (2.0 * h)
        } else {
            (tau_synapse / (tau_membrane - tau_synapse)) * (d - k_s)
        };
        Self {
            p: R::from_f64(p),
            d: R::from_f64(d),
            e: R::from_f64(e),
        }
    }

    #[inline]
    pub(super) fn apply(&self, u_tilde: R, g_tilde: R, a_tilde: R) -> R {
        a_tilde * self.p + u_tilde * self.d + g_tilde * self.e
    }
}

/// Precomputed exact adaptation tables, mirroring [`Coefficients`].
#[derive(Debug, Clone)]
pub(super) struct AdaptTables<R> {
    pub(super) step: AdaptDecay<R>,
    short: Vec<AdaptDecay<R>>,
    long: Vec<AdaptDecay<R>>,
}

impl<R: Real> AdaptTables<R> {
    pub(super) fn new_for_tau(model: &Model, tau_membrane: f64, tau_adapt: f64) -> Self {
        Self {
            step: AdaptDecay::over_tau(model.dt, tau_membrane, model.tau_synapse, tau_adapt, 1),
            short: (0..SHORT as u64)
                .map(|n| {
                    AdaptDecay::over_tau(model.dt, tau_membrane, model.tau_synapse, tau_adapt, n)
                })
                .collect(),
            long: (0..22)
                .map(|bit| {
                    AdaptDecay::over_tau(
                        model.dt,
                        tau_membrane,
                        model.tau_synapse,
                        tau_adapt,
                        (SHORT as u64) << bit,
                    )
                })
                .collect(),
        }
    }

    fn new(model: &Model, tau_adapt: f64) -> Self {
        Self::new_for_tau(model, model.tau_membrane, tau_adapt)
    }

    /// Carries `(u, g, a)` forward over `steps` steps with constant `level` and
    /// zero held current, in closed form, using the given short/long `Decay` lookup.
    #[inline]
    pub(super) fn carry_with(
        &self,
        short_decay: impl Fn(usize) -> super::model::Decay<R>,
        long_decay: impl Fn(usize) -> super::model::Decay<R>,
        (u, g, a): (R, R, R),
        level: R,
        steps: u32,
    ) -> (R, R, R) {
        if steps == 0 {
            return (u, g, a);
        }
        let mut ut = u - level;
        let mut gt = g - level;
        let mut at = a - level;
        if (steps as usize) < SHORT {
            let n = steps as usize;
            let next_a = self.short[n].apply(ut, gt, at);
            let (next_u, next_g) = short_decay(n).apply(ut, gt);
            return (next_u + level, next_g + level, next_a + level);
        }
        let mut blocks = steps as usize / SHORT;
        let mut bit = 0;
        while blocks > 0 {
            if blocks & 1 == 1 {
                let next_a = self.long[bit].apply(ut, gt, at);
                let (next_u, next_g) = long_decay(bit).apply(ut, gt);
                (ut, gt, at) = (next_u, next_g, next_a);
            }
            blocks >>= 1;
            bit += 1;
        }
        let rem = steps as usize % SHORT;
        let next_a = self.short[rem].apply(ut, gt, at);
        let (next_u, next_g) = short_decay(rem).apply(ut, gt);
        (next_u + level, next_g + level, next_a + level)
    }

    /// Carries `(u, g, a)` forward over `steps` steps with constant `level` and
    /// zero held current, in closed form.
    #[inline]
    pub(super) fn carry(
        &self,
        k: &Coefficients<R>,
        u: R,
        g: R,
        a: R,
        level: R,
        steps: u32,
    ) -> (R, R, R) {
        self.carry_with(
            |n| *k.decay_short(n),
            |bit| *k.decay_long_block(bit),
            (u, g, a),
            level,
            steps,
        )
    }
}

/// One extracellular compartment that pools graded cells' voltages and
/// subtracts its slow potential from its members' voltages before release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldCompartment {
    /// Weighted sources whose voltages drive this compartment's local mean:
    /// `(id, weight)`, where `id < neurons` is a graph neuron and
    /// `id >= neurons` is sender `id - neurons`.
    pub sources: Vec<(u32, u32)>,
    /// Indices of compartments whose local means are averaged to drive this
    /// compartment's field potential.
    pub neighbours: Vec<u32>,
    /// Graded cells (`id < neurons` for graph neurons, `id >= neurons` for
    /// senders) whose release subtracts this compartment's field potential.
    pub members: Vec<u32>,
}

/// Internal runtime state of one extracellular compartment.
#[derive(Debug, Clone)]
pub(super) struct CompartmentState<R> {
    pub(super) sources: Vec<(u32, u32)>,
    pub(super) inv_weight_sum: R,
    pub(super) neighbours: Vec<u32>,
    pub(super) inv_neighbours: R,
    pub(super) members: Vec<u32>,
    pub(super) potential: R,
}

/// Extracellular field pools installed on a fly (e.g., blowfly lamina cartridge
/// potentials, `Weckstrom 2010`).
#[derive(Debug, Clone)]
pub(super) struct FieldPools<R> {
    pub(super) tau_ms: f64,
    keep: R,
    take: R,
    pub(super) compartments: Vec<CompartmentState<R>>,
    /// Per cell or sender (`0..neurons + senders.len()`): its compartment index,
    /// or `u32::MAX` if not a member of any compartment.
    pub(super) membership: Vec<u32>,
    /// Per graph neuron (`0..neurons`): whether it is referenced as a source or
    /// member of any compartment and must therefore stay awake in the lazy kernel.
    pub(super) tracked: Vec<bool>,
    /// Scratch buffer holding each compartment's current local mean `v_c`.
    pub(super) values: Vec<R>,
}

impl<R: Real> FieldPools<R> {
    pub(super) fn new(
        model: &Model,
        neurons: usize,
        senders: usize,
        tau_ms: f64,
        specs: &[FieldCompartment],
    ) -> Result<Self, KernelError> {
        if !tau_ms.is_finite() || tau_ms <= 0.0 {
            return Err(KernelError::Release(format!(
                "field pool time constant is {tau_ms} ms; it must be positive"
            )));
        }
        let total = neurons + senders;
        let count = specs.len();
        let mut membership = vec![u32::MAX; total];
        let mut tracked = vec![false; neurons];
        let mut compartments = Vec::with_capacity(count);
        for (index, spec) in specs.iter().enumerate() {
            let mut weight_sum: u64 = 0;
            for &(id, weight) in &spec.sources {
                if (id as usize) >= total {
                    return Err(KernelError::Release(format!(
                        "field compartment {index} names cell {id} out of {total}"
                    )));
                }
                if (id as usize) < neurons {
                    tracked[id as usize] = true;
                }
                weight_sum += u64::from(weight);
            }
            for &neighbour in &spec.neighbours {
                if (neighbour as usize) >= count {
                    return Err(KernelError::Release(format!(
                        "field compartment {index} names neighbour {neighbour} out of {count}"
                    )));
                }
            }
            for &member in &spec.members {
                if (member as usize) >= total {
                    return Err(KernelError::Release(format!(
                        "field compartment {index} names member {member} out of {total}"
                    )));
                }
                if membership[member as usize] != u32::MAX {
                    return Err(KernelError::Release(format!(
                        "cell {member} belongs to more than one field compartment"
                    )));
                }
                membership[member as usize] = index as u32;
                if (member as usize) < neurons {
                    tracked[member as usize] = true;
                }
            }
            let inv_weight_sum = if weight_sum > 0 {
                R::from_f64(1.0 / (weight_sum as f64))
            } else {
                R::ZERO
            };
            let inv_neighbours = if !spec.neighbours.is_empty() {
                R::from_f64(1.0 / (spec.neighbours.len() as f64))
            } else {
                R::ZERO
            };
            compartments.push(CompartmentState {
                sources: spec.sources.clone(),
                inv_weight_sum,
                neighbours: spec.neighbours.clone(),
                inv_neighbours,
                members: spec.members.clone(),
                potential: R::ZERO,
            });
        }
        let keep = exp(-model.dt / tau_ms);
        Ok(Self {
            tau_ms,
            keep: R::from_f64(keep),
            take: R::from_f64(1.0 - keep),
            compartments,
            membership,
            tracked,
            values: vec![R::ZERO; count],
        })
    }

    pub(super) fn rest(&mut self) {
        for compartment in &mut self.compartments {
            compartment.potential = R::ZERO;
        }
    }
}

/// Per-neuron release adaptation time constants (`tau_adapt`, in ms).
///
/// `tau_idx[i] == 0` inherits [`Release::adapt`]; `tau_idx[i] >= 1` overrides it
/// with `taus[tau_idx[i] as usize]` (where `0.0` means sustained / non-adapting).
/// `pair_slot[i]` indexes directly into `pair_tables` (1-based; `0` means
/// neuron `i` does not adapt) with exact tables precomputed for each distinct
/// `(tau_membrane, tau_adapt)` pair.
#[derive(Debug, Clone)]
pub(super) struct PerNeuronAdapt<R> {
    pub(super) taus: Vec<f64>,
    pub(super) tau_idx: Vec<u16>,
    pub(super) pair_slot: Vec<u16>,
    pub(super) pair_tables: Vec<((u64, u64), AdaptTables<R>)>,
}

impl<R: Real> PerNeuronAdapt<R> {
    fn new(
        neurons: usize,
        model: &Model,
        default_adapt: f64,
        kinetics: Option<&super::kinetics::MembraneKinetics<R>>,
    ) -> Self {
        let mut pair_tables = Vec::new();
        let mut pair_slot = vec![0u16; neurons];
        if default_adapt > 0.0 {
            if let Some(kin) = kinetics {
                for entry in &kin.table {
                    let key = (entry.tau_ms.to_bits(), default_adapt.to_bits());
                    let tables = AdaptTables::new_for_tau(model, entry.tau_ms, default_adapt);
                    pair_tables.push((key, tables));
                }
                for (slot, &k_idx) in pair_slot.iter_mut().zip(&kin.index) {
                    *slot = k_idx + 1;
                }
            } else {
                let key = (model.tau_membrane.to_bits(), default_adapt.to_bits());
                pair_tables.push((key, AdaptTables::new(model, default_adapt)));
                pair_slot.fill(1);
            }
        }
        Self {
            taus: vec![default_adapt],
            tau_idx: vec![0; neurons],
            pair_slot,
            pair_tables,
        }
    }

    fn slot_for_pair(&mut self, model: &Model, tau_m: f64, tau_a: f64) -> Result<u16, KernelError> {
        if tau_a == 0.0 {
            return Ok(0);
        }
        let key = (tau_m.to_bits(), tau_a.to_bits());
        if let Some(pos) = self.pair_tables.iter().position(|(k, _)| *k == key) {
            return Ok((pos + 1) as u16);
        }
        if self.pair_tables.len() >= usize::from(u16::MAX) {
            return Err(KernelError::Release(
                "too many distinct (tau_membrane, release_adapt) pairs".to_owned(),
            ));
        }
        self.pair_tables
            .push((key, AdaptTables::new_for_tau(model, tau_m, tau_a)));
        Ok(self.pair_tables.len() as u16)
    }

    fn effective_tau(&self, neuron: usize, default_adapt: f64) -> f64 {
        let idx = self.tau_idx[neuron] as usize;
        if idx == 0 {
            default_adapt
        } else {
            self.taus[idx]
        }
    }

    fn set(
        &mut self,
        neuron: usize,
        tau_adapt: f64,
        default_adapt: f64,
        model: &Model,
        tau_m: f64,
    ) -> Result<(), KernelError> {
        if !tau_adapt.is_finite() || tau_adapt < 0.0 {
            return Err(KernelError::Release(format!(
                "release_adapt for neuron {neuron} is {tau_adapt}; it cannot be negative or non-finite"
            )));
        }
        let idx = if tau_adapt.to_bits() == default_adapt.to_bits() {
            0u16
        } else if let Some(pos) = self.taus[1..]
            .iter()
            .position(|t| t.to_bits() == tau_adapt.to_bits())
        {
            (pos + 1) as u16
        } else {
            if self.taus.len() >= usize::from(u16::MAX) {
                return Err(KernelError::Release(
                    "too many distinct per-neuron release_adapt values".to_owned(),
                ));
            }
            self.taus.push(tau_adapt);
            (self.taus.len() - 1) as u16
        };
        self.tau_idx[neuron] = idx;
        self.pair_slot[neuron] = self.slot_for_pair(model, tau_m, tau_adapt)?;
        Ok(())
    }

    fn refresh_tau_m(
        &mut self,
        neuron: usize,
        default_adapt: f64,
        model: &Model,
        tau_m: f64,
    ) -> Result<(), KernelError> {
        let tau_a = self.effective_tau(neuron, default_adapt);
        self.pair_slot[neuron] = self.slot_for_pair(model, tau_m, tau_a)?;
        Ok(())
    }

    pub(super) fn is_neutral(&self) -> bool {
        self.tau_idx.iter().all(|&idx| idx == 0)
    }

    pub(super) fn memory(&self) -> usize {
        self.taus.capacity() * 8
            + (self.tau_idx.capacity() + self.pair_slot.capacity()) * 2
            + self.pair_tables.len()
                * (std::mem::size_of::<((u64, u64), AdaptTables<R>)>()
                    + (SHORT + 22) * std::mem::size_of::<AdaptDecay<R>>())
    }
}

/// A fly's graded neurons and what they have sent. A fly has one only once a
/// neuron is marked graded, a sender is added, or field pools are installed.
#[derive(Debug, Clone)]
pub(super) struct Graded<R> {
    pub(super) release: Release,
    /// Precomputed `f64::from(release.ceiling())` so stepping avoids repeated
    /// division and `floor` calls.
    pub(super) ceiling_f64: f64,
    /// `Some(1.0 / release.step)` when `release.step` is an exact power of two
    /// (bit-for-bit identical to `/ release.step` in IEEE-754).
    pub(super) inv_step_exact: Option<f64>,
    /// `0.5 * release.step`, used as a fast reject in [`Graded::settled`].
    pub(super) half_step: f64,
    /// Millivolts of level for one unit of pull.
    pub(super) scale: R,
    /// How each neuron signals (spiking, tonic graded, or rectified graded).
    pub(super) kind: Vec<GradedKind>,
    /// Per neuron (and then per sender), the release it last sent, in steps.
    /// Zero for a neuron that is not graded.
    pub(super) sent: Vec<i32>,
    /// Per neuron, the signed contacts times release of its graded senders, as
    /// arrived.
    pub(super) pull: Vec<i64>,
    /// Changes of release in transit: `ring[s % delay]` holds the changes sent
    /// at the most recent step congruent to `s`, as (neuron, change), ascending
    /// by neuron.
    pub(super) ring: Vec<Vec<(u32, i32)>>,
    /// Working storage: the changes sent at the current step.
    pub(super) changed: Vec<(u32, i32)>,
    /// The senders that are not neurons. Sender `i` is known to `sent` and to
    /// the changes in transit as number `kind.len() + i`.
    pub(super) senders: Vec<Sender<R>>,
    /// Per neuron, the slow adapted baseline voltage `a` above rest. Empty when
    /// no neuron adapts (`release.adapt == 0.0` and no per-neuron override > 0).
    pub(super) adapt: Vec<R>,
    /// Precomputed exact adaptation factors. `None` when `release.adapt == 0.0`.
    pub(super) adapt_tables: Option<AdaptTables<R>>,
    /// Optional per-neuron release adaptation overrides. `None` when uniform.
    pub(super) per_neuron_adapt: Option<PerNeuronAdapt<R>>,
    /// Optional extracellular field pools (H5). `None` unless installed.
    pub(super) fields: Option<FieldPools<R>>,
}

/// A graded cell that is not a neuron of the graph: see the module's
/// documentation.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Sender<R> {
    /// The current held on it, in the millivolts it would settle at.
    pub(super) current: R,
    /// Its voltage above rest.
    pub(super) u: R,
    /// Its adapted baseline voltage above rest (zero when adaptation is off).
    pub(super) adapt: R,
    /// Its targets with their signed contacts, ascending by target.
    pub(super) edges: Vec<(u32, i32)>,
}

impl<R: Real> Graded<R> {
    pub(super) fn new(neurons: usize, model: &Model, release: Release) -> Self {
        let (adapt, adapt_tables) = if release.is_adapting() {
            (
                vec![R::ZERO; neurons],
                Some(AdaptTables::new(model, release.adapt)),
            )
        } else {
            (Vec::new(), None)
        };
        let inv_step_exact = (release.step.is_normal()
            && (release.step.to_bits() & ((1u64 << 52) - 1)) == 0)
            .then_some(1.0 / release.step);
        Self {
            release,
            ceiling_f64: f64::from(release.ceiling()),
            inv_step_exact,
            half_step: 0.5 * release.step,
            scale: R::from_f64(release.millivolts(model)),
            kind: vec![GradedKind::Spiking; neurons],
            sent: vec![0; neurons],
            pull: vec![0; neurons],
            ring: vec![Vec::new(); model.delay_steps() as usize],
            changed: Vec::new(),
            senders: Vec::new(),
            adapt,
            adapt_tables,
            per_neuron_adapt: None,
            fields: None,
        }
    }

    #[inline(always)]
    pub(super) fn is_graded(&self, neuron: usize) -> bool {
        self.kind[neuron].is_graded()
    }

    #[inline]
    pub(super) fn has_rectified(&self) -> bool {
        self.kind.iter().any(|k| k.is_rectified())
    }

    /// Bit-for-bit equivalent to [`Release::of_kind`], using the cached ceiling,
    /// branchless clamping, and (when `release.step` is a power of two) exact
    /// reciprocal multiply.
    #[inline(always)]
    pub(super) fn release_of_kind(&self, kind: GradedKind, u: f64) -> i32 {
        release_of_kind_parts(
            kind,
            u,
            self.release.rest,
            self.release.step,
            self.inv_step_exact,
            self.ceiling_f64,
        )
    }

    #[inline(always)]
    pub(super) fn release_for_neuron(&self, neuron: usize, u: R) -> i32 {
        let baseline = self.baseline_for_neuron(neuron);
        self.release_of_kind(self.kind[neuron], (u - baseline).to_f64())
    }

    /// Whether any neuron adapts (globally or via a per-neuron override).
    #[inline(always)]
    pub(super) fn any_adapting(&self) -> bool {
        !self.adapt.is_empty()
    }

    /// Whether global `release_adapt` is on (used for senders and uniform defaults).
    #[inline(always)]
    pub(super) fn is_adapting(&self) -> bool {
        self.adapt_tables.is_some()
    }

    /// Whether one specific neuron adapts its release baseline.
    #[inline(always)]
    pub(super) fn neuron_adapts(&self, neuron: usize) -> bool {
        match &self.per_neuron_adapt {
            Some(per) => per.pair_slot[neuron] != 0,
            None => !self.adapt.is_empty(),
        }
    }

    /// One neuron's effective release adaptation time constant, in ms (`0.0` = sustained).
    pub(super) fn neuron_adapt_tau(&self, neuron: usize) -> f64 {
        match &self.per_neuron_adapt {
            Some(per) => per.effective_tau(neuron, self.release.adapt),
            None => self.release.adapt,
        }
    }

    /// Exact adaptation tables for one neuron, or `None` if it is sustained.
    #[inline(always)]
    pub(super) fn neuron_adapt_tables<'a>(
        &'a self,
        neuron: usize,
        kinetics: Option<&'a super::kinetics::MembraneKinetics<R>>,
    ) -> Option<&'a AdaptTables<R>> {
        if let Some(per) = &self.per_neuron_adapt {
            let slot = per.pair_slot[neuron] as usize;
            return (slot != 0).then(|| &per.pair_tables[slot - 1].1);
        }
        if let Some(kin) = kinetics {
            kin.entry(neuron).adapt.as_ref()
        } else {
            self.adapt_tables.as_ref()
        }
    }

    /// Sets one neuron's release adaptation time constant (`0.0` = sustained).
    pub(super) fn set_neuron_adapt(
        &mut self,
        neuron: usize,
        tau_adapt: f64,
        model: &Model,
        tau_m: f64,
        kinetics: Option<&super::kinetics::MembraneKinetics<R>>,
    ) -> Result<(), KernelError> {
        if !tau_adapt.is_finite() || tau_adapt < 0.0 {
            return Err(KernelError::Release(format!(
                "release_adapt for neuron {neuron} is {tau_adapt}; it cannot be negative or non-finite"
            )));
        }
        if self.per_neuron_adapt.is_none() && tau_adapt.to_bits() == self.release.adapt.to_bits() {
            return Ok(());
        }
        let neurons = self.kind.len();
        let default_adapt = self.release.adapt;
        let per = self
            .per_neuron_adapt
            .get_or_insert_with(|| PerNeuronAdapt::new(neurons, model, default_adapt, kinetics));
        per.set(neuron, tau_adapt, default_adapt, model, tau_m)?;
        let slot = per.pair_slot[neuron];
        let neutral = per.is_neutral();
        if slot != 0 && self.adapt.is_empty() {
            self.adapt = vec![R::ZERO; neurons];
        } else if slot == 0 && !self.adapt.is_empty() {
            self.adapt[neuron] = R::ZERO;
        }
        if neutral {
            self.per_neuron_adapt = None;
            if !self.release.is_adapting() {
                self.adapt.clear();
            }
        }
        Ok(())
    }

    /// Updates one neuron's cached `(tau_m, tau_adapt)` table slot after its
    /// membrane time constant changes.
    pub(super) fn refresh_neuron_adapt_tau_m(
        &mut self,
        neuron: usize,
        model: &Model,
        tau_m: f64,
    ) -> Result<(), KernelError> {
        let default_adapt = self.release.adapt;
        if let Some(per) = &mut self.per_neuron_adapt {
            per.refresh_tau_m(neuron, default_adapt, model, tau_m)?;
        }
        Ok(())
    }

    #[inline(always)]
    pub(super) fn has_fields(&self) -> bool {
        self.fields.is_some()
    }

    /// Whether a graph neuron is referenced by any extracellular field pool
    /// (as a source or a member) and therefore must stay awake in the lazy kernel.
    #[inline(always)]
    pub(super) fn is_field_tracked(&self, neuron: usize) -> bool {
        self.fields
            .as_ref()
            .is_some_and(|fields| fields.tracked[neuron])
    }

    /// The baseline voltage subtracted from a graded cell's voltage before
    /// computing release: its field compartment's potential if it belongs to
    /// one, else its adapted baseline `a` if this neuron adapts, else zero.
    #[inline(always)]
    pub(super) fn baseline_for_neuron(&self, neuron: usize) -> R {
        if let Some(fields) = &self.fields {
            let pool = fields.membership[neuron];
            if pool != u32::MAX {
                return fields.compartments[pool as usize].potential;
            }
        }
        if self.neuron_adapts(neuron) {
            self.adapt[neuron]
        } else {
            R::ZERO
        }
    }

    #[inline]
    pub(super) fn baseline_for_sender(&self, index: usize) -> R {
        if let Some(fields) = &self.fields {
            let pool = fields.membership[self.kind.len() + index];
            if pool != u32::MAX {
                return fields.compartments[pool as usize].potential;
            }
        }
        if self.is_adapting() {
            self.senders[index].adapt
        } else {
            R::ZERO
        }
    }

    /// Advances one graded neuron's adapted baseline `a` by one step using its
    /// pre-update `(u_old, g_old, a_old)`, its graded `level` and held `current`,
    /// handling uniform, per-neuron `tau_m`, and per-neuron `tau_adapt`.
    #[inline(always)]
    pub(super) fn step_neuron_adapt_any(
        &mut self,
        neuron: usize,
        u_old: R,
        g_old: R,
        level: R,
        current: R,
        kinetics: Option<&super::kinetics::MembraneKinetics<R>>,
    ) {
        let step = if let Some(per) = &self.per_neuron_adapt {
            let slot = per.pair_slot[neuron] as usize;
            if slot == 0 {
                return;
            }
            per.pair_tables[slot - 1].1.step
        } else if let Some(kin) = kinetics {
            let Some(tables) = &kin.entry(neuron).adapt else {
                return;
            };
            tables.step
        } else if let Some(tables) = &self.adapt_tables {
            tables.step
        } else {
            return;
        };
        let eq = level + current;
        let a_old = self.adapt[neuron];
        self.adapt[neuron] = step.apply(u_old - eq, g_old - level, a_old - eq) + eq;
    }

    /// Exponential-Euler update of `a` (`da/dt = (u - a) / tau_adapt`) for a
    /// conductance-based graded neuron, matching Brian2's `exponential_euler`.
    #[inline(always)]
    pub(super) fn step_neuron_adapt_exp_euler(&mut self, neuron: usize, u_old: R) {
        let p = if let Some(per) = &self.per_neuron_adapt {
            let slot = per.pair_slot[neuron] as usize;
            if slot == 0 {
                return;
            }
            per.pair_tables[slot - 1].1.step.p
        } else if let Some(tables) = &self.adapt_tables {
            tables.step.p
        } else {
            return;
        };
        let a_old = self.adapt[neuron];
        self.adapt[neuron] = u_old + (a_old - u_old) * p;
    }

    /// Updates every sender's state `(u, adapt)` by one step, without yet
    /// computing or queueing its release.
    pub(super) fn step_senders_state(&mut self, k: &Coefficients<R>) {
        let adapt_step = self.adapt_tables.as_ref().map(|t| t.step);
        for sender in &mut self.senders {
            let u_old = sender.u;
            let (u, _) = k.step.apply(u_old, R::ZERO);
            sender.u = u + sender.current * k.charge;
            if let Some(step) = adapt_step {
                let eq = sender.current;
                sender.adapt = step.apply(u_old - eq, R::ZERO, sender.adapt - eq) + eq;
            }
        }
    }

    /// Computes and queues the release of every sender.
    pub(super) fn send_senders_release(&mut self) {
        let first = self.kind.len();
        for index in 0..self.senders.len() {
            let u = self.senders[index].u;
            let baseline = self.baseline_for_sender(index);
            let release = self.release_of_kind(GradedKind::Tonic, (u - baseline).to_f64());
            self.send((first + index) as u32, release);
        }
    }

    /// One step of every sender when no extracellular field pools are installed:
    /// state update followed immediately by release.
    pub(super) fn step_senders(&mut self, k: &Coefficients<R>) {
        self.step_senders_state(k);
        self.send_senders_release();
    }

    /// Updates every extracellular compartment's potential from the current
    /// voltages of its sources and neighbours.
    pub(super) fn step_fields(&mut self, cells: &[Cell<R>]) {
        let Some(fields) = self.fields.as_mut() else {
            return;
        };
        let neurons = self.kind.len();
        for (index, compartment) in fields.compartments.iter().enumerate() {
            if compartment.sources.is_empty() {
                fields.values[index] = R::ZERO;
                continue;
            }
            let mut sum = R::ZERO;
            for &(id, weight) in &compartment.sources {
                let u = if (id as usize) < neurons {
                    cells[id as usize].u
                } else {
                    self.senders[id as usize - neurons].u
                };
                sum += u * R::from_f64(f64::from(weight));
            }
            fields.values[index] = sum * compartment.inv_weight_sum;
        }
        for compartment in &mut fields.compartments {
            if compartment.neighbours.is_empty() {
                continue;
            }
            let mut sum = R::ZERO;
            for &neighbour in &compartment.neighbours {
                sum += fields.values[neighbour as usize];
            }
            let mean = sum * compartment.inv_neighbours;
            compartment.potential = compartment.potential * fields.keep + mean * fields.take;
        }
    }

    /// The targets of a sender that is not a neuron, taken out of it while its
    /// change of release is delivered; [`Graded::give_back`] returns them.
    /// Nothing for a neuron.
    pub(super) fn take_edges(&mut self, sender: u32) -> Vec<(u32, i32)> {
        match (sender as usize).checked_sub(self.kind.len()) {
            Some(index) => std::mem::take(&mut self.senders[index].edges),
            None => Vec::new(),
        }
    }

    pub(super) fn give_back(&mut self, sender: u32, edges: Vec<(u32, i32)>) {
        if let Some(index) = (sender as usize).checked_sub(self.kind.len()) {
            self.senders[index].edges = edges;
        }
    }

    /// The level a neuron's synaptic variable is drawn to, in millivolts.
    #[inline]
    pub(super) fn level(&self, neuron: usize, gain: &[R]) -> R {
        let level = R::from_f64(self.pull[neuron] as f64) * self.scale;
        if gain.is_empty() {
            level
        } else {
            level * gain[neuron]
        }
    }

    /// Notes what a graded neuron releases at this step. If it differs from what
    /// the neuron last sent, the difference is put among this step's changes.
    #[inline]
    pub(super) fn send(&mut self, neuron: u32, release: i32) {
        let sent = &mut self.sent[neuron as usize];
        if release != *sent {
            self.changed.push((neuron, release - *sent));
            *sent = release;
        }
    }

    /// Whether a graded neuron in this state will go on releasing what it last
    /// sent for as long as nothing reaches it.
    ///
    /// Without adaptation, `u` stays between `u`, `g` and `level`, and release
    /// is monotone. With adaptation, both `u` and `a` stay inside
    /// `[min(u, g, level, a), max(u, g, level, a)]`, so `|u(t) - a(t)| <= hi - lo`
    /// for all `t >= 0`. A neuron tracked by an extracellular field pool never
    /// sleeps.
    #[inline(always)]
    pub(super) fn settled(&self, neuron: usize, u: R, g: R, level: R) -> bool {
        if self.is_field_tracked(neuron) {
            return false;
        }
        let kind = self.kind[neuron];
        let sent = self.sent[neuron];
        if self.neuron_adapts(neuron) {
            let zero_rel = self.release_of_kind(kind, 0.0);
            if sent != zero_rel {
                return false;
            }
            let a = self.adapt[neuron].to_f64();
            let uf = u.to_f64();
            let gf = g.to_f64();
            let lf = level.to_f64();
            let lo = uf.min(gf).min(lf).min(a);
            let hi = uf.max(gf).max(lf).max(a);
            let span = hi - lo;
            if kind == GradedKind::Rectified {
                return span < self.half_step;
            }
            if span >= self.release.step {
                return false;
            }
            self.release_of_kind(kind, -span) == sent && self.release_of_kind(kind, span) == sent
        } else {
            self.release_of_kind(kind, u.to_f64()) == sent
                && self.release_of_kind(kind, g.to_f64()) == sent
                && self.release_of_kind(kind, level.to_f64()) == sent
        }
    }

    /// The release of a sender that has reached its targets: what it last sent,
    /// less what is still in transit.
    pub(super) fn arrived(&self, neuron: u32) -> i32 {
        let in_transit: i32 = self
            .ring
            .iter()
            .flatten()
            .filter(|&&(sender, _)| sender == neuron)
            .map(|&(_, change)| change)
            .sum();
        self.sent[neuron as usize] - in_transit
    }

    /// Puts this step's changes in transit in place of the ones that have just
    /// arrived, whose list is handed back empty to be used again.
    pub(super) fn dispatch(&mut self, slot: usize, mut arrived: Vec<(u32, i32)>) {
        arrived.clear();
        self.changed.sort_unstable();
        self.ring[slot] = std::mem::replace(&mut self.changed, arrived);
    }

    /// Whether nothing here would change what the fly does: no neuron graded,
    /// no sender, no field pools, no per-neuron adaptation override, no pull,
    /// nothing in transit.
    pub(super) fn is_neutral(&self) -> bool {
        !self.kind.iter().any(|k| k.is_graded())
            && self.senders.is_empty()
            && self.fields.is_none()
            && self
                .per_neuron_adapt
                .as_ref()
                .is_none_or(PerNeuronAdapt::is_neutral)
            && self.pull.iter().all(|&pull| pull == 0)
            && self.ring.iter().all(Vec::is_empty)
    }

    /// Whether checkpoints need the extended layout (`GRADED\x00\x03` or
    /// `GRADED\x00\x04`) rather than the earlier markers.
    pub(super) fn needs_extended_checkpoint(&self) -> bool {
        self.release.is_adapting() || self.fields.is_some() || self.has_rectified()
    }

    /// Back to the start: nothing sent, nothing pulled, nothing in transit,
    /// adapted baselines and field potentials at zero. Which neurons are graded,
    /// senders with their currents, and field pools are kept.
    pub(super) fn rest(&mut self) {
        for sender in &mut self.senders {
            sender.u = R::ZERO;
            sender.adapt = R::ZERO;
        }
        self.adapt.fill(R::ZERO);
        if let Some(fields) = &mut self.fields {
            fields.rest();
        }
        self.sent.fill(0);
        self.pull.fill(0);
        self.ring.iter_mut().for_each(Vec::clear);
        self.changed.clear();
    }
}

/// Branchless, bit-for-bit equivalent to [`Release::of_kind`] for a graded
/// neuron (`kind` is `Tonic` or `Rectified`), taking preloaded scalar fields so
/// LLVM keeps them in registers across loops that mutate `sent` / `changed`.
#[inline(always)]
pub(super) fn release_of_kind_parts(
    kind: GradedKind,
    u: f64,
    rest: f64,
    step: f64,
    inv_step_exact: Option<f64>,
    ceiling_f64: f64,
) -> i32 {
    if kind == GradedKind::Spiking {
        return 0;
    }
    let shifted = if kind == GradedKind::Tonic {
        u + rest
    } else {
        u
    };
    let scaled = match inv_step_exact {
        Some(inv) => shifted * inv,
        None => shifted / step,
    };
    let steps = (scaled + 0.5).floor();
    // IEEE-754 `max`/`min` maps NaN and <= 0.0 to 0.0, and > ceiling to ceiling,
    // compiling to branchless `fmaxnm` + `fminnm` on ARM64.
    steps.max(0.0).min(ceiling_f64) as i32
}

/// One exact step of a neuron's state about a level: the published step on
/// `u - level` and `g - level`. Without a level it is the published step itself,
/// to the bit.
#[inline]
pub(super) fn about<R: Real>(
    level: Option<R>,
    u: R,
    g: R,
    step: impl FnOnce(R, R) -> (R, R),
) -> (R, R) {
    match level {
        None => step(u, g),
        Some(level) => {
            let (u, g) = step(u - level, g - level);
            (u + level, g + level)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_is_the_nearest_step_between_zero_and_the_ceiling() {
        let release = Release::proposed();
        assert_eq!(release.ceiling(), 160);
        // At rest: 20 mV above the point where release stops, in steps of 0.25.
        assert_eq!(release.of(0.0), 80);
        assert_eq!(release.of(1e-12), 80);
        assert_eq!(release.of(-1e-12), 80);
        assert_eq!(release.of(0.124), 80);
        assert_eq!(release.of(0.126), 81);
        assert_eq!(release.of(-0.126), 79);
        assert_eq!(release.of(-20.0), 0);
        assert_eq!(release.of(-500.0), 0);
        assert_eq!(release.of(20.0), 160);
        assert_eq!(release.of(1e9), 160);
        assert_eq!(release.of(f64::NAN), 0);
        let silent = Release {
            rest: 0.0,
            ..release
        };
        assert_eq!(silent.of(0.0), 0);
        assert_eq!(silent.of(1.0), 4);
        assert_eq!(release.of_rectified(0.0), 0);
        assert_eq!(release.of_rectified(-1e-12), 0);
        assert_eq!(release.of_rectified(0.124), 0);
        assert_eq!(release.of_rectified(0.126), 1);
        assert_eq!(release.of_rectified(-10.0), 0);
        assert_eq!(release.of_rectified(1.0), 4);
        assert_eq!(release.of_rectified(40.0), 160);
        assert_eq!(release.of_rectified(100.0), 160);
        assert_eq!(release.of_rectified(f64::NAN), 0);
        assert_eq!(release.of_kind(GradedKind::Spiking, 10.0), 0);
        assert_eq!(release.of_kind(GradedKind::Tonic, 0.0), 80);
        assert_eq!(release.of_kind(GradedKind::Rectified, 0.0), 0);
        assert_eq!(release.of_kind(GradedKind::Rectified, 1.0), 4);
    }

    #[test]
    fn a_unit_of_pull_is_worth_what_a_spike_train_of_that_rate_holds() {
        // 10 spikes a second for each millivolt, a step of a quarter millivolt:
        // 2.5 spikes a second, each adding 0.275 mV and decaying over 5 ms.
        let millivolts = Release::proposed().millivolts(&Model::shiu());
        assert!((millivolts - 2.5 / 1000.0 * 5.0 * 0.275).abs() < 1e-18);
    }

    #[test]
    fn constants_that_cannot_be_run_are_refused() {
        let broken = |change: fn(&mut Release)| {
            let mut release = Release::proposed();
            change(&mut release);
            matches!(release.validate(), Err(KernelError::Release(_)))
        };
        assert!(Release::proposed().validate().is_ok());
        assert!(broken(|r| r.step = 0.0));
        assert!(broken(|r| r.rest = -1.0));
        assert!(broken(|r| r.rate = f64::NAN));
        assert!(broken(|r| r.adapt = -1.0));
        assert!(broken(|r| r.adapt = f64::INFINITY));
        assert!(broken(|r| r.span = 0.1));
        assert!(broken(|r| r.step = 1e-9));
        let mut release = Release::proposed();
        for name in Release::NAMES {
            release.set(name, 3.0).unwrap();
            assert_eq!(release.get(name), Some(3.0));
        }
        assert!(release.set("weight", 1.0).is_none());
    }

    #[test]
    fn a_step_about_a_level_is_the_published_step_shifted() {
        let step = |u: f64, g: f64| (u * 0.5 + g * 0.25, g * 0.75);
        assert_eq!(about(None, 4.0, 8.0, step), (4.0, 6.0));
        // About 8: u - 8 = -4 and g - 8 = 0 give (-2, 0), shifted back.
        assert_eq!(about(Some(8.0), 4.0, 8.0, step), (6.0, 8.0));
        // A neuron at its level stays there.
        assert_eq!(about(Some(-3.0), -3.0, -3.0, step), (-3.0, -3.0));
    }

    #[test]
    fn closed_form_adapt_agrees_with_single_stepping_including_confluent_tau() {
        let model = Model::shiu();
        let k = Coefficients::<f64>::new(&model).unwrap();
        // Test distinct tau_a, tau_a == tau_membrane (20 ms), and tau_a == tau_synapse (5 ms).
        for tau_a in [5.0, 20.0, 50.0, 100.0, 1400.0] {
            let tables = AdaptTables::<f64>::new(&model, tau_a);
            let level = -35.0;
            for steps in [0u32, 1, 2, 17, 1023, 1024, 1025, 5_000, 70_000] {
                let (mut u, mut g, mut a) = (4.0, -25.0, -10.0);
                for _ in 0..steps {
                    let (u0, g0, a0) = (u, g, a);
                    let (un, gn) = about(Some(level), u0, g0, |uu, gg| k.step.apply(uu, gg));
                    let an = tables.step.apply(u0 - level, g0 - level, a0 - level) + level;
                    (u, g, a) = (un, gn, an);
                }
                let (cu, cg, ca) = tables.carry(&k, 4.0, -25.0, -10.0, level, steps);
                assert!(
                    (cu - u).abs() < 1e-10 && (cg - g).abs() < 1e-10 && (ca - a).abs() < 1e-10,
                    "tau_a={tau_a}, steps={steps}: ({cu},{cg},{ca}) vs ({u},{g},{a})"
                );
            }
        }
    }
}
