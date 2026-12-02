//! Per-neuron membrane time constants (`tau_m`) and conductance-based shunting
//! synapses (`e_exc`, `e_inh`).
//!
//! Both are opt-in and live behind `Option<Box<...>>` on [`super::Fly`], so a
//! fly that uses neither pays no memory or runtime cost and produces bit-for-bit
//! identical results and checkpoints. See `vault/design/shunting and cell kinetics.md`.

use std::mem::size_of;

use super::KernelError;
use super::exact::exp;
use super::fly::{Cell, TOUCHED};
use super::graded::{AdaptTables, Graded};
use super::graph::Graph;
use super::model::{Decay, Model, SHORT};
use super::overlay::Overlay;
use super::real::Real;

/// Precomputed exact decay tables for one distinct membrane time constant.
#[derive(Debug, Clone)]
pub(super) struct TauEntry<R> {
    pub(super) tau_ms: f64,
    pub(super) step: Decay<R>,
    pub(super) charge: R,
    short: Vec<Decay<R>>,
    long: Vec<Decay<R>>,
    pub(super) adapt: Option<AdaptTables<R>>,
}

impl<R: Real> TauEntry<R> {
    fn new(model: &Model, tau_ms: f64, tau_adapt: f64) -> Self {
        let adapt = (tau_adapt > 0.0).then(|| AdaptTables::new_for_tau(model, tau_ms, tau_adapt));
        Self {
            tau_ms,
            step: Decay::over_tau(model.dt, tau_ms, model.tau_synapse, 1),
            charge: R::from_f64(1.0 - exp(-(model.dt / tau_ms))),
            short: (0..SHORT as u64)
                .map(|n| Decay::over_tau(model.dt, tau_ms, model.tau_synapse, n))
                .collect(),
            long: (0..22)
                .map(|k| Decay::over_tau(model.dt, tau_ms, model.tau_synapse, (SHORT as u64) << k))
                .collect(),
            adapt,
        }
    }

    #[inline]
    pub(super) fn decay(&self, u: R, g: R, steps: u32) -> (R, R) {
        match self.short.get(steps as usize) {
            Some(short) => short.apply(u, g),
            None => {
                let mut u = u;
                let mut g = g;
                let mut blocks = steps as usize / SHORT;
                let mut k = 0;
                while blocks > 0 {
                    if blocks & 1 == 1 {
                        (u, g) = self.long[k].apply(u, g);
                    }
                    blocks >>= 1;
                    k += 1;
                }
                self.short[steps as usize % SHORT].apply(u, g)
            }
        }
    }

    #[inline]
    pub(super) fn decay_short(&self, steps: usize) -> Decay<R> {
        self.short[steps]
    }

    #[inline]
    pub(super) fn decay_long_block(&self, bit: usize) -> Decay<R> {
        self.long[bit]
    }

    fn refresh_adapt(&mut self, model: &Model, tau_adapt: f64) {
        self.adapt =
            (tau_adapt > 0.0).then(|| AdaptTables::new_for_tau(model, self.tau_ms, tau_adapt));
    }
}

/// Per-neuron membrane time constants. `table[0]` is always the model default.
#[derive(Debug, Clone)]
pub(super) struct MembraneKinetics<R> {
    pub(super) index: Vec<u16>,
    pub(super) table: Vec<TauEntry<R>>,
}

impl<R: Real> MembraneKinetics<R> {
    pub(super) fn new(neurons: usize, model: &Model, tau_adapt: f64) -> Self {
        Self {
            index: vec![0; neurons],
            table: vec![TauEntry::new(model, model.tau_membrane, tau_adapt)],
        }
    }

    pub(super) fn set(
        &mut self,
        neuron: usize,
        tau_ms: f64,
        model: &Model,
        tau_adapt: f64,
    ) -> Result<(), KernelError> {
        if !tau_ms.is_finite() || tau_ms <= 0.0 {
            return Err(KernelError::Model(format!(
                "tau_membrane for neuron {neuron} is {tau_ms}; it must be positive and finite"
            )));
        }
        if tau_ms.to_bits() == model.tau_membrane.to_bits() {
            self.index[neuron] = 0;
            return Ok(());
        }
        let slot = if let Some(pos) = self
            .table
            .iter()
            .position(|entry| entry.tau_ms.to_bits() == tau_ms.to_bits())
        {
            pos
        } else {
            if self.table.len() >= usize::from(u16::MAX) {
                return Err(KernelError::Model(
                    "too many distinct per-neuron tau_membrane values".to_owned(),
                ));
            }
            self.table.push(TauEntry::new(model, tau_ms, tau_adapt));
            self.table.len() - 1
        };
        self.index[neuron] = slot as u16;
        Ok(())
    }

