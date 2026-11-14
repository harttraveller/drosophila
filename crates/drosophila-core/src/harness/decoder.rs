//! Stateful readouts: spike counts of groups of neurons become a value.
//!
//! A decoder's only input is how many spikes each of its groups fired since it
//! last looked. It keeps what it needs between ticks: smoothed rates, a baseline,
//! a short history. `calibrate` takes the present smoothed rates as rest; call it
//! after warming up, with nothing driving the fly.

use std::collections::VecDeque;

use crate::kernel::exact::exp;

/// The smoothed firing rate of one group, in spikes per second per neuron.
#[derive(Debug, Clone)]
pub struct Meter {
    /// Which of the rig's groups this reads.
    pub group: usize,
    /// The number of neurons in the group.
    size: f64,
    tau: f64,
    pub hz: f64,
}

impl Meter {
    pub fn new(group: usize, size: usize, tau: f64) -> Self {
        Self {
            group,
            size: size.max(1) as f64,
            tau,
            hz: 0.0,
        }
    }

    /// Takes the group's spikes over the last `dt` milliseconds into the smoothed
    /// rate, which follows the instantaneous rate with time constant `tau`.
    fn update(&mut self, spikes: &[f64], dt: f64) -> f64 {
        let instant = spikes[self.group] / self.size * 1000.0 / dt;
        self.hz += (1.0 - exp(-dt / self.tau)) * (instant - self.hz);
        self.hz
    }

    fn reset(&mut self) {
        self.hz = 0.0;
    }
}

/// One group's share of a level.
#[derive(Debug, Clone)]
pub struct LevelTerm {
    pub meter: Meter,
    pub weight: f64,
    pub full_scale: f64,
    pub rest: f64,
}

/// Sustained firing of a group that turns a level negative.
#[derive(Debug, Clone)]
pub struct Reversal {
    pub meter: Meter,
    pub above: f64,
    pub after: f64,
    pub scale: f64,
    pub held: f64,
}

/// 0 to 1, or negative while a reversal holds.
#[derive(Debug, Clone)]
pub struct Level {
    pub terms: Vec<LevelTerm>,
    pub reverse: Option<Reversal>,
}

impl Level {
    fn step(&mut self, spikes: &[f64], dt: f64) -> f64 {
        let mut total = 0.0;
        for term in &mut self.terms {
            let above = (term.meter.update(spikes, dt) - term.rest).max(0.0);
            total += term.weight * (above / term.full_scale).min(1.0);
        }
        let mut value = total.clamp(0.0, 1.0);
        if let Some(reverse) = &mut self.reverse {
            let rate = reverse.meter.update(spikes, dt);
            reverse.held = if rate > reverse.above {
                reverse.held + dt
            } else {
                0.0
            };
            if reverse.held >= reverse.after {
                value = -reverse.scale * (rate / (2.0 * reverse.above)).min(1.0);
            }
        }
        value
    }

    fn calibrate(&mut self) {
        for term in &mut self.terms {
            term.rest = term.meter.hz;
        }
    }

    fn reset(&mut self) {
        for term in &mut self.terms {
            term.meter.reset();
            term.rest = 0.0;
        }
        if let Some(reverse) = &mut self.reverse {
            reverse.meter.reset();
            reverse.held = 0.0;
        }
    }
}

/// -1 to 1: left minus right.
#[derive(Debug, Clone)]
pub struct Difference {
    /// (left, right, weight) per pair.
    pub pairs: Vec<(Meter, Meter, f64)>,
    pub full_scale: f64,
    /// Seconds over which the baseline follows the difference; `None` holds it.
    pub recenter: Option<f64>,
    /// Left plus right at calibration, for the gate.
    pub rest_sum: f64,
    /// Left minus right to subtract.
    pub baseline: f64,
    left: f64,
    right: f64,
}

impl Difference {
    pub fn new(pairs: Vec<(Meter, Meter, f64)>, full_scale: f64, recenter: Option<f64>) -> Self {
        Self {
            pairs,
            full_scale,
            recenter,
            rest_sum: 0.0,
            baseline: 0.0,
            left: 0.0,
            right: 0.0,
        }
    }

