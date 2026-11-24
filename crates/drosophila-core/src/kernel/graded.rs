//! Neurons that do not spike.
//!
//! The published model has one kind of neuron: it is silent until its voltage
//! crosses a threshold, and then tells its targets so. The first cells of the
//! fly's eye do not work that way. They hold a voltage about a resting level and
//! release transmitter all the time, more of it or less as the voltage moves. This
//! module is what a fly needs to have such neurons; `vault/design/graded neurons.md`
//! says why each choice was made and what no source measures.
//!
//! **A graded neuron** has the same two equations as any other and never fires:
//! no threshold, no reset, no refractory period. A neuron is graded if a fly
//! marks it so ([`super::Fly::set_graded`]); none is unless marked.
//!
//! **Its release** is a whole number of steps, from its voltage `u` above rest:
//!
//! ```text
//! release = clamp( floor( (u + rest) / step + 1/2 ), 0, ceiling )
//! ```
//!
//! It is above zero at rest when [`Release::rest`] is.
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
use super::model::{Coefficients, Model};
use super::real::Real;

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
}

impl Release {
    /// The constants proposed in the design.
    pub fn proposed() -> Self {
        Self {
            rest: 20.0,
            span: 40.0,
            rate: 10.0,
            step: 0.25,
        }
    }

    /// The names of the constants, as [`Release::set`] takes them.
    pub const NAMES: [&'static str; 4] = [
        "release_rest",
        "release_span",
        "release_rate",
        "release_step",
    ];

    /// The unit of each constant, in the order of [`Release::NAMES`].
    pub const UNITS: [&'static str; 4] = ["mV", "mV", "Hz/mV", "mV"];

    /// What each constant is, in the order of [`Release::NAMES`].
    pub const ABOUT: [&'static str; 4] = [
        "how far above the voltage where its release stops a graded neuron rests",
        "the range of voltage over which a graded neuron's release grows",
        "what a millivolt of release is worth, as the rate of a spiking neuron",
        "the grain of a graded neuron's release",
    ];

    /// One constant by its name. `None` if there is no constant of that name.
    pub fn get(&self, name: &str) -> Option<f64> {
        Some(match name {
            "release_rest" => self.rest,
            "release_span" => self.span,
            "release_rate" => self.rate,
            "release_step" => self.step,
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
            _ => return None,
        };
        *field = value;
        Some(())
    }

    /// The highest release, in steps.
    pub fn ceiling(&self) -> i32 {
        (self.span / self.step + 0.5).floor() as i32
    }

    /// The release, in steps, of a graded neuron `u` millivolts above rest. The
    /// nearest whole step, so that a neuron exactly at rest is in the middle of
    /// a step and not on the edge of one.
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

/// A fly's graded neurons and what they have sent. A fly has one only once a
/// neuron is marked graded.
#[derive(Debug, Clone)]
pub(super) struct Graded<R> {
    pub(super) release: Release,
    /// Millivolts of level for one unit of pull.
    pub(super) scale: R,
    /// Whether each neuron is graded.
    pub(super) is: Vec<bool>,
    /// Per neuron, the release it last sent, in steps. Zero for a neuron that
    /// is not graded.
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
    /// the changes in transit as number `is.len() + i`.
    pub(super) senders: Vec<Sender<R>>,
}

/// A graded cell that is not a neuron of the graph: see the module's
/// documentation.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Sender<R> {
    /// The current held on it, in the millivolts it would settle at.
    pub(super) current: R,
    /// Its voltage above rest.
    pub(super) u: R,
    /// Its targets with their signed contacts, ascending by target.
    pub(super) edges: Vec<(u32, i32)>,
}

impl<R: Real> Graded<R> {
    pub(super) fn new(neurons: usize, model: &Model, release: Release) -> Self {
        Self {
            release,
            scale: R::from_f64(release.millivolts(model)),
            is: vec![false; neurons],
            sent: vec![0; neurons],
            pull: vec![0; neurons],
            ring: vec![Vec::new(); model.delay_steps() as usize],
            changed: Vec::new(),
            senders: Vec::new(),
        }
    }

    /// One step of every sender: the step of a neuron that receives nothing
    /// but its current, then its release. Run after the neurons' own, in both
    /// kernels.
    pub(super) fn step_senders(&mut self, k: &Coefficients<R>) {
        let first = self.is.len();
        for index in 0..self.senders.len() {
            let sender = &mut self.senders[index];
            let (u, _) = k.step.apply(sender.u, R::ZERO);
            sender.u = u + sender.current * k.charge;
            let release = self.release.of(sender.u.to_f64());
            self.send((first + index) as u32, release);
        }
    }

    /// The targets of a sender that is not a neuron, taken out of it while its
    /// change of release is delivered; [`Graded::give_back`] returns them.
    /// Nothing for a neuron.
    pub(super) fn take_edges(&mut self, sender: u32) -> Vec<(u32, i32)> {
        match (sender as usize).checked_sub(self.is.len()) {
            Some(index) => std::mem::take(&mut self.senders[index].edges),
            None => Vec::new(),
        }
    }

    pub(super) fn give_back(&mut self, sender: u32, edges: Vec<(u32, i32)>) {
        if let Some(index) = (sender as usize).checked_sub(self.is.len()) {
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
    /// sent for as long as nothing reaches it. Its voltage moves towards its
    /// synaptic variable and that towards its level, so it stays between the
    /// three, and release never falls as voltage rises.
    #[inline]
    pub(super) fn settled(&self, neuron: usize, u: R, g: R, level: R) -> bool {
        let sent = self.sent[neuron];
        self.release.of(u.to_f64()) == sent
            && self.release.of(g.to_f64()) == sent
            && self.release.of(level.to_f64()) == sent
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
    /// no sender, no pull, nothing in transit.
    pub(super) fn is_neutral(&self) -> bool {
        !self.is.contains(&true)
            && self.senders.is_empty()
            && self.pull.iter().all(|&pull| pull == 0)
            && self.ring.iter().all(Vec::is_empty)
    }

    /// Back to the start: nothing sent, nothing pulled, nothing in transit. Which
    /// neurons are graded is kept, and so are the senders with their currents.
    pub(super) fn rest(&mut self) {
        for sender in &mut self.senders {
            sender.u = R::ZERO;
        }
        self.sent.fill(0);
        self.pull.fill(0);
        self.ring.iter_mut().for_each(Vec::clear);
        self.changed.clear();
    }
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
}