    #[inline]
    pub(super) fn tau_ms(&self, neuron: usize) -> f64 {
        self.table[self.index[neuron] as usize].tau_ms
    }

    #[inline]
    pub(super) fn entry(&self, neuron: usize) -> &TauEntry<R> {
        &self.table[self.index[neuron] as usize]
    }

    pub(super) fn is_neutral(&self) -> bool {
        self.index.iter().all(|&slot| slot == 0)
    }

    pub(super) fn refresh_adapt(&mut self, model: &Model, tau_adapt: f64) {
        for entry in &mut self.table {
            entry.refresh_adapt(model, tau_adapt);
        }
    }

    pub(super) fn memory(&self) -> usize {
        self.index.capacity() * 2
            + self.table.len() * (size_of::<TauEntry<R>>() + (SHORT + 22) * size_of::<Decay<R>>())
    }
}

/// Reversal-potential constants for one conductance-based parameter set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct CondParams {
    /// Excitatory reversal potential above `v_rest`, in millivolts (`> 0`).
    pub(super) e_exc: f64,
    /// Inhibitory reversal potential relative to `v_rest`, in millivolts (`< 0`).
    pub(super) e_inh: f64,
    /// `1 / e_exc`.
    pub(super) inv_exc: f64,
    /// `1 / (-e_inh)`.
    pub(super) inv_inh: f64,
}

impl CondParams {
    fn new(e_exc: f64, e_inh: f64) -> Self {
        Self {
            e_exc,
            e_inh,
            inv_exc: 1.0 / e_exc,
            inv_inh: 1.0 / (-e_inh),
        }
    }
}

/// Per-neuron conductance-based shunting state.
///
/// `index[i] == 0` means neuron `i` uses the published additive current-based
/// synapse equation. `index[i] >= 1` points into `table[index[i] - 1]`.
#[derive(Debug, Clone)]
pub(super) struct Conductance<R> {
    pub(super) index: Vec<u16>,
    /// Bitset mirroring `index[i] != 0` (~20 KB for 166k neurons, L1-resident)
    /// so graded edge delivery skips non-conductance targets without touching
    /// the larger `index` / `pull_exc` / `pull_inh` arrays.
    pub(super) bits: Vec<u64>,
    pub(super) table: Vec<CondParams>,
    /// Non-negative excitatory conductance in mV of resting driving force.
    pub(super) g_e: Vec<R>,
    /// Non-negative inhibitory conductance in mV of resting driving force.
    pub(super) g_i: Vec<R>,
    /// Non-negative excitatory graded pull (contacts * release).
    pub(super) pull_exc: Vec<i64>,
    /// Non-negative inhibitory graded pull (|contacts| * release).
    pub(super) pull_inh: Vec<i64>,
    /// Working storage for spike gathering when conductance is enabled.
    pub(super) contacts_pos: Vec<i32>,
    pub(super) contacts_neg: Vec<i32>,
}

/// Portable, deterministic `exp(x)` for `x <= 0.0`, built from IEEE `+` and `*`
/// alone so every CPU and OS produces identical bits, without the double-double
/// cost of [`super::exact::exp`]. Accurate to `< 1e-15` over all `x <= 0.0`.
#[inline]
fn exp_neg(x: f64) -> f64 {
    if x <= -745.0 {
        return 0.0;
    }
    let mut r = x;
    let mut halvings = 0u32;
    while r < -0.25 {
        r *= 0.5;
        halvings += 1;
    }
    // 12-term Horner Taylor polynomial: at |r| <= 0.25, |r|^13 / 13! < 2.4e-18.
    const INV_FACT: [f64; 12] = [
        1.0 / 479_001_600.0,
        1.0 / 39_916_800.0,
        1.0 / 3_628_800.0,
        1.0 / 362_880.0,
        1.0 / 40_320.0,
        1.0 / 5040.0,
        1.0 / 720.0,
        1.0 / 120.0,
        1.0 / 24.0,
        1.0 / 6.0,
        1.0 / 2.0,
        1.0,
    ];
    let mut y = INV_FACT[0];
    for &c in &INV_FACT[1..] {
        y = c + r * y;
    }
    y = 1.0 + r * y;
    for _ in 0..halvings {
        y *= y;
    }
    y
}

impl<R: Real> Conductance<R> {
    pub(super) fn new(neurons: usize) -> Self {
        Self {
            index: vec![0; neurons],
            bits: vec![0; neurons.div_ceil(64)],
            table: Vec::new(),
            g_e: vec![R::ZERO; neurons],
            g_i: vec![R::ZERO; neurons],
            pull_exc: vec![0; neurons],
            pull_inh: vec![0; neurons],
            contacts_pos: vec![0; neurons],
            contacts_neg: vec![0; neurons],
        }
    }