    fn step(&mut self, spikes: &[f64], dt: f64) -> f64 {
        let weight: f64 = self.pairs.iter().map(|pair| pair.2).sum();
        let (mut left, mut right) = (0.0, 0.0);
        for (l, r, w) in &mut self.pairs {
            left += *w * l.update(spikes, dt);
            right += *w * r.update(spikes, dt);
        }
        self.left = left / weight;
        self.right = right / weight;
        let raw = self.left - self.right;
        let gate = if self.rest_sum > 0.0 {
            ((self.left + self.right) / self.rest_sum).min(1.0)
        } else {
            1.0
        };
        let scaled = (raw - self.baseline) / self.full_scale;
        // The baseline is there to remove a standing bias between the sides. A
        // difference at or beyond full scale is a turn, not a bias, so the
        // baseline holds still through it. Otherwise a long hard turn would move
        // the baseline far and be followed by a turn the other way.
        if let Some(seconds) = self.recenter.filter(|&seconds| seconds > 0.0)
            && scaled.abs() < 1.0
        {
            self.baseline += (dt / (seconds * 1000.0)).min(1.0) * (raw - self.baseline);
        }
        (gate * scaled).clamp(-1.0, 1.0)
    }

    fn calibrate(&mut self) {
        self.rest_sum = self.left + self.right;
        self.baseline = self.left - self.right;
    }

    fn reset(&mut self) {
        for (left, right, _) in &mut self.pairs {
            left.reset();
            right.reset();
        }
        self.rest_sum = 0.0;
        self.baseline = 0.0;
        self.left = 0.0;
        self.right = 0.0;
    }
}

/// Something that happens: a burst of spikes.
#[derive(Debug, Clone)]
pub struct Event {
    pub group: usize,
    pub spikes: f64,
    pub window: f64,
    pub refractory: f64,
    now: f64,
    quiet_until: f64,
    recent: VecDeque<(f64, f64)>,
}

impl Event {
    pub fn new(group: usize, spikes: f64, window: f64, refractory: f64) -> Self {
        Self {
            group,
            spikes,
            window,
            refractory,
            now: 0.0,
            quiet_until: 0.0,
            recent: VecDeque::new(),
        }
    }

    fn step(&mut self, spikes: &[f64], dt: f64) -> bool {
        self.now += dt;
        self.recent.push_back((self.now, spikes[self.group]));
        while self
            .recent
            .front()
            .is_some_and(|&(at, _)| at <= self.now - self.window)
        {
            self.recent.pop_front();
        }
        if self.now < self.quiet_until {
            return false;
        }
        if self.recent.iter().map(|&(_, count)| count).sum::<f64>() < self.spikes {
            return false;
        }
        self.quiet_until = self.now + self.refractory;
        true
    }

    /// Suppresses the event for `ms` from now.
    pub fn veto(&mut self, ms: f64) {
        self.quiet_until = self.quiet_until.max(self.now + ms);
    }

    fn reset(&mut self) {
        self.now = 0.0;
        self.quiet_until = 0.0;
        self.recent.clear();
    }
}

/// On or off, with hysteresis and a minimum dwell.
#[derive(Debug, Clone)]
pub struct Switch {
    pub level: Level,
    pub on: f64,
    pub off: f64,
    pub dwell: f64,
    pub state: bool,
    age: f64,
}

impl Switch {
    pub fn new(level: Level, on: f64, off: f64, dwell: f64) -> Self {
        Self {
            level,
            on,
            off,
            dwell,
            state: false,
            age: 0.0,
        }
    }

    fn step(&mut self, spikes: &[f64], dt: f64) -> bool {
        let value = self.level.step(spikes, dt);
        self.age += dt;
        let wanted = if self.state {
            value > self.off
        } else {
            value >= self.on
        };
        if wanted != self.state && self.age >= self.dwell {
            self.state = wanted;
            self.age = 0.0;
        }
        self.state
    }
}

/// Any of the readouts an action entry can ask for.
#[derive(Debug, Clone)]
pub enum Decoder {
    Level(Level),
    Difference(Difference),
    Event(Event),
    Switch(Switch),
    Rate(Meter),
}

impl Decoder {
    /// The rig's groups this decoder reads, in the order it holds them.
    pub fn groups(&self) -> Vec<usize> {
        fn of(level: &Level) -> Vec<usize> {
            let terms = level.terms.iter().map(|term| term.meter.group);
            terms
                .chain(level.reverse.iter().map(|reverse| reverse.meter.group))
                .collect()
        }
        match self {
            Self::Level(level) => of(level),
            Self::Difference(difference) => difference
                .pairs
                .iter()
                .flat_map(|(left, right, _)| [left.group, right.group])
                .collect(),
            Self::Event(event) => vec![event.group],
            Self::Switch(switch) => of(&switch.level),
            Self::Rate(meter) => vec![meter.group],
        }
    }

