//! The channel list: every signal a body exchanges with a brain.
//!
//! A channel is one named signal with a unit and a range. Sensor channels go from
//! the body to the brain, actuator channels the other way. A channel has one or
//! more elements, each with a label: `flow_yaw` has `left` and `right`.
//!
//! The list is the same for every body: a robot, the simulated fly, a body with
//! every joint. A body uses the channels it can and leaves the rest alone. The
//! list is versioned, and a channel is never renamed or removed, only added, so a
//! harness written against one version still means the same thing later. A new
//! channel goes at the end of the list whatever its direction, so that no earlier
//! index or slot moves.
//!
//! The actuator channels are meant to cover what a fly can be seen to do, at the
//! grain of a behaviour and not of a muscle: walking forwards, backwards and
//! sideways, turning, halting, jumping, taking off, steering in flight, landing,
//! feeding, grooming, courtship and aggression. The muscle-level channels are
//! there as well, for a body with joints.

/// The version of the list. It goes up when channels are added.
pub const VERSION: u32 = 4;

/// Which way a channel carries its signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// From the body to the brain.
    Sensor,
    /// From the brain to the body.
    Actuator,
}

/// One named signal.
#[derive(Debug, Clone, PartialEq)]
pub struct Channel {
    pub name: &'static str,
    pub direction: Direction,
    /// The label of each element. A channel with one element has the label "".
    pub elements: Vec<String>,
    /// What a value means, and its range.
    pub unit: &'static str,
    pub low: f64,
    pub high: f64,
    /// An actuator that is not a level but something that happens: its value is 1
    /// on the tick it fires and 0 otherwise.
    pub event: bool,
    /// For each element, the element on the other side of the body, or itself.
    pub mirror: Vec<usize>,
}

const SIDES: [&str; 2] = ["left", "right"];
const LEGS: [&str; 6] = ["LF", "LM", "LH", "RF", "RM", "RH"];
const AXES: [&str; 3] = ["x", "y", "z"];
/// The hinges of a leg added in version 4.
const HINGES: [&str; 3] = ["coxa_abduct", "coxa_twist", "femur_twist"];

/// The glomeruli of the antennal lobe that MaleCNS names receptor neurons for.
pub const GLOMERULI: [&str; 53] = [
    "D", "DA1", "DA2", "DA3", "DA4l", "DA4m", "DC1", "DC2", "DC3", "DC4", "DL1", "DL2d", "DL2v",
    "DL3", "DL4", "DL5", "DM1", "DM2", "DM3", "DM4", "DM5", "DM6", "DP1l", "DP1m", "V", "VA1d",
    "VA1v", "VA2", "VA3", "VA4", "VA5", "VA6", "VA7l", "VA7m", "VC1", "VC2", "VC3", "VC4", "VC5",
    "VL1", "VL2a", "VL2p", "VM1", "VM2", "VM3", "VM4", "VM5d", "VM5v", "VM6l", "VM6m", "VM6v",
    "VM7d", "VM7v",
];

/// Element labels for something that exists once per item of `outer` and of `inner`.
fn grid(outer: &[&str], inner: &[&str]) -> Vec<String> {
    outer
        .iter()
        .flat_map(|a| inner.iter().map(move |b| format!("{a}.{b}")))
        .collect()
}

/// The largest value of each hex coordinate of an eye column.
pub const HEX: (u8, u8) = (36, 39);

/// The name of the ommatidium at a pair of hex coordinates: `12_07`.
pub fn ommatidium(hex1: u8, hex2: u8) -> String {
    format!("{hex1:02}_{hex2:02}")
}

/// Every ommatidium name, the first coordinate varying slowest.
fn ommatidia() -> Vec<String> {
    (1..=HEX.0)
        .flat_map(|hex1| (1..=HEX.1).map(move |hex2| ommatidium(hex1, hex2)))
        .collect()
}

