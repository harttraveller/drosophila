//! A fly with a body: something that decides, and a body, ticked together.
//!
//! What decides is a [`Mind`]. A [`Fly`] is one: a brain under a harness. The
//! other two here have no brain and are for comparison: [`Clock`] acts on the
//! time alone, and a clock with nothing scheduled stands still.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::body::{Body, Ground};
use super::{Fly, SimError};
use crate::harness::{Direction, HarnessError, Layout};
use crate::kernel::Real;
use crate::kernel::hash::StateHasher;

/// The sensor channels a creature's brain does not hear unless asked to. Both
/// are reported by the body or the world whether or not the brain hears them.
///
/// - `leg_contact` floods the brain as the literature harness encodes it: six
///   legs on the ground give half a million spikes a second
///   (`vault/record/findings.md`, entry 12; open question Q002). It stays
///   off until that is settled.
/// - `ommatidium` is the light on single ommatidia, for the photoreceptors. The
///   eye reaches the brain in two ways, by measured features and by this, and
///   the features are the default. A run that wants the photoreceptors
///   switches this on, and usually the features off.
pub const QUIET: [&str; 2] = ["leg_contact", "ommatidium"];

/// What turns a body's sensor values into actuator values, tick by tick.
pub trait Mind {
    fn layout(&self) -> &Layout;

    /// The length of a tick, ms.
    fn tick_ms(&self) -> f64;

    /// One tick: every sensor value in, every actuator value out.
    fn tick(&mut self, sensors: &[f64]) -> Result<Vec<f64>, SimError>;

    /// Back to the start, with a new seed if one is given and it has a use for
    /// one.
    fn reset(&mut self, seed: Option<u64>) -> Result<(), SimError>;

    /// A hash of its state, for checking a replay.
    fn hash(&self) -> u64;
}

impl<R: Real> Mind for Fly<R> {
    fn layout(&self) -> &Layout {
        Fly::layout(self)
    }

    fn tick_ms(&self) -> f64 {
        Fly::tick_ms(self)
    }

    fn tick(&mut self, sensors: &[f64]) -> Result<Vec<f64>, SimError> {
        Fly::tick(self, sensors)
    }

    fn reset(&mut self, seed: Option<u64>) -> Result<(), SimError> {
        Fly::reset(self, seed)
    }

    fn hash(&self) -> u64 {
        self.state_hash()
    }
}

/// What a [`Clock`] does with one actuator value.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beat {
    /// The value while the beat is on.
    pub value: f64,
    /// Seconds from one start of the beat to the next. Without one the value is
    /// held all the time.
    #[serde(default)]
    pub period: Option<f64>,
    /// The fraction of each period the beat is on. An event fires once, at the
    /// start of each period, whatever this is.
    #[serde(default = "half")]
    pub duty: f64,
    /// Seconds before the first period starts.
    #[serde(default)]
    pub delay: f64,
}

fn half() -> f64 {
    0.5
}

/// A mind with no brain: each actuator value follows a schedule set in advance,
/// and nothing it senses changes what it does. With no schedule it stands
/// still. It is what a fly is compared with.
#[derive(Debug, Clone)]
pub struct Clock {
    layout: Layout,
    tick_ms: f64,
    /// Per scheduled value: its slot, whether it is an event, and its beat.
    beats: Vec<(usize, bool, Beat)>,
    ticks: u64,
}

impl Clock {
    /// A clock that does nothing.
    pub fn still(tick_ms: f64) -> Self {
        Self {
            layout: Layout::new(),
            tick_ms,
            beats: Vec::new(),
            ticks: 0,
        }
    }

    /// A clock with a schedule. Each key names an actuator value: `walk_forward`
    /// or `song.pulse`.
    pub fn new(tick_ms: f64, schedule: &BTreeMap<String, Beat>) -> Result<Self, SimError> {
        let mut clock = Self::still(tick_ms);
        for (name, beat) in schedule {
            let (channel, element) = name.split_once('.').unwrap_or((name, ""));
            let found = clock
                .layout
                .channel(channel)
                .filter(|(_, found)| found.direction == Direction::Actuator);
            let slot = clock.layout.slot(channel, element);
            let (Some((_, found)), Some(slot)) = (found, slot) else {
                return Err(SimError::Harness(HarnessError::Channel(format!(
                    "no actuator value {name}"
                ))));
            };
            clock.beats.push((slot, found.event, *beat));
        }
        Ok(clock)
    }
}

