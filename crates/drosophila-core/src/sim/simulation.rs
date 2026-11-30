//! A world and the creatures in it, ticked together.
//!
//! One tick goes in a fixed order, so that a run is the same every time and the
//! same whatever the number of threads:
//!
//! 1. Every creature's senses are read from the world as it stands, the other
//!    creatures included.
//! 2. Every creature ticks: its mind decides and its body moves. Each uses only
//!    what was read in step 1, so they can run side by side.
//! 3. The world's things move.
//! 4. In the order the creatures were given: the world holds each body out of
//!    walls and things, and gives it what it eats.
//!
//! Changes to the world ([`Simulation::edit`]) are made between ticks and kept
//! in a list with the tick they were made at.

use super::SimError;
use super::body::Body;
use super::creature::{Creature, Mind};
use super::eye::{Eyes, Vector, View, length, sub};
use super::world::{Edit, Neighbour, Slots, World};
use crate::harness::{Direction, HarnessError};
use crate::kernel::hash::StateHasher;
use serde::{Deserialize, Serialize};

/// How a creature is held, as an experimenter holds a fly. A preparation the
/// run chooses, listed by [`Simulation::engineered`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tether {
    /// Not held.
    #[default]
    Free,
    /// Held in place and free to turn, as on a pin it can spin about. Its legs
    /// walk, and what they would have done is tallied, but it stays where it
    /// is; its eyes see its own turning and no other motion of its own.
    Pivot,
    /// Held in place and facing one way, as a fly glued to a pin over a ball
    /// is. Its legs walk and turn, and what they would have done is tallied,
    /// but the body does not move and its eyes see no motion of its own
    /// making.
    Fixed,
}

/// What one creature has done so far in a run. The scores of a scenario are
/// worked out from this.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tally {
    /// Food taken in, microlitres, and when the first of it was, seconds.
    pub ingested: f64,
    pub first_intake: Option<f64>,
    /// Seconds with a foot on something that has a taste.
    pub on_food: f64,
    /// Seconds with the proboscis more than half out.
    pub proboscis_out: f64,
    /// Seconds with food in reach, at a foot or at the proboscis, and how many
    /// of them the proboscis was more than half out for; and the same for the
    /// seconds with no food in reach.
    pub with_food: f64,
    pub out_with_food: f64,
    pub without_food: f64,
    pub out_without_food: f64,
    /// When it left the ground: each jump and each take-off, seconds.
    pub leaps: Vec<f64>,
    /// When something that moves ran into it, seconds.
    pub struck: Vec<f64>,
    /// How far it has travelled, mm, and the net change of its heading, rad,
    /// positive to the left.
    pub path: f64,
    pub turned: f64,
    /// Where it started.
    pub start: Vector,
    start_yaw: f64,
    last_position: Vector,
    last_yaw: f64,
    last_leaps: u32,
    was_struck: bool,
}

/// A world with creatures in it.
#[derive(Debug, Clone)]
pub struct Simulation<M: Mind, B: Body> {
    pub world: World,
    creatures: Vec<Creature<M, B>>,
    eyes: Eyes,
    slots: Slots,
    /// Sensor values the run itself sets on every creature each tick: the name,
    /// the slot and the value.
    inputs: Vec<(String, usize, f64)>,
    tallies: Vec<Tally>,
    views: Vec<View>,
    sensed: Vec<Vec<f64>>,
    acted: Vec<Vec<f64>>,
    edits: Vec<(u64, Edit)>,
    tether: Tether,
    ticks: u64,
    tick_ms: f64,
    sensor_count: usize,
}

impl<M: Mind + Send, B: Body + Send> Simulation<M, B> {
    /// Puts creatures in a world with default eyes. They must share one tick length.
    pub fn new(world: World, creatures: Vec<Creature<M, B>>) -> Result<Self, SimError> {
        Self::with_eyes(world, creatures, Eyes::default())
    }

    /// Puts creatures in a world with the given compound eyes. They must share
    /// one tick length.
    pub fn with_eyes(
        world: World,
        creatures: Vec<Creature<M, B>>,
        eyes: Eyes,
    ) -> Result<Self, SimError> {
        let Some(first) = creatures.first() else {
            return Err(SimError::World("a simulation needs a creature".to_owned()));
        };
        let tick_ms = first.mind().tick_ms();
        if creatures
            .iter()
            .any(|creature| creature.mind().tick_ms() != tick_ms)
        {
            return Err(SimError::Tick(
                "the creatures of one world must share a tick length".to_owned(),
            ));
        }
        let layout = first.mind().layout();
        let slots = Slots::new(layout);
        world.check(&slots)?;
        let tallies = creatures
            .iter()
            .map(|creature| {
                let state = creature.body().state();
                Tally {
                    start: state.position,
                    start_yaw: state.yaw,
                    last_position: state.position,
                    last_yaw: state.yaw,
                    last_leaps: state.jumps + state.takeoffs,
                    ..Tally::default()
                }
            })
            .collect();
        Ok(Self {
            sensor_count: layout.sensor_count(),
            views: vec![View::default(); creatures.len()],
            sensed: vec![Vec::new(); creatures.len()],
            acted: vec![Vec::new(); creatures.len()],
            world,
            creatures,
            eyes,
            slots,
            inputs: Vec::new(),
            tallies,
            edits: Vec::new(),
            tether: Tether::Free,
            ticks: 0,
            tick_ms,
        })
    }

