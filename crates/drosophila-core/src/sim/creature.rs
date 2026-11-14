//! A fly with a body: the brain's fly and a body, ticked together.

use super::body::{Body, Ground};
use super::{Fly, SimError};
use crate::harness::{Direction, HarnessError};
use crate::kernel::Real;
use crate::kernel::hash::StateHasher;

/// The sensor channels a creature's brain does not hear unless asked to.
///
/// The body reports every one of its senses. This one floods the brain as the
/// literature harness encodes it: six legs on the ground give half a million
/// spikes a second (`meta/agent/docs/findings.md`, entry 12; open question
/// Q002). It stays reported, and stays off, until that is settled.
pub const QUIET: [&str; 1] = ["leg_contact"];

/// A brain and a body. Each tick the body's own senses are laid over what the
/// world supplies, the brain ticks, and the body does what the brain asked.
#[derive(Debug, Clone)]
pub struct Creature<R: Real, B: Body> {
    fly: Fly<R>,
    body: B,
    /// Per sensor value: whether the brain hears it.
    heard: Vec<bool>,
}

impl<R: Real, B: Body> Creature<R, B> {
    /// Joins a fly and a body. The channels of [`QUIET`] start switched off.
    pub fn new(fly: Fly<R>, body: B) -> Self {
        let heard = vec![true; fly.layout().sensor_count()];
        let mut creature = Self { fly, body, heard };
        for channel in QUIET {
            creature
                .hear(channel, false)
                .expect("the quiet channels are in the channel list");
        }
        creature
    }

    /// Switches a sensor channel on or off for the brain. A channel that is off
    /// reaches the brain as zero, whatever the body or the world reports on it.
    pub fn hear(&mut self, channel: &str, on: bool) -> Result<(), SimError> {
        let layout = self.fly.layout();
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

    /// The sensor channels the brain does not hear.
    pub fn unheard(&self) -> Vec<&'static str> {
        let layout = self.fly.layout();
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
    /// the actuator values the brain gave and the body carried out.
    pub fn tick(
        &mut self,
        surroundings: &[f64],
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
        for (value, &heard) in sensors.iter_mut().zip(&self.heard) {
            if !heard {
                *value = 0.0;
            }
        }
        let actuators = self.fly.tick(&sensors)?;
        self.body.act(&actuators, self.fly.tick_ms(), ground);
        Ok(actuators)
    }

    /// Both back to rest, with a new seed for the brain if one is given.
    pub fn reset(&mut self, seed: Option<u64>) -> Result<(), SimError> {
        self.fly.reset(seed)?;
        self.body.reset();
        Ok(())
    }

    /// A hash of the brain's state and the body's.
    pub fn state_hash(&self) -> u64 {
        let mut hasher = StateHasher::new();
        hasher.word(self.fly.state_hash());
        hasher.word(self.body.hash());
        hasher.finish()
    }

    /// Everything engineered that is in use: the body's declared parts and the
    /// senses the brain is not given.
    pub fn engineered(&self) -> Vec<String> {
        let mut out = self.body.engineered();
        for channel in self.unheard() {
            out.push(format!("sense switched off: {channel}"));
        }
        out
    }

    pub fn fly(&self) -> &Fly<R> {
        &self.fly
    }

    pub fn fly_mut(&mut self) -> &mut Fly<R> {
        &mut self.fly
    }

    pub fn body(&self) -> &B {
        &self.body
    }

    pub fn body_mut(&mut self) -> &mut B {
        &mut self.body
    }
}
