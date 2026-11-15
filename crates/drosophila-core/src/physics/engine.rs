//! The engine: one mechanism, stepped.
//!
//! - **Dynamics**: Featherstone's articulated-body algorithm, which finds the
//!   accelerations of a tree of bodies in a number of operations in proportion
//!   to its joints, without forming a mass matrix.
//! - **Integration**: velocities first, then positions with the new
//!   velocities (semi-implicit Euler). Of first order.
//! - **Stiff forces are taken at the end of the step.** A servo, a joint's
//!   spring and damper, a stop and the ground are springs and dampers. Taken
//!   at the start of a step, a stiff one on a light part overshoots unless
//!   the step is very short. Each is taken instead as what it will be once
//!   the part has moved for the step: the force is worked out from where the
//!   part will be at its present speed, and how it changes with the
//!   acceleration becomes an inertia, `dt*damping + dt^2*stiffness`, added to
//!   the joint or to the body at the point. The step then need not shrink
//!   for a stiff spring. The idea is that of MuJoCo's `discrete` integrator
//!   (its documentation, "Computation", under the integrators), applied here
//!   to plain springs; for a joint it is the "stable PD" of Tan, Liu and Turk
//!   (2011), from memory.
//! - **The ground** is a spring and a damper along its normal, and along it a
//!   spring to the point where the pad took hold, so that a foot that grips
//!   does not creep. What the grip can hold is limited by friction; past
//!   that the pad slides and its hold moves with it. A sliding pad's
//!   friction is taken at the start of the step, which is the one force here
//!   that is.
//!
//! Nothing is allocated in a step.

// Matrix arithmetic written by index reads as the mathematics does.
#![allow(clippy::needless_range_loop)]

use super::mechanism::{Mechanism, PhysicsError};
use super::spatial::{
    ID3, M3, M6, Transform, V3, V6, add, add6, cross, cross_force, cross_motion, dot, dot6, head,
    join, m6v, matrix_of, mtv, mv, rotation, scale, skew, solve6, spatial_inertia, tail, transpose,
    turned,
};

/// The ground: a flat floor at height 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    /// Force per millimetre a pad is pressed in, and per millimetre it is
    /// pulled along from where it took hold.
    pub stiffness: f64,
    /// Force per millimetre per second.
    pub damping: f64,
    /// The most a grip holds, as a share of the force pressing the pad down.
    pub friction: f64,
}

impl Default for Ground {
    /// Stiff enough that a fly's foot sinks a few micrometres. Hand-set.
    fn default() -> Self {
        Self {
            stiffness: 4.0e5,
            damping: 48.0,
            friction: 1.0,
        }
    }
}

/// What holds a joint at the ends of its range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stops {
    pub stiffness: f64,
    pub damping: f64,
}

impl Default for Stops {
    /// Hand-set.
    fn default() -> Self {
        Self {
            stiffness: 5.0e5,
            damping: 500.0,
        }
    }
}

/// What drives one joint for one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drive {
    /// A servo: torque `stiffness * (target - angle) - damping * speed`,
    /// held to `limit` either way.
    pub target: f64,
    pub stiffness: f64,
    pub damping: f64,
    pub limit: f64,
    /// A torque as it is, for what is not a servo.
    pub torque: f64,
}

impl Default for Drive {
    /// Nothing: the joint swings on what the mechanism gives it.
    fn default() -> Self {
        Self {
            target: 0.0,
            stiffness: 0.0,
            damping: 0.0,
            limit: f64::INFINITY,
            torque: 0.0,
        }
    }
}

/// Everything worked out in a step, kept so that a step allocates nothing.
#[derive(Debug, Clone, Default)]
struct Scratch {
    transforms: Vec<Transform>,
    velocity: Vec<V6>,
    bias: Vec<V6>,
    force: Vec<V6>,
    added: Vec<M6>,
    inertia: Vec<M6>,
    carried: Vec<V6>,
    lever: Vec<V6>,
    denominator: Vec<f64>,
    torque: Vec<f64>,
    acceleration: Vec<V6>,
}