impl Mind for Clock {
    fn layout(&self) -> &Layout {
        &self.layout
    }

    fn tick_ms(&self) -> f64 {
        self.tick_ms
    }

    fn tick(&mut self, sensors: &[f64]) -> Result<Vec<f64>, SimError> {
        if sensors.len() != self.layout.sensor_count() {
            return Err(SimError::Harness(HarnessError::Sensors {
                expected: self.layout.sensor_count(),
                found: sensors.len(),
            }));
        }
        let seconds = self.tick_ms / 1000.0;
        let now = self.ticks as f64 * seconds;
        let mut out = vec![0.0; self.layout.actuator_count()];
        for &(slot, event, beat) in &self.beats {
            let since = now - beat.delay;
            if since < 0.0 {
                continue;
            }
            let on = match beat.period.filter(|&period| period > 0.0) {
                None => !event || self.ticks == (beat.delay / seconds).ceil() as u64,
                Some(period) => {
                    let cycle = since / period;
                    if event {
                        // The tick in which a period starts.
                        let before = (since - seconds) / period;
                        since < seconds || cycle.floor() > before.floor()
                    } else {
                        cycle.fract() < beat.duty
                    }
                }
            };
            if on {
                out[slot] = beat.value;
            }
        }
        self.ticks += 1;
        Ok(out)
    }

    fn reset(&mut self, _seed: Option<u64>) -> Result<(), SimError> {
        self.ticks = 0;
        Ok(())
    }

    fn hash(&self) -> u64 {
        self.ticks
    }
}

/// A mind and a body. Each tick the body's own senses are laid over what the
/// world supplies, the mind ticks, and the body does what it asked.
#[derive(Debug, Clone)]
pub struct Creature<M: Mind, B: Body> {
    mind: M,
    body: B,
    /// Per sensor value: whether the mind hears it.
    heard: Vec<bool>,
}

impl<M: Mind, B: Body> Creature<M, B> {
    /// Joins a mind and a body. The channels of [`QUIET`] start switched off.
    pub fn new(mind: M, body: B) -> Self {
        let heard = vec![true; mind.layout().sensor_count()];
        let mut creature = Self { mind, body, heard };
        for channel in QUIET {
            creature
                .hear(channel, false)
                .expect("the quiet channels are in the channel list");
        }
        creature
    }

    /// Switches a sensor channel on or off for the mind. A channel that is off
    /// reaches it as zero, whatever the body or the world reports on it.
    pub fn hear(&mut self, channel: &str, on: bool) -> Result<(), SimError> {
        let layout = self.mind.layout();
        let found = layout
            .channel(channel)
            .filter(|(_, found)| found.direction == Direction::Sensor);
        let Some((_, found)) = found else {
            return Err(SimError::Harness(HarnessError::Channel(format!(
                "no sensor channel {channel}"
            ))));
        };
        let slots: Vec<usize> = found
            .elements
            .iter()
            .filter_map(|element| layout.slot(channel, element))
            .collect();
        for slot in slots {
            self.heard[slot] = on;
        }
        Ok(())
    }

