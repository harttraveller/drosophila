//! The step, skipping every neuron that provably cannot fire. This is what runs.
//!
//! Most neurons, most of the time, sit below threshold with too little synaptic
//! drive to get there. Their equations have an exact solution over any number of
//! steps, so such a neuron need not be stepped at all: its state is left as it was
//! and brought up to date in one go when something reaches it.
//!
//! **When a neuron may sleep.** With `u` the voltage above rest and `g` the
//! synaptic variable, `u` always moves towards `g`, and `g` towards zero. So if
//! both are at or below the threshold, `u` can never rise above it without new
//! input. That test costs two comparisons. Only neurons that fail it are stepped.
//!
//! **What wakes one.** Input: a spike arriving or an external event. The neuron is
//! first brought up to date in closed form (a table lookup and three
//! multiplications, whatever the gap), then the input is added, then the test is
//! made again.
//!
//! **How it differs from the dense kernel.** In exact arithmetic, not at all. In
//! floating point, carrying a state over `n` steps at once rounds differently from
//! `n` single steps, so the two kernels agree spike for spike for a while and then
//! only in their statistics. Each is fully reproducible on its own.
//!
//! **A held current** keeps its neuron awake for as long as it is held, since it
//! can carry the neuron to threshold with no input arriving.
//!
//! **With graded neurons** ([`super::graded`]) a neuron's synaptic variable is
//! drawn to a level and not to zero, so the test has a third term: the level must
//! be at or below the threshold too. A graded neuron does not fire and is asleep
//! on another test: its voltage, its synaptic variable and its level (and its
//! adapted baseline when adaptation is on) guarantee that its release cannot
//! change without new input. A change of a neuron's pull wakes it as a spike
//! would: it is first brought up to date about its old level, then the pull is
//! changed. Neurons tracked by extracellular field pools stay awake.
//!
//! Nothing here depends on where a call to `advance` begins or ends: a sleeping
//! neuron is brought up to date only when input reaches it, never because a call
//! finished. Reading a voltage computes the present value without storing it.

use super::fly::{AWAKE, Cell, FIRED, Fly, Kernel, TOUCHED, gather};
use super::graded::{Graded, GradedKind, about, release_of_kind_parts};
use super::kinetics::{Conductance, MembraneKinetics, for_each_effective_edge, gather_conductance};
use super::model::Coefficients;
use super::real::Real;

impl<R: Real> Cell<R> {
    /// Whether the neuron can never fire without new input. `level` is what its
    /// graded inputs hold its synaptic variable at, in a fly that has graded
    /// neurons.
    #[inline]
    fn can_sleep(&self, k: &Coefficients<R>, level: Option<R>) -> bool {
        self.u <= k.threshold
            && self.g <= k.threshold
            && level.is_none_or(|level| level <= k.threshold)
    }

    /// The state `(u, g)` as it is once `to` steps are accounted for. Steps at
    /// which the neuron is frozen change nothing.
    #[inline]
    fn carried(
        &self,
        k: &Coefficients<R>,
        kinetics: Option<&MembraneKinetics<R>>,
        neuron: usize,
        to: u32,
        level: Option<R>,
    ) -> (R, R) {
        let from = self.at.max(self.frozen_until);
        // A neuron exactly at rest stays there, which is the common case.
        let rest = level.unwrap_or(R::ZERO);
        if to <= from || (self.u == rest && self.g == rest) {
            (self.u, self.g)
        } else if let Some(kin) = kinetics {
            let entry = kin.entry(neuron);
            about(level, self.u, self.g, |u, g| entry.decay(u, g, to - from))
        } else {
            about(level, self.u, self.g, |u, g| k.decay(u, g, to - from))
        }
    }