    pub(super) fn set(&mut self, neuron: usize, e_exc: f64, e_inh: f64) -> Result<(), KernelError> {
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
        let slot = if let Some(pos) = self.table.iter().position(|p| {
            p.e_exc.to_bits() == e_exc.to_bits() && p.e_inh.to_bits() == e_inh.to_bits()
        }) {
            pos + 1
        } else {
            if self.table.len() + 1 >= usize::from(u16::MAX) {
                return Err(KernelError::Model(
                    "too many distinct conductance reversal-potential sets".to_owned(),
                ));
            }
            self.table.push(CondParams::new(e_exc, e_inh));
            self.table.len()
        };
        self.index[neuron] = slot as u16;
        self.bits[neuron >> 6] |= 1u64 << (neuron & 63);
        Ok(())
    }

    pub(super) fn clear(&mut self, neuron: usize) {
        self.index[neuron] = 0;
        self.bits[neuron >> 6] &= !(1u64 << (neuron & 63));
        self.g_e[neuron] = R::ZERO;
        self.g_i[neuron] = R::ZERO;
    }

    #[inline(always)]
    pub(super) fn params(&self, neuron: usize) -> Option<CondParams> {
        if (self.bits[neuron >> 6] & (1u64 << (neuron & 63))) == 0 {
            return None;
        }
        let slot = self.index[neuron] as usize;
        Some(self.table[slot - 1])
    }

    #[inline(always)]
    pub(super) fn is_conductance(&self, neuron: usize) -> bool {
        (self.bits[neuron >> 6] & (1u64 << (neuron & 63))) != 0
    }

    pub(super) fn is_neutral(&self) -> bool {
        self.index.iter().all(|&slot| slot == 0)
    }

    #[inline]
    pub(super) fn levels(&self, neuron: usize, scale: R, gain: &[R]) -> (R, R) {
        let mut l_e = R::from_f64(self.pull_exc[neuron] as f64) * scale;
        let mut l_i = R::from_f64(self.pull_inh[neuron] as f64) * scale;
        if !gain.is_empty() {
            let g = gain[neuron];
            l_e = l_e * g;
            l_i = l_i * g;
        }
        (l_e, l_i)
    }

    /// Whether a conductance neuron has zero conductance and zero graded pull,
    /// so `G == 1` and exact passive decay tables apply.
    #[inline(always)]
    pub(super) fn is_quiet_conductance(&self, neuron: usize) -> bool {
        self.g_e[neuron] == R::ZERO
            && self.g_i[neuron] == R::ZERO
            && self.pull_exc[neuron] == 0
            && self.pull_inh[neuron] == 0
    }

    /// One exponential-Euler step of a conductance-based neuron, matching
    /// Brian2's `method="exponential_euler"`.
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn step_neuron(
        &mut self,
        neuron: usize,
        params: CondParams,
        u_old: R,
        held: R,
        l_e: R,
        l_i: R,
        dt: f64,
        tau_m: f64,
        b: R,
    ) -> (R, R) {
        let g_e_old = self.g_e[neuron];
        let g_i_old = self.g_i[neuron];
        let ge = g_e_old.to_f64();
        let gi = g_i_old.to_f64();
        let g_tot = 1.0 + ge * params.inv_exc + gi * params.inv_inh;
        let u_inf = (ge - gi + held.to_f64()) / g_tot;
        let decay = exp_neg(-(dt * g_tot) / tau_m);
        let u_next = R::from_f64(u_inf + (u_old.to_f64() - u_inf) * decay);
        let g_e_next = l_e + (g_e_old - l_e) * b;
        let g_i_next = l_i + (g_i_old - l_i) * b;
        self.g_e[neuron] = g_e_next;
        self.g_i[neuron] = g_i_next;
        (u_next, g_e_next - g_i_next)
    }

    #[inline]
    pub(super) fn reset_neuron(&mut self, neuron: usize) {
        self.g_e[neuron] = R::ZERO;
        self.g_i[neuron] = R::ZERO;
    }

    pub(super) fn rest(&mut self) {
        self.g_e.fill(R::ZERO);
        self.g_i.fill(R::ZERO);
        self.pull_exc.fill(0);
        self.pull_inh.fill(0);
    }

