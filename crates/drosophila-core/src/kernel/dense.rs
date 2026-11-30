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
use super::graded::{Graded, about};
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
            overlay,
            graded,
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
        for (neuron, cell) in cells.iter_mut().enumerate() {
            if now < cell.frozen_until {
                continue;
            }
            let u_old = cell.u;
            let g_old = cell.g;
            let level = graded.as_deref().map(|graded| graded.level(neuron, gain));
            (cell.u, cell.g) = about(level, u_old, g_old, |u, g| k.step.apply(u, g));
            let held = if current.is_empty() {
                R::ZERO
            } else {
                let c = current[neuron];
                cell.u += c * k.charge;
                c
            };
            match graded.as_deref_mut() {
                Some(graded) if graded.is[neuron] => {
                    if graded.is_adapting() {
                        graded.step_neuron_adapt(
                            neuron,
                            u_old,
                            g_old,
                            level.unwrap_or(R::ZERO),
                            held,
                        );
                    }
                    if !has_fields {
                        let release = if silenced.get(neuron) {
                            0
                        } else {
                            let baseline = graded.baseline_for_neuron(neuron);
                            graded.release.of((cell.u - baseline).to_f64())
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
        stats.updates += cells.len() as u64;
        if let Some(graded) = graded.as_deref_mut() {
            if has_fields {
                graded.step_senders_state(k);
                graded.step_fields(cells);
                for (neuron, cell) in cells.iter().enumerate() {
                    if graded.is[neuron] && now >= cell.frozen_until {
                        let release = if silenced.get(neuron) {
                            0
                        } else {
                            let baseline = graded.baseline_for_neuron(neuron);
                            graded.release.of((cell.u - baseline).to_f64())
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
                    for &(target, contacts) in &senders[index].edges {
                        pull[target as usize] += i64::from(contacts) * i64::from(change);
                    }
                    continue;
                }
                let (targets, counts) = net.graph.out_edges(source);
                stats.delivered += targets.len() as u64;
                for (&target, &contacts) in targets.iter().zip(counts) {
                    graded.pull[target as usize] += i64::from(contacts) * i64::from(change);
                }
                for &(target, contacts) in overlay.row(source).unwrap_or(&[]) {
                    graded.pull[target as usize] += i64::from(contacts) * i64::from(change);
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