    /// Holds a sensor value at a level on every creature for the rest of the
    /// run: an input the experimenter applies, such as the walking drive. The
    /// name is a channel, or a channel and an element: `walk_drive`,
    /// `taste_labellum.sugar`. It is listed by [`Simulation::engineered`].
    pub fn set_input(&mut self, name: &str, value: f64) -> Result<(), SimError> {
        let layout = self.creatures[0].mind().layout();
        let (channel, element) = name.split_once('.').unwrap_or((name, ""));
        let found = layout
            .channel(channel)
            .filter(|(_, found)| found.direction == Direction::Sensor);
        let (Some(_), Some(slot)) = (found, layout.slot(channel, element)) else {
            return Err(SimError::Harness(HarnessError::Channel(format!(
                "no sensor value {name}"
            ))));
        };
        self.inputs.retain(|(held, _, _)| held != name);
        self.inputs.push((name.to_owned(), slot, value));
        Ok(())
    }

    /// Lets go of an input set by [`Simulation::set_input`]. Returns whether
    /// it was held.
    pub fn clear_input(&mut self, name: &str) -> bool {
        let before = self.inputs.len();
        self.inputs.retain(|(held, _, _)| held != name);
        self.inputs.len() != before
    }

    /// The inputs held, by name, in the order they were set.
    pub fn inputs(&self) -> impl Iterator<Item = (&str, f64)> {
        self.inputs
            .iter()
            .map(|(name, _, value)| (name.as_str(), *value))
    }

    /// How the creatures are held.
    pub fn tethered(&self) -> Tether {
        self.tether
    }

    /// Holds every creature in one of the ways of [`Tether`], or lets it go.
    pub fn tether(&mut self, tether: Tether) {
        self.tether = tether;
    }

    /// Changes the world, between ticks. The change is kept with the number of
    /// the tick it came before.
    pub fn edit(&mut self, edit: Edit) -> Result<(), SimError> {
        self.world.apply(&edit)?;
        self.world.check(&self.slots)?;
        self.edits.push((self.ticks, edit));
        Ok(())
    }

    fn neighbours(&self) -> Vec<Neighbour> {
        self.creatures
            .iter()
            .map(|creature| {
                let anatomy = creature.body().anatomy();
                Neighbour {
                    centre: anatomy.centre,
                    radius: anatomy.radius,
                    velocity: anatomy.velocity,
                    song: creature.body().state().song,
                }
            })
            .collect()
    }