    /// Brings a sleeping neuron up to date, including its adapted baseline if
    /// it is an adapting graded neuron, so that input can be added to it.
    #[inline]
    fn catch_up(
        &mut self,
        k: &Coefficients<R>,
        kinetics: Option<&MembraneKinetics<R>>,
        to: u32,
        level: Option<R>,
        graded: Option<&mut Graded<R>>,
        neuron: usize,
    ) {
        if let Some(graded) = graded
            && graded.is_graded(neuron)
            && graded.neuron_adapts(neuron)
        {
            let from = self.at.max(self.frozen_until);
            let rest = level.unwrap_or(R::ZERO);
            if to > from && !(self.u == rest && self.g == rest && graded.adapt[neuron] == rest) {
                let tables = graded
                    .neuron_adapt_tables(neuron, kinetics)
                    .expect("adapting neuron has tables");
                let (u, g, a) = if let Some(kin) = kinetics {
                    let entry = kin.entry(neuron);
                    tables.carry_with(
                        |n| entry.decay_short(n),
                        |bit| entry.decay_long_block(bit),
                        (self.u, self.g, graded.adapt[neuron]),
                        rest,
                        to - from,
                    )
                } else {
                    tables.carry(k, self.u, self.g, graded.adapt[neuron], rest, to - from)
                };
                (self.u, self.g) = (u, g);
                graded.adapt[neuron] = a;
            }
            self.at = to;
            return;
        }
        (self.u, self.g) = self.carried(k, kinetics, neuron, to, level);
        self.at = to;
    }

    /// Whether the neuron needs no stepping until something reaches it: a
    /// spiking neuron that cannot fire, or a graded one whose release cannot
    /// change. A silenced graded neuron releases nothing whatever its voltage,
    /// unless an extracellular field pool tracks its voltage. A conductance
    /// neuron with any active conductance or graded pull stays awake so Dense
    /// and Lazy execute the exact same exponential-Euler steps.
    #[inline(always)]
    fn idle_with_level(
        &self,
        k: &Coefficients<R>,
        graded: Option<&Graded<R>>,
        cond: Option<&Conductance<R>>,
        neuron: usize,
        level: Option<R>,
        silenced: bool,
    ) -> bool {
        if cond.is_some_and(|c| c.is_conductance(neuron) && !c.is_quiet_conductance(neuron)) {
            return false;
        }
        match graded {
            None => self.can_sleep(k, None),
            Some(graded) => {
                if graded.is_field_tracked(neuron) {
                    return false;
                }
                let lvl = level.unwrap_or(R::ZERO);
                if graded.is_graded(neuron) {
                    silenced || graded.settled(neuron, self.u, self.g, lvl)
                } else {
                    self.can_sleep(k, Some(lvl))
                }
            }
        }
    }

    #[inline(always)]
    fn idle(
        &self,
        k: &Coefficients<R>,
        graded: Option<&Graded<R>>,
        cond: Option<&Conductance<R>>,
        neuron: usize,
        gain: &[R],
        silenced: bool,
    ) -> bool {
        let level = graded.map(|g| g.level(neuron, gain));
        self.idle_with_level(k, graded, cond, neuron, level, silenced)
    }
}

/// Steps one awake, unfrozen neuron forward by `dt` (conductance-based, custom
/// `tau_m`, or default model), updating its adapted baseline if it is an
/// adapting graded neuron.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn step_awake_cell<R: Real>(
    neuron: usize,
    cell: &mut Cell<R>,
    k: &Coefficients<R>,
    dt: f64,
    default_tau_m: f64,
    gain: &[R],
    level: Option<R>,
    held_val: R,
    graded: Option<&mut Graded<R>>,
    kinetics: Option<&MembraneKinetics<R>>,
    conductance: Option<&mut Conductance<R>>,
) {
    let u_old = cell.u;
    let g_old = cell.g;
    let is_cond = if let Some(cond) = conductance
        && let Some(params) = cond.params(neuron)
    {
        let (l_e, l_i) = graded
            .as_deref()
            .map_or((R::ZERO, R::ZERO), |g| cond.levels(neuron, g.scale, gain));
        let tau_m = kinetics.map_or(default_tau_m, |kin| kin.tau_ms(neuron));
        (cell.u, cell.g) = cond.step_neuron(
            neuron, params, u_old, held_val, l_e, l_i, dt, tau_m, k.step.b,
        );
        true
    } else {
        if let Some(kin) = kinetics {
            let entry = kin.entry(neuron);
            (cell.u, cell.g) = about(level, u_old, g_old, |u, g| entry.step.apply(u, g));
            if held_val != R::ZERO {
                cell.u += held_val * entry.charge;
            }
        } else {
            (cell.u, cell.g) = about(level, u_old, g_old, |u, g| k.step.apply(u, g));
            if held_val != R::ZERO {
                cell.u += held_val * k.charge;
            }
        }
        false
    };
    if let Some(graded) = graded
        && graded.is_graded(neuron)
        && graded.any_adapting()
    {
        if is_cond {
            graded.step_neuron_adapt_exp_euler(neuron, u_old);
        } else {
            graded.step_neuron_adapt_any(
                neuron,
                u_old,
                g_old,
                level.unwrap_or(R::ZERO),
                held_val,
                kinetics,
            );
        }
    }
}