    /// The sensor channels the mind does not hear.
    pub fn unheard(&self) -> Vec<&'static str> {
        let layout = self.mind.layout();
        layout
            .channels()
            .iter()
            .filter(|channel| channel.direction == Direction::Sensor)
            .filter(|channel| {
                channel.elements.iter().any(|element| {
                    layout
                        .slot(channel.name, element)
                        .is_some_and(|slot| !self.heard[slot])
                })
            })
            .map(|channel| channel.name)
            .collect()
    }

    /// One tick. `surroundings` holds what the world supplies: one value per
    /// element of every sensor channel, zero where it supplies nothing. Returns
    /// the actuator values the mind gave and the body carried out.
    pub fn tick(
        &mut self,
        surroundings: &[f64],
        ground: &dyn Ground,
    ) -> Result<Vec<f64>, SimError> {
        self.tick_with_overrides(surroundings, &[], ground)
    }

    /// One tick with explicit experimenter sensor overrides applied after the
    /// body writes its own sensors, so held inputs on body-owned channels are
    /// not overwritten.
    pub fn tick_with_overrides(
        &mut self,
        surroundings: &[f64],
        overrides: &[(usize, f64)],
        ground: &dyn Ground,
    ) -> Result<Vec<f64>, SimError> {
        if surroundings.len() != self.heard.len() {
            return Err(SimError::Harness(HarnessError::Sensors {
                expected: self.heard.len(),
                found: surroundings.len(),
            }));
        }
        let mut sensors = surroundings.to_vec();
        self.body.sense(&mut sensors);
        for &(slot, value) in overrides {
            sensors[slot] = value;
        }
        for (value, &heard) in sensors.iter_mut().zip(&self.heard) {
            if !heard {
                *value = 0.0;
            }
        }
        let actuators = self.mind.tick(&sensors)?;
        self.body.act(&actuators, self.mind.tick_ms(), ground);
        Ok(actuators)
    }

    /// Both back to rest, with a new seed for the mind if one is given.
    pub fn reset(&mut self, seed: Option<u64>) -> Result<(), SimError> {
        self.mind.reset(seed)?;
        self.body.reset();
        Ok(())
    }

    /// A hash of the mind's state and the body's.
    pub fn state_hash(&self) -> u64 {
        let mut hasher = StateHasher::new();
        hasher.word(self.mind.hash());
        hasher.word(self.body.hash());
        hasher.finish()
    }

    /// Everything engineered that is in use: the body's declared parts and the
    /// senses the mind is not given.
    pub fn engineered(&self) -> Vec<String> {
        let mut out = self.body.engineered();
        for channel in self.unheard() {
            out.push(format!("sense switched off: {channel}"));
        }
        out
    }

    pub fn mind(&self) -> &M {
        &self.mind
    }

    pub fn mind_mut(&mut self) -> &mut M {
        &mut self.mind
    }

    pub fn body(&self) -> &B {
        &self.body
    }

    pub fn body_mut(&mut self) -> &mut B {
        &mut self.body
    }
}

impl<R: Real, B: Body> Creature<Fly<R>, B> {
    /// The fly that is this creature's mind.
    pub fn fly(&self) -> &Fly<R> {
        &self.mind
    }

    pub fn fly_mut(&mut self) -> &mut Fly<R> {
        &mut self.mind
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_follows_its_schedule_and_nothing_else() {
        let schedule: BTreeMap<String, Beat> = serde_json::from_str(
            r#"{
                "walk_forward": {"value": 0.4},
                "proboscis_extend": {"value": 1.0, "period": 1.0, "duty": 0.25, "delay": 0.5},
                "jump": {"value": 1.0, "period": 2.0}
            }"#,
        )
        .unwrap();
        let mut clock = Clock::new(20.0, &schedule).unwrap();
        let layout = clock.layout().clone();
        let slot = |channel: &str| layout.slot(channel, "").unwrap();
        let mut loud = vec![0.0; layout.sensor_count()];
        loud[layout.slot("taste_labellum", "sugar").unwrap()] = 1.0;
        let (mut jumps, mut extended, mut ticks) = (Vec::new(), 0, 0);
        for tick in 0..250_u64 {
            let out = clock.tick(&loud).unwrap();
            assert_eq!(out[slot("walk_forward")], 0.4);
            if out[slot("jump")] > 0.5 {
                jumps.push(tick);
            }
            if out[slot("proboscis_extend")] > 0.5 {
                extended += 1;
            }
            ticks += 1;
        }
        // 5 s at 20 ms: a jump at 0, 2 and 4 s; the proboscis out for a quarter
        // of each second after the first half second.
        assert_eq!(jumps, [0, 100, 200]);
        assert!((60..=66).contains(&extended), "{extended}");
        assert_eq!((ticks, clock.hash()), (250, 250));
        clock.reset(None).unwrap();
        assert_eq!(clock.hash(), 0);

        let mut still = Clock::still(20.0);
        assert!(still.tick(&loud).unwrap().iter().all(|&value| value == 0.0));
        assert!(still.tick(&[0.0; 3]).is_err());
        let wrong: BTreeMap<String, Beat> =
            serde_json::from_str(r#"{"taste_labellum.sugar": {"value": 1.0}}"#).unwrap();
        assert!(
            Clock::new(20.0, &wrong).is_err(),
            "a sense is not an action"
        );
    }
}
