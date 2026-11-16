//! Where the legs of the reduced body are, for a picture of it.
//!
//! The reduced body has no legs. Its gait stand-in ([`super::Parts::gait`])
//! keeps one number for them, where the first tripod is in its stepping cycle,
//! and says from it which feet are down. This module turns that into a place
//! for every part of a leg, so that a view can draw the stand-in stepping
//! and need not make up a pose of its own.
//!
//! **It is a picture of the stand-in and of nothing else.** Nothing here is
//! read by the body, the world or the brain: the sensors, the feet the world
//! tastes and touches with ([`super::Anatomy::feet`], fixed points of the
//! reduced body's own frame) and the run are the same with or without it.
//! It is not how a fly moves its legs. What it draws:
//!
//! - **The legs are the jointed body's** (`bodies/fly-legs.json`), standing
//!   as that body stands when it is made.
//! - **A foot that is down stays where it is on the ground.** Over the time
//!   the stand-in keeps a foot down, the body goes over it at the body's
//!   speed and turning rate, so in the body's frame the foot goes back along
//!   a straight line of that length, with the middle of the line where the
//!   foot is when the body stands. A step drawn this way is as long as the
//!   stand-in's law of stance time with speed makes it: about 0.9 mm at any
//!   speed.
//! - **A foot that is up goes forward along the same line at an even rate**,
//!   lifted by half a sine of [`LIFT`]. The lift is hand-set.
//! - **The six hinges of a leg that the jointed body drives are turned to put
//!   the foot there**, within their ranges, and the joints of the tarsus are
//!   left as they stand. Six hinges can put a foot in one place in many
//!   ways; the one drawn is the one a search from the standing pose comes to
//!   by the smallest turns. It is nobody's motor output.
//! - **No step is drawn longer than [`REACH`].** The stand-in sets one
//!   stepping rate from how fast the body goes and not from how fast it
//!   turns, so a slow body turning fast would need steps no leg can take;
//!   the feet are then drawn sliding. A body that turns on the spot is below
//!   the speed at which the stand-in steps at all, and its legs are drawn
//!   still.
//!
//! With the gait stand-in switched off, when the body stands, and in the
//! air, the legs are drawn as they stand.

use std::f64::consts::PI;
use std::sync::OnceLock;

use super::body::{State, TRIPOD};
use super::eye::rotation;
use super::jointed::{DRIVEN, FLY, HINGES};
use crate::physics::spatial::{
    ID3, M3, V3, add, cross, dot, mm, mv, rotation as turned, solve6, sub,
};
use crate::physics::{LEGS, Mechanism, quaternion_of, sin_cos};

/// How high a foot is lifted in the middle of its swing, mm. Hand-set, and
/// part of the picture only.
pub const LIFT: f64 = 0.1;
/// The longest step that is drawn, mm.
pub const REACH: f64 = 1.2;

/// One leg, as the picture needs it.
#[derive(Debug)]
struct Leg {
    /// The links of its driven hinges, outwards.
    links: [usize; DRIVEN],
    /// The middle of its foot's pad in the frame of the last of them, with
    /// the joints beyond at zero.
    foot: V3,
    /// Where the foot is in the root's frame with every joint at zero.
    rest: V3,
}

/// The jointed body's legs, read once.
#[derive(Debug)]
struct Legs {
    mechanism: Mechanism,
    /// How high the root's origin is above a floor the lowest foot touches.
    height: f64,
    legs: [Leg; 6],
}

impl Legs {
    fn new() -> Self {
        let mechanism = Mechanism::from_json(FLY).expect("the body in the crate is sound");
        let mut placed = Vec::new();
        mechanism.placed(
            (ID3, [0.0; 3]),
            &vec![0.0; mechanism.links.len()],
            &mut placed,
        );
        let mut height = f64::NEG_INFINITY;
        let legs = std::array::from_fn(|leg| {
            let links: [usize; DRIVEN] = std::array::from_fn(|joint| {
                mechanism
                    .link(&format!("{}.{}", LEGS[leg], HINGES[joint]))
                    .expect("every leg has its driven hinges")
            });
            assert!(
                mechanism.links[links[0]].parent == 0
                    && (1..DRIVEN)
                        .all(|joint| mechanism.links[links[joint]].parent == links[joint - 1] + 1),
                "a leg's driven hinges follow one another from the body"
            );
            let pad = mechanism
                .pads
                .iter()
                .find(|pad| pad.name == LEGS[leg])
                .expect("every leg has a foot");
            // Every frame has the root's axes while the joints are at zero.
            let rest = add(placed[pad.body].1, pad.at);
            height = height.max(pad.radius - rest[2]);
            Leg {
                links,
                foot: sub(rest, placed[links[DRIVEN - 1] + 1].1),
                rest,
            }
        });
        Self {
            mechanism,
            height,
            legs,
        }
    }