/// One mechanism in the world. See the module's documentation.
#[derive(Debug, Clone)]
pub struct Engine {
    mechanism: Mechanism,
    /// The spatial inertia of each body in its own frame: the root's, then
    /// each link's.
    inertias: Vec<M6>,
    pub gravity: V3,
    pub ground: Ground,
    /// The height of the floor.
    pub floor: f64,
    pub stops: Stops,
    /// The root's attitude as a unit quaternion (scalar first), its place,
    /// and its velocity in its own frame: turning, then moving.
    orientation: [f64; 4],
    position: V3,
    velocity: V6,
    angles: Vec<f64>,
    speeds: Vec<f64>,
    /// For each pad that grips: where on the ground it took hold.
    holds: Vec<Option<[f64; 2]>>,
    /// The force of the ground on each pad in the last step, in the world.
    pressed: Vec<V3>,
    time: f64,
    /// Each body's axes (as columns, body to world) and origin in the world.
    placed: Vec<(M3, V3)>,
    scratch: Scratch,
}

impl Engine {
    /// A mechanism at rest at the origin, upright, its joints at zero, under
    /// the gravity of the Earth along -z.
    pub fn new(mechanism: Mechanism) -> Result<Self, PhysicsError> {
        mechanism.check()?;
        let bodies = mechanism.links.len() + 1;
        let mut inertias = Vec::with_capacity(bodies);
        inertias.push(spatial_inertia(
            mechanism.root.mass,
            [0.0; 3],
            &mechanism.root.inertia,
        ));
        for link in &mechanism.links {
            inertias.push(spatial_inertia(link.mass, link.centre, &link.inertia));
        }
        let identity = Transform {
            e: ID3,
            r: [0.0; 3],
        };
        let mut engine = Self {
            inertias,
            gravity: [0.0, 0.0, -9810.0],
            ground: Ground::default(),
            floor: 0.0,
            stops: Stops::default(),
            orientation: [1.0, 0.0, 0.0, 0.0],
            position: [0.0; 3],
            velocity: [0.0; 6],
            angles: vec![0.0; bodies - 1],
            speeds: vec![0.0; bodies - 1],
            holds: vec![None; mechanism.pads.len()],
            pressed: vec![[0.0; 3]; mechanism.pads.len()],
            time: 0.0,
            placed: vec![(ID3, [0.0; 3]); bodies],
            scratch: Scratch {
                transforms: vec![identity; bodies - 1],
                velocity: vec![[0.0; 6]; bodies],
                bias: vec![[0.0; 6]; bodies],
                force: vec![[0.0; 6]; bodies],
                added: vec![[[0.0; 6]; 6]; bodies],
                inertia: vec![[[0.0; 6]; 6]; bodies],
                carried: vec![[0.0; 6]; bodies],
                lever: vec![[0.0; 6]; bodies - 1],
                denominator: vec![0.0; bodies - 1],
                torque: vec![0.0; bodies - 1],
                acceleration: vec![[0.0; 6]; bodies],
            },
            mechanism,
        };
        engine.place_bodies();
        Ok(engine)
    }

    /// Puts the mechanism somewhere, at rest: the root's place and attitude
    /// (a unit quaternion, scalar first) and every joint's angle.
    pub fn place(
        &mut self,
        position: V3,
        orientation: [f64; 4],
        angles: &[f64],
    ) -> Result<(), PhysicsError> {
        if angles.len() != self.angles.len() {
            return Err(PhysicsError(format!(
                "{} has {} joints and was given {} angles",
                self.mechanism.name,
                self.angles.len(),
                angles.len()
            )));
        }
        self.position = position;
        self.orientation = turned(orientation, [0.0; 3]);
        self.angles.copy_from_slice(angles);
        self.speeds.fill(0.0);
        self.velocity = [0.0; 6];
        self.holds.fill(None);
        self.pressed.fill([0.0; 3]);
        self.place_bodies();
        Ok(())
    }

    /// Moves the root to another place and attitude and leaves everything
    /// else as it is: the joints, and every velocity. For something outside
    /// that moves the body (a wall it may not pass, a hand). Pads lose their
    /// hold.
    pub fn set_root(&mut self, position: V3, orientation: [f64; 4]) {
        self.position = position;
        self.orientation = turned(orientation, [0.0; 3]);
        self.holds.fill(None);
        self.place_bodies();
    }

    /// Sets it moving: the root's turning rate and velocity, both in its own
    /// frame, and every joint's speed.
    pub fn set_moving(
        &mut self,
        turning: V3,
        moving: V3,
        speeds: &[f64],
    ) -> Result<(), PhysicsError> {
        if speeds.len() != self.speeds.len() {
            return Err(PhysicsError(format!(
                "{} has {} joints and was given {} speeds",
                self.mechanism.name,
                self.speeds.len(),
                speeds.len()
            )));
        }
        self.velocity = join(turning, moving);
        self.speeds.copy_from_slice(speeds);
        Ok(())
    }