impl<R: Real> Fly<R> {
    pub(super) fn step_lazy(&mut self) {
        let Self {
            net,
            step,
            cells,
            ring,
            awake,
            input,
            exempt,
            silenced,
            gain,
            current,
            v_leak,
            overlay,
            graded,
            kinetics,
            conductance,
            readout,
            stats,
            touched,
            fired,
            kicked,
            ..
        } = self;
        let k = &net.k;
        let now = *step;
        // Once this step's update is done, a neuron's state accounts for this many.
        let next = now + 1;
        let has_fields = graded.as_deref().is_some_and(Graded::has_fields);
        let has_current = !current.is_empty();
        let has_v_leak = !v_leak.is_empty();

        // 1. Update and 2. threshold, for the neurons that are awake. Each then
        // stays awake, goes to sleep, or fires.
        fired.clear();
        stats.updates += awake.len() as u64;
        if !has_fields {
            let mut staying = 0;
            if kinetics.is_none() && conductance.is_none() {
                for index in 0..awake.len() {
                    let neuron = awake[index];
                    let idx = neuron as usize;
                    let cell = &mut cells[idx];
                    let cur = if has_current { current[idx] } else { R::ZERO };
                    let leak = if has_v_leak { v_leak[idx] } else { R::ZERO };
                    let held = cur != R::ZERO || leak != R::ZERO;
                    let held_val = cur + leak;
                    let level = graded.as_deref().map(|graded| graded.level(idx, gain));
                    if now >= cell.frozen_until {
                        let u_old = cell.u;
                        let g_old = cell.g;
                        (cell.u, cell.g) = about(level, u_old, g_old, |u, g| k.step.apply(u, g));
                        if held_val != R::ZERO {
                            cell.u += held_val * k.charge;
                        }
                        if let Some(graded) = graded.as_deref_mut()
                            && graded.is_graded(idx)
                            && graded.any_adapting()
                        {
                            graded.step_neuron_adapt_any(
                                idx,
                                u_old,
                                g_old,
                                level.unwrap_or(R::ZERO),
                                held_val,
                                None,
                            );
                        }
                    }
                    cell.at = next;
                    let quiet = silenced.get(idx);
                    let sleeps = match graded.as_deref_mut() {
                        Some(graded) if graded.is_graded(idx) => {
                            let release = if quiet {
                                0
                            } else {
                                graded.release_for_neuron(idx, cell.u)
                            };
                            graded.send(neuron, release);
                            cell.idle_with_level(k, Some(graded), None, idx, level, quiet)
                        }
                        _ => {
                            if cell.u > k.threshold {
                                cell.flags = FIRED;
                                fired.push(neuron);
                                continue;
                            }
                            cell.can_sleep(k, level)
                        }
                    };
                    if sleeps && !held {
                        cell.flags = 0;
                    } else {
                        awake[staying] = neuron;
                        staying += 1;
                    }
                }
            } else if let Some(graded) = graded.as_deref_mut() {
                let any_adapting = graded.any_adapting();
                let has_gain = !gain.is_empty();
                let scale = graded.scale;
                let rest = graded.release.rest;
                let rel_step = graded.release.step;
                let inv_step = graded.inv_step_exact;
                let ceiling_f64 = graded.ceiling_f64;
                let half_step = graded.half_step;
                let tonic_zero = release_of_kind_parts(
                    GradedKind::Tonic,
                    0.0,
                    rest,
                    rel_step,
                    inv_step,
                    ceiling_f64,
                );
                for index in 0..awake.len() {
                    let neuron = awake[index];
                    let idx = neuron as usize;
                    let cell = &mut cells[idx];
                    let cur = if has_current { current[idx] } else { R::ZERO };
                    let leak = if has_v_leak { v_leak[idx] } else { R::ZERO };
                    let held_val = cur + leak;
                    let held = cur != R::ZERO || leak != R::ZERO;
                    let kind = graded.kind[idx];
                    let cond_params = conductance.as_deref().and_then(|c| c.params(idx));
                    let level = if cond_params.is_none() {
                        let mut lvl = R::from_f64(graded.pull[idx] as f64) * scale;
                        if has_gain {
                            lvl = lvl * gain[idx];
                        }
                        lvl
                    } else {
                        R::ZERO
                    };
                    if now >= cell.frozen_until {
                        let u_old = cell.u;
                        let g_old = cell.g;
                        if let Some(params) = cond_params {
                            let cond = conductance.as_deref_mut().expect("conductance present");
                            let (l_e, l_i) = cond.levels(idx, scale, gain);
                            let tau_m = kinetics
                                .as_deref()
                                .map_or(net.model.tau_membrane, |kin| kin.tau_ms(idx));
                            (cell.u, cell.g) = cond.step_neuron(
                                idx,
                                params,
                                u_old,
                                held_val,
                                l_e,
                                l_i,
                                net.model.dt,
                                tau_m,
                                k.step.b,
                            );
                            if kind.is_graded() && any_adapting {
                                graded.step_neuron_adapt_exp_euler(idx, u_old);
                            }
                        } else {
                            if let Some(kin) = kinetics.as_deref() {
                                let entry = kin.entry(idx);
                                (cell.u, cell.g) =
                                    about(Some(level), u_old, g_old, |u, g| entry.step.apply(u, g));
                                if held {
                                    cell.u += held_val * entry.charge;
                                }
                            } else {
                                (cell.u, cell.g) =
                                    about(Some(level), u_old, g_old, |u, g| k.step.apply(u, g));
                                if held {
                                    cell.u += held_val * k.charge;
                                }
                            }
                            if kind.is_graded() && any_adapting {
                                graded.step_neuron_adapt_any(
                                    idx,
                                    u_old,
                                    g_old,
                                    level,
                                    held_val,
                                    kinetics.as_deref(),
                                );
                            }
                        }
                    }
                    cell.at = next;
                    let quiet = silenced.get(idx);
                    let sleeps = if kind.is_graded() {
                        let adapts = any_adapting && graded.neuron_adapts(idx);
                        let release = if quiet {
                            0
                        } else {
                            let base = if adapts { graded.adapt[idx] } else { R::ZERO };
                            release_of_kind_parts(
                                kind,
                                (cell.u - base).to_f64(),
                                rest,
                                rel_step,
                                inv_step,
                                ceiling_f64,
                            )
                        };
                        graded.send(neuron, release);
                        if cond_params.is_some()
                            && !conductance
                                .as_deref()
                                .expect("conductance present")
                                .is_quiet_conductance(idx)
                        {
                            false
                        } else if quiet {
                            true
                        } else if adapts {
                            let zero_rel = if kind == GradedKind::Tonic {
                                tonic_zero
                            } else {
                                0
                            };
                            if release != zero_rel {
                                false
                            } else {
                                let a = graded.adapt[idx].to_f64();
                                let uf = cell.u.to_f64();
                                let gf = cell.g.to_f64();
                                let lf = level.to_f64();
                                let lo = uf.min(gf).min(lf).min(a);
                                let hi = uf.max(gf).max(lf).max(a);
                                let span = hi - lo;
                                if kind == GradedKind::Rectified {
                                    span < half_step
                                } else if span >= rel_step {
                                    false
                                } else {
                                    release_of_kind_parts(
                                        kind,
                                        -span,
                                        rest,
                                        rel_step,
                                        inv_step,
                                        ceiling_f64,
                                    ) == release
                                        && release_of_kind_parts(
                                            kind,
                                            span,
                                            rest,
                                            rel_step,
                                            inv_step,
                                            ceiling_f64,
                                        ) == release
                                }
                            }
                        } else {
                            release_of_kind_parts(
                                kind,
                                cell.u.to_f64(),
                                rest,
                                rel_step,
                                inv_step,
                                ceiling_f64,
                            ) == release
                                && release_of_kind_parts(
                                    kind,
                                    cell.g.to_f64(),
                                    rest,
                                    rel_step,
                                    inv_step,
                                    ceiling_f64,
                                ) == release
                                && release_of_kind_parts(
                                    kind,
                                    level.to_f64(),
                                    rest,
                                    rel_step,
                                    inv_step,
                                    ceiling_f64,
                                ) == release
                        }
                    } else {
                        if cell.u > k.threshold {
                            cell.flags = FIRED;
                            fired.push(neuron);
                            continue;
                        }
                        if cond_params.is_some()
                            && !conductance
                                .as_deref()
                                .expect("conductance present")
                                .is_quiet_conductance(idx)
                        {
                            false
                        } else {
                            cell.can_sleep(k, Some(level))
                        }
                    };
                    if sleeps && !held {
                        cell.flags = 0;
                    } else {
                        awake[staying] = neuron;
                        staying += 1;
                    }
                }
            } else {
                for index in 0..awake.len() {
                    let neuron = awake[index];
                    let idx = neuron as usize;
                    let cell = &mut cells[idx];
                    let cur = if has_current { current[idx] } else { R::ZERO };
                    let leak = if has_v_leak { v_leak[idx] } else { R::ZERO };
                    let held_val = cur + leak;
                    let held = cur != R::ZERO || leak != R::ZERO;
                    if now >= cell.frozen_until {
                        step_awake_cell(
                            idx,
                            cell,
                            k,
                            net.model.dt,
                            net.model.tau_membrane,
                            gain,
                            None,
                            held_val,
                            None,
                            kinetics.as_deref(),
                            conductance.as_deref_mut(),
                        );
                    }
                    cell.at = next;
                    if cell.u > k.threshold {
                        cell.flags = FIRED;
                        fired.push(neuron);
                        continue;
                    }
                    let sleeps = cell.idle_with_level(
                        k,
                        None,
                        conductance.as_deref(),
                        idx,
                        None,
                        silenced.get(idx),
                    );
                    if sleeps && !held {
                        cell.flags = 0;
                    } else {
                        awake[staying] = neuron;
                        staying += 1;
                    }
                }
            }
            awake.truncate(staying);
            // The senders that are not neurons are few and are stepped every step.
            if let Some(graded) = graded.as_deref_mut() {
                graded.step_senders(k);
            }
        } else {
            // With extracellular field pools: update all awake neurons and senders
            // first, update the field pools, then compute graded releases and sleep.
            for &neuron in awake.iter() {
                let idx = neuron as usize;
                let cell = &mut cells[idx];
                let cur = if has_current { current[idx] } else { R::ZERO };
                let leak = if has_v_leak { v_leak[idx] } else { R::ZERO };
                let held_val = cur + leak;
                if now >= cell.frozen_until {
                    let level = graded.as_deref().map(|g| g.level(idx, gain));
                    step_awake_cell(
                        idx,
                        cell,
                        k,
                        net.model.dt,
                        net.model.tau_membrane,
                        gain,
                        level,
                        held_val,
                        graded.as_deref_mut(),
                        kinetics.as_deref(),
                        conductance.as_deref_mut(),
                    );
                }
                cell.at = next;
                let is_graded = graded
                    .as_deref()
                    .is_some_and(|graded| graded.is_graded(idx));
                if !is_graded && cell.u > k.threshold {
                    cell.flags = FIRED;
                    fired.push(neuron);
                }
            }
            let graded_ref = graded.as_deref_mut().expect("has_fields implies graded");
            graded_ref.step_senders_state(k);
            graded_ref.step_fields(cells);
            let mut staying = 0;
            for index in 0..awake.len() {
                let neuron = awake[index];
                let idx = neuron as usize;
                let cell = &mut cells[idx];
                if cell.flags & FIRED != 0 {
                    continue;
                }
                let held = (has_current && current[idx] != R::ZERO)
                    || (has_v_leak && v_leak[idx] != R::ZERO);
                let quiet = silenced.get(idx);
                if graded_ref.is_graded(idx) {
                    let release = if quiet {
                        0
                    } else {
                        graded_ref.release_for_neuron(idx, cell.u)
                    };
                    graded_ref.send(neuron, release);
                }
                let sleeps = cell.idle(
                    k,
                    Some(graded_ref),
                    conductance.as_deref(),
                    idx,
                    gain,
                    quiet,
                );
                if sleeps && !held {
                    cell.flags = 0;
                } else {
                    awake[staying] = neuron;
                    staying += 1;
                }
            }
            awake.truncate(staying);
            graded_ref.send_senders_release();
        }
        // Ascending, as the dense kernel finds them, so the spike log and the
        // spikes in transit do not depend on the order neurons woke in.
        fired.sort_unstable();

        // In parts 3 and 4, input reaches a neuron like this: it is brought up to
        // date, the input is added, and it wakes if it could now fire. A frozen
        // neuron drops the input. So does one that fired at this step, since the
        // reset in part 5 would erase it anyway.

        // 3. Arrivals.
        let slot = (now % k.delay) as usize;
        let (mut dropped, mut woken, mut inhibited) = (0u64, 0u64, 0u64);
        if let Some(cond) = conductance.as_deref_mut() {
            let (reached, delivered) =
                gather_conductance(cells, cond, touched, &net.graph, overlay, &ring[slot]);
            stats.delivered += delivered;
            for &target in &touched[..reached] {
                let idx = target as usize;
                let cell = &mut cells[idx];
                cell.flags &= !TOUCHED;
                if cell.flags & FIRED != 0 {
                    continue;
                }
                if cond.is_conductance(idx) {
                    let pos = cond.contacts_pos[idx];
                    let neg = cond.contacts_neg[idx];
                    if pos == 0 && neg == 0 {
                        continue;
                    }
                    if now < cell.frozen_until {
                        dropped += 1;
                        continue;
                    }
                    let level = graded.as_deref().map(|graded| graded.level(idx, gain));
                    cell.catch_up(
                        k,
                        kinetics.as_deref(),
                        next,
                        level,
                        graded.as_deref_mut(),
                        idx,
                    );
                    let mut ge_add = R::from_i32(pos) * k.weight;
                    let mut gi_add = R::from_i32(neg) * k.weight;
                    if !gain.is_empty() {
                        let g = gain[idx];
                        ge_add = ge_add * g;
                        gi_add = gi_add * g;
                    }
                    cond.g_e[idx] += ge_add;
                    cond.g_i[idx] += gi_add;
                    cell.g = cond.g_e[idx] - cond.g_i[idx];
                    let quiet = silenced.get(idx);
                    if cell.flags & AWAKE == 0
                        && !cell.idle(k, graded.as_deref(), Some(cond), idx, gain, quiet)
                    {
                        cell.flags |= AWAKE;
                        awake.push(target);
                        woken += 1;
                    } else {
                        inhibited += u64::from(cell.contacts < 0);
                    }
                } else {
                    if cell.contacts == 0 {
                        continue;
                    }
                    if now < cell.frozen_until {
                        dropped += 1;
                        continue;
                    }
                    let mut millivolts = R::from_i32(cell.contacts) * k.weight;
                    if !gain.is_empty() {
                        millivolts = millivolts * gain[idx];
                    }
                    let level = graded.as_deref().map(|graded| graded.level(idx, gain));
                    cell.catch_up(
                        k,
                        kinetics.as_deref(),
                        next,
                        level,
                        graded.as_deref_mut(),
                        idx,
                    );
                    cell.g += millivolts;
                    let quiet = silenced.get(idx);
                    if cell.flags & AWAKE == 0
                        && !cell.idle(k, graded.as_deref(), Some(cond), idx, gain, quiet)
                    {
                        cell.flags |= AWAKE;
                        awake.push(target);
                        woken += 1;
                    } else {
                        inhibited += u64::from(cell.contacts < 0);
                    }
                }
            }
        } else {
            let (reached, delivered) = gather(cells, touched, &net.graph, overlay, &ring[slot]);
            stats.delivered += delivered;
            for &target in &touched[..reached] {
                let idx = target as usize;
                let cell = &mut cells[idx];
                cell.flags &= !TOUCHED;
                if cell.contacts == 0 || cell.flags & FIRED != 0 {
                    continue;
                }
                if now < cell.frozen_until {
                    dropped += 1;
                    continue;
                }
                let mut millivolts = R::from_i32(cell.contacts) * k.weight;
                if !gain.is_empty() {
                    millivolts = millivolts * gain[idx];
                }
                let level = graded.as_deref().map(|graded| graded.level(idx, gain));
                cell.catch_up(
                    k,
                    kinetics.as_deref(),
                    next,
                    level,
                    graded.as_deref_mut(),
                    idx,
                );
                cell.g += millivolts;
                let quiet = silenced.get(idx);
                if cell.flags & AWAKE == 0
                    && !cell.idle(k, graded.as_deref(), None, idx, gain, quiet)
                {
                    cell.flags |= AWAKE;
                    awake.push(target);
                    woken += 1;
                } else {
                    inhibited += u64::from(cell.contacts < 0);
                }
            }
        }

        // Changes of release sent `delay` steps ago reach their targets' pulls. A
        // sleeping target is brought up to date about its old level first, and
        // wakes if the new one can make it fire or change its own release. One
        // that fired at this step keeps the change: a pull is a state, and the
        // reset in part 5 looks at it.
        if let Some(graded) = graded.as_deref_mut() {
            let arriving = std::mem::take(&mut graded.ring[slot]);
            let has_cond = conductance.is_some();
            for &(source, change) in &arriving {
                let outside = source as usize >= cells.len();
                let change_i64 = i64::from(change);
                let own = if outside {
                    graded.take_edges(source)
                } else {
                    Vec::new()
                };
                let mut deliver = |target: u32, contacts: i32| {
                    let index = target as usize;
                    let cell = &mut cells[index];
                    let asleep = cell.flags & (AWAKE | FIRED) == 0;
                    if !asleep {
                        graded.pull[index] += i64::from(contacts) * change_i64;
                        if let Some(cond) = conductance.as_deref_mut() {
                            cond.add_pull(index, contacts, change);
                        }
                        return;
                    }
                    let old_level = graded.level(index, gain);
                    cell.catch_up(
                        k,
                        kinetics.as_deref(),
                        next,
                        Some(old_level),
                        Some(graded),
                        index,
                    );
                    graded.pull[index] += i64::from(contacts) * change_i64;
                    if let Some(cond) = conductance.as_deref_mut() {
                        cond.add_pull(index, contacts, change);
                    }
                    if !cell.idle(
                        k,
                        Some(graded),
                        conductance.as_deref(),
                        index,
                        gain,
                        silenced.get(index),
                    ) {
                        cell.flags |= AWAKE;
                        awake.push(target);
                        woken += 1;
                    }
                };
                if outside {
                    stats.delivered += own.len() as u64;
                    for &(target, contacts) in &own {
                        deliver(target, contacts);
                    }
                    graded.give_back(source, own);
                } else if has_cond {
                    let (targets, _) = net.graph.out_edges(source);
                    stats.delivered += targets.len() as u64;
                    for_each_effective_edge(&net.graph, overlay, source, deliver);
                } else {
                    let (targets, counts) = net.graph.out_edges(source);
                    stats.delivered += targets.len() as u64;
                    for (&target, &contacts) in targets.iter().zip(counts) {
                        deliver(target, i32::from(contacts));
                    }
                    for &(target, contacts) in overlay.row(source).unwrap_or(&[]) {
                        deliver(target, contacts);
                    }
                }
            }
            graded.dispatch(slot, arriving);
        }

        // 4. External input.
        kicked.clear();
        input.collect(now, kicked);
        for &neuron in kicked.iter() {
            let idx = neuron as usize;
            let cell = &mut cells[idx];
            if cell.flags & FIRED != 0 {
                continue;
            }
            if now < cell.frozen_until {
                dropped += 1;
                continue;
            }
            let level = graded.as_deref().map(|graded| graded.level(idx, gain));
            cell.catch_up(
                k,
                kinetics.as_deref(),
                next,
                level,
                graded.as_deref_mut(),
                idx,
            );
            cell.u += k.input_weight;
            let quiet = silenced.get(idx);
            if cell.flags & AWAKE == 0
                && !cell.idle(
                    k,
                    graded.as_deref(),
                    conductance.as_deref(),
                    idx,
                    gain,
                    quiet,
                )
            {
                cell.flags |= AWAKE;
                awake.push(neuron);
                woken += 1;
            }
        }
        stats.dropped += dropped;
        stats.woken += woken;
        stats.inhibited += inhibited;

        // 5. Reset. A neuron that has just been reset can sleep, unless it holds a
        // current, is tracked by a field pool, has active conductance pull, or its
        // graded inputs hold it above the threshold.
        let in_transit = &mut ring[slot];
        in_transit.clear();
        for &neuron in fired.iter() {
            let idx = neuron as usize;
            let cell = &mut cells[idx];
            cell.u = k.reset;
            cell.g = R::ZERO;
            if let Some(cond) = conductance.as_deref_mut() {
                cond.reset_neuron(idx);
            }
            let refractory = if exempt.get(idx) { 0 } else { k.refractory };
            cell.frozen_until = now + refractory;
            cell.flags = 0;
            let level = graded.as_deref().map(|graded| graded.level(idx, gain));
            let held =
                (has_current && current[idx] != R::ZERO) || (has_v_leak && v_leak[idx] != R::ZERO);
            let tracked = graded
                .as_deref()
                .is_some_and(|graded| graded.is_field_tracked(idx));
            let cond_active = conductance
                .as_deref()
                .is_some_and(|c| c.is_conductance(idx) && !c.is_quiet_conductance(idx));
            if held || tracked || cond_active || !cell.can_sleep(k, level) {
                cell.flags = AWAKE;
                awake.push(neuron);
            }
            readout.record(now, neuron);
            if !silenced.get(idx) {
                in_transit.push(neuron);
            }
        }

        if graded.is_some() && awake.len() > 2048 && (now & 1023) == 0 {
            // Periodically re-sort large graded awake lists into ascending
            // neuron order for sequential cache streaming across cells, pull,
            // adapt, sent, and kinetics arrays. Only done when graded neurons
            // exist so baseline spiking checkpoints/hashes stay bit-identical.
            awake.sort_unstable();
        }
        *step = next;
    }

