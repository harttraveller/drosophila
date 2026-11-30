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
use super::graded::{Graded, about};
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
    fn carried(&self, k: &Coefficients<R>, to: u32, level: Option<R>) -> (R, R) {
        let from = self.at.max(self.frozen_until);
        // A neuron exactly at rest stays there, which is the common case.
        let rest = level.unwrap_or(R::ZERO);
        if to <= from || (self.u == rest && self.g == rest) {
            (self.u, self.g)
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
        to: u32,
        level: Option<R>,
        graded: Option<&mut Graded<R>>,
        neuron: usize,
    ) {
        if let Some(graded) = graded
            && graded.is[neuron]
            && let Some(tables) = &graded.adapt_tables
        {
            let from = self.at.max(self.frozen_until);
            let rest = level.unwrap_or(R::ZERO);
            if to > from && !(self.u == rest && self.g == rest && graded.adapt[neuron] == rest) {
                let (u, g, a) =
                    tables.carry(k, self.u, self.g, graded.adapt[neuron], rest, to - from);
                (self.u, self.g) = (u, g);
                graded.adapt[neuron] = a;
            }
            self.at = to;
            return;
        }
        (self.u, self.g) = self.carried(k, to, level);
        self.at = to;
    }

    /// Whether the neuron needs no stepping until something reaches it: a
    /// spiking neuron that cannot fire, or a graded one whose release cannot
    /// change. A silenced graded neuron releases nothing whatever its voltage,
    /// unless an extracellular field pool tracks its voltage.
    #[inline]
    fn idle(
        &self,
        k: &Coefficients<R>,
        graded: Option<&Graded<R>>,
        neuron: usize,
        gain: &[R],
        silenced: bool,
    ) -> bool {
        match graded {
            None => self.can_sleep(k, None),
            Some(graded) => {
                if graded.is_field_tracked(neuron) {
                    return false;
                }
                let level = graded.level(neuron, gain);
                if graded.is[neuron] {
                    silenced || graded.settled(neuron, self.u, self.g, level)
                } else {
                    self.can_sleep(k, Some(level))
                }
            }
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
        // Once this step's update is done, a neuron's state accounts for this many.
        let next = now + 1;
        let has_fields = graded.as_deref().is_some_and(Graded::has_fields);

        // 1. Update and 2. threshold, for the neurons that are awake. Each then
        // stays awake, goes to sleep, or fires.
        fired.clear();
        stats.updates += awake.len() as u64;
        if !has_fields {
            let mut staying = 0;
            for index in 0..awake.len() {
                let neuron = awake[index];
                let cell = &mut cells[neuron as usize];
                // A neuron holding a current is never put to sleep: the current can
                // carry it to threshold without any input arriving.
                let held = !current.is_empty() && current[neuron as usize] != R::ZERO;
                let level = graded
                    .as_deref()
                    .map(|graded| graded.level(neuron as usize, gain));
                if now >= cell.frozen_until {
                    let u_old = cell.u;
                    let g_old = cell.g;
                    (cell.u, cell.g) = about(level, u_old, g_old, |u, g| k.step.apply(u, g));
                    let held_val = if held {
                        let c = current[neuron as usize];
                        cell.u += c * k.charge;
                        c
                    } else {
                        R::ZERO
                    };
                    if let Some(graded) = graded.as_deref_mut()
                        && graded.is[neuron as usize]
                        && graded.is_adapting()
                    {
                        graded.step_neuron_adapt(
                            neuron as usize,
                            u_old,
                            g_old,
                            level.unwrap_or(R::ZERO),
                            held_val,
                        );
                    }
                }
                cell.at = next;
                let quiet = silenced.get(neuron as usize);
                let sleeps = match graded.as_deref_mut() {
                    // A graded neuron does not fire. It sends its release if that has
                    // changed.
                    Some(graded) if graded.is[neuron as usize] => {
                        let release = if quiet {
                            0
                        } else {
                            let baseline = graded.baseline_for_neuron(neuron as usize);
                            graded.release.of((cell.u - baseline).to_f64())
                        };
                        graded.send(neuron, release);
                        cell.idle(k, Some(graded), neuron as usize, gain, quiet)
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
            awake.truncate(staying);
            // The senders that are not neurons are few and are stepped every step.
            if let Some(graded) = graded.as_deref_mut() {
                graded.step_senders(k);
            }
        } else {
            // With extracellular field pools: update all awake neurons and senders
            // first, update the field pools, then compute graded releases and sleep.
            for &neuron in awake.iter() {
                let cell = &mut cells[neuron as usize];
                let held = !current.is_empty() && current[neuron as usize] != R::ZERO;
                let level = graded
                    .as_deref()
                    .map(|graded| graded.level(neuron as usize, gain));
                if now >= cell.frozen_until {
                    let u_old = cell.u;
                    let g_old = cell.g;
                    (cell.u, cell.g) = about(level, u_old, g_old, |u, g| k.step.apply(u, g));
                    let held_val = if held {
                        let c = current[neuron as usize];
                        cell.u += c * k.charge;
                        c
                    } else {
                        R::ZERO
                    };
                    if let Some(graded) = graded.as_deref_mut()
                        && graded.is[neuron as usize]
                        && graded.is_adapting()
                    {
                        graded.step_neuron_adapt(
                            neuron as usize,
                            u_old,
                            g_old,
                            level.unwrap_or(R::ZERO),
                            held_val,
                        );
                    }
                }
                cell.at = next;
                let is_graded = graded
                    .as_deref()
                    .is_some_and(|graded| graded.is[neuron as usize]);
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
                let cell = &mut cells[neuron as usize];
                if cell.flags & FIRED != 0 {
                    continue;
                }
                let held = !current.is_empty() && current[neuron as usize] != R::ZERO;
                let quiet = silenced.get(neuron as usize);
                if graded_ref.is[neuron as usize] {
                    let release = if quiet {
                        0
                    } else {
                        let baseline = graded_ref.baseline_for_neuron(neuron as usize);
                        graded_ref.release.of((cell.u - baseline).to_f64())
                    };
                    graded_ref.send(neuron, release);
                }
                let sleeps = cell.idle(k, Some(graded_ref), neuron as usize, gain, quiet);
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
        let (reached, delivered) = gather(cells, touched, &net.graph, overlay, &ring[slot]);
        stats.delivered += delivered;
        let (mut dropped, mut woken, mut inhibited) = (0u64, 0u64, 0u64);
        for &target in &touched[..reached] {
            let cell = &mut cells[target as usize];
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
                millivolts = millivolts * gain[target as usize];
            }
            let level = graded
                .as_deref()
                .map(|graded| graded.level(target as usize, gain));
            cell.catch_up(k, next, level, graded.as_deref_mut(), target as usize);
            cell.g += millivolts;
            let quiet = silenced.get(target as usize);
            if cell.flags & AWAKE == 0
                && !cell.idle(k, graded.as_deref(), target as usize, gain, quiet)
            {
                cell.flags |= AWAKE;
                awake.push(target);
                woken += 1;
            } else {
                inhibited += u64::from(cell.contacts < 0);
            }
        }

        // Changes of release sent `delay` steps ago reach their targets' pulls. A
        // sleeping target is brought up to date about its old level first, and
        // wakes if the new one can make it fire or change its own release. One
        // that fired at this step keeps the change: a pull is a state, and the
        // reset in part 5 looks at it.
        if let Some(graded) = graded.as_deref_mut() {
            let arriving = std::mem::take(&mut graded.ring[slot]);
            for &(source, change) in &arriving {
                // A sender that is not a neuron has no edges in the graph: its
                // targets are its own, taken out of it for the while.
                let outside = source as usize >= cells.len();
                let own = graded.take_edges(source);
                let (targets, counts): (&[u32], &[i16]) = if outside {
                    (&[], &[])
                } else {
                    net.graph.out_edges(source)
                };
                stats.delivered += (targets.len() + own.len()) as u64;
                let stored = targets.iter().zip(counts).map(|(&t, &c)| (t, i32::from(c)));
                let changed = if outside {
                    &own[..]
                } else {
                    overlay.row(source).unwrap_or(&[])
                };
                for (target, contacts) in stored.chain(changed.iter().copied()) {
                    let index = target as usize;
                    let cell = &mut cells[index];
                    let asleep = cell.flags & (AWAKE | FIRED) == 0;
                    if asleep {
                        let old_level = graded.level(index, gain);
                        cell.catch_up(k, next, Some(old_level), Some(graded), index);
                    }
                    graded.pull[index] += i64::from(contacts) * i64::from(change);
                    if asleep && !cell.idle(k, Some(graded), index, gain, silenced.get(index)) {
                        cell.flags |= AWAKE;
                        awake.push(target);
                        woken += 1;
                    }
                }
                graded.give_back(source, own);
            }
            graded.dispatch(slot, arriving);
        }

        // 4. External input.
        kicked.clear();
        input.collect(now, kicked);
        for &neuron in kicked.iter() {
            let cell = &mut cells[neuron as usize];
            if cell.flags & FIRED != 0 {
                continue;
            }
            if now < cell.frozen_until {
                dropped += 1;
                continue;
            }
            let level = graded
                .as_deref()
                .map(|graded| graded.level(neuron as usize, gain));
            cell.catch_up(k, next, level, graded.as_deref_mut(), neuron as usize);
            cell.u += k.input_weight;
            let quiet = silenced.get(neuron as usize);
            if cell.flags & AWAKE == 0
                && !cell.idle(k, graded.as_deref(), neuron as usize, gain, quiet)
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
        // current, is tracked by a field pool, or its graded inputs hold it above
        // the threshold.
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
            cell.flags = 0;
            let level = graded
                .as_deref()
                .map(|graded| graded.level(neuron as usize, gain));
            let held = !current.is_empty() && current[neuron as usize] != R::ZERO;
            let tracked = graded
                .as_deref()
                .is_some_and(|graded| graded.is_field_tracked(neuron as usize));
            if held || tracked || !cell.can_sleep(k, level) {
                cell.flags = AWAKE;
                awake.push(neuron);
            }
            readout.record(now, neuron);
            if !silenced.get(neuron as usize) {
                in_transit.push(neuron);
            }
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
                cell.carried(&self.net.k, self.step, level)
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
        if !graded.is[neuron] || !graded.is_adapting() {
            return R::ZERO;
        }
        match self.kernel {
            Kernel::Dense => graded.adapt[neuron],
            Kernel::Lazy => {
                let cell = &self.cells[neuron];
                let from = cell.at.max(cell.frozen_until);
                let level = graded.level(neuron, &self.gain);
                let a = graded.adapt[neuron];
                if self.step <= from || (cell.u == level && cell.g == level && a == level) {
                    a
                } else {
                    graded
                        .adapt_tables
                        .as_ref()
                        .expect("adapting has tables")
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
        self.cells[neuron].catch_up(&self.net.k, step, level, self.graded.as_deref_mut(), neuron);
    }
}