    /// Where every body is in the world.
    fn place_bodies(&mut self) {
        self.placed[0] = (matrix_of(self.orientation), self.position);
        for (index, link) in self.mechanism.links.iter().enumerate() {
            let (axes, origin) = self.placed[link.parent];
            self.placed[index + 1] = (
                crate::physics::spatial::mm(&axes, &rotation(link.joint.axis, self.angles[index])),
                add(origin, mv(&axes, link.joint.at)),
            );
        }
    }

    /// The velocity of every body in its own frame, into `out`.
    fn body_velocities(&self, out: &mut [V6]) {
        out[0] = self.velocity;
        for (index, link) in self.mechanism.links.iter().enumerate() {
            let transform = Transform {
                e: transpose(&rotation(link.joint.axis, self.angles[index])),
                r: link.joint.at,
            };
            let joint = join(scale(link.joint.axis, self.speeds[index]), [0.0; 3]);
            out[index + 1] = add6(&transform.motion(&out[link.parent]), &joint);
        }
    }

    /// One step of `dt` seconds, with one drive for each joint.
    ///
    /// # Panics
    /// If the number of drives is not the number of joints.
    pub fn step(&mut self, dt: f64, drives: &[Drive]) {
        let joints = self.mechanism.links.len();
        assert_eq!(drives.len(), joints, "one drive for each joint");
        let mut work = std::mem::take(&mut self.scratch);
        let (k, c) = (self.ground.stiffness, self.ground.damping);

        // The velocity of every body, outwards from the root.
        work.velocity[0] = self.velocity;
        for (index, link) in self.mechanism.links.iter().enumerate() {
            let transform = Transform {
                e: transpose(&rotation(link.joint.axis, self.angles[index])),
                r: link.joint.at,
            };
            let joint = join(scale(link.joint.axis, self.speeds[index]), [0.0; 3]);
            work.velocity[index + 1] = add6(&transform.motion(&work.velocity[link.parent]), &joint);
            work.bias[index + 1] = cross_motion(&work.velocity[index + 1], &joint);
            work.transforms[index] = transform;
        }

        // Forces from outside: each body's weight, and the ground at each pad.
        for body in 0..=joints {
            let (mass, centre) = if body == 0 {
                (self.mechanism.root.mass, [0.0; 3])
            } else {
                let link = &self.mechanism.links[body - 1];
                (link.mass, link.centre)
            };
            let weight = mtv(&self.placed[body].0, scale(self.gravity, mass));
            work.force[body] = join(cross(centre, weight), weight);
            work.added[body] = [[0.0; 6]; 6];
        }
        for (index, pad) in self.mechanism.pads.iter().enumerate() {
            let (axes, origin) = self.placed[pad.body];
            let at = add(origin, mv(&axes, pad.at));
            let depth = self.floor + pad.radius - at[2];
            self.pressed[index] = [0.0; 3];
            if depth <= 0.0 {
                self.holds[index] = None;
                continue;
            }
            let spatial = &work.velocity[pad.body];
            let speed = mv(&axes, add(tail(spatial), cross(head(spatial), pad.at)));
            // The force as it will be once the pad has moved for the step at
            // its present speed.
            let normal = (k * (depth - dt * speed[2]) - c * speed[2]).max(0.0);
            if normal == 0.0 {
                self.holds[index] = None;
                continue;
            }
            let hold = *self.holds[index].get_or_insert([at[0], at[1]]);
            let mut along = [
                -k * (at[0] + dt * speed[0] - hold[0]) - c * speed[0],
                -k * (at[1] + dt * speed[1] - hold[1]) - c * speed[1],
            ];
            let size = (along[0] * along[0] + along[1] * along[1]).sqrt();
            let most = self.ground.friction * normal;
            let grips = size <= most;
            if !grips {
                // It slides: the hold moves to where the spring is at its
                // limit.
                let keep = most / size;
                along = [along[0] * keep, along[1] * keep];
                self.holds[index] = Some([
                    at[0] + (along[0] + c * speed[0]) / k,
                    at[1] + (along[1] + c * speed[1]) / k,
                ]);
            }
            let world = [along[0], along[1], normal];
            self.pressed[index] = world;
            let force = mtv(&axes, world);
            work.force[pad.body] = add6(&work.force[pad.body], &join(cross(pad.at, force), force));
            // What the force's change with the acceleration adds to the body:
            // an inertia at the pad, along each direction in which it is held.
            let weight = dt * c + dt * dt * k;
            let held = [
                if grips { weight } else { 0.0 },
                if grips { weight } else { 0.0 },
                weight,
            ];
            let lever = skew(pad.at);
            // Each row gives one direction in the world of the pad's velocity,
            // from the body's spatial velocity.
            let mut to_pad = [[0.0; 6]; 3];
            for a in 0..3 {
                for b in 0..3 {
                    to_pad[a][b] = -(axes[a][0] * lever[0][b]
                        + axes[a][1] * lever[1][b]
                        + axes[a][2] * lever[2][b]);
                    to_pad[a][b + 3] = axes[a][b];
                }
            }
            let added = &mut work.added[pad.body];
            for a in 0..6 {
                for b in 0..6 {
                    added[a][b] += to_pad[0][a] * held[0] * to_pad[0][b]
                        + to_pad[1][a] * held[1] * to_pad[1][b]
                        + to_pad[2][a] * held[2] * to_pad[2][b];
                }
            }
        }

        // Articulated inertias and the forces they carry, inwards.
        for body in 0..=joints {
            let momentum = m6v(&self.inertias[body], &work.velocity[body]);
            let turning = cross_force(&work.velocity[body], &momentum);
            for a in 0..6 {
                work.carried[body][a] = turning[a] - work.force[body][a];
                for b in 0..6 {
                    work.inertia[body][a][b] = self.inertias[body][a][b] + work.added[body][a][b];
                }
            }
        }
        for index in (0..joints).rev() {
            let link = &self.mechanism.links[index];
            let hinge = &link.joint;
            let drive = &drives[index];
            let (angle, speed) = (self.angles[index], self.speeds[index]);
            let axis = join(hinge.axis, [0.0; 3]);
            let lever = m6v(&work.inertia[index + 1], &axis);
            // Everything on the joint that is a spring or a damper, taken at
            // the end of the step. A servo at its limit is a plain torque.
            let ahead = angle + dt * speed;
            let mut spring = hinge.spring;
            let mut damper = hinge.damper;
            let mut torque =
                hinge.spring * (hinge.rest - ahead) - hinge.damper * speed + drive.torque;
            let servo = drive.stiffness * (drive.target - ahead) - drive.damping * speed;
            if servo.abs() <= drive.limit {
                torque += servo;
                spring += drive.stiffness;
                damper += drive.damping;
            } else {
                torque += servo.signum() * drive.limit;
            }
            if let Some([low, high]) = hinge.range {
                let past = if angle < low {
                    Some(low)
                } else if angle > high {
                    Some(high)
                } else {
                    None
                };
                if let Some(end) = past {
                    torque += self.stops.stiffness * (end - ahead) - self.stops.damping * speed;
                    spring += self.stops.stiffness;
                    damper += self.stops.damping;
                }
            }
            let denominator = dot6(&axis, &lever) + damper * dt + spring * dt * dt + hinge.armature;
            let net = torque - dot6(&axis, &work.carried[index + 1]);
            let mut inner = work.inertia[index + 1];
            for a in 0..6 {
                for b in 0..6 {
                    inner[a][b] -= lever[a] * lever[b] / denominator;
                }
            }
            let mut passed = add6(
                &work.carried[index + 1],
                &m6v(&inner, &work.bias[index + 1]),
            );
            for a in 0..6 {
                passed[a] += lever[a] * net / denominator;
            }
            let back = work.transforms[index].inertia_back(&inner);
            let force_back = work.transforms[index].force_back(&passed);
            for a in 0..6 {
                work.carried[link.parent][a] += force_back[a];
                for b in 0..6 {
                    work.inertia[link.parent][a][b] += back[a][b];
                }
            }
            work.lever[index] = lever;
            work.denominator[index] = denominator;
            work.torque[index] = net;
        }

        // Accelerations, outwards; then velocities, then positions with the
        // new velocities.
        let minus: V6 = std::array::from_fn(|a| -work.carried[0][a]);
        work.acceleration[0] = solve6(&work.inertia[0], &minus);
        for (index, link) in self.mechanism.links.iter().enumerate() {
            let carried = add6(
                &work.transforms[index].motion(&work.acceleration[link.parent]),
                &work.bias[index + 1],
            );
            let turning =
                (work.torque[index] - dot6(&work.lever[index], &carried)) / work.denominator[index];
            work.acceleration[index + 1] =
                add6(&carried, &join(scale(link.joint.axis, turning), [0.0; 3]));
            self.speeds[index] += dt * turning;
            self.angles[index] += dt * self.speeds[index];
        }
        for a in 0..6 {
            self.velocity[a] += dt * work.acceleration[0][a];
        }
        self.orientation = turned(self.orientation, scale(head(&self.velocity), dt));
        let axes = matrix_of(self.orientation);
        self.position = add(self.position, scale(mv(&axes, tail(&self.velocity)), dt));
        self.time += dt;
        self.scratch = work;
        self.place_bodies();
    }