fn labels(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// The label of the same thing on the other side of the body: `left` and `right`
/// exchange, and so do a leading `L` and `R` on a leg. Anything else is itself.
pub(crate) fn mirrored(label: &str) -> String {
    let (head, tail) = label.split_once('.').map_or((label, ""), |(a, b)| (a, b));
    let other = match head {
        "left" => "right".to_owned(),
        "right" => "left".to_owned(),
        leg if LEGS.contains(&leg) => {
            let side = if leg.starts_with('L') { 'R' } else { 'L' };
            format!("{side}{}", &leg[1..])
        }
        same => same.to_owned(),
    };
    if tail.is_empty() {
        other
    } else {
        format!("{other}.{tail}")
    }
}

fn channel(
    name: &'static str,
    direction: Direction,
    elements: Vec<String>,
    unit: &'static str,
    (low, high): (f64, f64),
) -> Channel {
    let mirror = elements
        .iter()
        .map(|label| {
            let other = mirrored(label);
            elements
                .iter()
                .position(|candidate| *candidate == other)
                .expect("every lateral element has its partner")
        })
        .collect();
    Channel {
        name,
        direction,
        elements,
        unit,
        low,
        high,
        event: false,
        mirror,
    }
}

/// Every channel. A channel's position in this list is its index. Version 1's
/// channels come first, sensors before actuators; later versions add to the end.
pub fn channels() -> Vec<Channel> {
    use Direction::{Actuator, Sensor};
    let sides = || labels(&SIDES);
    let legs = || labels(&LEGS);
    let one = || vec![String::new()];
    let sensor = |name, elements, unit, range| channel(name, Sensor, elements, unit, range);
    let actuator = |name, elements, unit, range| channel(name, Actuator, elements, unit, range);
    let event = |name| Channel {
        event: true,
        ..channel(
            name,
            Actuator,
            vec![String::new()],
            "1 on the tick it happens",
            (0.0, 1.0),
        )
    };
    let unit = (0.0, 1.0);
    let signed = (-1.0, 1.0);
    let turn = std::f64::consts::PI;

    let list = vec![
        // Vision, as the body measures it per eye.
        sensor("eye_mean_luminance", sides(), "relative radiance", unit),
        sensor(
            "flow_yaw",
            sides(),
            "rad/s of image motion, front to back positive",
            (-20.0, 20.0),
        ),
        sensor(
            "flow_pitch",
            sides(),
            "rad/s of image motion, upward positive",
            (-20.0, 20.0),
        ),
        sensor("flow_roll", sides(), "rad/s of image motion", (-20.0, 20.0)),
        sensor(
            "flow_forward",
            sides(),
            "rad/s of expansion from ahead",
            (-20.0, 20.0),
        ),
        sensor(
            "flow_side",
            sides(),
            "rad/s of image motion from sideslip",
            (-20.0, 20.0),
        ),
        sensor(
            "flow_lift",
            sides(),
            "rad/s of image motion from rising",
            (-20.0, 20.0),
        ),
        sensor(
            "loom_size",
            sides(),
            "rad, angular size of the largest expanding patch",
            (0.0, turn),
        ),
        sensor(
            "loom_expansion",
            sides(),
            "rad/s, growth of that patch",
            (0.0, 20.0),
        ),
        sensor("loom_azimuth", sides(), "rad", (-turn, turn)),
        sensor("loom_elevation", sides(), "rad", (-turn / 2.0, turn / 2.0)),
        sensor(
            "target_azimuth",
            sides(),
            "rad, of a small moving object",
            (-turn, turn),
        ),
        sensor(
            "target_elevation",
            sides(),
            "rad",
            (-turn / 2.0, turn / 2.0),
        ),
        sensor("target_size", sides(), "rad", (0.0, turn)),
        sensor("target_speed", sides(), "rad/s", (0.0, 20.0)),
        // Smell and taste.
        sensor(
            "odor",
            grid(&SIDES, &GLOMERULI),
            "concentration per antenna and glomerulus",
            unit,
        ),
        sensor("co2", sides(), "concentration", unit),
        sensor(
            "taste_labellum",
            labels(&["sugar", "bitter", "water", "low_salt", "high_salt"]),
            "strength of each taste at the proboscis",
            unit,
        ),
        sensor(
            "taste_leg",
            grid(&LEGS, &["sugar", "bitter", "water", "pheromone"]),
            "strength of each taste at each leg",
            unit,
        ),
        // The body's own state.
        sensor(
            "leg_contact",
            legs(),
            "fraction of the tick in contact with the ground",
            unit,
        ),
        sensor("leg_load", legs(), "body weights carried", unit),
        sensor("leg_phase", legs(), "fraction of the stepping cycle", unit),
        sensor(
            "leg_joint_angle",
            grid(&LEGS, &["coxa", "femur", "tibia"]),
            "rad",
            (-turn, turn),
        ),
        sensor(
            "leg_joint_velocity",
            grid(&LEGS, &["coxa", "femur", "tibia"]),
            "rad/s",
            (-200.0, 200.0),
        ),
        sensor(
            "body_touch",
            grid(&SIDES, &["head", "thorax", "abdomen", "wing"]),
            "contact strength",
            unit,
        ),
        sensor(
            "antenna_deflection",
            sides(),
            "from relative airflow, signed",
            signed,
        ),
        sensor(
            "sound",
            grid(&SIDES, &["pulse", "sine"]),
            "strength in each band of courtship song",
            unit,
        ),
        sensor(
            "angular_velocity",
            labels(&AXES),
            "rad/s in the body's frame",
            (-100.0, 100.0),
        ),
        sensor(
            "linear_acceleration",
            labels(&AXES),
            "m/s^2 in the body's frame",
            (-100.0, 100.0),
        ),
        sensor(
            "gravity_direction",
            labels(&AXES),
            "unit vector in the body's frame",
            signed,
        ),
        sensor("airspeed", one(), "m/s", (0.0, 5.0)),
        sensor(
            "temperature",
            sides(),
            "degrees C at each antenna",
            (0.0, 50.0),
        ),
        sensor("humidity", one(), "relative humidity", unit),
        sensor("noxious", labels(&["heat", "damage"]), "strength", unit),
        sensor("wing_state", one(), "0 folded, 1 beating", unit),
        sensor("energy", one(), "reserve, 1 is full", unit),
        sensor("water", one(), "reserve, 1 is full", unit),
        sensor("crop_fill", one(), "1 is full", unit),
        sensor("time_of_day", one(), "fraction of the day", unit),
        // What the brain asks of the body.
        actuator(
            "walk_forward",
            one(),
            "fraction of top walking speed; negative is backwards",
            signed,
        ),
        actuator(
            "walk_turn",
            one(),
            "fraction of top turning rate; positive is to the left",
            signed,
        ),
        actuator("walk_halt", one(), "brake", unit),
        event("jump"),
        event("takeoff"),
        event("land"),
        actuator(
            "wing_amplitude",
            sides(),
            "stroke amplitude; 1 hovers",
            (0.0, 1.8),
        ),
        actuator(
            "wing_frequency",
            one(),
            "fraction of the range around 218 Hz",
            signed,
        ),
        actuator("flight_pitch", one(), "attitude target", signed),
        actuator("flight_roll", one(), "attitude target", signed),
        actuator("proboscis_extend", one(), "extension", unit),
        actuator("ingest", one(), "pump rate", unit),
        actuator(
            "groom",
            labels(&["antenna", "head", "front_legs", "abdomen", "wings"]),
            "strength of each grooming program",
            unit,
        ),
        actuator("wing_extend", sides(), "courtship posture", unit),
        actuator("song", labels(&["pulse", "sine"]), "sound emitted", unit),
        actuator("abdomen_bend", one(), "bend", signed),
        actuator("head", labels(&["yaw", "pitch", "roll"]), "gaze", signed),
        actuator("antenna", sides(), "active positioning", signed),
        event("leg_kick"),
        // For a body with joints: one command per leg and muscle group. The
        // reduced body leaves these unconnected.
        actuator(
            "leg_muscle",
            grid(
                &LEGS,
                &["protract", "retract", "lift", "depress", "flex", "extend"],
            ),
            "drive to one muscle group of one leg",
            unit,
        ),
        actuator(
            "wing_steering_muscle",
            grid(
                &SIDES,
                &[
                    "b1", "b2", "b3", "i1", "i2", "iii1", "iii3", "iii4", "hg1", "hg2", "hg3",
                    "hg4",
                ],
            ),
            "drive to one steering muscle of one wing",
            unit,
        ),
        // Added in version 2: the behaviours version 1 had no channel for.
        actuator(
            "walk_sideways",
            one(),
            "fraction of top sideways speed; positive is to the left",
            signed,
        ),
        actuator(
            "flight_yaw",
            one(),
            "fraction of top turning rate in flight; positive is to the left",
            signed,
        ),
        actuator(
            "foreleg_reach",
            sides(),
            "front leg raised and extended: tapping, reaching, fencing",
            unit,
        ),
        actuator(
            "wing_threat",
            one(),
            "both wings raised, as towards a rival",
            unit,
        ),
        event("lunge"),
        actuator("copulate", one(), "mounting and copulation", unit),
        // An internal state, like `energy`. The model is silent without input, so
        // nothing in it starts a walk; this is where a body supplies the urge.
        sensor(
            "walk_drive",
            one(),
            "the urge to walk; 0 is none, 1 is full",
            unit,
        ),
        // Version 3. The light on single ommatidia, for a harness that drives
        // the photoreceptors. An ommatidium is named by its side and by the two
        // hex coordinates of the column of the medulla it feeds (`left.12_07`),
        // over the whole range those coordinates take; an eye has an ommatidium
        // at fewer than two thirds of them, and the rest stay at zero.
        sensor(
            "ommatidium",
            grid(
                &SIDES,
                &ommatidia().iter().map(String::as_str).collect::<Vec<_>>(),
            ),
            "relative radiance at one ommatidium",
            unit,
        ),
        // Version 4. The hinges of a jointed leg that version 1 had no
        // channel for: two more where the coxa meets the body, and the
        // femur's turning about its own length. They are named as the
        // flybody model names them, and a positive angle is that model's.
        // `leg_joint_angle`, `leg_joint_velocity` and `leg_muscle` go on
        // carrying the coxa's third hinge, the femur and the tibia.
        sensor(
            "leg_hinge_angle",
            grid(&LEGS, &HINGES),
            "rad",
            (-turn, turn),
        ),
        sensor(
            "leg_hinge_velocity",
            grid(&LEGS, &HINGES),
            "rad/s",
            (-200.0, 200.0),
        ),
        // One pair of muscle groups for each hinge `leg_muscle` has none for.
        // `_pos` turns the hinge its positive way and `_neg` turns it back.
        // The pair of the coxa's third hinge is here too, under the hinge's
        // own name: what that hinge does differs between the three pairs of
        // legs, and only in the front legs is it protraction.
        actuator(
            "leg_hinge_muscle",
            grid(
                &LEGS,
                &[
                    "coxa_abduct_pos",
                    "coxa_abduct_neg",
                    "coxa_twist_pos",
                    "coxa_twist_neg",
                    "coxa_pos",
                    "coxa_neg",
                    "femur_twist_pos",
                    "femur_twist_neg",
                ],
            ),
            "drive to one muscle group of one leg",
            unit,
        ),
    ];
    list
}

/// Where each channel's elements sit in the flat list of all sensor values or of
/// all actuator values.
#[derive(Debug, Clone)]
pub struct Layout {
    channels: Vec<Channel>,
    /// Per channel: the position of its first element among the values of its
    /// direction.
    offsets: Vec<usize>,
    sensor_count: usize,
    actuator_count: usize,
}

impl Default for Layout {
    fn default() -> Self {
        Self::new()
    }
}

impl Layout {
    pub fn new() -> Self {
        let channels = channels();
        let mut offsets = Vec::with_capacity(channels.len());
        let (mut sensors, mut actuators) = (0, 0);
        for channel in &channels {
            let count = match channel.direction {
                Direction::Sensor => &mut sensors,
                Direction::Actuator => &mut actuators,
            };
            offsets.push(*count);
            *count += channel.elements.len();
        }
        Self {
            channels,
            offsets,
            sensor_count: sensors,
            actuator_count: actuators,
        }
    }

    pub fn channels(&self) -> &[Channel] {
        &self.channels
    }

    /// The number of sensor values a body supplies each tick.
    pub fn sensor_count(&self) -> usize {
        self.sensor_count
    }

    /// The number of actuator values a brain returns each tick.
    pub fn actuator_count(&self) -> usize {
        self.actuator_count
    }

    /// A channel by name, with its index.
    pub fn channel(&self, name: &str) -> Option<(usize, &Channel)> {
        self.channels
            .iter()
            .enumerate()
            .find(|(_, channel)| channel.name == name)
    }

    /// The position of one element among the values of its channel's direction.
    pub fn slot(&self, channel: &str, element: &str) -> Option<usize> {
        let (index, found) = self.channel(channel)?;
        let within = found.elements.iter().position(|label| label == element)?;
        Some(self.offsets[index] + within)
    }

    /// As [`Layout::slot`], for the element on the other side of the body.
    pub fn mirrored_slot(&self, channel: &str, element: &str) -> Option<usize> {
        let (index, found) = self.channel(channel)?;
        let within = found.elements.iter().position(|label| label == element)?;
        Some(self.offsets[index] + found.mirror[within])
    }

    /// The name of every value of one direction, in order: `flow_yaw.left`.
    pub fn names(&self, direction: Direction) -> Vec<String> {
        self.channels
            .iter()
            .filter(|channel| channel.direction == direction)
            .flat_map(|channel| {
                channel.elements.iter().map(move |element| {
                    if element.is_empty() {
                        channel.name.to_owned()
                    } else {
                        format!("{}.{element}", channel.name)
                    }
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_every_value_has_a_slot() {
        let layout = Layout::new();
        let mut names: Vec<&str> = layout.channels().iter().map(|c| c.name).collect();
        names.sort_unstable();
        let before = names.len();
        names.dedup();
        assert_eq!(names.len(), before);
        for direction in [Direction::Sensor, Direction::Actuator] {
            let values = layout.names(direction);
            let mut unique = values.clone();
            unique.sort();
            unique.dedup();
            assert_eq!(unique.len(), values.len());
        }
        assert_eq!(layout.names(Direction::Sensor).len(), layout.sensor_count());
        assert_eq!(
            layout.names(Direction::Actuator).len(),
            layout.actuator_count()
        );
    }

    /// The list is a published vocabulary: these indices and slots must not move.
    #[test]
    fn the_first_version_is_pinned() {
        let layout = Layout::new();
        assert_eq!(layout.channel("wing_steering_muscle").unwrap().0, 59);
        assert_eq!(layout.slot("wing_steering_muscle", "right.hg4"), Some(88));
        assert_eq!(layout.slot("time_of_day", ""), Some(254));
        assert_eq!(layout.channel("eye_mean_luminance").unwrap().0, 0);
        assert_eq!(layout.channel("taste_labellum").unwrap().0, 17);
        assert_eq!(layout.channel("walk_forward").unwrap().0, 39);
        assert_eq!(layout.slot("flow_yaw", "right"), Some(3));
        assert_eq!(layout.slot("taste_labellum", "sugar"), Some(138));
        assert_eq!(layout.slot("walk_turn", ""), Some(1));
        assert_eq!(layout.slot("proboscis_extend", ""), Some(11));
        assert_eq!(layout.slot("nothing", ""), None);
        assert_eq!(layout.slot("flow_yaw", "middle"), None);
    }

    /// Version 2 added to the end: seven channels, one sensor value and seven
    /// actuator values, after everything version 1 had.
    #[test]
    fn the_second_version_is_pinned() {
        let layout = Layout::new();
        assert_eq!(layout.channel("walk_sideways").unwrap().0, 60);
        assert_eq!(layout.channel("walk_drive").unwrap().0, 66);
        assert_eq!(layout.slot("walk_sideways", ""), Some(89));
        assert_eq!(layout.slot("flight_yaw", ""), Some(90));
        assert_eq!(layout.slot("foreleg_reach", "right"), Some(92));
        assert_eq!(layout.slot("wing_threat", ""), Some(93));
        assert_eq!(layout.slot("lunge", ""), Some(94));
        assert_eq!(layout.slot("copulate", ""), Some(95));
        assert_eq!(layout.slot("walk_drive", ""), Some(255));
        assert!(layout.channel("lunge").unwrap().1.event);
        assert_eq!(
            layout.channel("walk_drive").unwrap().1.direction,
            Direction::Sensor
        );
    }

    /// Version 3 added one sensor channel to the end: the light on each
    /// ommatidium, 1,404 names for each eye.
    #[test]
    fn the_third_version_is_pinned() {
        let layout = Layout::new();
        let (index, channel) = layout.channel("ommatidium").unwrap();
        assert_eq!((index, channel.elements.len()), (67, 2808));
        assert_eq!(layout.slot("ommatidium", "left.01_01"), Some(256));
        assert_eq!(layout.slot("ommatidium", "left.01_02"), Some(257));
        assert_eq!(layout.slot("ommatidium", "left.36_39"), Some(1659));
        assert_eq!(layout.slot("ommatidium", "right.01_01"), Some(1660));
        assert_eq!(layout.slot("ommatidium", "right.36_39"), Some(3063));
        assert_eq!(layout.slot("ommatidium", "left.37_01"), None);
        assert_eq!(
            layout.mirrored_slot("ommatidium", "left.12_07"),
            layout.slot("ommatidium", "right.12_07")
        );
        assert_eq!(ommatidium(12, 7), "12_07");
    }

    /// Version 4 added three channels to the end, for the hinges of a jointed
    /// leg the list had none for: 36 sensor values and 48 actuator values.
    #[test]
    fn the_fourth_version_is_pinned() {
        let layout = Layout::new();
        assert_eq!(VERSION, 4);
        assert_eq!(layout.channels().len(), 71);
        assert_eq!(
            (layout.sensor_count(), layout.actuator_count()),
            (3100, 144)
        );
        assert_eq!(layout.channel("leg_hinge_angle").unwrap().0, 68);
        assert_eq!(layout.slot("leg_hinge_angle", "LF.coxa_abduct"), Some(3064));
        assert_eq!(
            layout.slot("leg_hinge_velocity", "LF.coxa_abduct"),
            Some(3082)
        );
        assert_eq!(
            layout.slot("leg_hinge_velocity", "RH.femur_twist"),
            Some(3099)
        );
        let (index, channel) = layout.channel("leg_hinge_muscle").unwrap();
        assert_eq!((index, channel.elements.len()), (70, 48));
        assert_eq!(
            layout.slot("leg_hinge_muscle", "LF.coxa_abduct_pos"),
            Some(96)
        );
        assert_eq!(
            layout.slot("leg_hinge_muscle", "RH.femur_twist_neg"),
            Some(143)
        );
        assert_eq!(
            layout.mirrored_slot("leg_hinge_muscle", "LM.coxa_twist_pos"),
            layout.slot("leg_hinge_muscle", "RM.coxa_twist_pos")
        );
        assert_eq!(
            layout.mirrored_slot("leg_hinge_angle", "LH.femur_twist"),
            layout.slot("leg_hinge_angle", "RH.femur_twist")
        );
    }

    #[test]
    fn mirroring_exchanges_left_and_right_and_leaves_the_rest() {
        let layout = Layout::new();
        let pair = |channel: &str, a: &str, b: &str| {
            assert_eq!(layout.mirrored_slot(channel, a), layout.slot(channel, b));
            assert_eq!(layout.mirrored_slot(channel, b), layout.slot(channel, a));
        };
        pair("flow_yaw", "left", "right");
        pair("leg_contact", "LF", "RF");
        pair("leg_joint_angle", "LH.tibia", "RH.tibia");
        pair("odor", "left.DM1", "right.DM1");
        pair("taste_leg", "LM.sugar", "RM.sugar");
        pair("body_touch", "left.wing", "right.wing");
        pair("foreleg_reach", "left", "right");
        pair("taste_labellum", "sugar", "sugar");
        pair("angular_velocity", "y", "y");
        assert!(layout.channel("jump").unwrap().1.event);
        assert!(!layout.channel("walk_turn").unwrap().1.event);
    }

    #[test]
    fn the_fine_grained_channels_for_a_jointed_body_are_there() {
        let layout = Layout::new();
        assert_eq!(layout.channel("leg_muscle").unwrap().1.elements.len(), 36);
        assert_eq!(
            layout
                .channel("wing_steering_muscle")
                .unwrap()
                .1
                .elements
                .len(),
            24
        );
        for name in ["leg_joint_angle", "leg_load", "leg_contact"] {
            assert_eq!(layout.channel(name).unwrap().1.direction, Direction::Sensor);
        }
    }
}
