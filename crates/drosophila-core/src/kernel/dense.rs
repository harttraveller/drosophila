//! The step, with every neuron updated every time. This is the reference: it is
//! written to be read and checked against Brian2, not to be fast.
//!
//! One step has five parts, in this order. The order is the one Brian2 runs the
//! published model in, and three projects that tested against Brian2 agree on it.
//!
//! 1. **Update.** Every neuron that is not frozen moves one step forward by the
//!    exact solution of its equations.
//! 2. **Threshold.** A neuron whose voltage is now strictly above threshold fires.
//! 3. **Arrivals.** The spikes fired `delay` steps ago reach their targets. A
//!    frozen target drops what arrives.
//! 4. **External input.** Input events add to the voltage, again unless the neuron
//!    is frozen.
//! 5. **Reset.** Each neuron that fired returns to the reset voltage with its
//!    synaptic variable at zero, is frozen for the refractory period, and has its
//!    spike put in transit.
//!
//! A fly with graded neurons ([`super::graded`]) does three things more. In part
//! 1 a neuron is updated about the level its graded inputs hold it at (and its
//! adapted baseline if adaptive release is on). In part 2 a graded neuron does
//! not fire: its release is worked out from its voltage (less its baseline or
//! extracellular field potential), and if that differs from what it last sent,
//! the difference is put in transit. In part 3 the changes sent `delay` steps ago
//! are added to their targets' pulls, frozen or not, since a pull is a state and
//! not an event.
//!
//! Two consequences worth knowing. A spike fired at step `t` changes its targets'
//! synaptic variable at step `t + delay` and their voltage one step later. And
//! because the reset comes last, anything that reaches a neuron in the step it
//! fires is erased.

use super::fly::{Fly, gather};
use super::graded::{Graded, about, release_of_kind_parts};
use super::kinetics::{for_each_effective_edge, gather_conductance};
use super::real::Real;