    /// Where a leg's foot is in the root's frame with its driven hinges at
    /// these angles, and each hinge's axis and place there.
    fn foot(&self, leg: &Leg, angles: [f64; DRIVEN]) -> (V3, [V3; DRIVEN], [V3; DRIVEN]) {
        let (mut axes, mut origin) = (ID3, [0.0; 3]);
        let (mut about, mut at) = ([[0.0; 3]; DRIVEN], [[0.0; 3]; DRIVEN]);
        for joint in 0..DRIVEN {
            let hinge = &self.mechanism.links[leg.links[joint]].joint;
            origin = add(origin, mv(&axes, hinge.at));
            about[joint] = mv(&axes, hinge.axis);
            at[joint] = origin;
            axes = mm(&axes, &turned(hinge.axis, angles[joint]));
        }
        (add(origin, mv(&axes, leg.foot)), about, at)
    }

    /// The angles of a leg's driven hinges that put its foot at a place in
    /// the root's frame, or as near to it as their ranges allow. Found from
    /// the standing pose, so the same place always gives the same angles.
    fn reach(&self, leg: &Leg, target: V3) -> [f64; DRIVEN] {
        /// What keeps a step finite where the hinges cannot move the foot
        /// the way that is asked, and picks the smallest turns among the
        /// many that would.
        const DAMPING: f64 = 1.0e-4;
        /// The most a hinge is turned in one round, rad.
        const MOST: f64 = 0.3;
        let range = |joint: usize| {
            self.mechanism.links[leg.links[joint]]
                .joint
                .range
                .unwrap_or([f64::NEG_INFINITY, f64::INFINITY])
        };
        let mut angles = [0.0; DRIVEN];
        for _ in 0..40 {
            let (foot, about, at) = self.foot(leg, angles);
            let short = sub(target, foot);
            if dot(short, short) < 1.0e-18 {
                break;
            }
            // How the foot moves as each hinge turns.
            let moves: [V3; DRIVEN] =
                std::array::from_fn(|joint| cross(about[joint], sub(foot, at[joint])));
            // A hinge at a stop that the step would push through is held, and
            // the step is found again with the others.
            let mut free = [true; DRIVEN];
            let step = loop {
                let mut a = [[0.0; DRIVEN]; DRIVEN];
                let mut b = [0.0; DRIVEN];
                for row in 0..DRIVEN {
                    if !free[row] {
                        a[row][row] = 1.0;
                        continue;
                    }
                    b[row] = dot(moves[row], short);
                    for column in 0..DRIVEN {
                        if free[column] {
                            a[row][column] = dot(moves[row], moves[column]);
                        }
                    }
                    a[row][row] += DAMPING;
                }
                let mut step = solve6(&a, &b);
                let largest = step.iter().fold(0.0_f64, |most, turn| most.max(turn.abs()));
                if largest > MOST {
                    step = step.map(|turn| turn * MOST / largest);
                }
                let mut held = false;
                for joint in 0..DRIVEN {
                    let [low, high] = range(joint);
                    let next = angles[joint] + step[joint];
                    if free[joint]
                        && ((next > high && angles[joint] >= high)
                            || (next < low && angles[joint] <= low))
                    {
                        free[joint] = false;
                        held = true;
                    }
                }
                if !held {
                    break step;
                }
            };
            for joint in 0..DRIVEN {
                let [low, high] = range(joint);
                angles[joint] = (angles[joint] + step[joint]).clamp(low, high);
            }
        }
        angles
    }
}

fn legs() -> &'static Legs {
    static LEGS: OnceLock<Legs> = OnceLock::new();
    LEGS.get_or_init(Legs::new)
}

/// Where a leg's foot is in the body's frame, measured from where it is when
/// the body stands: how far along its step, and how high.
///
/// `phase` is where the leg is in its cycle, `duty` the share of the cycle it
/// is down for, and `step` the line it goes back along while it is down.
fn footing(phase: f64, duty: f64, step: [f64; 2]) -> V3 {
    let (along, lift) = if phase < duty {
        (0.5 - phase / duty, 0.0)
    } else {
        let swing = (phase - duty) / (1.0 - duty);
        (swing - 0.5, LIFT * sin_cos(PI * swing).0)
    };
    [step[0] * along, step[1] * along, lift]
}