    pub fn mechanism(&self) -> &Mechanism {
        &self.mechanism
    }

    /// Seconds stepped since it was made.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// The root's place in the world.
    pub fn position(&self) -> V3 {
        self.position
    }

    /// The root's attitude, a unit quaternion, scalar first.
    pub fn orientation(&self) -> [f64; 4] {
        self.orientation
    }

    /// The root's turning rate and velocity, both in its own frame.
    pub fn velocity(&self) -> (V3, V3) {
        (head(&self.velocity), tail(&self.velocity))
    }

    pub fn angles(&self) -> &[f64] {
        &self.angles
    }

    pub fn speeds(&self) -> &[f64] {
        &self.speeds
    }

    /// A body's axes in the world (as columns) and its origin. Body 0 is the
    /// root; link `i` is body `i + 1`.
    pub fn body(&self, body: usize) -> (M3, V3) {
        self.placed[body]
    }

    /// Where a pad's centre is in the world.
    pub fn pad(&self, pad: usize) -> V3 {
        let pad = &self.mechanism.pads[pad];
        let (axes, origin) = self.placed[pad.body];
        add(origin, mv(&axes, pad.at))
    }

    /// The force of the ground on a pad in the last step, in the world.
    pub fn pressed(&self, pad: usize) -> V3 {
        self.pressed[pad]
    }