    /// Adds a signed contact count times a graded release delta to `pull_exc`
    /// or `pull_inh` if `target` is a conductance-based neuron.
    #[inline(always)]
    pub(super) fn add_pull(&mut self, target: usize, contacts: i32, change: i32) {
        if (self.bits[target >> 6] & (1u64 << (target & 63))) == 0 {
            return;
        }
        if contacts > 0 {
            self.pull_exc[target] += i64::from(contacts) * i64::from(change);
        } else if contacts < 0 {
            self.pull_inh[target] += i64::from(-contacts) * i64::from(change);
        }
    }

    /// Recomputes `pull_exc` and `pull_inh` from scratch from every graded
    /// neuron and sender's currently arrived release. Used when conductance is
    /// first installed or an overlay/graded membership is mutated mid-run.
    pub(super) fn recompute_pulls(&mut self, graph: &Graph, overlay: &Overlay, graded: &Graded<R>) {
        self.pull_exc.fill(0);
        self.pull_inh.fill(0);
        let neurons = graph.neuron_count();
        for neuron in 0..neurons {
            if !graded.is_graded(neuron) {
                continue;
            }
            let arrived = graded.arrived(neuron as u32);
            if arrived == 0 {
                continue;
            }
            for_each_effective_edge(graph, overlay, neuron as u32, |target, contacts| {
                self.add_pull(target as usize, contacts, arrived);
            });
        }
        for (idx, sender) in graded.senders.iter().enumerate() {
            let arrived = graded.arrived((neurons + idx) as u32);
            if arrived == 0 {
                continue;
            }
            for &(target, contacts) in &sender.edges {
                self.add_pull(target as usize, contacts, arrived);
            }
        }
    }

    pub(super) fn memory(&self) -> usize {
        self.index.capacity() * 2
            + self.bits.capacity() * 8
            + self.table.capacity() * size_of::<CondParams>()
            + (self.g_e.capacity() + self.g_i.capacity()) * size_of::<R>()
            + (self.pull_exc.capacity() + self.pull_inh.capacity()) * 8
            + (self.contacts_pos.capacity() + self.contacts_neg.capacity()) * 4
    }
}

/// Visits every outgoing effective edge `(target, net_contacts)` of `source`
/// (combining `graph` and `overlay` cleanly so opposite-sign changes cancel).
#[inline(always)]
pub(super) fn for_each_effective_edge(
    graph: &Graph,
    overlay: &Overlay,
    source: u32,
    mut visit: impl FnMut(u32, i32),
) {
    let (targets, counts) = graph.out_edges(source);
    let Some(changes) = overlay.row(source) else {
        for (&target, &contacts) in targets.iter().zip(counts) {
            visit(target, i32::from(contacts));
        }
        return;
    };
    let mut i = 0;
    let mut j = 0;
    while i < targets.len() && j < changes.len() {
        let gt = targets[i];
        let ot = changes[j].0;
        if gt < ot {
            visit(gt, i32::from(counts[i]));
            i += 1;
        } else if ot < gt {
            visit(ot, changes[j].1);
            j += 1;
        } else {
            let net = i32::from(counts[i]) + changes[j].1;
            if net != 0 {
                visit(gt, net);
            }
            i += 1;
            j += 1;
        }
    }
    while i < targets.len() {
        visit(targets[i], i32::from(counts[i]));
        i += 1;
    }
    while j < changes.len() {
        visit(changes[j].0, changes[j].1);
        j += 1;
    }
}

/// Like [`super::fly::gather`], but also accumulates positive and negative
/// arriving contacts separately in `cond` so conductance-based neurons receive
/// exact non-negative excitatory and inhibitory arrivals.
pub(super) fn gather_conductance<R: Real>(
    cells: &mut [Cell<R>],
    cond: &mut Conductance<R>,
    touched: &mut [u32],
    graph: &Graph,
    overlay: &Overlay,
    sources: &[u32],
) -> (usize, u64) {
    let mut count = 0;
    let mut delivered = 0;
    let mut add = |target: u32, contacts: i32| {
        let idx = target as usize;
        let cell = &mut cells[idx];
        let again = i32::from(cell.flags & TOUCHED != 0);
        cell.contacts = cell.contacts * again + contacts;
        let pos = contacts.max(0);
        let neg = (-contacts).max(0);
        cond.contacts_pos[idx] = cond.contacts_pos[idx] * again + pos;
        cond.contacts_neg[idx] = cond.contacts_neg[idx] * again + neg;
        cell.flags |= TOUCHED;
        touched[count] = target;
        count += 1 - again as usize;
    };
    for &source in sources {
        let (targets, _) = graph.out_edges(source);
        delivered += targets.len() as u64;
        for_each_effective_edge(graph, overlay, source, &mut add);
    }
    (count, delivered)
}