    /// One tick of the world and everything in it.
    pub fn tick(&mut self) -> Result<(), SimError> {
        let seconds = self.tick_ms / 1000.0;
        let now = self.time();

        // 1. What each creature senses.
        let neighbours = self.neighbours();
        let mut surroundings = Vec::with_capacity(self.creatures.len());
        for (index, creature) in self.creatures.iter().enumerate() {
            let mut values = vec![0.0; self.sensor_count];
            let others: Vec<Neighbour> = neighbours
                .iter()
                .enumerate()
                .filter(|&(other, _)| other != index)
                .map(|(_, neighbour)| *neighbour)
                .collect();
            let mut anatomy = creature.body().anatomy();
            if self.tether != Tether::Free {
                anatomy.velocity = [0.0; 3];
            }
            if self.tether == Tether::Fixed {
                anatomy.spin = [0.0; 3];
            }
            self.views[index] =
                self.world
                    .sense(&anatomy, &self.eyes, &others, &self.slots, &mut values);
            for &(_, slot, value) in &self.inputs {
                values[slot] = value;
            }
            let tally = &mut self.tallies[index];
            let underfoot = self.slots.tastes_underfoot(&values);
            let out = creature.body().state().proboscis > 0.5;
            if underfoot {
                tally.on_food += seconds;
            }
            if underfoot || self.slots.tastes_at_mouth(&values) {
                tally.with_food += seconds;
                tally.out_with_food += f64::from(u8::from(out)) * seconds;
            } else {
                tally.without_food += seconds;
                tally.out_without_food += f64::from(u8::from(out)) * seconds;
            }
            surroundings.push(values);
        }

        // 2. Every creature ticks, side by side when there are several.
        let world = &self.world;
        let overrides: Vec<(usize, f64)> = self
            .inputs
            .iter()
            .map(|&(_, slot, value)| (slot, value))
            .collect();
        if self.creatures.len() == 1 {
            self.acted[0] =
                self.creatures[0].tick_with_overrides(&surroundings[0], &overrides, world)?;
        } else {
            let overrides = overrides.as_slice();
            let results: Vec<Result<Vec<f64>, SimError>> = std::thread::scope(|scope| {
                let handles: Vec<_> = self
                    .creatures
                    .iter_mut()
                    .zip(&surroundings)
                    .map(|(creature, values)| {
                        scope.spawn(move || creature.tick_with_overrides(values, overrides, world))
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|handle| handle.join().expect("a creature's tick does not panic"))
                    .collect()
            });
            for (index, result) in results.into_iter().enumerate() {
                self.acted[index] = result?;
            }
        }

        self.sensed = surroundings;

        // 3. The world moves on.
        self.world.advance(seconds);
        self.ticks += 1;

        // 4. Each body meets the world, in order. Precompute neighbours once
        // and update each creature's entry in place after it is moved.
        let mut neighbours = self.neighbours();
        let mut others = Vec::with_capacity(self.creatures.len().saturating_sub(1));
        for index in 0..self.creatures.len() {
            others.clear();
            for (other, neighbour) in neighbours.iter().enumerate() {
                if other != index {
                    others.push(*neighbour);
                }
            }
            let creature = &mut self.creatures[index];
            let tally = &mut self.tallies[index];
            let struck = !self.world.hold(creature.body_mut(), &others).is_empty();
            if struck && !tally.was_struck {
                tally.struck.push(now);
            }
            tally.was_struck = struck;
            let taken = self.world.feed(creature.body_mut(), seconds);
            if taken > 0.0 {
                tally.ingested += taken;
                tally.first_intake.get_or_insert(now);
            }
            let anatomy = creature.body().anatomy();
            neighbours[index].centre = anatomy.centre;
            neighbours[index].radius = anatomy.radius;
            neighbours[index].velocity = anatomy.velocity;
            let state = creature.body().state();
            if state.proboscis > 0.5 {
                tally.proboscis_out += seconds;
            }
            let leaps = state.jumps + state.takeoffs;
            for _ in tally.last_leaps..leaps {
                tally.leaps.push(now);
            }
            tally.last_leaps = leaps;
            tally.path += length(sub(state.position, tally.last_position));
            tally.turned += state.yaw - tally.last_yaw;
            tally.last_position = state.position;
            tally.last_yaw = state.yaw;
            if self.tether != Tether::Free {
                creature.body_mut().state_mut().position = tally.start;
                tally.last_position = tally.start;
            }
            if self.tether == Tether::Fixed {
                creature.body_mut().state_mut().yaw = tally.start_yaw;
                tally.last_yaw = tally.start_yaw;
            }
        }
        Ok(())
    }

    /// The creatures, in the order they were given.
    pub fn creatures(&self) -> &[Creature<M, B>] {
        &self.creatures
    }

    pub fn creature_mut(&mut self, index: usize) -> &mut Creature<M, B> {
        &mut self.creatures[index]
    }

    /// What a creature has done so far.
    pub fn tally(&self, index: usize) -> &Tally {
        &self.tallies[index]
    }

    /// What a creature's eyes saw at the last tick: the light on every
    /// ommatidium, and the measured features.
    pub fn view(&self, index: usize) -> &View {
        &self.views[index]
    }

    /// What the world and the run gave a creature's senses at the last tick,
    /// before its body added its own: one value per element of every sensor
    /// channel. Empty before the first tick.
    pub fn sensed(&self, index: usize) -> &[f64] {
        &self.sensed[index]
    }

    /// The actuator values a creature's mind gave at the last tick. Empty
    /// before the first tick.
    pub fn acted(&self, index: usize) -> &[f64] {
        &self.acted[index]
    }

    pub fn eyes(&self) -> &Eyes {
        &self.eyes
    }

    /// The changes made to the world, each with the tick it came before.
    pub fn edits(&self) -> &[(u64, Edit)] {
        &self.edits
    }

    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    pub fn tick_ms(&self) -> f64 {
        self.tick_ms
    }

    /// Seconds since the start.
    pub fn time(&self) -> f64 {
        self.ticks as f64 * self.tick_ms / 1000.0
    }

    /// A hash of everything: the world, and every creature's mind and body.
    pub fn state_hash(&self) -> u64 {
        let mut hasher = StateHasher::new();
        hasher.word(self.ticks);
        hasher.word(self.world.hash());
        for creature in &self.creatures {
            hasher.word(creature.state_hash());
        }
        hasher.finish()
    }

    /// Everything in use that is not the fly: the first creature's declared
    /// parts and switched-off senses, and the inputs the run sets.
    pub fn engineered(&self) -> Vec<String> {
        let mut out = self.creatures[0].engineered();
        match self.tether {
            Tether::Free => {}
            Tether::Pivot => {
                out.push("preparation: tethered, held in place and free to turn".to_owned());
            }
            Tether::Fixed => {
                out.push("preparation: tethered, held in place and facing one way".to_owned());
            }
        }
        for (name, _, value) in &self.inputs {
            out.push(format!("input set by the run: {name} = {value}"));
        }
        out
    }
}