    /// A neuron's voltage above rest and synaptic variable as they are now. In the
    /// lazy kernel a sleeping neuron's present state is worked out here and not
    /// stored, so that reading never changes a result.
    pub(super) fn state(&self, neuron: usize) -> (R, R) {
        let cell = &self.cells[neuron];
        match self.kernel {
            Kernel::Dense => (cell.u, cell.g),
            Kernel::Lazy => {
                let level = self
                    .graded
                    .as_deref()
                    .map(|graded| graded.level(neuron, &self.gain));
                cell.carried(
                    &self.net.k,
                    self.kinetics.as_deref(),
                    neuron,
                    self.step,
                    level,
                )
            }
        }
    }

    /// A graded neuron's adapted baseline voltage above rest as it is now,
    /// without mutating a sleeping neuron in the lazy kernel. Zero when
    /// adaptation is off or the neuron is not graded.
    pub(super) fn state_adapt(&self, neuron: usize) -> R {
        let Some(graded) = self.graded.as_deref() else {
            return R::ZERO;
        };
        if !graded.is_graded(neuron) {
            return R::ZERO;
        }
        let Some(tables) = graded.neuron_adapt_tables(neuron, self.kinetics.as_deref()) else {
            return R::ZERO;
        };
        match self.kernel {
            Kernel::Dense => graded.adapt[neuron],
            Kernel::Lazy => {
                let cell = &self.cells[neuron];
                let from = cell.at.max(cell.frozen_until);
                let level = graded.level(neuron, &self.gain);
                let a = graded.adapt[neuron];
                if self.step <= from || (cell.u == level && cell.g == level && a == level) {
                    a
                } else if let Some(kin) = self.kinetics.as_deref() {
                    let entry = kin.entry(neuron);
                    tables
                        .carry_with(
                            |n| entry.decay_short(n),
                            |bit| entry.decay_long_block(bit),
                            (cell.u, cell.g, a),
                            level,
                            self.step - from,
                        )
                        .2
                } else {
                    tables
                        .carry(&self.net.k, cell.u, cell.g, a, level, self.step - from)
                        .2
                }
            }
        }
    }

    /// Lazy kernel: brings a neuron's stored `(u, g, adapt)` up to `self.step`.
    pub(super) fn catch_up_stored(&mut self, neuron: usize) {
        let step = self.step;
        let level = self
            .graded
            .as_deref()
            .map(|graded| graded.level(neuron, &self.gain));
        self.cells[neuron].catch_up(
            &self.net.k,
            self.kinetics.as_deref(),
            step,
            level,
            self.graded.as_deref_mut(),
            neuron,
        );
    }
}