    /// Whether every number of its state is still a number.
    pub fn sound(&self) -> bool {
        self.position
            .iter()
            .chain(&self.velocity)
            .chain(&self.orientation)
            .chain(&self.angles)
            .chain(&self.speeds)
            .all(|value| value.is_finite())
    }

    /// The energy of its motion, and its energy of height under its gravity.
    pub fn energy(&self) -> (f64, f64) {
        let mut velocity = vec![[0.0; 6]; self.inertias.len()];
        self.body_velocities(&mut velocity);
        let mut kinetic = 0.0;
        let mut potential = 0.0;
        for (body, speed) in velocity.iter().enumerate() {
            kinetic += 0.5 * dot6(speed, &m6v(&self.inertias[body], speed));
            let (mass, centre) = self.mass_of(body);
            let (axes, origin) = self.placed[body];
            potential -= mass * dot(self.gravity, add(origin, mv(&axes, centre)));
        }
        (kinetic, potential)
    }

    /// The momentum of the whole in the world.
    pub fn momentum(&self) -> V3 {
        let mut velocity = vec![[0.0; 6]; self.inertias.len()];
        self.body_velocities(&mut velocity);
        let mut total = [0.0; 3];
        for (body, speed) in velocity.iter().enumerate() {
            let (mass, centre) = self.mass_of(body);
            let at_centre = add(tail(speed), cross(head(speed), centre));
            total = add(total, scale(mv(&self.placed[body].0, at_centre), mass));
        }
        total
    }

    fn mass_of(&self, body: usize) -> (f64, V3) {
        if body == 0 {
            (self.mechanism.root.mass, [0.0; 3])
        } else {
            let link = &self.mechanism.links[body - 1];
            (link.mass, link.centre)
        }
    }

    /// A hash of the whole state, bit for bit: for checking that a run is the
    /// run it was.
    pub fn hash(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |value: f64| {
            for byte in value.to_bits().to_le_bytes() {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
            }
        };
        for &value in self
            .orientation
            .iter()
            .chain(&self.position)
            .chain(&self.velocity)
            .chain(&self.angles)
            .chain(&self.speeds)
        {
            eat(value);
        }
        for hold in &self.holds {
            let [x, y] = hold.unwrap_or([f64::NAN, f64::NAN]);
            eat(x);
            eat(y);
        }
        hash
    }
}