/// The places of the reduced body's parts, as [`super::Body::poses`] gives
/// them: the root and then each link of the jointed body's description.
///
/// `stepping` is the time a foot is down in a step, seconds, and the share of
/// the step's cycle that is; `None` if the legs are not stepping.
pub(super) fn poses(state: &State, stepping: Option<(f64, f64)>, out: &mut Vec<[f64; 7]>) {
    let legs = legs();
    let mut angles = vec![0.0; legs.mechanism.links.len()];
    if let Some((stance, duty)) = stepping {
        for (index, leg) in legs.legs.iter().enumerate() {
            // How fast the body goes over the ground at this foot, in its own
            // frame, and so how far while the foot is down.
            let mut step = [
                (state.speed - state.yaw_rate * leg.rest[1]) * stance,
                (state.side_speed + state.yaw_rate * leg.rest[0]) * stance,
            ];
            let length = step[0].hypot(step[1]);
            if length > REACH {
                step = step.map(|part| part * REACH / length);
            }
            let phase = (state.leg_phase + TRIPOD[index]).fract();
            let found = legs.reach(leg, add(leg.rest, footing(phase, duty, step)));
            for joint in 0..DRIVEN {
                angles[leg.links[joint]] = found[joint];
            }
        }
    }
    let [forward, left, up] = rotation(state.yaw, state.pitch, state.roll);
    let axes: M3 = std::array::from_fn(|row| [forward[row], left[row], up[row]]);
    let [x, y, z] = state.position;
    let mut placed = Vec::with_capacity(angles.len() + 1);
    legs.mechanism
        .placed((axes, [x, y, z + legs.height]), &angles, &mut placed);
    out.extend(placed.iter().map(|(axes, at)| {
        let [w, x, y, z] = quaternion_of(axes);
        [at[0], at[1], at[2], w, x, y, z]
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far a leg's foot is from where it is asked to be, mm.
    fn short(legs: &Legs, leg: &Leg, offset: V3) -> f64 {
        let target = add(leg.rest, offset);
        let (foot, _, _) = legs.foot(leg, legs.reach(leg, target));
        let short = sub(target, foot);
        dot(short, short).sqrt()
    }

    #[test]
    fn a_foot_that_is_down_is_where_the_step_puts_it() {
        let legs = legs();
        for (index, leg) in legs.legs.iter().enumerate() {
            let (foot, _, _) = legs.foot(leg, [0.0; DRIVEN]);
            assert!(sub(foot, leg.rest).iter().all(|part| part.abs() < 1e-12));
            // The whole of a step of the length the stand-in gives, straight
            // and to the side: the foot is on its line and on the ground.
            for part in 0..=20 {
                let along = f64::from(part) / 20.0 - 0.5;
                for step in [[0.95, 0.0], [0.0, 0.3], [0.7, 0.3], [-0.4, -0.3]] {
                    let missed = short(legs, leg, [step[0] * along, step[1] * along, 0.0]);
                    assert!(
                        missed < 0.06,
                        "{}: {step:?} at {along}: {missed}",
                        LEGS[index]
                    );
                    if step == [0.95, 0.0] {
                        assert!(missed < 1e-6, "{}: {along}: {missed}", LEGS[index]);
                    }
                }
            }
        }
    }

    #[test]
    fn a_lifted_foot_is_as_near_as_the_joints_allow() {
        let legs = legs();
        let mut worst = [0.0_f64; 6];
        for (index, leg) in legs.legs.iter().enumerate() {
            for part in 0..=40 {
                let phase = 0.5 + 0.5 * f64::from(part) / 40.0;
                let missed = short(legs, leg, footing(phase, 0.5, [0.95, 0.0]));
                worst[index] = worst[index].max(missed);
            }
            // Within its ranges every angle, whatever is asked.
            for target in [[3.0, 0.0, 0.0], [0.0, 0.0, 2.0], [-2.0, -2.0, -2.0]] {
                let angles = legs.reach(leg, add(leg.rest, target));
                for (angle, link) in angles.iter().zip(leg.links) {
                    let [low, high] = legs.mechanism.links[link].joint.range.unwrap();
                    assert!((low..=high).contains(angle));
                }
            }
        }
        // Every foot is lifted as asked.
        for leg in 0..6 {
            assert!(worst[leg] < 1e-6, "{}: {}", LEGS[leg], worst[leg]);
        }
    }

    /// With the three hinges the body had at first (one upright axis at the
    /// body, the femur, the tibia) a front foot behind where it stands could
    /// be lifted by 0.03 mm at most (`findings.md`, entry 31). With the
    /// flybody model's hinges every foot can be lifted well clear anywhere
    /// along a step.
    #[test]
    fn every_foot_can_be_lifted_anywhere_along_its_step() {
        let legs = legs();
        for (index, leg) in legs.legs.iter().enumerate() {
            let mut least = f64::INFINITY;
            for along in [-0.45, 0.0, 0.45] {
                // The most it can be lifted there, to a hundredth of a
                // millimetre, by this search from the standing pose.
                let (mut low, mut high) = (0.0, 2.0);
                while high - low > 0.01 {
                    let middle = 0.5 * (low + high);
                    if short(legs, leg, [along, 0.0, middle]) < 1e-4 {
                        low = middle;
                    } else {
                        high = middle;
                    }
                }
                println!("{} at {along}: lifted {low:.2} mm", LEGS[index]);
                least = least.min(low);
            }
            assert!(least > 0.3, "{}: {least}", LEGS[index]);
        }
    }

    #[test]
    fn a_cycle_ends_where_it_starts() {
        let step = [0.9, 0.2];
        let start = footing(0.0, 0.7, step);
        let end = footing(1.0 - 1e-12, 0.7, step);
        assert!(sub(start, end).iter().all(|part| part.abs() < 1e-9));
        // Down: from the front of the step to the back, on the ground.
        assert_eq!(footing(0.0, 0.7, step), [0.45, 0.1, 0.0]);
        let back = footing(0.7 - 1e-12, 0.7, step);
        assert!((back[0] + 0.45).abs() < 1e-9 && back[2] == 0.0);
        // Up: highest half way.
        let top = footing(0.85, 0.7, step);
        assert!((top[2] - LIFT).abs() < 1e-9 && top[0].abs() < 1e-9);
    }
}