impl<R: Real> Fly<R> {
    pub(super) fn step_dense(&mut self) {
        let Self {
            net,
            step,
            cells,
            ring,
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
        let has_fields = graded.as_deref().is_some_and(Graded::has_fields);

        // 1. Update, and 2. threshold.
        fired.clear();
        if kinetics.is_none() && conductance.is_none() {
            // Fast path: uniform tau_membrane and additive synapses (no extra
            // branches inside the per-neuron loop).
            for (neuron, cell) in cells.iter_mut().enumerate() {
                if now < cell.frozen_until {
                    continue;
                }
                let u_old = cell.u;
                let g_old = cell.g;
                let level = graded.as_deref().map(|graded| graded.level(neuron, gain));
                (cell.u, cell.g) = about(level, u_old, g_old, |u, g| k.step.apply(u, g));
                let held = if current.is_empty() && v_leak.is_empty() {
                    R::ZERO
                } else {
                    let c = if current.is_empty() {
                        R::ZERO
                    } else {
                        current[neuron]
                    };
                    let d = if v_leak.is_empty() {
                        c
                    } else {
                        c + v_leak[neuron]
                    };
                    if d != R::ZERO {
                        cell.u += d * k.charge;
                    }
                    d
                };
                match graded.as_deref_mut() {
                    Some(graded) if graded.is_graded(neuron) => {
                        if graded.any_adapting() {
                            graded.step_neuron_adapt_any(
                                neuron,
                                u_old,
                                g_old,
                                level.unwrap_or(R::ZERO),
                                held,
                                None,
                            );
                        }
                        if !has_fields {
                            let release = if silenced.get(neuron) {
                                0
                            } else {
                                graded.release_for_neuron(neuron, cell.u)
                            };
                            graded.send(neuron as u32, release);
                        }
                    }
                    _ => {
                        if cell.u > k.threshold {
                            fired.push(neuron as u32);
                        }
                    }
                }
            }
        } else if let Some(graded) = graded.as_deref_mut() {
            let any_adapting = graded.any_adapting();
            let has_gain = !gain.is_empty();
            let has_current = !current.is_empty();
            let has_v_leak = !v_leak.is_empty();
            let scale = graded.scale;
            let rest = graded.release.rest;
            let rel_step = graded.release.step;
            let inv_step = graded.inv_step_exact;
            let ceiling_f64 = graded.ceiling_f64;
            for (neuron, cell) in cells.iter_mut().enumerate() {
                if now < cell.frozen_until {
                    continue;
                }
                let u_old = cell.u;
                let g_old = cell.g;
                let mut held = if has_current {
                    current[neuron]
                } else {
                    R::ZERO
                };
                if has_v_leak {
                    held += v_leak[neuron];
                }
                let kind = graded.kind[neuron];
                if let Some(cond) = conductance.as_deref_mut()
                    && let Some(params) = cond.params(neuron)
                {
                    let (l_e, l_i) = cond.levels(neuron, scale, gain);
                    let tau_m = kinetics
                        .as_deref()
                        .map_or(net.model.tau_membrane, |kin| kin.tau_ms(neuron));
                    (cell.u, cell.g) = cond.step_neuron(
                        neuron,
                        params,
                        u_old,
                        held,
                        l_e,
                        l_i,
                        net.model.dt,
                        tau_m,
                        k.step.b,
                    );
                    if kind.is_graded() {
                        if any_adapting {
                            graded.step_neuron_adapt_exp_euler(neuron, u_old);
                        }
                        if !has_fields {
                            let release = if silenced.get(neuron) {
                                0
                            } else {
                                let base = if any_adapting && graded.neuron_adapts(neuron) {
                                    graded.adapt[neuron]
                                } else {
                                    R::ZERO
                                };
                                release_of_kind_parts(
                                    kind,
                                    (cell.u - base).to_f64(),
                                    rest,
                                    rel_step,
                                    inv_step,
                                    ceiling_f64,
                                )
                            };
                            graded.send(neuron as u32, release);
                        }
                    } else if cell.u > k.threshold {
                        fired.push(neuron as u32);
                    }
                } else {
                    let mut level = R::from_f64(graded.pull[neuron] as f64) * scale;
                    if has_gain {
                        level = level * gain[neuron];
                    }
                    if let Some(kin) = kinetics.as_deref() {
                        let entry = kin.entry(neuron);
                        (cell.u, cell.g) =
                            about(Some(level), u_old, g_old, |u, g| entry.step.apply(u, g));
                        if held != R::ZERO {
                            cell.u += held * entry.charge;
                        }
                    } else {
                        (cell.u, cell.g) =
                            about(Some(level), u_old, g_old, |u, g| k.step.apply(u, g));
                        if held != R::ZERO {
                            cell.u += held * k.charge;
                        }
                    }
                    if kind.is_graded() {
                        if any_adapting {
                            graded.step_neuron_adapt_any(
                                neuron,
                                u_old,
                                g_old,
                                level,
                                held,
                                kinetics.as_deref(),
                            );
                        }
                        if !has_fields {
                            let release = if silenced.get(neuron) {
                                0
                            } else {
                                let base = if any_adapting && graded.neuron_adapts(neuron) {
                                    graded.adapt[neuron]
                                } else {
                                    R::ZERO
                                };
                                release_of_kind_parts(
                                    kind,
                                    (cell.u - base).to_f64(),
                                    rest,
                                    rel_step,
                                    inv_step,
                                    ceiling_f64,
                                )
                            };
                            graded.send(neuron as u32, release);
                        }
                    } else if cell.u > k.threshold {
                        fired.push(neuron as u32);
                    }
                }
            }
        } else {
            for (neuron, cell) in cells.iter_mut().enumerate() {
                if now < cell.frozen_until {
                    continue;
                }
                let u_old = cell.u;
                let g_old = cell.g;
                let mut held = if current.is_empty() {
                    R::ZERO
                } else {
                    current[neuron]
                };
                if !v_leak.is_empty() {
                    held += v_leak[neuron];
                }
                if let Some(cond) = conductance.as_deref_mut()
                    && let Some(params) = cond.params(neuron)
                {
                    let tau_m = kinetics
                        .as_deref()
                        .map_or(net.model.tau_membrane, |kin| kin.tau_ms(neuron));
                    (cell.u, cell.g) = cond.step_neuron(
                        neuron,
                        params,
                        u_old,
                        held,
                        R::ZERO,
                        R::ZERO,
                        net.model.dt,
                        tau_m,
                        k.step.b,
                    );
                } else if let Some(kin) = kinetics.as_deref() {
                    let entry = kin.entry(neuron);
                    (cell.u, cell.g) = entry.step.apply(u_old, g_old);
                    if held != R::ZERO {
                        cell.u += held * entry.charge;
                    }
                } else {
                    (cell.u, cell.g) = k.step.apply(u_old, g_old);
                    if held != R::ZERO {
                        cell.u += held * k.charge;
                    }
                }
                if cell.u > k.threshold {
                    fired.push(neuron as u32);
                }
            }
        }
        stats.updates += cells.len() as u64;
        if let Some(graded) = graded.as_deref_mut() {
            if has_fields {
                graded.step_senders_state(k);
                graded.step_fields(cells);
                for (neuron, cell) in cells.iter().enumerate() {
                    if graded.is_graded(neuron) && now >= cell.frozen_until {
                        let release = if silenced.get(neuron) {
                            0
                        } else {
                            graded.release_for_neuron(neuron, cell.u)
                        };
                        graded.send(neuron as u32, release);
                    }
                }
                graded.send_senders_release();
            } else {
                graded.step_senders(k);
            }
        }

        // 3. Arrivals. Contacts are summed per target as integers, then turned into
        // millivolts once, so the order of the spikes cannot change the result.
        let slot = (now % k.delay) as usize;
        if let Some(cond) = conductance.as_deref_mut() {
            let (reached, delivered) =
                gather_conductance(cells, cond, touched, &net.graph, overlay, &ring[slot]);
            stats.delivered += delivered;
            for &target in &touched[..reached] {
                let idx = target as usize;
                let cell = &mut cells[idx];
                cell.flags = 0;
                if cond.is_conductance(idx) {
                    let pos = cond.contacts_pos[idx];
                    let neg = cond.contacts_neg[idx];
                    if pos == 0 && neg == 0 {
                        continue;
                    }
                    if now < cell.frozen_until {
                        stats.dropped += 1;
                        continue;
                    }
                    stats.inhibited += u64::from(cell.contacts < 0);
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
                } else {
                    if cell.contacts == 0 {
                        continue;
                    }
                    if now < cell.frozen_until {
                        stats.dropped += 1;
                        continue;
                    }
                    stats.inhibited += u64::from(cell.contacts < 0);
                    let mut millivolts = R::from_i32(cell.contacts) * k.weight;
                    if !gain.is_empty() {
                        millivolts = millivolts * gain[idx];
                    }
                    cell.g += millivolts;
                }
            }
        } else {
            let (reached, delivered) = gather(cells, touched, &net.graph, overlay, &ring[slot]);
            stats.delivered += delivered;
            for &target in &touched[..reached] {
                let cell = &mut cells[target as usize];
                cell.flags = 0;
                if cell.contacts == 0 {
                    continue;
                }
                if now < cell.frozen_until {
                    stats.dropped += 1;
                    continue;
                }
                stats.inhibited += u64::from(cell.contacts < 0);
                let mut millivolts = R::from_i32(cell.contacts) * k.weight;
                if !gain.is_empty() {
                    millivolts = millivolts * gain[target as usize];
                }
                cell.g += millivolts;
            }
        }

        // Changes of release sent `delay` steps ago reach their targets' pulls, and
        // this step's changes take their place in transit.
        if let Some(graded) = graded.as_deref_mut() {
            let arriving = std::mem::take(&mut graded.ring[slot]);
            for &(source, change) in &arriving {
                if source as usize >= cells.len() {
                    // A sender that is not a neuron: its targets are its own.
                    let index = source as usize - cells.len();
                    let Graded { pull, senders, .. } = &mut *graded;
                    stats.delivered += senders[index].edges.len() as u64;
                    if let Some(cond) = conductance.as_deref_mut() {
                        for &(target, contacts) in &senders[index].edges {
                            pull[target as usize] += i64::from(contacts) * i64::from(change);
                            cond.add_pull(target as usize, contacts, change);
                        }
                    } else {
                        for &(target, contacts) in &senders[index].edges {
                            pull[target as usize] += i64::from(contacts) * i64::from(change);
                        }
                    }
                    continue;
                }
                let (targets, counts) = net.graph.out_edges(source);
                stats.delivered += targets.len() as u64;
                if let Some(cond) = conductance.as_deref_mut() {
                    for_each_effective_edge(&net.graph, overlay, source, |target, contacts| {
                        graded.pull[target as usize] += i64::from(contacts) * i64::from(change);
                        cond.add_pull(target as usize, contacts, change);
                    });
                } else {
                    for (&target, &contacts) in targets.iter().zip(counts) {
                        graded.pull[target as usize] += i64::from(contacts) * i64::from(change);
                    }
                    for &(target, contacts) in overlay.row(source).unwrap_or(&[]) {
                        graded.pull[target as usize] += i64::from(contacts) * i64::from(change);
                    }
                }
            }
            graded.dispatch(slot, arriving);
        }

        // 4. External input.
        kicked.clear();
        input.collect(now, kicked);
        for &neuron in kicked.iter() {
            let cell = &mut cells[neuron as usize];
            if now < cell.frozen_until {
                stats.dropped += 1;
            } else {
                cell.u += k.input_weight;
            }
        }

        // 5. Reset. A neuron that fired at step `now` is next updated at step
        // `now + refractory`; one without a refractory period, at the next step.
        let in_transit = &mut ring[slot];
        in_transit.clear();
        for &neuron in fired.iter() {
            let cell = &mut cells[neuron as usize];
            cell.u = k.reset;
            cell.g = R::ZERO;
            if let Some(cond) = conductance.as_deref_mut() {
                cond.reset_neuron(neuron as usize);
            }
            let refractory = if exempt.get(neuron as usize) {
                0
            } else {
                k.refractory
            };
            cell.frozen_until = now + refractory;
            readout.record(now, neuron);
            if !silenced.get(neuron as usize) {
                in_transit.push(neuron);
            }
        }

        *step = now + 1;
    }
}