    /// Takes each group's spikes over the last `dt` milliseconds and returns the
    /// decoded value. An event or a switch gives 1 or 0.
    pub fn step(&mut self, spikes: &[f64], dt: f64) -> f64 {
        match self {
            Self::Level(level) => level.step(spikes, dt),
            Self::Difference(difference) => difference.step(spikes, dt),
            Self::Event(event) => f64::from(u8::from(event.step(spikes, dt))),
            Self::Switch(switch) => f64::from(u8::from(switch.step(spikes, dt))),
            Self::Rate(meter) => meter.update(spikes, dt),
        }
    }

    /// Takes the present smoothed rates as rest.
    pub fn calibrate(&mut self) {
        match self {
            Self::Level(level) => level.calibrate(),
            Self::Difference(difference) => difference.calibrate(),
            Self::Switch(switch) => switch.level.calibrate(),
            Self::Event(_) | Self::Rate(_) => {}
        }
    }

    /// Forgets everything, including calibration.
    pub fn reset(&mut self) {
        match self {
            Self::Level(level) => level.reset(),
            Self::Difference(difference) => difference.reset(),
            Self::Event(event) => event.reset(),
            Self::Switch(switch) => {
                switch.level.reset();
                switch.state = false;
                switch.age = 0.0;
            }
            Self::Rate(meter) => meter.reset(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feeds a decoder the spikes that groups of one neuron each fire at fixed
    /// rates, for some ticks of 20 ms, and returns each tick's value.
    fn run(decoder: &mut Decoder, rates: &[f64], ticks: usize) -> Vec<f64> {
        let spikes: Vec<f64> = rates.iter().map(|hz| hz * 0.02).collect();
        (0..ticks).map(|_| decoder.step(&spikes, 20.0)).collect()
    }

    fn level(full_scale: f64) -> Level {
        Level {
            terms: vec![LevelTerm {
                meter: Meter::new(0, 1, 100.0),
                weight: 1.0,
                full_scale,
                rest: 0.0,
            }],
            reverse: None,
        }
    }

    #[test]
    fn a_level_is_the_rate_over_full_scale_and_only_above_rest() {
        let mut decoder = Decoder::Level(level(30.0));
        let settled = *run(&mut decoder, &[15.0], 100).last().unwrap();
        assert!((settled - 0.5).abs() < 1e-6, "{settled}");
        assert_eq!(*run(&mut decoder, &[300.0], 100).last().unwrap(), 1.0);
        // After calibration the present rate is rest, so the level is zero.
        run(&mut decoder, &[15.0], 200);
        decoder.calibrate();
        assert!(
            run(&mut decoder, &[15.0], 5)
                .iter()
                .all(|&value| value < 1e-6)
        );
        assert!(*run(&mut decoder, &[30.0], 100).last().unwrap() > 0.49);
        decoder.reset();
        assert!(*run(&mut decoder, &[15.0], 100).last().unwrap() > 0.49);
    }

    #[test]
    fn a_level_reverses_only_when_its_reverse_group_persists() {
        let mut walking = level(30.0);
        walking.reverse = Some(Reversal {
            meter: Meter::new(1, 1, 150.0),
            above: 20.0,
            after: 200.0,
            scale: 0.5,
            held: 0.0,
        });
        let mut decoder = Decoder::Level(walking);
        // Two ticks of a burst are not persistence.
        let burst = run(&mut decoder, &[30.0, 200.0], 2);
        assert!(burst.iter().all(|&value| value >= 0.0));
        run(&mut decoder, &[30.0, 0.0], 50);
        let held = run(&mut decoder, &[30.0, 60.0], 60);
        assert!(held[2] >= 0.0, "not yet");
        assert!(
            (held.last().unwrap() + 0.5).abs() < 1e-3,
            "{:?}",
            held.last()
        );
    }

    #[test]
    fn a_difference_removes_bias_and_fades_when_the_pair_goes_silent() {
        let pair = (Meter::new(0, 1, 150.0), Meter::new(1, 1, 150.0), 1.0);
        let mut decoder = Decoder::Difference(Difference::new(vec![pair], 25.0, None));
        // At rest the left fires more. Without calibration that reads as a turn.
        assert!(*run(&mut decoder, &[30.0, 20.0], 200).last().unwrap() > 0.39);
        decoder.calibrate();
        assert!(run(&mut decoder, &[30.0, 20.0], 5)[4].abs() < 1e-6);
        // More on the right: a turn to the right.
        assert!(*run(&mut decoder, &[30.0, 45.0], 200).last().unwrap() < -0.59);
        // Both silent: with rest subtracted this would be a fixed turn; the gate
        // takes it to zero instead.
        assert!(run(&mut decoder, &[0.0, 0.0], 300).last().unwrap().abs() < 1e-6);
    }

    #[test]
    fn a_slow_baseline_absorbs_a_held_turn() {
        let pair = (Meter::new(0, 1, 150.0), Meter::new(1, 1, 150.0), 1.0);
        let mut decoder = Decoder::Difference(Difference::new(vec![pair], 25.0, Some(8.0)));
        let values = run(&mut decoder, &[40.0, 20.0], 3000);
        assert!(values[30] > 0.5, "the turn shows at first: {}", values[30]);
        assert!(
            values.last().unwrap().abs() < 0.01,
            "and fades over a minute"
        );
    }

    /// A turn at full scale is not a bias: the baseline holds still through it,
    /// so that when the turn ends there is no turn the other way.
    #[test]
    fn a_hard_turn_leaves_no_rebound() {
        let pair = || (Meter::new(0, 1, 150.0), Meter::new(1, 1, 150.0), 1.0);
        let mut decoder = Decoder::Difference(Difference::new(vec![pair()], 25.0, Some(8.0)));
        // 5 s of a difference six times full scale, then both sides equal.
        let turning = run(&mut decoder, &[170.0, 20.0], 250);
        assert!(turning[50..].iter().all(|&value| value == 1.0));
        let after = run(&mut decoder, &[20.0, 20.0], 250);
        assert!(
            after[50..].iter().all(|value| value.abs() < 0.05),
            "worst after the turn: {}",
            after[50..]
                .iter()
                .fold(0.0_f64, |worst, value| worst.max(value.abs()))
        );
        // A difference inside full scale is still absorbed, and that does leave
        // a rebound no larger than the turn itself.
        let mut mild = Decoder::Difference(Difference::new(vec![pair()], 25.0, Some(8.0)));
        run(&mut mild, &[35.0, 20.0], 1000);
        let rebound = run(&mut mild, &[20.0, 20.0], 50);
        assert!(rebound[49] < -0.3 && rebound[49] > -0.61, "{}", rebound[49]);
    }

    #[test]
    fn an_event_fires_once_per_burst_and_can_be_vetoed() {
        let mut decoder = Decoder::Event(Event::new(0, 4.0, 50.0, 1000.0));
        // 100 Hz is 2 spikes a tick: the fourth arrives on the second tick.
        let values = run(&mut decoder, &[100.0], 60);
        assert_eq!(values[..3], [0.0, 1.0, 0.0]);
        assert_eq!(
            values.iter().filter(|&&value| value == 1.0).count(),
            2,
            "once a second"
        );
        // 40 Hz is 0.8 spikes a tick, 2.4 in any 50 ms: never 4.
        let mut slow = Decoder::Event(Event::new(0, 4.0, 50.0, 1000.0));
        assert!(
            run(&mut slow, &[40.0], 200)
                .iter()
                .all(|&value| value == 0.0)
        );
        let mut vetoed = Event::new(0, 4.0, 50.0, 1000.0);
        vetoed.veto(500.0);
        let mut vetoed = Decoder::Event(vetoed);
        let values = run(&mut vetoed, &[100.0], 30);
        // Quiet for 500 ms: the 25th tick is the first that ends at or after it.
        assert_eq!(values.iter().position(|&value| value == 1.0), Some(24));
    }

    #[test]
    fn a_switch_has_hysteresis_and_a_dwell() {
        let mut decoder = Decoder::Switch(Switch::new(level(40.0), 0.5, 0.3, 400.0));
        assert!(
            run(&mut decoder, &[15.0], 100)
                .iter()
                .all(|&value| value == 0.0),
            "0.375 is below on"
        );
        assert_eq!(
            *run(&mut decoder, &[24.0], 100).last().unwrap(),
            1.0,
            "0.6 is above on"
        );
        assert_eq!(
            *run(&mut decoder, &[15.0], 100).last().unwrap(),
            1.0,
            "0.375 is above off"
        );
        assert_eq!(
            *run(&mut decoder, &[8.0], 100).last().unwrap(),
            0.0,
            "0.2 is below off"
        );
        // A change is not taken sooner than the dwell after the last one: switched
        // on and then left without input, it stays on for 400 ms, though its level
        // has fallen below the off threshold long before.
        while run(&mut decoder, &[40.0], 1)[0] == 0.0 {}
        let values = run(&mut decoder, &[0.0], 40);
        assert_eq!(values.iter().position(|&value| value == 0.0), Some(19));
    }

    #[test]
    fn a_rate_is_the_smoothed_rate_per_neuron() {
        let mut decoder = Decoder::Rate(Meter::new(0, 4, 100.0));
        // The group has 4 neurons, so 80 spikes a second is 20 each.
        let value = *run(&mut decoder, &[80.0], 100).last().unwrap();
        assert!((value - 20.0).abs() < 1e-6);
    }
}
